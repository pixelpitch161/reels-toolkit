//! The follow cam (design 6.1). It looks straight down, it only ever glides, from wherever it is, and nothing in it
//! moves with the beat. The opening shows the whole field; then a turn is two pictures:
//!
//! - **The aim.** As the next shooter is called, on the last beat of the hit before, the camera leaves in one glide and
//!   shows the shooter at one side of the screen and its target, the ring round it, at the other, with their mates
//!   behind them. There it stands while the shooter winds up.
//! - **The hit.** As late as it can without hurrying it leans in along the shot's way, so that the blow lands at one
//!   place of the screen ([`STAGE`]), everything else the turn will strike already in the picture. It punches in a
//!   little inside the hit stop ([`picture_time`]) and stays, creeping in by a hair, while the blow has its effect.
//!
//! The fewer balls still stand, the closer it comes. At the K.O. it is on the last ball as that goes, stays two beats
//! on the empty place, glides to the winner and creeps in on it till the last bar, in which the next fight's bill lies
//! on the opening picture ([`super::cards::Times::room`]): the video loops.
//!
//! One function finds every picture ([`solve`]): what must be whole in the free part of the screen ([`FREE`]: clear of
//! the top bar, the caption and the phone's buttons), what the picture is about and where on the screen that belongs,
//! and how close it may come. It gives up as little as it can of either. A turn is read through its record alone: whom
//! it strikes, where and when, not what its fighter's table says it might do.
//!
//! The camera is a list of keys ([`cam_plan`]) on the video's time, every move from an eighth to an eighth of the
//! music; between two keys it eases from the first's view to the second's ([`cam_at`]). A view is (`cx`, `cy`, `z`):
//! the page point in the middle of the screen and the zoom, the screen's pixels a page unit ([`to_screen`]).

use bf_barfight::kit::{Flight, Form};
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_barfight::shot::Trace;
use bf_barfight::time::victory_bar;
use bf_barfight::world::StatusKind;
use bf_barfight::{Hit, Match, Play, Status, Turn};
use bf_core::dmath;

use super::strike::Shows;
use super::{ring_of, shot_pos};
use crate::config::{FPS, H, W, lerp, ss};

mod acts;

pub use self::acts::{Wants, Wish};

/// Where the camera looks: the page point in the middle of the screen (`cx`, `cy`) and the zoom `z`.
type View = (f64, f64, f64);
/// A circle of the page: its middle and its radius.
type Circle = [f64; 3];

/// The whole page across the screen: how the desk's empty page is drawn ([`super::preview`]). No picture of the follow
/// cam goes so far back.
pub const WHOLE: View = (PAGE_W / 2.0, PAGE_H / 2.0, W as f64 / PAGE_W);
/// The middle of the screen.
const MID: (f64, f64) = (W as f64 / 2.0, H as f64 / 2.0);

/// The part of the screen that is free for the fight, as (`x0`, `y0`, `x1`, `y1`): under the top bar, over the phone's
/// caption, inside the safe zone's sides.
pub(crate) const FREE: [f64; 4] = [20.0, 176.0, 340.0, 500.0];
/// The phone's own buttons: what reaches under this row ends left of this column.
pub(crate) const BUTTONS: (f64, f64) = (290.0, 300.0);
/// The foot of the slip with a special's name: what its aim shows stays under it, if that costs little.
const UNDER_SLIP: f64 = 210.0;
/// How much of its zoom an aim keeps at least where it stays under the slip.
const SLIP_COSTS: f64 = 0.86;
/// How much of its zoom the picture of a side whose domes or wall go up keeps at least where it shows the ball their
/// shooter aims at too.
const TARGET_COSTS: f64 = 0.75;
/// How much of its zoom a hit keeps at least where it shows the second act its attack plays elsewhere too ([`acts`]); where
/// that would cost more, the camera goes there after the hit. The second for an attack whose sight is its own side (domes
/// that go up): there the blow is the lesser thing.
const ACT_COSTS: f64 = 0.8;
const ACT_AT_HOME: f64 = 0.58;
/// How far off the picture of a blow that goes on to others may be for the blow to land in the middle.
const NEAR_ENOUGH: f64 = 0.95;
/// Where on the screen the page's lower edge lies where an attack plays on it.
const FOOT_AT: (f64, f64) = (170.0, 470.0);
/// What a picture shows without needing it whole (a shot's way): inside these edges of the screen.
const SEEN: [f64; 4] = [6.0, 96.0, 354.0, 590.0];
/// The one place of the screen where a blow lands.
pub(crate) const STAGE: (f64, f64) = (176.0, 330.0);
/// How far from it a hit may be moved, across and up or down (the half axes of an ellipse round it), to show the next
/// shooter too or for the page's edges.
const TUCK: (f64, f64) = (48.0, 52.0);
/// The page's top edge never comes lower on the screen than the first row, its bottom edge never higher than the
/// second: what lies round the page frames the fight and does not fill the picture.
const EDGES: (f64, f64) = (210.0, 460.0);

/// The closest zoom of a picture, by how many balls still stand, both sides together ([`crowd`]): five or more, three
/// or four, two. An aim's balls are 24, 26 and 29 pixels round at the most (a special's that strikes many at once 24,
/// always);
const AIM: [f64; 3] = [1.09, 1.18, 1.30];
/// a hit's 26, 28 and 30;
const HIT: [f64; 3] = [1.18, 1.27, 1.36];
/// those of a special's hit, and of one that pops a ball, 28, 30 and 31.
const BIG_HIT: [f64; 3] = [1.27, 1.36, 1.40];
/// How much closer or farther one picture is at most than the one before (but the K.O.): the camera never lunges.
const SWING: f64 = 1.68;
/// The widest zoom of any picture: a ball of 16.5 pixels.
pub(crate) const Z_MIN: f64 = 0.75;
/// The K.O.: the last ball at 35 pixels.
pub const Z_KO: f64 = 1.6;
/// The winner: 35 pixels as the camera arrives, 41 as it leaves.
pub(crate) const Z_WINNER: (f64, f64) = (1.6, 1.85);
/// Where on the screen the winner stands, under the winners' words.
pub(crate) const WINNER_AT: (f64, f64) = (180.0, 370.0);
/// The closest zoom of the opening picture.
const OPENING: f64 = 1.0;

/// How much closer the punch comes: on an ordinary hit, on a special's and the K.O., on a wide special's.
const PUNCH: f64 = 1.05;
const BIG_PUNCH: f64 = 1.07;
const WIDE_PUNCH: f64 = 1.06;
/// How much closer a picture that stands creeps in, a beat: a third of a pixel a frame at the edge of the screen, never
/// seen as a move.
const CREEP: f64 = 0.006;
/// The most a glide moves the picture in one frame at 30 a second, in pixels, where it has the time: away from a hit,
/// and in along a shot.
const AWAY: f64 = 9.5;
const LEAN: f64 = 7.5;
/// Past this many a glide that is tied to something else (to the last beat, off a side whose domes went up; to a shot whose
/// head the camera keeps up with; to the beats after the K.O., on the way to the winner) takes half a beat or a beat longer.
const HURRIED: (f64, f64) = (15.0, 22.0);

/// How far round a ball a picture keeps clear, in page units: round the shooter and every ball struck,
const ROUND: f64 = BALL_R + 8.0;
/// round a ball of the side whose domes or wall go up,
const ROUND_HOME: f64 = BALL_R + 10.0;
/// round the ball aimed at, its ring: at least its mat's corners, at most this much of a blast's;
const RING: (f64, f64) = (41.0, 60.0);
/// and round the point where a shot bounces off the page's edge.
const ROUND_BOUNCE: f64 = 7.0;

