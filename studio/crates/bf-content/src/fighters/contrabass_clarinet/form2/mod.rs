//! CONTRABASS CLARINET's second form in the picture: THE TUGBOAT. The clarinet's ball sits in a small round tug whose funnel is the
//! folded silver clarinet itself; a tow rope runs from its stern over the far corner post into a bank of fog, and what is on the
//! other end shows only its lights until BIGGER BOAT, or until the tug has won. What it does when is read once from the fight's
//! events (`show.rs`); here is where the tug, its ball and the enemy are at any moment; `scene.rs` draws the picture of it from the
//! parts in the other files.
//!
//! The tug's place in the fight is the point of the floor under its ball. The picture lifts the ball from there into its seat.

use bf_core::dmath::{self as dm, PI};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{FrameCtx, Phase};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::title::layout::Layout;

#[path = "../../harp/form2/canvas.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod canvas;

mod fog;
mod kraken;
mod mine;
mod panel;
mod rope;
mod scene;
#[cfg(test)]
mod sheets;
mod ship;
mod show;
mod solid;
mod tug;
mod water;

use canvas::{P2, Rgb};
use show::{Show, W2, between, go, jolt};
use tug::Tug;

/// The outline round everything.
const INK: Rgb = [8, 12, 22];
/// A ball's radius in pixels where the tug is drawn at its own size.
const RP: f64 = 21.6;
/// How high a ball is lifted at most (ring units); what lies higher is moved up the picture instead, or it would swell.
const HIGHEST: f64 = 2.8;
/// The far corner's post: its place on the floor, and how high its top is.
const POST: W2 = [-3.24, -3.24];
const POST_TOP: f64 = 1.42;
/// The fields in which the picture's state of its ball carries the tug's own place from [`Second::state`] to the drawing.
const AT: [&str; 2] = ["kc_x", "kc_z"];

/// The seconds after the freeze of a K.O. it loses: the rope goes tight, its motor strains, it gives up.
const TIGHT: f64 = 0.05;
const STRAINS: f64 = 0.45;
const GIVES_UP: f64 = 1.5;
/// And how long before the video begins again it comes back out of the fog.
const RETURNS: f64 = 1.05;

/// The second form's look.
#[derive(Clone, Debug)]
pub(super) struct Second {
    k: usize,
    show: Show,
}

/// The tug at one moment.
#[derive(Clone, Copy, Debug)]
struct Boat {
    tug: Tug,
    /// The floor under its ball.
    at: W2,
    /// It is in the fog: behind the pale puffs.
    in_fog: bool,
}

/// Where a point of the ring is on the picture.
fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// How big things are drawn at `q`.
fn scale(cam: &Cam, q: W2) -> f64 {
    R * cam.f / cam.depth(&[to_world(q[0], q[1], R)])[0] / RP
}

fn depth(cam: &Cam, q: W2) -> f64 {
    cam.depth(&[to_world(q[0], q[1], R)])[0]
}

/// Whether the second form's ACCORDION has folded its ball up: it draws all of it itself then, and there is no boat.
fn folded(st: &BallState) -> bool {
    st.scale < 0.05
}

