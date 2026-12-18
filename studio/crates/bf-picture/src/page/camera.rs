//! The follow cam (design 6.1): bar 1 shows the whole page; each turn the camera pulls back as the fighter aims, to
//! show the shooter and its target ring together, pushes in along the shot as it flies, punches in on the hit and
//! stays there until the next fighter aims. Specials are filmed to fit their form: the camera hops along the hits of
//! one that strikes several places, and pulls back to fit what a wide one hit. After the K.O. it pushes in close on
//! the K.O.'s shooter and holds through the victory, and over the last bar it glides back to the whole page, so the
//! video loops.
//!
//! Every move starts on a beat and glides, eased in and out; nothing moves with the beat. The camera is a list of keys
//! ([`cam_plan`]): between two keys it eases from the first's view to the second's ([`cam_at`]), so two keys of one
//! view hold it and every other pair is one glide, whose zoom goes one way. The keys are on the video's time: the
//! first hit of each turn holds the picture still for a sixteenth note ([`picture_time`]), and the camera's punch in
//! on that hit eases in over that sixteenth while the picture holds.
//!
//! The camera is Boxing's, in Boxing's world (the Bar Fight look plan's mapping, from its spike): the page lies on the
//! arena's floor, a page unit [`S`] world units so a ball is Boxing's ball, its top far from the camera and side A on
//! the left ([`to_world`]), and the balls float with their middles [`BALL_Y`] over it. A view is (`cx`, `cy`, `z`): the
//! page point the camera looks at and the zoom; [`world`] is its camera, Boxing's at pitch 58 looking at that point
//! from `27.5 / z` away, so zoom 1 is Boxing's own framing (a ball 22 pixels across its radius), and [`project`] puts a
//! world point on the screen as Boxing does. The zoom stays from the whole page ([`Z_MIN`], 0.46: the page's near edge
//! is nearer the camera than its middle, so it needs a little more room than the screen's width) to 1.4, but for the
//! K.O.'s close-up at 1.8: an aim shows the shooter and its target (at most at 1.0), the follow ends on the landing at
//! Boxing's framing, 1.0, and the punch takes it to 1.12, where the camera stays on the hit. The camera frames what
//! it shows, in 3D, into the safe zone under the match's top bar and beat dots ([`FRAME`]: [`SAFE`], the part of the
//! screen the apps leave visible, from the row under the dots down), not the whole screen ([`place`], [`fit`]).
//!
//! The page is still drawn flat until the drawing moves to Boxing's 3D pieces: through a view, the flat drawing puts
//! the page point (`x`, `y`) at `sx = (x - cx) z + 180`, `sy = (y - cy) z + 320` ([`to_screen`]).

use bf_barfight::kit::Form;
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_barfight::shot::Trace;
use bf_barfight::{Hit, Match, Play, Turn};

use super::hud::UNDER_DOTS;
use super::{ring_of, shot_pos};
use crate::camera::{Cam, NEAR, V3};
use crate::config::{H, SAFE, W, ease, lerp};
use crate::scene::R_BALL;

/// World units a page unit: Boxing's ball's radius over the page's, 0.6 / 22, so a ball on the page is Boxing's ball.
pub const S: f64 = R_BALL / BALL_R;
/// How high a ball's middle floats over the page, in world units: 0.38 clear of it.
pub const BALL_Y: f64 = 0.98;
/// How high over the page the camera looks, in world units.
const LOOK_Y: f64 = 0.3;
/// How far the camera is from the point it looks at at zoom 1, in world units: Boxing's own framing (Boxing's camera
/// keys run 26.7 to 27.6).
const DIST: f64 = 27.5;
/// The camera's pitch and its vertical field of view, in degrees, and the screen row of its optical centre: Boxing's.
const PITCH: f64 = 58.0;
const FOV: f64 = 36.0;
const SY: f64 = 288.0;

/// The world point under the page point (`x`, `y`), on the floor (`y = 0`): the page's middle on the world's origin,
/// `X = (x - 360) S`, `Z = (y - 320) S`, so the page's top is far from the camera and side A on the left.
pub fn to_world(x: f64, y: f64) -> V3 {
    [(x - PAGE_W / 2.0) * S, 0.0, (y - PAGE_H / 2.0) * S]
}