/// A key of the follow cam: at `t`, seconds of the video, the camera looks at the page point (`cx`, `cy`) with the zoom
/// `z`. It eases there from the key before, in and out; or, where `even`, goes there at one speed (a picture that
/// stands, creeping in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CamKey {
    pub t: f64,
    pub cx: f64,
    pub cy: f64,
    pub z: f64,
    pub even: bool,
}

impl CamKey {
    /// Its view, (`cx`, `cy`, `z`).
    pub fn view(&self) -> View {
        (self.cx, self.cy, self.z)
    }
}

/// Where the page point (`x`, `y`) is on the screen through the camera `view`: `sx = (x - cx) z + 180`,
/// `sy = (y - cy) z + 320`.
pub fn to_screen(view: View, x: f64, y: f64) -> (f64, f64) {
    let (cx, cy, z) = view;
    ((x - cx) * z + MID.0, (y - cy) * z + MID.1)
}

/// The page point under the screen point (`sx`, `sy`) through the camera `view`.
pub fn to_page(view: View, sx: f64, sy: f64) -> (f64, f64) {
    let (cx, cy, z) = view;
    ((sx - MID.0) / z + cx, (sy - MID.1) / z + cy)
}

/// The view at `t` on the keys `keys` (in time order): before the first key its view, after the last its view, and
/// between two keys on the way from the first's view to the second's ([`CamKey`]), centre and zoom together. No keys is
/// the whole page.
pub fn cam_at(keys: &[CamKey], t: f64) -> View {
    let k = keys.partition_point(|key| key.t <= t);
    match (k.checked_sub(1).map(|i| &keys[i]), keys.get(k)) {
        (Some(a), Some(b)) => {
            // b.t > t >= a.t
            let u = if b.even {
                (t - a.t) / (b.t - a.t)
            } else {
                ss(a.t, b.t, t)
            };
            (lerp(a.cx, b.cx, u), lerp(a.cy, b.cy, u), lerp(a.z, b.z, u))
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

/// The K.O.: its turn, when it landed, the ball it popped and the winner's ball the camera goes to after it: the one whose
/// blow popped the last ball, or, where that is gone or is one of the losers' own, the nearest of the winners that still
/// stands.
struct Ko<'m> {
    turn: &'m Turn,
    t: f64,
    last: usize,
    winner: usize,
}

/// The K.O. of the match `m`, where it has one.
fn ko(m: &Match) -> Option<Ko<'_>> {
    let (t, n, side) = (m.t_ko?, m.ko_turn?, m.winner?);
    let turn = m.turns.iter().find(|turn| turn.n == n)?;
    let hit = turn.hits.iter().rev().find(|h| h.popped && h.t == t)?;
    let gone = |b: usize| (m.turns.iter().flat_map(|turn| &turn.hits)).any(|h| h.ball == b && h.popped && h.t <= t);
    let left = turn.hp.iter().map(|&hp| hp > 0.0);
    let stands: Vec<usize> = (left.enumerate())
        .filter(|&(b, left)| m.balls[b].side == side && (left || !gone(b)))
        .map(|(b, _)| b)
        .collect();
    let lost = m.place(hit.ball, t);
    let far = |b: usize| {
        let [x, y] = m.place(b, t);
        dmath::hypot(x - lost[0], y - lost[1])
    };
    let winner = (stands.iter().copied().find(|&b| b == hit.by))
        .or_else(|| stands.iter().copied().min_by(|&a, &b| far(a).total_cmp(&far(b))))?;
    Some(Ko {
        turn,
        t,
        last: hit.ball,
        winner,
    })
}

/// The ball the camera goes to after the K.O. ([`Ko`]).
pub(super) fn winner(m: &Match) -> Option<usize> {
    ko(m).map(|ko| ko.winner)
}

/// The follow cam's keys for the match `m`, in time order on the video's time (see the module's notes).
pub fn cam_plan(m: &Match, shows: Shows) -> Vec<CamKey> {
    framed_plan(m, shows).0
}

/// What the camera made of a turn: the turn's place in the match, when it stands on its aim and when on its hit.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "only the tests ask what a turn's pictures show")
)]
pub(crate) struct Framed {
    pub turn: usize,
    pub aim: f64,
    pub hit: f64,
}

/// [`cam_plan`]'s keys, and what each turn's pictures are.
pub(crate) fn framed_plan(m: &Match, shows: Shows) -> (Vec<CamKey>, Vec<Framed>) {
    let mut plan = Plan::new(m, shows);
    for k in 0..m.turns.len() {
        // a K.O. at the aim is the K.O.'s, below
        if m.turns[k].play != Play::Over {
            plan.turn(k);
        }
    }
    if m.t_ko.is_some() {
        plan.ko();
    } else {
        plan.no_ko();
    }
    (plan.keys, plan.framed)
}

/// What a picture is asked for ([`solve`]).
#[derive(Clone, Copy)]
struct Picture<'a> {
    /// What must be whole in the free part of the screen.
    whole: &'a [Circle],
    /// Page points that must be in the frame.
    seen: &'a [[f64; 2]],
    /// The page point it is about, where on the screen that belongs, and how far from there it may be moved (the half axes
    /// of an ellipse).
    about: [f64; 2],
    at: (f64, f64),
    tuck: (f64, f64),
    /// The closest zoom, which it wants, and the widest.
    zoom: (f64, f64),
    /// The middles of the other balls that stand: better out of sight than cut in half.
    mates: &'a [[f64; 2]],
    /// A ball it would like to show too, and what it costs not to.
    next: Option<([f64; 2], f64)>,
    /// The top of the free part.
    top: f64,
}

impl Default for Picture<'_> {
    fn default() -> Self {
        Picture {
            whole: &[],
            seen: &[],
            about: [PAGE_W / 2.0, PAGE_H / 2.0],
            at: STAGE,
            tuck: (f64::INFINITY, f64::INFINITY),
            zoom: (OPENING, Z_MIN),
            mates: &[],
            next: None,
            top: FREE[1],
        }
    }
}

/// What a picture pays, in pixels it might be moved across instead: for a whole step of zoom, for a pixel up or down,
/// for a ball cut by the edge of the screen or by the top bar, for one out of sight or covered.
const DEAR_ZOOM: f64 = 300.0;
const DEAR_DOWN: f64 = 0.7;
const DEAR_CUT: f64 = 22.0;
const DEAR_GONE: f64 = 7.0;
/// The steps it looks in: of zoom, down and across.
const STEP: (f64, f64, f64) = (0.02, 5.0, 8.0);
/// How many steps across it looks to either side.
const ACROSS: i32 = 6;

