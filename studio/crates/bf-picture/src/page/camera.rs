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
//! A view is (`cx`, `cy`, `z`): the page point in the middle of the screen and the zoom, the screen's pixels a page
//! unit ([`to_screen`]). The zoom stays from 0.5 (the whole page across) to 1.4, but for the K.O.'s close-up at 1.8.
//! The camera frames what it shows into the safe zone under the match's top bar and beat dots ([`FRAME`]: [`SAFE`],
//! the part of the screen the apps leave visible, from the row under the dots down), not the whole screen
//! ([`place`]).

use bf_barfight::kit::Form;
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_barfight::shot::Trace;
use bf_barfight::{Hit, Match, Play, Turn};

use super::hud::UNDER_DOTS;
use super::{ring_of, shot_pos};
use crate::config::{H, SAFE, W, ease, lerp};

/// The zoom that shows the whole page across: the screen's width over the page's, 0.5.
pub const Z_MIN: f64 = W as f64 / PAGE_W;
/// The closest the camera comes before the K.O.
pub const Z_MAX: f64 = 1.4;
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
/// How much closer the camera comes as it follows a shot, at most.
pub(crate) const PUSH: f64 = 0.15;
/// How much closer it punches in on the hit.
const PUNCH: f64 = 0.12;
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
///    hits; for a wide special, all of it), into the frame at a zoom from 0.5 to 1.4 ([`fit`]). The glide is
///    done when the shot leaves, where that comes first (a homing shot leaves half a beat after the aim). A lost turn
///    glides to the whole page.
/// 3. From the beat at or after the shot leaves (`t_one - beats * beat`), but a beat after the aim at the soonest, so
///    the camera follows the shot and never leads it: a glide to the shot's landing, 0.15 closer (at most 1.4). A
///    turn whose blows fly no way (a crash from above) glides there from the aim bar's third beat. A wide special
///    keeps its frame.
/// 4. On the one, where the shot lands something: a punch 0.12 closer (at most 1.4) on the landing, over a
///    sixteenth, while the hit stop holds the picture still. Then the camera stays on the hit until the next aim,
///    but a special's: on each later beat of the hit bar where its hits land somewhere else, a special hops there
///    over an eighth, its zoom kept; a wide one (beam, wave, big ring, fan, every ball) punches in round the middle
///    of the frame, keeping its landing in it, and pulls back over the second beat to fit what it hit.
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
        let aim_view = fit(&on);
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
                self.glide(follow, one, view(p, (aim_view.2 + PUSH).min(Z_MAX)), Vec::new());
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
            let (sx, sy) = frame_middle();
            let (cx, cy) = to_page(now, sx, sy);
            place([cx, cy], around(p), z)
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
        let (Some(t_ko), Some((turn, by))) = (m.t_ko, ko_by(m)) else {
            return;
        };
        let ball = &m.balls[by];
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

/// The turn of the K.O. of the match `m`, where it has one, and the ball whose hit popped the last ball: for a K.O. at
/// the aim, the ball that left the damage. The K.O.'s close-up is on that ball ([`Plan::ko`]), and the winner photo
/// stands clear of it ([`super::cards`]).
pub(super) fn ko_by(m: &Match) -> Option<(&Turn, usize)> {
    let (t_ko, n) = (m.t_ko?, m.ko_turn?);
    let turn = m.turns.iter().find(|turn| turn.n == n)?;
    let by = (turn.hits.iter().rev())
        .find(|h| h.popped && h.t == t_ko)
        .map(|h| h.by)
        .or(turn.ball)?;
    (by < m.balls.len()).then_some((turn, by))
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
/// 0.5 to 1.4, placed by [`place`]; the whole page for none.
pub(crate) fn fit(on: &[[f64; 3]]) -> (f64, f64, f64) {
    if on.is_empty() {
        return WHOLE;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &[x, y, r] in on {
        (x0, y0, x1, y1) = (x0.min(x - r), y0.min(y - r), x1.max(x + r), y1.max(y + r));
    }
    let (w, h) = (x1 - x0 + 2.0 * MARGIN, y1 - y0 + 2.0 * MARGIN);
    let [s0, t0, s1, t1] = FRAME;
    let z = ((s1 - s0) / w).min((t1 - t0) / h).clamp(Z_MIN, Z_MAX);
    place([(x0 + x1) / 2.0, (y0 + y1) / 2.0], [x0, y0, x1, y1], z)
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

/// The view at the zoom `z` that shows the page point `c` in the middle of the frame, moved as little as keeps the
/// page filling the screen where it can (across, the page is wider than the screen from zoom 0.5 on; down, from zoom
/// 1 on; where it cannot, the page sits in the screen's middle), but never so far that the box `keep` (`x0`, `y0`,
/// `x1`, `y1`, page units) leaves the frame, where it fits in it: there the desk shows past the page's edge rather
/// than the box under the apps' buttons and bars or under the top bar.
pub(crate) fn place(c: [f64; 2], keep: [f64; 4], z: f64) -> (f64, f64, f64) {
    let [s0, t0, s1, t1] = FRAME;
    let axis = |c: f64, lo: f64, hi: f64, frame: (f64, f64), mid: f64, page: f64| {
        // the page point `c` in the frame's middle
        let wanted = c - ((frame.0 + frame.1) / 2.0 - mid) / z;
        let half = mid / z;
        let filled = if 2.0 * half >= page {
            page / 2.0
        } else {
            wanted.clamp(half, page - half)
        };
        // the centres that keep `lo..hi` in the frame
        let (from, to) = (hi - (frame.1 - mid) / z, lo - (frame.0 - mid) / z);
        if from <= to { filled.clamp(from, to) } else { filled }
    };
    (
        axis(c[0], keep[0], keep[2], (s0, s1), MID.0, PAGE_W),
        axis(c[1], keep[1], keep[3], (t0, t1), MID.1, PAGE_H),
        z,
    )
}