/// Where the middle of a ball standing at the page point (`x`, `y`) is in the world: [`BALL_Y`] over the page.
pub fn ball_middle(x: f64, y: f64) -> V3 {
    let [wx, _, wz] = to_world(x, y);
    [wx, BALL_Y, wz]
}

/// The camera through the view (`cx`, `cy`, `z`): Boxing's camera looking at the page point (`cx`, `cy`), 0.3 over the
/// page, from `27.5 / z` away, at yaw 0, pitch 58, a field of view of 36 degrees and its optical centre on
/// row 288. At zoom 1 it is Boxing's own framing: a ball is 22 pixels across its radius.
pub fn world(view: (f64, f64, f64)) -> Cam {
    let (cx, cy, z) = view;
    let [x, _, wz] = to_world(cx, cy);
    Cam::new([x, LOOK_Y, wz], DIST / z, 0.0, PITCH, FOV, Some(SY), 0.0, NEAR)
}

/// Where the world point `p` is through the camera `cam`, as (screen x, screen y, depth): Boxing's own projection of a
/// point (`Cam::wp` and `Cam::depth` of one row), to the bit. `None` for a point nearer than the camera's near plane,
/// or behind it.
pub fn project(cam: &Cam, p: V3) -> Option<(f64, f64, f64)> {
    let c = cam.to_cam(&[p])[0];
    (c[2] >= cam.near).then(|| {
        let (x, y) = cam.proj(&[c])[0];
        (x, y, c[2])
    })
}

/// The whole page's zoom: the closest, to a hundredth, at which the camera looking at the page's middle keeps its four
/// corners 4 pixels inside the frame. The page's near edge is nearer the camera than its middle, so at the flat
/// page's 0.5 (the screen's width over the page's) its near corners fall 11 pixels outside; at 0.46 every ball stands
/// in the safe zone too.
pub const Z_MIN: f64 = 0.46;
/// The closest the camera comes before the K.O.
pub const Z_MAX: f64 = 1.4;
/// Where the camera's follow of a shot ends, on its landing as it lands: Boxing's own framing. The closest an aim
/// comes, so from the aim the camera only pushes in.
pub const Z_FOLLOW: f64 = 1.0;
/// The K.O.'s close-up on its shooter.
pub const Z_KO: f64 = 1.8;
/// The whole page: bar 1's view, and the last bar's.
pub const WHOLE: (f64, f64, f64) = (PAGE_W / 2.0, PAGE_H / 2.0, Z_MIN);

/// The page round what a view frames, in page units, on every side.
const MARGIN: f64 = 60.0;
/// The part of the screen the camera frames what it shows into, as (`x0`, `y0`, `x1`, `y1`): the safe zone under the
/// top bar and the beat dots (ruling R41), so nothing it frames sits under them.
const FRAME: [f64; 4] = [SAFE.0 as f64, UNDER_DOTS as f64, SAFE.2 as f64, SAFE.3 as f64];
/// How far round a point a view keeps in the frame, in page units: a ball's radius (the landing of a shot is on a
/// ball's edge, or on cover).
const AROUND: f64 = BALL_R;
/// How far round each point of a shot's way an aim frames, in page units: the shot's head as it flies there.
const HEAD: f64 = 10.0;
/// How much closer the camera punches in on the hit: from the follow's 1.0 to 1.12.
const PUNCH: f64 = 0.12;
/// How far from a page point the camera may look to frame it, in page units, either way: room to bring it to any row
/// of the frame at every zoom (a point the camera has passed counts as under the screen's foot).
const REACH: f64 = 1000.0;
/// How far a special's later hits must lie from where the camera looks for it to hop to them, in page units.
const HOP_MIN: f64 = 40.0;
/// How near a beat a time counts as on it, in beats.
const ON_BEAT: f64 = 1e-6;
/// The middle of the screen.
const MID: (f64, f64) = (W as f64 / 2.0, H as f64 / 2.0);

/// A key of the follow cam: at `t`, seconds of picture time, the camera looks at the page point (`cx`, `cy`) with the
/// zoom `z`. From each key it eases to the next ([`cam_at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CamKey {
    pub t: f64,
    pub cx: f64,
    pub cy: f64,
    pub z: f64,
}

impl CamKey {
    /// Its view, (`cx`, `cy`, `z`).
    pub fn view(&self) -> (f64, f64, f64) {
        (self.cx, self.cy, self.z)
    }
}