/// The picture `p`, as near as it can be to what it asks for: of the zooms from the closest down, and of the places
/// round the one it wants, the cheapest at which all that must be whole is, with the page's edges in their places
/// ([`EDGES`]). `None` where not even the widest zoom fits it all in.
fn solve(p: &Picture) -> Option<View> {
    let [x0, _, _, y1] = FREE;
    let steps = ((p.zoom.0 - p.zoom.1) / STEP.0 + 1e-6).max(0.0) as i32;
    // the cheapest so far: what it costs, how far the page is moved on the screen, and the zoom
    let mut best: Option<(f64, f64, f64, f64)> = None;
    for k in 0..=steps {
        let z = p.zoom.0 - STEP.0 * f64::from(k);
        let far = DEAR_ZOOM * (p.zoom.0 - z);
        if best.is_some_and(|(cost, ..)| cost <= far) {
            break;
        }
        // how far the page is moved where the point is where it belongs
        let (wx, wy) = (p.at.0 - p.about[0] * z, p.at.1 - p.about[1] * z);
        let mut rows = (wy - p.tuck.1, wy + p.tuck.1);
        for &[_, y, r] in p.whole {
            rows = (rows.0.max(p.top - (y - r) * z), rows.1.min(y1 - (y + r) * z));
        }
        for &[_, y] in p.seen {
            rows = (rows.0.max(SEEN[1] - y * z), rows.1.min(SEEN[3] - y * z));
        }
        if rows.0 > rows.1 + 1e-6 {
            continue;
        }
        // the page's edges where they belong, or as near as what must be whole lets them
        let (low, high) = (EDGES.1 - PAGE_H * z, EDGES.0);
        rows = (
            low.clamp(rows.0, rows.1.max(rows.0)),
            high.clamp(rows.0, rows.1.max(rows.0)),
        );
        let from = wy.clamp(rows.0, rows.1.max(rows.0));
        for ty in spread(from, STEP.1, rows) {
            let up = DEAR_DOWN * (ty - wy).abs();
            if best.is_some_and(|(cost, ..)| cost <= far + up) {
                continue;
            }
            let across = if p.tuck.0.is_finite() {
                let down = (ty - wy) / p.tuck.1;
                p.tuck.0 * (1.0 - down * down).max(0.0).sqrt()
            } else {
                f64::INFINITY
            };
            let mut cols = (wx - across, wx + across);
            for &[x, y, r] in p.whole {
                cols = (
                    cols.0.max(x0 - (x - r) * z),
                    cols.1.min(right_of(y * z + ty, r * z) - x * z),
                );
            }
            for &[x, _] in p.seen {
                cols = (cols.0.max(SEEN[0] - x * z), cols.1.min(SEEN[2] - x * z));
            }
            if cols.0 > cols.1 + 1e-6 {
                continue;
            }
            let from = wx.clamp(cols.0, cols.1.max(cols.0));
            for tx in spread(from, STEP.2, cols).take(2 * ACROSS as usize + 1) {
                let mut cost = far + up + (tx - wx).abs();
                for &[x, y] in p.mates {
                    cost += dear(x * z + tx, y * z + ty, BALL_R * z, p.top);
                }
                if let Some(([x, y], dear)) = p.next
                    && !clear(x * z + tx, y * z + ty, BALL_R * z)
                {
                    cost += dear;
                }
                if best.is_none_or(|(least, ..)| cost < least) {
                    best = Some((cost, tx, ty, z));
                }
            }
        }
    }
    best.map(|(_, tx, ty, z)| ((MID.0 - tx) / z, (MID.1 - ty) / z, z))
}

/// How far right the middle of a circle may be on the screen, its middle on the row `y` and `r` pixels round: all of it
/// in the free part, and what of it reaches under the buttons' row left of the buttons.
fn right_of(y: f64, r: f64) -> f64 {
    let under = BUTTONS.0 - y;
    let reach = if under <= 0.0 {
        r
    } else {
        (r * r - under * under).max(0.0).sqrt()
    };
    if y + r > BUTTONS.0 {
        (FREE[2] - r).min(BUTTONS.1 - reach)
    } else {
        FREE[2] - r
    }
}

/// `from` and the places round it, `step` apart, the nearest first, as far as they lie in `within`.
fn spread(from: f64, step: f64, within: (f64, f64)) -> impl Iterator<Item = f64> {
    // (a way that may go on without end is cut off after sixty steps)
    let reach = |to: f64| (((to - from).abs() / step + 1e-9).min(60.0)) as i32;
    let (less, more) = (reach(within.0), reach(within.1));
    std::iter::once(from).chain((1..=less.max(more)).flat_map(move |k| {
        let by = f64::from(k) * step;
        [(k <= more).then_some(from + by), (k <= less).then_some(from - by)]
            .into_iter()
            .flatten()
    }))
}

/// Whether a ball at (`x`, `y`) of the screen, `r` pixels round, is clear of the bar, the caption, the buttons and the
/// screen's sides (a hair under any of them does not count).
pub(crate) fn clear(x: f64, y: f64, r: f64) -> bool {
    let right = if y + 0.6 * r > BUTTONS.0 {
        BUTTONS.1 + 6.0
    } else {
        FREE[2] + 8.0
    };
    x - r >= FREE[0] - 8.0 && x + r <= right && y - r >= FREE[1] - 4.0 && y + r <= FREE[3] + 14.0
}

/// Whether all the circles `on` the page are whole in the free part of the screen through the camera `view` ([`clear`]).
fn whole_in(view: View, on: &[Circle]) -> bool {
    on.iter().all(|&[x, y, r]| {
        let (x, y) = to_screen(view, x, y);
        clear(x, y, r * view.2)
    })
}

/// In how many of the frames in which it can be there the camera has what the attacks of the match `m` want of it
/// ([`Act::camera`](crate::page::strike::Act::camera)), and how many those are, for each turn that wants something: a blow
/// that lands in that time has the picture first, and the camera needs a beat and a half to come.
pub fn wishes_seen(m: &Match, shows: Shows) -> Vec<(usize, Wish, [usize; 2])> {
    let (plan, beat) = (Plan::new(m, shows), m.clock.bar / 4.0);
    let keys = cam_plan(m, shows);
    let mut told = Vec::new();
    for (k, turn) in m.turns.iter().enumerate() {
        let (Some(act), Some(shooter)) = (acts::of(shows, m, k), turn.ball) else {
            continue;
        };
        let me = m.place(shooter, turn.t_one);
        let foes = if act.from < 1.0 {
            plan.foes(k)
        } else {
            plan.foes_after(k)
        };
        let rounds = act.round(me, &foes);
        let blow = blows(turn).map(|h| h.t).fold(turn.t_one, f64::max);
        let frame = |b: f64| (turn.t_one + b * beat) * f64::from(FPS);
        let mut seen = [0, 0];
        for f in frame(act.from).ceil() as usize..=frame(act.to) as usize {
            let t = f as f64 / f64::from(FPS);
            if t < turn.t_one || act.from < 1.0 || t > blow + 1.5 * beat {
                let view = cam_at(&keys, t);
                let there = match act.wants {
                    Wants::Foot(_) => to_screen(view, me[0], PAGE_H).1 <= FREE[3] + 14.0,
                    Wants::Shooter(..) | Wants::Foes(_) => whole_in(view, &rounds),
                };
                seen[0] += usize::from(there);
                seen[1] += 1;
            }
        }
        told.push((k, act, seen));
    }
    told
}

/// What a ball at (`x`, `y`) of the screen, `r` pixels round, costs a picture whose free part starts at the row `top`:
/// nothing where it is clear, little where it is out of sight or covered, more where it is cut.
fn dear(x: f64, y: f64, r: f64, top: f64) -> f64 {
    let bar = 100.0;
    let (w, h) = (W as f64, H as f64);
    if clear(x, y, r) {
        0.0
    } else if x <= -r || x >= w + r || y >= h + r || y <= bar - r {
        DEAR_GONE
    } else if x < 0.9 * r || x > w - 0.9 * r || (y > bar - r && y < top + 0.5 * r) {
        DEAR_CUT
    } else {
        DEAR_GONE
    }
}