fn mix(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// Puts a ball's middle on the pixel `to`: moves its place to the side and lifts it.
fn put(st: &mut BallState, cam: &Cam, to: P2) {
    let aside = |p: W2, x: f64, d: f64| {
        let q = show::spot(x, d);
        [p[0] + q[0], p[1] + q[1]]
    };
    for i in 0..8 {
        let high = i > 3 && st.lift >= HIGHEST;
        let at = |x: f64, h: f64| {
            let (d, h) = if high { (-h, 0.0) } else { (0.0, h) };
            px(cam, aside(st.p, x, d), R + st.lift + h)
        };
        let (from, side, up) = (at(0.0, 0.0), at(0.1, 0.0), at(0.0, 0.1));
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let h = 0.1 * dy / (up.1 - from.1);
        let x = 0.1 * (dx - (up.0 - from.0) * h / 0.1) / (side.0 - from.0);
        st.p = aside(st.p, x, if high { -h } else { 0.0 });
        if !high {
            st.lift = (st.lift + h).min(HIGHEST);
        }
        if dx.abs() + dy.abs() < 0.05 {
            break;
        }
    }
}

impl Second {
    /// The tug of side `k`, if this fight was fought in its form.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Option<Second> {
        Show::read(p, k).map(|show| Second { k, show })
    }

    /// Where the fight has fighter `k` at `t`.
    fn fight(p: &PictureCtx, k: usize, t: f64) -> W2 {
        p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), k)
    }

    // ------------------------------------------------------------------------------------------------ the tug

    /// Where its bow points (the engine's angle).
    fn heading(&self, p: &PictureCtx, t: f64) -> f64 {
        let s = &self.show;
        let c = p.corner0[self.k];
        // in its corner it looks at the middle
        let home = dm::atan2(-c[1], -c[0]);
        let turn = |a: f64, b: f64, u: f64| a + bf_core::py::wrap_pi(b - a) * u;
        if t < s.t_fight {
            return home;
        }
        let now = s.pose(s.run(t).min(s.t_ko)).th;
        if t < s.t_hs {
            return turn(home, now, go(t, s.t_fight, s.t_fight + 0.35));
        }
        let shown = if s.won {
            // it turns round to us, a little aside, so that one sees who it is
            turn(now, 0.25 * PI + 0.75, go(t, s.t_hs + 0.15, s.t_hs + 1.5))
        } else {
            let q = p.p_ko[self.k];
            let away = dm::atan2(q[1] - POST[1], q[0] - POST[0]);
            turn(now, away, go(t, s.t_hs + TIGHT, s.t_hs + 0.55))
        };
        turn(shown, home, go(t, s.t_glide, s.t_rev - 0.1))
    }

    /// The tug at the video's time `t` with its place in the fight at `at`; `None` while the fog has it.
    fn boat(&self, p: &PictureCtx, cam: &Cam, t: f64, at: W2) -> Option<Boat> {
        let s = &self.show;
        let r = s.run(t);
        let fighting = (s.t_fight..s.t_hs).contains(&t);
        let pose = s.pose(r.min(s.t_ko));
        let mut tug = Tug {
            at: px(cam, at, 0.0),
            s: scale(cam, at),
            th: self.heading(p, t),
            roll: 0.035 * dm::sin(2.3 * r),
            pitch: 0.028 * dm::sin(1.7 * r + 0.8),
            lights: s.wide(t) > 0.45,
            ..Tug::default()
        };
        if fighting {
            self.moves(&mut tug, r, pose);
            if let Some((b, u)) = s.column(r).filter(|c| c.0.2 == 1 || c.0.2 == 3) {
                self.rides(cam, &mut tug, b.1, u);
            }
        } else if t >= s.t_hs {
            for w in &s.calls {
                tug.funnel = tug.funnel.max(swell(t - w));
            }
        }
        let mut boat = Boat { tug, at, in_fog: false };
        if !s.won && t >= s.t_hs && t < s.t_glide {
            self.lost(p, cam, t, &mut boat)?;
        }
        Some(boat)
    }

    /// How it leans, rears and swells in the fight.
    fn moves(&self, tug: &mut Tug, r: f64, pose: show::Pose) {
        let s = &self.show;
        tug.roll = (tug.roll - 0.022 * s.turns(r)).clamp(-0.12, 0.12);
        let push = (pose.v / 5.0).clamp(-1.0, 1.0);
        tug.pitch += if push > 0.0 { 0.075 * push } else { 0.05 * push };
        tug.pitch += 0.13 * s.bulge(r) * if (8..=10).contains(&pose.mode) { 1.0 } else { -0.4 };
        let flat = if pose.foe == 1 { 0.55 } else { 0.0 };
        let hit = s
            .bomps
            .iter()
            .filter(|b| b.2)
            .map(|b| jolt(r, b.0, 0.4))
            .fold(0.0, f64::max);
        let bump = s
            .mines
            .iter()
            .flat_map(|m| m.touches.iter().filter(|q| q.2 == 1).map(|q| jolt(r, q.0, 0.25)))
            .chain(s.liners.iter().filter_map(|m| m.boop).map(|q| jolt(r, q.0, 0.4)))
            .fold(0.0, f64::max);
        tug.squash = (flat + 0.5 * hit + 0.8 * bump).min(1.0);
        for q in &s.toots {
            tug.funnel = tug.funnel.max(swell(r - q.0));
        }
        // the rope has it: it hops
        for (t0, _) in &s.twangs {
            let u = (r - t0) / 0.30;
            if (0.0..1.0).contains(&u) {
                tug.lift = tug.lift.max(4.0 * 0.55 * u * (1.0 - u));
            }
        }
        if s.spins(r) {
            tug.roll = 0.11 * dm::sin(19.0 * r);
        }
    }

    /// The mine has blown it up: it sits on the column of water, and comes down beside it.
    fn rides(&self, cam: &Cam, tug: &mut Tug, b: W2, u: f64) {
        let s = scale(cam, b);
        let foot = px(cam, b, 0.0);
        let top = mine::column_top(foot, u, s);
        let on = go(u, 0.0, 0.05) * (1.0 - go(u, 0.55, 0.9));
        tug.at = (tug.at.0 + (foot.0 - tug.at.0) * on, tug.at.1 + (foot.1 - tug.at.1) * on);
        tug.lift = ((foot.1 - top.1) / s - 24.0).max(0.0) / solid::KZ;
        tug.roll = 0.11 * dm::sin(9.0 * u);
        tug.pitch = 0.14 * dm::sin(7.0 * u + 0.5);
    }

    /// It has lost: whoever is on the other end of the rope notices nothing and takes it along, stern first.
    fn lost(&self, p: &PictureCtx, cam: &Cam, t: f64, boat: &mut Boat) -> Option<()> {
        let s = &self.show;
        let u = t - s.t_hs;
        let from = p.p_ko[self.k];
        let gone = show::LEFT_BEHIND - GIVES_UP;
        let back = t - (s.t_glide - RETURNS);
        // how far on its way from where it lost to the fog
        let v = if back >= 0.0 {
            let v = 1.0 - (back / (RETURNS - 0.1)).min(1.0);
            v * v
        } else if u < GIVES_UP {
            // full ahead: it gains a hand's breadth and shakes
            let on = go(u, STRAINS, STRAINS + 0.3) * (1.0 - go(u, GIVES_UP - 0.2, GIVES_UP));
            boat.tug.pitch = 0.10 * on;
            boat.tug.roll += 0.03 * on * dm::sin(60.0 * u);
            let way = boat.tug.th;
            boat.at = [from[0] + 0.28 * on * dm::cos(way), from[1] + 0.28 * on * dm::sin(way)];
            boat.tug.at = px(cam, boat.at, 0.0);
            boat.tug.at.0 += 1.2 * on * dm::sin(75.0 * u);
            return Some(());
        } else {
            let v = (u - GIVES_UP) / gone;
            if v >= 1.0 {
                return None;
            }
            dm::pow(v, 1.7)
        };
        // over the floor to the corner, up over the ropes and into the fog
        const CLIMBS: f64 = 0.72;
        let floor = between(from, POST, (v / CLIMBS).min(1.0));
        let w = ((v - CLIMBS) / (1.0 - CLIMBS)).clamp(0.0, 1.0);
        boat.at = floor;
        let (foot, top) = (px(cam, floor, 0.0), px(cam, POST, POST_TOP));
        boat.tug.at = mix(foot, (top.0, top.1 - 34.0), w);
        boat.tug.s = scale(cam, floor) * (1.0 - 0.62 * w);
        let hop = go(v, CLIMBS - 0.22, CLIMBS);
        boat.tug.lift = (1.0 - w) * hop * (foot.1 - top.1 + 4.0).max(0.0) / solid::KZ / boat.tug.s;
        boat.tug.pitch = 0.16 * hop * (1.0 - w);
        boat.in_fog = w > 0.02;
        Some(())
    }

    // ------------------------------------------------------------------------------------------------ the balls

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        let cam = p.camera(t);
        if kk != self.k {
            if phase == Phase::Fight {
                self.enemy(&cam, st, t);
            }
            return;
        }
        let at = st.p;
        st.extra.insert(AT[0].into(), at[0]);
        st.extra.insert(AT[1].into(), at[1]);
        if st.shattered || folded(st) {
            return;
        }
        let Some(boat) = self.boat(p, &cam, t, at) else { return };
        st.lift = 0.0;
        st.scale = 1.0;
        put(st, &cam, boat.tug.places().ball);
        st.paint_h = Some(R);
        st.air_bias = depth(&cam, st.p) - depth(&cam, boat.at);
    }

    /// The enemy's ball, where this form has it.
    fn enemy(&self, cam: &Cam, st: &mut BallState, t: f64) {
        let s = &self.show;
        let r = s.run(t);
        let mut q = s.pose(r);
        let blast = s.column(r).filter(|c| c.0.2 >= 2);
        if q.foe == 0 && blast.is_some() {
            // (one that cannot be taken in the middle of its own move is blown up all the same)
            q.foe = 6;
        }
        if q.foe == 0 {
            return;
        }
        let (floor, deep) = (px(cam, st.p, 0.0), depth(cam, st.p));
        let up = floor.1 - px(cam, st.p, R).1;
        // as high as the engine has it
        let high = (px(cam, st.p, 0.0).1 - px(cam, st.p, 1.0).1) * q.foe_z;
        let mut to = (floor.0, floor.1 - up - high);
        st.th += q.foe_turn;
        match q.foe {
            6 => {
                if let Some((b, u)) = blast {
                    let (foot, k) = (px(cam, b.1, 0.0), scale(cam, b.1));
                    let top = mine::column_top(foot, u, k);
                    let on = go(u, 0.0, 0.05) * (1.0 - go(u, 0.55, 0.92));
                    let rise = foot.1 - top.1 - 24.0 * k;
                    // (with the tug up there too, each has a side of it)
                    let side = if b.2 == 3 { 24.0 * k } else { 0.0 };
                    to = (
                        floor.0 + (foot.0 + side - floor.0) * on,
                        floor.1 + (foot.1 - floor.1) * on - up - rise,
                    );
                }
            }
            8 => {
                // flat on the stem, a little up it
                let on = s
                    .liners
                    .iter()
                    .filter_map(|m| m.tink)
                    .map(|q| go(r, q.0, q.0 + 0.12))
                    .fold(0.0, f64::max);
                to.1 -= 13.0 * on;
                let press = s
                    .liners
                    .iter()
                    .flat_map(|m| m.pushes.iter())
                    .map(|q| jolt(r, *q, 0.35))
                    .fold(0.0, f64::max);
                st.sx = Some(1.0 + (0.12 + 0.16 * press) * on);
                st.sy = Some(1.0 - (0.06 + 0.12 * press) * on);
            }
            9 => {
                st.sx = Some(1.32);
                st.sy = Some(0.62);
                to.1 += 6.0;
            }
            _ => {}
        }
        if (to.0 - floor.0).abs() + (to.1 - floor.1 + up).abs() > 0.5 {
            put(st, cam, to);
            st.paint_h = Some(R);
            st.air_bias = depth(cam, st.p) - deep;
        }
    }

    /// Whether ball `kk` throws no shadow of its own: the tug's lies under the tug, and one high in the air would throw it far off.
    pub(super) fn shadeless(&self, kk: usize, st: &BallState) -> bool {
        if kk == self.k {
            st.extra.contains_key(AT[0])
        } else {
            st.lift > scene::ALOFT
        }
    }

    // ------------------------------------------------------------------------------------------------ camera and ropes

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Some(match e.kind.as_str() {
            "kc_bomp" if e.i(7) != 0 => 0.5,
            "kc_twang" if e.i(7) != 0 => 0.9,
            "kc_twang" => 0.4,
            "kc_snap" if e.i(7) != 0 => 1.2,
            "kcm_touch" => 0.35,
            "kcm_boom" => 2.6,
            "kcf_slap" => 1.2,
            "kcf_slam" => 1.8,
            "kcf_fling" => 1.4,
            "kcs_tink" => 0.25,
            "kcs_push" => 1.0,
            "kcs_anchor" => 2.8,
            _ => return None,
        })
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "kc_twang" if e.i(7) != 0 => Some(0.5),
            "kcm_boom" | "kcf_slam" | "kcs_anchor" => Some(1.0),
            "kcf_slap" | "kcs_push" => Some(0.6),
            _ => None,
        }
    }

    // ------------------------------------------------------------------------------------------------ names, parts, card

    /// Its standard attack is named once, at the first shove.
    pub(super) fn banner(&self) -> Vec<(f64, f64, String)> {
        self.show
            .toots
            .first()
            .map(|q| (q.0, q.0 + 4.0 * self.show.beat, TUG_LIFE.to_string()))
            .into_iter()
            .collect()
    }

    /// BIGGER BOAT is only named when it comes out of the fog.
    pub(super) fn waits(&self, name: &str) -> f64 {
        if name == BIGGER_BOAT { 4.0 * self.show.beat } else { 0.0 }
    }

    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        self.now(p, f).map_or_else(Vec::new, |n| self.covers(n, f))
    }
}

/// The names of its standard attack and its last special on the banners.
const TUG_LIFE: &str = "TUG LIFE";
const BIGGER_BOAT: &str = "BIGGER BOAT";

/// How swollen the funnel is `u` seconds after a toot begins: it takes a breath before it.
fn swell(u: f64) -> f64 {
    if u < 0.0 {
        ((u + 0.16) / 0.16).clamp(0.0, 1.0)
    } else {
        (1.0 - u / 0.10).max(0.0)
    }
}

/// The panel's sea on the VS card, what stays put before it, and what the card's ball wears.
pub(super) fn wall(base: &mut RgbF) {
    panel::wall(base);
}

pub(super) fn deco(side: usize, card: &Layout) -> (RgbF, Img<f64>) {
    panel::deco(side, card)
}

pub(super) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    panel::worn(side, r)
}