/// Where the page point (`x`, `y`) is on the screen through the camera `view`: `sx = (x - cx) z + 180`,
/// `sy = (y - cy) z + 320`.
pub fn to_screen(view: (f64, f64, f64), x: f64, y: f64) -> (f64, f64) {
    let (cx, cy, z) = view;
    ((x - cx) * z + MID.0, (y - cy) * z + MID.1)
}

/// The page point under the screen point (`sx`, `sy`) through the camera `view`.
pub fn to_page(view: (f64, f64, f64), sx: f64, sy: f64) -> (f64, f64) {
    let (cx, cy, z) = view;
    ((sx - MID.0) / z + cx, (sy - MID.1) / z + cy)
}

/// The view at `t` on the keys `keys` (in time order): before the first key its view, after the last its view, and
/// between two keys the first's view eased to the second's (quintic, in and out), centre and zoom together. No keys is
/// the whole page.
pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64) {
    let k = keys.partition_point(|key| key.t <= t);
    match (k.checked_sub(1).map(|i| &keys[i]), keys.get(k)) {
        (Some(a), Some(b)) => {
            // b.t > t >= a.t
            let e = ease((t - a.t) / (b.t - a.t));
            (lerp(a.cx, b.cx, e), lerp(a.cy, b.cy, e), lerp(a.z, b.z, e))
        }
        (Some(a), None) => a.view(),
        (None, Some(b)) => b.view(),
        (None, None) => WHOLE,
    }
}

/// The picture's time at the video's time `t` (design 6.1, CI2): the first hit of each turn holds the picture still
/// for a sixteenth note, so from the one of a turn whose shot lands something on it ([`lands`]) until a sixteenth
/// later the picture stays on the one. Everywhere else it is `t`. The music never stops for it.
pub fn picture_time(m: &Match, t: f64) -> f64 {
    let stop = m.clock.bar / 16.0;
    (m.turns.iter())
        .find(|turn| t >= turn.t_one && t < turn.t_one + stop && lands(turn))
        .map_or(t, |turn| turn.t_one)
}

/// Whether the turn's shot lands something on the one: its own way's first contact (which lands on the one), or a
/// hit or a bite then. A turn that shot nothing (a lost turn, a K.O. at the aim) and a shot that touched nothing land
/// nothing.
pub(crate) fn lands(turn: &Turn) -> bool {
    own_contact(turn) || turn.hits.iter().any(|h| h.t == turn.t_one) || turn.bites.iter().any(|b| b.t == turn.t_one)
}

/// Whether the turn's own way (its first trace) touched something on the one.
fn own_contact(turn: &Turn) -> bool {
    (turn.traces.first()).is_some_and(|tr| tr.contacts.first().is_some_and(|&(_, slot)| slot == 0))
}

/// Where the turn's shot lands on the one, where it lands something ([`lands`]): its own way's first contact (where
/// its head is on the one), else the first hit then, else the first bite.
pub(crate) fn landing(m: &Match, turn: &Turn) -> Option<[f64; 2]> {
    let own = (turn.traces.first())
        .filter(|_| own_contact(turn))
        .and_then(|tr| shot_pos(tr, turn.t_one, m.clock.bar, turn.t_one));
    own.or_else(|| turn.hits.iter().find(|h| h.t == turn.t_one).map(|h| [h.x, h.y]))
        .or_else(|| turn.bites.iter().find(|b| b.t == turn.t_one).map(|b| [b.x, b.y]))
}