/// The view `v`, `k` times as close, the page point `on` staying where it is on the screen.
pub(super) fn closer(v: View, on: [f64; 2], k: f64) -> View {
    let (sx, sy) = to_screen(v, on[0], on[1]);
    let z = v.2 * k;
    (on[0] - (sx - MID.0) / z, on[1] - (sy - MID.1) / z, z)
}

/// How far the picture moves on the screen from the view `v` to the view `w`, in pixels, where the camera likes the
/// action.
pub(crate) fn way_px(v: View, w: View) -> f64 {
    let moved = |v: View, w: View| {
        let (px, py) = to_page(v, STAGE.0, STAGE.1);
        let (x, y) = to_screen(w, px, py);
        dmath::hypot(x - STAGE.0, y - STAGE.1)
    };
    moved(v, w).max(moved(w, v))
}

/// How many balls a match still has, as the zooms count them: 0 for five or more, 1 for three or four, 2 for two.
fn crowd(standing: usize) -> usize {
    match standing {
        5.. => 0,
        3 | 4 => 1,
        _ => 2,
    }
}

/// The middle of the box round the circles `on`.
fn middle(on: &[Circle]) -> [f64; 2] {
    let edge = |k: usize, s: f64| {
        on.iter()
            .map(move |c| s * (c[k] + s * c[2]))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    [0, 1].map(|k| (edge(k, 1.0) - edge(k, -1.0)) / 2.0)
}

/// The ring round the ball the turn aims at, as a picture has room for it ([`RING`]).
fn ring(m: &Match, turn: &Turn) -> Option<Circle> {
    ring_of(m, turn).map(|[x, y, r]| [x, y, r.clamp(RING.0, RING.1)])
}

/// How a turn is filmed, by what it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filmed {
    /// In along the shot.
    Shot,
    /// The same, for a special.
    Special,
    /// It strikes many at once: everybody it will strike is in the picture from the aim on.
    Wide,
    /// Something goes up over its own side: the camera stays with them until the last beat.
    Home,
}

impl Filmed {
    fn of(play: &Play) -> Filmed {
        let Play::Special { form, .. } = play else {
            return Filmed::Shot;
        };
        match form {
            Form::Beam | Form::Wave | Form::BigRing | Form::Fan | Form::EveryBall | Form::Swarm => Filmed::Wide,
            Form::Shield | Form::Cover => Filmed::Home,
            _ => Filmed::Special,
        }
    }
}

/// The hits of the turn's shot: those from its one on (before it, what was left on balls goes off at the aim).
fn blows(turn: &Turn) -> impl Iterator<Item = &Hit> {
    turn.hits.iter().filter(|h| h.t >= turn.t_one)
}

/// When the first of what the turn's shot strikes lands: a hit or a bite; the one where it strikes nothing.
fn first_blow(turn: &Turn) -> f64 {
    let bites = turn.bites.iter().map(|b| b.t).filter(|&t| t >= turn.t_one);
    let first = blows(turn).map(|h| h.t).chain(bites).fold(f64::INFINITY, f64::min);
    if first.is_finite() { first } else { turn.t_one }
}

/// The balls the hits `hits` land on, each once, in the order they are struck.
fn struck<'a>(hits: impl Iterator<Item = &'a Hit>) -> Vec<usize> {
    let mut on = Vec::new();
    for h in hits {
        if !on.contains(&h.ball) {
            on.push(h.ball);
        }
    }
    on
}

/// The balls on which something left by an earlier turn goes off as this one aims.
pub(super) fn gone_off(turn: &Turn) -> Vec<usize> {
    struck(turn.hits.iter().filter(|h| h.t < turn.t_one))
}

/// The points of the way `trace` flies to its first contact: where its head is as it flies there. Of one that touched
/// nothing as far as the point `at` it was meant for lies.
fn way_there(trace: &Trace, at: Option<[f64; 2]>) -> &[[f64; 2]] {
    let pts = &trace.path.pts;
    let along = super::lengths(pts);
    let total = along.last().copied().unwrap_or(0.0);
    let to = match (trace.contacts.first(), at, pts.first()) {
        (Some(&(share, _)), ..) => share * total,
        (None, Some(at), Some(from)) => dmath::hypot(at[0] - from[0], at[1] - from[1]),
        _ => total,
    };
    let n = along.partition_point(|&a| a <= to + 1e-6);
    &pts[..n.max(1).min(pts.len())]
}

/// The keys being planned, for the match `m`.
struct Plan<'m> {
    m: &'m Match,
    /// What the attacks want of the camera ([`acts`]).
    shows: Shows,
    bar: f64,
    beat: f64,
    keys: Vec<CamKey>,
    framed: Vec<Framed>,
    /// The opening picture: every ball in the free part, and the first turn's ring.
    opening: View,
    /// Every turn's picture as its shooter aims ([`Plan::aim`]).
    aims: Vec<Option<View>>,
}

impl<'m> Plan<'m> {
    /// The opening picture from the start, and what every turn's aim looks like.
    fn new(m: &'m Match, shows: Shows) -> Plan<'m> {
        let mut all: Vec<Circle> = m.balls.iter().map(|b| [b.x, b.y, BALL_R + 4.0]).collect();
        let ring = m.turns.first().and_then(|turn| ring(m, turn));
        all.extend(ring);
        let show = |whole: &[Circle]| {
            solve(&Picture {
                whole,
                ..Picture::default()
            })
        };
        let opening = show(&all).or_else(|| show(&all[..m.balls.len()])).unwrap_or(WHOLE);
        let (cx, cy, z) = opening;
        let mut plan = Plan {
            m,
            shows,
            bar: m.clock.bar,
            beat: m.clock.bar / 4.0,
            keys: vec![CamKey {
                t: 0.0,
                cx,
                cy,
                z,
                even: false,
            }],
            framed: Vec::new(),
            opening,
            aims: Vec::new(),
        };
        plan.aims = (0..m.turns.len()).map(|k| plan.aim(k)).collect();
        plan
    }

    /// The view at `t`, as far as it is planned.
    fn at(&self, t: f64) -> View {
        cam_at(&self.keys, t)
    }

    /// The first eighth at or after `t`.
    fn eighth(&self, t: f64) -> f64 {
        let eighth = self.bar / 8.0;
        (t / eighth - 1e-6).ceil() * eighth
    }

    /// Goes to the view `to` from `t0` to `t1`, eased, or at one speed where `even`. What the plan held from `t0` on
    /// gives way to it: it starts from wherever the camera is then.
    fn go(&mut self, t0: f64, t1: f64, to: View, even: bool) {
        let (cx, cy, z) = self.at(t0);
        // (a creep that ends here, or is cut short here, stays one)
        let crept = self.keys.iter().find(|k| k.t >= t0).is_some_and(|k| k.even);
        self.keys.retain(|k| k.t < t0);
        self.keys.push(CamKey {
            t: t0,
            cx,
            cy,
            z,
            even: crept,
        });
        let (cx, cy, z) = to;
        self.keys.push(CamKey {
            t: t1.max(t0 + 1e-6),
            cx,
            cy,
            z,
            even,
        });
    }

    /// A glide to the view `to` from `t0` to `t1`.
    fn glide(&mut self, t0: f64, t1: f64, to: View) {
        self.go(t0, t1, to, false);
    }

    /// Stands from `t0` to `t1`, creeping in on the page point `on`.
    fn stand(&mut self, t0: f64, t1: f64, on: [f64; 2]) {
        if t1 > t0 + 1e-6 {
            let to = closer(self.at(t0), on, 1.0 + CREEP * (t1 - t0) / self.beat);
            self.go(t0, t1, to, true);
        }
    }

    /// The middle of the ball `b` as the shot of the turn `k` lands.
    fn ball(&self, k: usize, b: usize) -> [f64; 2] {
        self.m.place(b, self.m.turns[k].t_one)
    }

    /// The balls `on` as circles `r` round, where the shot of the turn `k` finds them.
    fn round(&self, k: usize, on: &[usize], r: f64) -> Vec<Circle> {
        on.iter().map(|&b| self.ball(k, b)).map(|[x, y]| [x, y, r]).collect()
    }

    /// Where the balls of the other side stand that stand as the turn `k` shoots.
    fn foes(&self, k: usize) -> Vec<[f64; 2]> {
        let side = self.m.turns[k].side;
        let foes = self.standing(k).into_iter().filter(|&b| self.m.balls[b].side != side);
        foes.map(|b| self.ball(k, b)).collect()
    }

    /// The same balls where they stand once the turn's blows are over.
    fn foes_after(&self, k: usize) -> Vec<[f64; 2]> {
        let turn = &self.m.turns[k];
        let foes = self
            .standing(k)
            .into_iter()
            .filter(|&b| self.m.balls[b].side != turn.side);
        foes.map(|b| self.m.place(b, turn.t_end)).collect()
    }

    /// The balls that stand as the turn `k` shoots.
    fn standing(&self, k: usize) -> Vec<usize> {
        let turn = &self.m.turns[k];
        let before = k.checked_sub(1).map(|j| &self.m.turns[j].hp);
        let off = |b: usize| (turn.hits.iter()).any(|h| h.ball == b && h.popped && h.t < turn.t_one);
        (0..self.m.balls.len())
            .filter(|&b| before.is_none_or(|hp| hp.get(b).is_none_or(|&hp| hp > 0.0)) && !off(b))
            .collect()
    }

    /// The ball that shoots after the turn `k`; before a K.O. at the aim, the ball that goes.
    fn next(&self, k: usize) -> Option<[f64; 2]> {
        let next = self.m.turns[k + 1..].iter().find(|turn| turn.play != Play::Lost)?;
        let ball = match next.play {
            Play::Over => ko(self.m)?.last,
            _ => next.ball?,
        };
        Some(self.m.place(ball, next.t_aim))
    }

    /// When the camera leaves the picture of the turn before `k`: as the next shooter is called, on the hit bar's last
    /// beat, but a beat after the last blow of that turn; and where something goes off as this turn aims, a beat after
    /// that, the camera on it by then.
    fn leave(&mut self, k: usize) -> f64 {
        let (m, beat) = (self.m, self.beat);
        let turn = &m.turns[k];
        let Some(before) = k.checked_sub(1).map(|j| &m.turns[j]) else {
            return turn.t_aim;
        };
        let last = blows(before).map(|h| h.t).fold(before.t_one, f64::max);
        let called = (turn.t_aim - beat).max(self.eighth(last + beat)).min(turn.t_aim + beat);
        let off = gone_off(turn);
        if off.is_empty() {
            return called;
        }
        let on: Vec<Circle> = (off.iter().map(|&b| m.place(b, turn.t_aim)))
            .map(|[x, y]| [x, y, ROUND])
            .collect();
        let view = self.at(turn.t_aim);
        let whole = |&[x, y, r]: &Circle| {
            let (sx, sy) = to_screen(view, x, y);
            clear(sx, sy, r * view.2)
        };
        if !on.iter().all(whole) {
            let hit = HIT[crowd(self.standing(k).len())];
            let about = middle(&on);
            let to = solve(&Picture {
                whole: &on,
                about,
                zoom: (hit, Z_MIN),
                ..Picture::default()
            });
            if let Some(to) = to {
                self.glide(called.min(turn.t_aim - beat / 2.0), turn.t_aim, to);
                self.stand(turn.t_aim, turn.t_end, about);
            }
        }
        turn.t_aim + beat
    }

    /// The pictures of the turn `k`.
    fn turn(&mut self, k: usize) {
        let turn = &self.m.turns[k];
        let leave = self.leave(k);
        let (Some(shooter), Some(aim)) = (turn.ball, self.aims[k]) else {
            self.lost(k, leave);
            return;
        };
        let eighth = self.bar / 8.0;
        // where the camera is on in the aim's picture as it stands
        let mid = to_page(aim, STAGE.0, STAGE.1);
        let mid = [mid.0, mid.1];
        let d1 = way_px(self.at(leave), aim);
        // (the first turn aims in the opening picture: there is nowhere to go)
        let away = if k == 0 { 0.0 } else { self.eighths(d1, AWAY).max(3.0) };
        let Some((view, on, punch)) = self.hit(k, shooter, aim) else {
            // it strikes nothing and its shot flies nowhere: the aim's picture stays
            self.glide(leave, leave + away * eighth, aim);
            self.stand(leave + away * eighth, turn.t_end, mid);
            return;
        };
        let first = first_blow(turn);
        let short = closer(view, on, 1.0 / punch);
        // The time from the leaving to the blow, shared out: the camera leans in as late as it can without hurrying, and
        // stands on the aim before that. Where there is no time for both, both glides are equally fast.
        let room = ((first - leave) / eighth).round();
        let d2 = way_px(aim, short);
        let lean = if d2 < 1.0 {
            // the aim's picture is the hit's
            0.0
        } else if Filmed::of(&turn.play) == Filmed::Home {
            // until its last beat the camera stays with those whose domes or wall go up
            self.eighths(d2, HURRIED.0).clamp(2.0, 3.0)
        } else {
            let most = if away == 0.0 {
                room - 2.0
            } else {
                (room * d2 / (d1 + d2)).round().min(room - 2.0)
            };
            let want = self.eighths(d2, LEAN);
            let want = if away + want > room { want.min(most) } else { want };
            // (never so early that the shot's head is left behind, if that needs no rush: a bank shot is followed from about
            // its bounce on)
            let mut lean = want.max(2.0);
            let least = self.eighths(d2, HURRIED.0).max(2.0);
            let one_shot = Filmed::of(&turn.play) != Filmed::Wide;
            while one_shot && lean > least && !self.keeps_up(turn, aim, short, (first - lean * eighth, first)) {
                lean -= 1.0;
            }
            lean
        };
        let settled = leave + away.min(room - lean) * eighth;
        let follow = first - lean * eighth;
        if k > 0 {
            self.glide(leave, settled, aim);
            self.stand(settled, follow, mid);
        }
        let view = if lean > 0.0 {
            self.glide(follow, first, short);
            view
        } else {
            closer(self.at(first), on, punch)
        };
        let done = first + self.bar / 16.0;
        self.glide(first, done, view);
        self.stand(done, turn.t_end, on);
        self.goes_along(k);
        self.second_act(k, shooter);
        self.framed.push(Framed {
            turn: k,
            aim: settled,
            hit: done,
        });
    }

    /// Goes along with the ball that the turn `k` knocks to another place of the page: it leaves with it, a sixteenth after
    /// the blow, and is there as the ball comes to rest or soon after, whom the turn still strikes then and the ball that
    /// shoots next in the picture where that costs little. Where it cannot have in one picture whom the turn still strikes, it
    /// leaves after the last of these blows.
    fn goes_along(&mut self, k: usize) {
        let turn = &self.m.turns[k];
        let Some(knock) = turn.knocks.iter().rfind(|knock| knock.t >= turn.t_one) else {
            return;
        };
        let on = [knock.x, knock.y];
        let later: Vec<&Hit> = blows(turn)
            .filter(|h| h.ball != knock.ball && h.t > knock.t + 1e-6)
            .collect();
        let last = later.iter().map(|h| h.t).fold(knock.t, f64::max);
        let near = HIT[crowd(self.standing(k).len())].min(self.near(k));
        let show = |balls: &[usize], tuck: (f64, f64), least: f64| {
            let mut whole = vec![[on[0], on[1], ROUND]];
            whole.extend(self.round(k, balls, ROUND));
            solve(&Picture {
                whole: &whole,
                about: on,
                tuck,
                zoom: (near, least),
                next: self.next(k).map(|p| (p, 90.0)),
                ..Picture::default()
            })
        };
        let free = (f64::INFINITY, f64::INFINITY);
        let all = (last > knock.t)
            .then(|| show(&struck(later.into_iter()), free, Z_MIN))
            .flatten();
        let Some((to, last)) = all
            .map(|to| (to, knock.t))
            .or_else(|| show(&[], TUCK, Z_MIN).map(|to| (to, last)))
        else {
            return;
        };
        // it hurries where the ball's own note rings there sooner, or the turn ends
        let rings = blows(turn).filter(|h| h.ball == knock.ball && h.t > last + 1e-6);
        let by = rings.map(|h| h.t).fold(turn.t_end, f64::min);
        let from = last + self.bar / 16.0;
        let way = way_px(self.at(from), to);
        let there = |most: f64| last + self.eighths(way, most).max(2.0) * self.bar / 8.0;
        let there = [HURRIED.0, HURRIED.1].map(there);
        let there = if there[0] > by + 1e-6 { there[1] } else { there[0] };
        if there < turn.t_end + 1e-6 {
            self.glide(from, there, to);
            self.stand(there, turn.t_end, on);
        }
    }

    /// Goes from the hit of the turn `k` to where its attack's second act plays ([`acts`]), where that is not in the picture
    /// already: once the last blow has been seen, in one glide that is there as it begins, or as soon as it can.
    fn second_act(&mut self, k: usize, shooter: usize) {
        let turn = &self.m.turns[k];
        let Some(act) = acts::of(self.shows, self.m, k) else {
            return;
        };
        let hit = struck(blows(turn));
        let (Some(&first), Some(last)) = (hit.first(), blows(turn).map(|h| h.t).reduce(f64::max)) else {
            return;
        };
        let few = crowd(self.standing(k).len());
        let (me, q) = (self.ball(k, shooter), self.ball(k, first));
        // (one that a blow of the turn knocked away stands at its new place by then)
        let rounds = act.round(me, &self.foes_after(k));
        let (to, on) = match act.wants {
            Wants::Foot(balls) => {
                let on = [lerp(me[0], q[0], 0.5), PAGE_H];
                let z = ((FREE[2] - FREE[0]) / (balls * BALL_R)).clamp(Z_MIN, AIM[few]);
                let (dx, dy) = ((FOOT_AT.0 - MID.0) / z, (FOOT_AT.1 - MID.1) / z);
                (Some((on[0] - dx, on[1] - dy, z)), on)
            }
            // with the ball it struck, where that costs little; else alone
            Wants::Shooter(..) | Wants::Foes(_) => {
                let both = [&self.round(k, &[first], ROUND)[..], &rounds].concat();
                let show = |whole: &[Circle], least: f64| {
                    let on = middle(whole);
                    let to = solve(&Picture {
                        whole,
                        about: on,
                        zoom: (HIT[few], least),
                        ..Picture::default()
                    });
                    to.map(|to| (Some(to), on))
                };
                show(&both, ACT_COSTS * HIT[few])
                    .or_else(|| show(&rounds, Z_MIN))
                    .unwrap_or((None, me))
            }
        };
        let seen = |view: View| match act.wants {
            Wants::Foot(_) => to_screen(view, on[0], on[1]).1 <= FREE[3],
            Wants::Shooter(..) | Wants::Foes(_) => whole_in(view, &rounds),
        };
        let Some(to) = to.filter(|_| !seen(self.at(last))) else {
            return;
        };
        let eighth = self.bar / 8.0;
        let from = self.eighth(last) + eighth;
        let starts = turn.t_one + act.from * self.beat;
        let takes = |most: f64| self.eighths(way_px(self.at(from), to), most).max(2.0) * eighth;
        // (it hurries where it would come too late otherwise)
        let takes = if from + takes(HURRIED.0) > starts + 1e-6 {
            takes(HURRIED.1)
        } else {
            takes(HURRIED.0)
        };
        // (as late as it can: the blow has the picture until then)
        let from = from.max(starts - takes);
        let from = self.eighth(from);
        if from + takes < turn.t_end {
            self.glide(from, from + takes, to);
            self.stand(from + takes, turn.t_end, on);
        }
    }

    /// Whether the head of the turn's own shot stays in the picture, as far as the view `from` has it in, while the camera
    /// glides from there to the view `to` between the two times `at`.
    fn keeps_up(&self, turn: &Turn, from: View, to: View, at: (f64, f64)) -> bool {
        let Some(trace) = turn.traces.first() else {
            return true;
        };
        let sees = |v: View, [x, y]: [f64; 2]| {
            let (x, y) = to_screen(v, x, y);
            (SEEN[0]..=SEEN[2]).contains(&x) && (SEEN[1]..=SEEN[3]).contains(&y)
        };
        (0..=16).all(|i| {
            let t = lerp(at.0, at.1, f64::from(i) / 16.0);
            let u = ss(at.0, at.1, t);
            let view = (lerp(from.0, to.0, u), lerp(from.1, to.1, u), lerp(from.2, to.2, u));
            shot_pos(trace, turn.t_one, self.bar, t).is_none_or(|head| sees(view, head) || !sees(from, head))
        })
    }

    /// The turn `k`, in which nobody shoots: the ball that is frozen, from `leave` on.
    fn lost(&mut self, k: usize, leave: f64) {
        let (m, turn) = (self.m, &self.m.turns[k]);
        let standing = self.standing(k);
        let ice = |s: &&Status| matches!(s.what, StatusKind::Thawed | StatusKind::Frozen);
        let own = || standing.iter().copied().find(|&b| m.balls[b].side == turn.side);
        let Some(cold) = turn.status.iter().find(ice).map(|s| s.ball).or_else(own) else {
            return;
        };
        let on = self.ball(k, cold);
        let mates: Vec<[f64; 2]> = (standing.iter().filter(|&&b| b != cold))
            .map(|&b| self.ball(k, b))
            .collect();
        let to = solve(&Picture {
            whole: &[[on[0], on[1], ROUND_HOME]],
            about: on,
            zoom: (HIT[crowd(standing.len())].min(self.near(k)), Z_MIN),
            mates: &mates,
            next: self.next(k).map(|p| (p, 45.0)),
            ..Picture::default()
        });
        if let Some(to) = to {
            let there = turn.t_aim + 2.0 * self.beat;
            self.glide(leave, there, to);
            self.stand(there, turn.t_end, on);
        }
    }

    /// How long a glide of `way` pixels takes at no more than `most` a frame, in whole eighths of a bar. (An eased glide
    /// is half as fast again in its middle as in the mean.)
    fn eighths(&self, way: f64, most: f64) -> f64 {
        (1.5 * way / (most * f64::from(FPS) * self.bar / 8.0)).ceil()
    }

    /// The closest zoom beside the pictures of the aim of the turn `k` and of the one after it.
    fn near(&self, k: usize) -> f64 {
        let aims = self.aims[k..].iter().take(2).flatten();
        SWING * aims.map(|v| v.2).fold(f64::INFINITY, f64::min)
    }

    /// The picture of the turn `k` as its shooter aims; `None` where nobody does.
    fn aim(&self, k: usize) -> Option<View> {
        let turn = &self.m.turns[k];
        let shooter = turn.ball.filter(|_| turn.play != Play::Over)?;
        if k == 0 {
            // the first turn aims in the opening bar: the opening picture has everybody in it
            return Some(self.opening);
        }
        let filmed = Filmed::of(&turn.play);
        let standing = self.standing(k);
        let hit = struck(blows(turn));
        let mut used = vec![shooter];
        used.extend(turn.aim.as_ref().map(|aim| aim.ball));
        used.extend(&hit);
        let mut whole = self.round(k, &[shooter], ROUND);
        whole.extend(ring(self.m, turn));
        let at = turn.aim.as_ref().map(|aim| [aim.x, aim.y]);
        let way = turn
            .traces
            .first()
            .map(|trace| way_there(trace, at))
            .unwrap_or_default();
        if turn.traces.first().is_some_and(|tr| tr.flight == Flight::Bank) {
            // (the point of its way nearest to an edge)
            let off = |p: &[f64; 2]| p[1].min(PAGE_H - p[1]);
            whole.extend((way.iter().min_by(|a, b| off(a).total_cmp(&off(b)))).map(|&[x, y]| [x, y, ROUND_BOUNCE]));
        }
        if filmed == Filmed::Wide || turn.aim.is_none() {
            whole.extend(self.round(k, &hit, ROUND));
            // whom a special without a target gives something to
            let given: Vec<usize> = (turn.status.iter())
                .filter(|s| s.t >= turn.t_one && matches!(s.what, StatusKind::Healed(_)))
                .map(|s| s.ball)
                .collect();
            whole.extend(self.round(k, &given, ROUND));
            used.extend(given);
        }
        // what plays at the shooter's while it winds up
        if let Some(act) = acts::of(self.shows, self.m, k).filter(|act| act.from < 0.0) {
            whole.extend(act.round(self.ball(k, shooter), &self.foes(k)));
        }
        let mates: Vec<[f64; 2]> = (standing.iter())
            .filter(|b| !used.contains(b))
            .map(|&b| self.ball(k, b))
            .collect();
        let seen: Vec<[f64; 2]> = way.iter().step_by(6).chain(way.last()).copied().collect();
        let few = if filmed == Filmed::Wide {
            0
        } else {
            crowd(standing.len())
        };
        let ask = Picture {
            whole: &whole,
            seen: &seen,
            about: middle(&whole),
            zoom: (AIM[few], Z_MIN),
            mates: &mates,
            ..Picture::default()
        };
        // under the slip with a special's name, where that costs little
        let find = |p: Picture| {
            let plain = solve(&p);
            let under = (filmed != Filmed::Shot).then(|| {
                solve(&Picture {
                    at: (STAGE.0, STAGE.1 + 22.0),
                    top: UNDER_SLIP,
                    ..p
                })
            });
            (under.flatten())
                .filter(|under| plain.is_none_or(|plain| under.2 >= SLIP_COSTS * plain.2))
                .or(plain)
        };
        if filmed == Filmed::Home {
            // its whole side, and the ball its shooter aims at where that costs little; else that ball as near as it comes
            let own = |b: &&usize| self.m.balls[**b].side == turn.side;
            let home: Vec<usize> = standing.iter().filter(own).copied().collect();
            let home = self.round(k, &home, ROUND_HOME);
            let both = [&home[..], &whole[..]].concat();
            let alone = find(Picture {
                whole: &home,
                seen: &[],
                about: turn.aim.as_ref().map_or(middle(&home), |aim| self.ball(k, aim.ball)),
                ..ask
            });
            return (find(Picture {
                whole: &both,
                about: middle(&both),
                ..ask
            }))
            .filter(|both| alone.is_none_or(|alone| both.2 >= TARGET_COSTS * alone.2))
            .or(alone)
            .or(Some(self.opening));
        }
        // where not all of that fits in: without the way and the mates, then the balls alone without the room round them,
        // then the shooter and its target
        let tight: Vec<Circle> = whole.iter().map(|&[x, y, r]| [x, y, r.min(BALL_R + 2.0)]).collect();
        let bare = Picture {
            seen: &[],
            mates: &[],
            ..ask
        };
        let two = &tight[..tight.len().min(2)];
        find(ask)
            .or_else(|| find(bare))
            .or_else(|| solve(&Picture { whole: &tight, ..bare }))
            .or_else(|| {
                solve(&Picture {
                    whole: two,
                    about: middle(two),
                    ..bare
                })
            })
            .or(Some(self.opening))
    }

    /// The picture of the turn `k` as it strikes, its shooter's aim the picture `aim`: the view the punch ends on, the page
    /// point the camera is on in it, and how much closer the punch comes. `None` where it strikes nothing and its shot, if
    /// it has one, flies nowhere.
    fn hit(&self, k: usize, shooter: usize, aim: View) -> Option<(View, [f64; 2], f64)> {
        let turn = &self.m.turns[k];
        if let Some(ko) = ko(self.m).filter(|ko| ko.turn.n == turn.n && self.is_the_hit(ko)) {
            let (view, on) = self.last_ball(&ko)?;
            let late = ko.t > first_blow(turn) + 1e-6;
            return Some(if late {
                (closer(view, on, 1.0 / BIG_PUNCH), on, PUNCH)
            } else {
                (view, on, BIG_PUNCH)
            });
        }
        let filmed = Filmed::of(&turn.play);
        let standing = self.standing(k);
        let few = crowd(standing.len());
        let hit = struck(blows(turn));
        let pops = blows(turn).any(|h| h.popped);
        let (closest, punch) = match filmed {
            Filmed::Wide => (HIT[few], WIDE_PUNCH),
            Filmed::Shot if pops => (BIG_HIT[few], PUNCH),
            Filmed::Shot => (HIT[few], PUNCH),
            Filmed::Special | Filmed::Home => (BIG_HIT[few], BIG_PUNCH),
        };
        let mut whole = self.round(k, &hit, ROUND);
        let on = match hit[..] {
            [] if filmed == Filmed::Wide => {
                // it strikes nobody: its whole picture stays
                let on = to_page(aim, STAGE.0, STAGE.1);
                let on = [on.0, on.1];
                return lands(turn).then(|| (closer(aim, on, punch), on, punch));
            }
            [] => {
                // a shot at cover: the hole, and the ball it opens the way to
                let end = turn
                    .traces
                    .first()
                    .and_then(|tr| shot_pos(tr, turn.t_one, self.bar, turn.t_one));
                let [x, y] = landing(self.m, turn).or(end)?;
                whole.push([x, y, ROUND]);
                whole.extend(turn.aim.iter().flat_map(|aim| self.round(k, &[aim.ball], ROUND)));
                middle(&whole)
            }
            [one, ref others @ ..] if others.is_empty() || filmed != Filmed::Wide => {
                // the ball it was meant for, and a little to the side the blow comes from: where the others stand, whom it
                // goes on to or splashes, is in the picture too, but its show plays here
                let (me, q) = (self.ball(k, shooter), self.ball(k, one));
                let d = dmath::hypot(me[0] - q[0], me[1] - q[1]).max(1.0);
                let by = if turn.traces.is_empty() { 0.0 } else { 0.36 * BALL_R / d };
                [lerp(q[0], me[0], by), lerp(q[1], me[1], by)]
            }
            _ => middle(&whole),
        };
        let mates: Vec<[f64; 2]> = (standing.iter())
            .filter(|&&b| !hit.contains(&b) && b != shooter)
            .map(|&b| self.ball(k, b))
            .collect();
        let ask = Picture {
            whole: &whole,
            about: on,
            tuck: TUCK,
            // (the punch starts from a hair farther off)
            zoom: (closest.min(self.near(k)), Z_MIN * punch),
            mates: &mates,
            next: self.next(k).map(|p| (p, 90.0)),
            ..Picture::default()
        };
        let free = (f64::INFINITY, f64::INFINITY);
        // in the middle where the balls stay big enough so; else a little beside it
        let near = Picture {
            zoom: (ask.zoom.0, NEAR_ENOUGH.min(ask.zoom.0)),
            ..ask
        };
        let view = solve(&near)
            .or_else(|| solve(&Picture { tuck: free, ..ask }))
            .or_else(|| {
                solve(&Picture {
                    whole: &whole[..1],
                    tuck: free,
                    ..ask
                })
            })?;
        // with the second act its attack plays at the shooter's, where that costs little, or where that is on already
        let act = acts::of(self.shows, self.m, k).filter(|act| !matches!(act.wants, Wants::Foot(_)));
        let both = act.and_then(|act| {
            let rounds = act.round(self.ball(k, shooter), &self.foes(k));
            let both = solve(&Picture {
                whole: &[&whole[..], &rounds].concat(),
                tuck: free,
                next: None,
                ..ask
            })?;
            let least = if filmed == Filmed::Home { ACT_AT_HOME } else { ACT_COSTS };
            (act.from < 1.0 || both.2 >= least * view.2).then_some(both)
        });
        Some((both.unwrap_or(view), on, punch))
    }

    /// The picture of the last ball as it goes, and its middle.
    fn last_ball(&self, ko: &Ko) -> Option<(View, [f64; 2])> {
        let on = self.m.place(ko.last, ko.t);
        let ask = Picture {
            about: on,
            zoom: (Z_KO, Z_KO),
            ..Picture::default()
        };
        // (with room round it for its glass, where the page's edge leaves that)
        let view = solve(&Picture {
            whole: &[[on[0], on[1], BALL_R + 16.0]],
            ..ask
        })
        .or_else(|| solve(&ask))?;
        Some((view, on))
    }

    /// Whether the K.O. is the picture of its turn's hit: where that strikes nobody but the last ball, and it goes within
    /// two beats. The camera is on it as the first blow lands then.
    fn is_the_hit(&self, ko: &Ko) -> bool {
        ko.turn.play != Play::Over
            && ko.t < ko.turn.t_one + 2.0 * self.beat + 1e-6
            && blows(ko.turn).all(|h| h.ball == ko.last)
    }

    /// Brings the camera to the last ball where the picture of its turn's hit is another: over the two beats before the ball
    /// goes, but never away from another ball that is struck until then: from an eighth after that on. Where that leaves too
    /// little time, in on the empty place as K.O.! slams in (the last ball is in the picture either way). `view` is the
    /// picture of the last ball, `on` its middle. Gives when the camera stands there.
    fn go_to_the_last_ball(&mut self, ko: &Ko, (view, on): (View, [f64; 2])) -> f64 {
        let (t, eighth) = (ko.t, self.bar / 8.0);
        let others = (self.m.turns.iter().flat_map(|turn| &turn.hits))
            .filter(|h| h.ball != ko.last && h.t <= t)
            .map(|h| h.t)
            .fold(0.0, f64::max);
        let from = (self.eighth(others) + eighth).clamp(t - 2.0 * self.beat, t);
        let short = closer(view, on, 1.0 / BIG_PUNCH);
        let way = way_px(self.at(from), short);
        let takes = |most: f64| self.eighths(way, most).max(2.0) * eighth;
        if from + takes(HURRIED.0) <= t + 1e-6 {
            self.glide(from, t, short);
            self.glide(t, t + eighth / 2.0, view);
            t + eighth / 2.0
        } else {
            let there = from + takes(HURRIED.1);
            self.glide(from, there, view);
            there
        }
    }

    /// The K.O. and what follows it.
    fn ko(&mut self) {
        let (m, beat) = (self.m, self.beat);
        let Some(ko) = ko(m) else {
            return;
        };
        let Some(last) = self.last_ball(&ko) else {
            return;
        };
        let (t, (view, on)) = (ko.t, last);
        let stands = t + self.bar / 16.0;
        let stands = if !self.is_the_hit(&ko) {
            self.go_to_the_last_ball(&ko, last)
        } else {
            if t > first_blow(ko.turn) + 1e-6 {
                // (its turn's hit has the camera on it already, and a hair farther off)
                self.glide(t, stands, view);
            }
            stands
        };
        // it stays two beats on the empty place, and arrives at the winner on the victory's one if that comes later
        let end = self.last_bar();
        let on_beat = (t / beat - 1e-6).ceil() * beat;
        let victory = victory_bar(t, &m.clock) as f64 * self.bar;
        let there = (on_beat + 4.0 * beat).max(victory);
        let ball = m.place(ko.winner, there);
        let come = solve(&Picture {
            whole: &[[ball[0], ball[1], BALL_R + 6.0]],
            about: ball,
            at: WINNER_AT,
            zoom: (Z_WINNER.0, 1.2),
            ..Picture::default()
        });
        let Some(come) = come.filter(|_| there + beat <= end) else {
            // too late for the winner: the camera stays
            self.stand(stands, end, on);
            return;
        };
        let glide = if self.eighths(way_px(view, come), HURRIED.1) > 4.0 {
            3.0
        } else {
            2.0
        };
        let leave = there - glide * beat;
        self.stand(stands, leave, on);
        self.glide(leave, there, come);
        self.go(there, end, closer(come, ball, Z_WINNER.1 / come.2), true);
    }

    /// When the last bar starts: the next fight's bill has the screen from then on.
    fn last_bar(&self) -> f64 {
        f64::from(self.m.clock.bars.saturating_sub(1)) * self.bar
    }

    /// A match that ends without a K.O. shows everybody who still stands.
    fn no_ko(&mut self) {
        let (m, end, beat) = (self.m, self.last_bar(), self.beat);
        let Some(turn) = m.turns.last().filter(|turn| turn.t_end + 3.0 * beat < end) else {
            return;
        };
        let left: Vec<Circle> = (0..m.balls.len())
            .filter(|&b| turn.hp.get(b).is_none_or(|&hp| hp > 0.0))
            .map(|b| m.place(b, turn.t_end))
            .map(|[x, y]| [x, y, ROUND])
            .collect();
        let on = middle(&left);
        let all = solve(&Picture {
            whole: &left,
            about: on,
            ..Picture::default()
        });
        if let Some(all) = all {
            let there = turn.t_end + 2.0 * beat;
            self.glide(turn.t_end, there, all);
            self.stand(there, end, on);
        }
    }
}

#[cfg(test)]
mod tests;