/// The follow cam's keys for the match `m`, in time order on the picture's time (see the module's notes):
///
/// 1. Bar 1: the whole page.
/// 2. Each turn, at its aim: a glide to frame the shooter, its target ring ([`ring_of`]) and the way its shot flies
///    to its first contact with 60 round them (or, for a special that picks its own balls, the shooter and what it
///    hits; for a wide special, all of it), into the frame at a zoom from the whole page's to 1.0 ([`fit`]). The
///    glide is done when the shot leaves, where that comes first (a homing shot leaves half a beat after the aim). A
///    lost turn glides to the whole page.
/// 3. From the beat at or after the shot leaves (`t_one - beats * beat`), but a beat after the aim at the soonest, so
///    the camera follows the shot and never leads it: a glide to the shot's landing at Boxing's own framing, zoom 1.0
///    ([`Z_FOLLOW`]). A turn whose blows fly no way (a crash from above) glides there from the aim bar's third beat.
///    A wide special keeps its frame.
/// 4. On the one, where the shot lands something: a punch 0.12 closer (at most 1.4) on the landing, over a
///    sixteenth, while the hit stop holds the picture still: 1.12 after a follow. Then the camera stays on the hit
///    until the next aim, but a special's: on each later beat of the hit bar where its hits land somewhere else, a
///    special hops there over an eighth, its zoom kept; a wide one (beam, wave, big ring, fan, every ball) punches in
///    round the middle of the frame, keeping its landing in it, and pulls back over the second beat to fit what it
///    hit.
/// 5. After the K.O.: from the first beat at or after it (and after the punch, where the K.O. is the turn's first hit),
///    a push in to 1.8 on the ball whose hit popped the last ball (for a K.O. at the aim, the ball that left the
///    damage), over the rest of the K.O.'s bar (a beat at least), held through the victory.
/// 6. The last bar: a glide back to the whole page over its first three beats, held through its last.
pub fn cam_plan(m: &Match) -> Vec<CamKey> {
    framed_plan(m).0
}

/// [`cam_plan`]'s keys, each with the balls it frames, by their index in the match (ruling R53, for the mini-map):
///
/// - an aim's key, its shooter and its target, or the balls a special that picks its own hits, and for a wide special
///   all it hits;
/// - each ball a turn's shot hits (from its one on), from the key the camera is at as the hit lands to the key it
///   settles on after it: the follow's end and the punch's for a hit on the one; the hold on the hit, a special's hop
///   or a wide one's pull back for a later one;
/// - the end of a wide special's pull back, which fits what it hit: the balls it hit that still stand as it starts;
/// - the K.O.'s close-up, its ball.
///
/// A glide's first key, where the camera is as it starts, frames what the camera framed there. Every other key (bar
/// 1's, a lost turn's, the last bar's whole page) frames nothing.
pub(crate) fn framed_plan(m: &Match) -> (Vec<CamKey>, Vec<Vec<usize>>) {
    let mut plan = Plan::new(m);
    for turn in &m.turns {
        // a K.O. at the aim is the K.O.'s, below
        if turn.play != Play::Over {
            plan.turn(turn);
        }
    }
    plan.ko();
    plan.close();
    plan.hits();
    (plan.keys, plan.frames)
}

/// How a special is filmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filmed {
    /// A normal shot: stay on the hit.
    Shot,
    /// A special: hop along its hits.
    Hops,
    /// A wide special: pull back to fit what it hit.
    Wide,
}

impl Filmed {
    fn of(play: &Play) -> Filmed {
        match play {
            Play::Special {
                form: Form::Beam | Form::Wave | Form::BigRing | Form::Fan | Form::EveryBall,
                ..
            } => Filmed::Wide,
            Play::Special { .. } => Filmed::Hops,
            _ => Filmed::Shot,
        }
    }
}

/// The keys being planned, for the match `m`.
struct Plan<'m> {
    m: &'m Match,
    bar: f64,
    beat: f64,
    keys: Vec<CamKey>,
    /// The balls each key frames ([`framed_plan`]).
    frames: Vec<Vec<usize>>,
}

impl<'m> Plan<'m> {
    /// The whole page from the start.
    fn new(m: &'m Match) -> Plan<'m> {
        let (cx, cy, z) = WHOLE;
        Plan {
            m,
            bar: m.clock.bar,
            beat: m.clock.bar / 4.0,
            keys: vec![CamKey { t: 0.0, cx, cy, z }],
            frames: vec![Vec::new()],
        }
    }

    /// The beat at or before `t`.
    fn beat_floor(&self, t: f64) -> f64 {
        (t / self.beat + ON_BEAT).floor() * self.beat
    }

    /// The beat at or after `t`.
    fn beat_ceil(&self, t: f64) -> f64 {
        (t / self.beat - ON_BEAT).ceil() * self.beat
    }

    /// A glide from `t0` (on a beat) to the view `to` at `t1`, which frames the balls `on`. What the plan held from
    /// `t0` on gives way to it: the glide starts from wherever the camera is at `t0`, framing what it framed there.
    fn glide(&mut self, t0: f64, t1: f64, to: (f64, f64, f64), on: Vec<usize>) {
        let (cx, cy, z) = cam_at(&self.keys, t0);
        let was = (self.keys.partition_point(|k| k.t <= t0).checked_sub(1))
            .map(|i| self.frames[i].clone())
            .unwrap_or_default();
        // the keys are in time order
        let kept = self.keys.partition_point(|k| k.t < t0);
        self.keys.truncate(kept);
        self.frames.truncate(kept);
        self.keys.push(CamKey { t: t0, cx, cy, z });
        self.frames.push(was);
        let (cx, cy, z) = to;
        self.keys.push(CamKey {
            t: t1.max(t0),
            cx,
            cy,
            z,
        });
        self.frames.push(on);
    }

    /// The turn's moves (steps 2 to 4 of [`cam_plan`]'s notes).
    fn turn(&mut self, turn: &Turn) {
        let (m, bar, beat) = (self.m, self.bar, self.beat);
        let (aim_t, one) = (turn.t_aim, turn.t_one);
        let Some(shooter) = turn.ball else {
            // a lost turn: nobody shoots
            self.glide(aim_t, aim_t + 2.0 * beat, WHOLE, Vec::new());
            return;
        };
        let filmed = Filmed::of(&turn.play);
        let struck = struck(m, turn);
        let hit: Vec<usize> = shot_hits(turn).map(|h| h.ball).collect();
        let me = &m.balls[shooter];
        let trace = turn.traces.first();
        // the aim: the shooter, its target ring and its shot's way there, or what the special hits; all of it for a
        // wide one. It frames the shooter and the ball aimed at, or the balls hit.
        let mut on = vec![[me.x, me.y, BALL_R]];
        let mut framed = vec![shooter];
        match ring_of(m, turn) {
            Some(ring) => on.push(ring),
            None => on.extend(&struck),
        }
        match &turn.aim {
            Some(aim) => framed.push(aim.ball),
            None => framed.extend(&hit),
        }
        if let Some(tr) = trace {
            on.extend(way_there(tr).iter().map(|&[x, y]| [x, y, HEAD]));
        }
        if filmed == Filmed::Wide && turn.aim.is_some() {
            on.extend(&struck);
            framed.extend(&hit);
        }
        let aim_view = fit_upto(&on, Z_FOLLOW);
        // the follow starts on the beat at or after the shot leaves, after a beat of the aim at least, so the camera
        // never leads the shot; the aim's glide is done by then, and by the time the shot leaves
        let launch = trace.map(|tr| one - bf_barfight::flight::beats(tr.flight) * beat);
        let follow = match launch {
            Some(l) => self.beat_ceil(l).max(self.beat_floor(aim_t) + beat),
            None => self.beat_floor(aim_t) + 2.0 * beat,
        };
        let settled = launch.map_or(follow, |l| follow.min(l));
        self.glide(aim_t, settled, aim_view, framed);
        let landing = landing(m, turn);
        // each ball hit is framed from the key the camera is at as the hit lands until it settles ([`Plan::hits`]):
        // the follow's end, the punch, a hop; a wide special's pull back frames too those it hit before it
        if filmed != Filmed::Wide {
            // where the shot is on the one: its landing, or the end of a way that touched nothing
            let end = landing.or_else(|| trace.and_then(|tr| shot_pos(tr, one, bar, one)));
            if let Some(p) = end {
                self.glide(follow, one, view(p, Z_FOLLOW), Vec::new());
            }
        }
        let Some(p) = landing else {
            return;
        };
        // the punch, over a sixteenth, while the hit stop holds the picture still: on the landing, or for a wide
        // special round the middle of the frame, its landing kept in it
        let now = cam_at(&self.keys, one);
        let z = (now.2 + PUNCH).min(Z_MAX);
        let punch = if filmed == Filmed::Wide {
            place(under(now, frame_middle()), around(p), z)
        } else {
            view(p, z)
        };
        self.glide(one, one + bar / 16.0, punch, Vec::new());
        match filmed {
            Filmed::Shot => {}
            Filmed::Wide => {
                if !struck.is_empty() {
                    // it fits what the special hit: the balls hit that still stand as it starts
                    let from = one + beat;
                    let popped = |b: usize| shot_hits(turn).any(|h| h.ball == b && h.popped && h.t <= from);
                    let standing = hit.iter().copied().filter(|&b| !popped(b)).collect();
                    self.glide(from, one + 2.0 * beat, fit(&struck), standing);
                }
            }
            Filmed::Hops => {
                let hits = struck_when(turn);
                for j in 1..4 {
                    let from = one + f64::from(j) * beat;
                    let here: Vec<[f64; 2]> = (hits.iter())
                        .filter(|(t, _)| *t >= from - ON_BEAT * beat && *t < from + beat - ON_BEAT * beat)
                        .map(|&(_, p)| p)
                        .collect();
                    if here.is_empty() {
                        continue;
                    }
                    let n = here.len() as f64;
                    let mid = [
                        here.iter().map(|p| p[0]).sum::<f64>() / n,
                        here.iter().map(|p| p[1]).sum::<f64>() / n,
                    ];
                    let (cx, cy, z) = cam_at(&self.keys, from);
                    let to = view(mid, z);
                    if (to.0 - cx).abs().max((to.1 - cy).abs()) > HOP_MIN {
                        self.glide(from, from + beat / 2.0, to, Vec::new());
                    }
                }
            }
        }
    }

    /// The K.O.'s close-up (step 5 of [`cam_plan`]'s notes), where the match has a K.O.
    fn ko(&mut self) {
        let m = self.m;
        let (Some(t_ko), Some(n)) = (m.t_ko, m.ko_turn) else {
            return;
        };
        let Some(turn) = m.turns.iter().find(|turn| turn.n == n) else {
            return;
        };
        // the ball whose hit popped the last ball: for a K.O. at the aim, the ball that left the damage
        let by = (turn.hits.iter().rev())
            .find(|h| h.popped && h.t == t_ko)
            .map(|h| h.by)
            .or(turn.ball);
        let Some((by, ball)) = by.and_then(|b| m.balls.get(b).map(|ball| (b, ball))) else {
            return;
        };
        // after the punch, where the K.O. is the first hit
        let after = if lands(turn) {
            t_ko.max(turn.t_one + self.bar / 16.0)
        } else {
            t_ko
        };
        let start = self.beat_ceil(after);
        let bar_end = ((t_ko / self.bar + ON_BEAT).floor() + 1.0) * self.bar;
        let end = bar_end.max(start + self.beat);
        self.glide(start, end, view([ball.x, ball.y], Z_KO), vec![by]);
    }

    /// The last bar's glide back to the whole page (step 6 of [`cam_plan`]'s notes).
    fn close(&mut self) {
        let last = f64::from(self.m.clock.bars.saturating_sub(1)) * self.bar;
        self.glide(last, last + 3.0 * self.beat, WHOLE, Vec::new());
    }

    /// Frames each ball the turns' shots hit ([`framed_plan`]), once every glide is planned: from the key the camera is
    /// at as the hit lands (the last at or before it) to the key it settles on after it, the end of the glides it is in
    /// then (for the hit on the one, the follow's end, where the punch starts, and the punch's end).
    fn hits(&mut self) {
        let m = self.m;
        for turn in m.turns.iter().filter(|turn| turn.play != Play::Over) {
            for h in shot_hits(turn) {
                let Some(mut k) = self.keys.partition_point(|key| key.t <= h.t).checked_sub(1) else {
                    continue;
                };
                self.frames[k].push(h.ball);
                while k + 1 < self.keys.len() && self.keys[k + 1].view() != self.keys[k].view() {
                    k += 1;
                    self.frames[k].push(h.ball);
                }
            }
        }
    }
}

/// The hits of the turn's shot: those from its one on (before it, the damage left by earlier shots going off at the
/// aim).
fn shot_hits(turn: &Turn) -> impl Iterator<Item = &Hit> {
    turn.hits.iter().filter(|h| h.t >= turn.t_one)
}

/// What the turn's shot struck from the one on, as circles (`x`, `y`, `r`): each ball it hit, whole; each bite; each
/// mark.
fn struck(m: &Match, turn: &Turn) -> Vec<[f64; 3]> {
    let balls = shot_hits(turn)
        .filter_map(|h| m.balls.get(h.ball))
        .map(|b| [b.x, b.y, BALL_R]);
    let bites = (turn.bites.iter())
        .filter(|b| b.t >= turn.t_one)
        .map(|b| [b.x, b.y, b.r]);
    let marks = (turn.marks.iter())
        .filter(|k| k.t >= turn.t_one)
        .map(|k| [k.x, k.y, k.r]);
    balls.chain(bites).chain(marks).collect()
}

/// When and where the turn's shot struck from the one on: each hit and each bite.
fn struck_when(turn: &Turn) -> Vec<(f64, [f64; 2])> {
    let hits = turn.hits.iter().map(|h| (h.t, [h.x, h.y]));
    let bites = turn.bites.iter().map(|b| (b.t, [b.x, b.y]));
    hits.chain(bites).filter(|&(t, _)| t >= turn.t_one).collect()
}

/// The points of the way `trace` flies to its first contact (all of it where it touched nothing): where its head is
/// as it flies there.
fn way_there(trace: &Trace) -> &[[f64; 2]] {
    let pts = &trace.path.pts;
    let along = super::lengths(pts);
    let total = along.last().copied().unwrap_or(0.0);
    let to = trace.contacts.first().map_or(total, |&(share, _)| share * total);
    let n = along.partition_point(|&a| a <= to + 1e-6);
    &pts[..n.max(1).min(pts.len())]
}

/// The view that frames the circles `on` (`x`, `y`, `r`) with [`MARGIN`] round them into the frame, at a zoom from
/// the whole page's to 1.4 ([`fit_upto`]); the whole page for none.
pub(crate) fn fit(on: &[[f64; 3]]) -> (f64, f64, f64) {
    fit_upto(on, Z_MAX)
}

/// The view that frames the circles `on` (`x`, `y`, `r`) with [`MARGIN`] round them into the frame, in 3D, at a zoom
/// from the whole page's to `most`: their box on the page (their bounding box and the margin round it), at the balls'
/// height, in the middle of the frame ([`centre`]) at the closest zoom at which it is all in the frame, found to the
/// last bit; where it fits at no zoom, in the middle of the frame at the whole page's. The whole page for none.
fn fit_upto(on: &[[f64; 3]], most: f64) -> (f64, f64, f64) {
    if on.is_empty() {
        return WHOLE;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &[x, y, r] in on {
        (x0, y0, x1, y1) = (x0.min(x - r), y0.min(y - r), x1.max(x + r), y1.max(y + r));
    }
    let b = [x0 - MARGIN, y0 - MARGIN, x1 + MARGIN, y1 + MARGIN];
    let fits = |z: f64| within(centre(b, z), b);
    let (mut lo, mut hi) = (Z_MIN, most.max(Z_MIN));
    if fits(hi) {
        return centre(b, hi);
    }
    if !fits(lo) {
        return centre(b, lo);
    }
    // it fits at `lo` and not at `hi`
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            return centre(b, lo);
        }
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

/// The view at the zoom `z` that shows the box `b` (`x0`, `y0`, `x1`, `y1`, page units, at the balls' height) in the
/// middle of the frame: its far and near edges as far over and under the frame's middle row, and its middle column on
/// the frame's middle column (the camera looks straight along the page's columns, so a box's two sides stand as far
/// either side of its middle).
fn centre(b: [f64; 4], z: f64) -> (f64, f64, f64) {
    let (col, row) = frame_middle();
    let cy = cy_for(b[1], b[3], row, z);
    let mid = (b[0] + b[2]) / 2.0;
    let cx = crossing(mid - REACH, mid + REACH, col, |cx| {
        let cam = world((cx, cy, z));
        (column(&cam, b[0], b[3]) + column(&cam, b[2], b[3])) / 2.0
    });
    (cx, cy, z)
}

/// Whether the box `b` (`x0`, `y0`, `x1`, `y1`, page units, at the balls' height) is in the frame through `view`: each
/// of its corners, and so all of it.
fn within(view: (f64, f64, f64), b: [f64; 4]) -> bool {
    let cam = world(view);
    let [s0, t0, s1, t1] = FRAME;
    [[b[0], b[1]], [b[2], b[1]], [b[0], b[3]], [b[2], b[3]]]
        .iter()
        .all(|&[x, y]| {
            project(&cam, ball_middle(x, y))
                .is_some_and(|(sx, sy, _)| (s0..=s1).contains(&sx) && (t0..=t1).contains(&sy))
        })
}

/// The view at the zoom `z` that shows the page point `c` in the middle of the frame, the box round it ([`AROUND`])
/// kept in the frame, placed by [`place`].
pub(crate) fn view(c: [f64; 2], z: f64) -> (f64, f64, f64) {
    place(c, around(c), z)
}

/// The box [`AROUND`] round the page point `c`, as (`x0`, `y0`, `x1`, `y1`).
fn around(c: [f64; 2]) -> [f64; 4] {
    [c[0] - AROUND, c[1] - AROUND, c[0] + AROUND, c[1] + AROUND]
}

/// The middle of the frame, on the screen.
fn frame_middle() -> (f64, f64) {
    let [x0, y0, x1, y1] = FRAME;
    ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

/// The view at the zoom `z` that shows the page point `c` (at the balls' height) in the middle of the frame, moved as
/// little as keeps the box `keep` (`x0`, `y0`, `x1`, `y1`, page units, at the balls' height) in the frame, where it
/// fits in it: first down, then across, each found to the last bit. Past the page's edge, the arena's floor shows.
pub(crate) fn place(c: [f64; 2], keep: [f64; 4], z: f64) -> (f64, f64, f64) {
    let [s0, t0, s1, t1] = FRAME;
    let (col, row) = frame_middle();
    let [x0, y0, x1, y1] = keep;
    // down: the box's near edge no lower than the frame's foot, its far edge no higher than its top
    let (lo, hi) = (cy_for(y1, y1, t1, z), cy_for(y0, y0, t0, z));
    let cy = cy_for(c[1], c[1], row, z);
    let cy = if lo <= hi { cy.clamp(lo, hi) } else { cy };
    // across, there: its right side no further right than the frame's, its left side no further left
    let at = |cx: f64, x: f64| {
        let cam = world((cx, cy, z));
        [y0, y1].map(|y| column(&cam, x, y))
    };
    let lo = crossing(x1 - REACH, x1 + REACH, s1, |cx| {
        let [far, near] = at(cx, x1);
        far.max(near)
    });
    let hi = crossing(x0 - REACH, x0 + REACH, s0, |cx| {
        let [far, near] = at(cx, x0);
        far.min(near)
    });
    let cx = crossing(c[0] - REACH, c[0] + REACH, col, |cx| {
        column(&world((cx, cy, z)), c[0], c[1])
    });
    let cx = if lo <= hi { cx.clamp(lo, hi) } else { cx };
    (cx, cy, z)
}

/// The `cy` of the view at the zoom `z` that shows the page rows `y0` and `y1` (at the balls' height) with their middle
/// on the screen's row `row`, found to the last bit. A page row shows on one screen row whatever `cx` (the camera looks
/// straight along the page's columns), and every row climbs the screen as `cy` grows.
fn cy_for(y0: f64, y1: f64, row: f64, z: f64) -> f64 {
    let mid = (y0 + y1) / 2.0;
    crossing(mid - REACH, mid + REACH, row, |cy| {
        let cam = world((PAGE_W / 2.0, cy, z));
        (row_of(&cam, y0) + row_of(&cam, y1)) / 2.0
    })
}

/// The screen row of the page row `y` (at the balls' height) through the camera `cam`; past the screen's foot for a
/// row behind the camera.
fn row_of(cam: &Cam, y: f64) -> f64 {
    project(cam, ball_middle(PAGE_W / 2.0, y)).map_or(f64::INFINITY, |(_, sy, _)| sy)
}

/// The screen column of the page point (`x`, `y`) (at the balls' height) through the camera `cam`.
fn column(cam: &Cam, x: f64, y: f64) -> f64 {
    project(cam, ball_middle(x, y)).map_or(f64::NAN, |(sx, _, _)| sx)
}

/// The page point, at the balls' height, that the screen point (`sx`, `sy`) shows through `view`.
fn under(view: (f64, f64, f64), (sx, sy): (f64, f64)) -> [f64; 2] {
    let (x, z, _) = world(view).ground_hit(&[sx], &[sy], BALL_Y);
    [x[0] / S + PAGE_W / 2.0, z[0] / S + PAGE_H / 2.0]
}

/// Where the function `g`, which falls as its argument grows, comes to `to` between `lo` and `hi`: the bracket halved
/// to the last bit (to its end where `g` stays over or under `to` all through it).
fn crossing(mut lo: f64, mut hi: f64, to: f64, g: impl Fn(f64) -> f64) -> f64 {
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            return mid;
        }
        if g(mid) > to {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}
