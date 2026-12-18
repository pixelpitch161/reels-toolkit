//! The camera (design 6.1) and the hit stop, played from the record.
//!
//! The camera is a list of keys, each a view (`z` 1 the whole stage) at a time; between two keys it glides, eased,
//! from one to the other, and a key the same as the one before holds it still. Every move starts on the music's
//! eighth-note grid and nothing moves with the beat. Per turn: from the wind-up (two beats before the turn starts)
//! it leans part of the way toward the mover (1.13) and holds the lean until the one; on the one it punches in a
//! touch (+0.06) toward the first fighter pushed, then settles back to the whole stage. A dive pushes in on the
//! catching hands (1.35) in the front crowd, on screen, and stays until the next side winds up; a fighter that
//! arrived on an edge square this turn (pushed there, else the mover's own walk) gets a close-up (1.4), gliding in
//! over a beat after the play and held. Wide specials pull back to the whole stage; specials with several pushes
//! follow them in glides at least a beat apart, pushes landing close together framed in one view. The K.O. closes
//! in on the winners (2.0) over the rest of its bar and holds through the victory; over the last bar the camera
//! glides back to the line-up view, the whole stage, so the video loops.
//!
//! Every view keeps what it is about whole on the screen, between the safe zone's sides and below the top bar,
//! zooming out where it must ([`fit`]): no fighter on the stage is ever behind the top bar or in the sky above it,
//! and while the LED wall has words on it (a special's name, the K.O. and the winners' names) at least 30 px of the
//! wall shows under the bar (Ruling 40). A held view never cuts a fighter on the stage at the frame's sides: each is
//! whole in it or wholly out of it, and a diver is whole in it until past the edge (Ruling 46). Through a special's
//! takeover (the banner's window) the wall's top stays at or above [`LED_TOP`] on the screen, so the band under the
//! bar is wall, never the sky or the speakers (Ruling 51).
//!
//! The hit stop ([`picture_time`]): on the first push of each turn that pushes someone, the picture holds for a
//! sixteenth note, then catches up over the next sixteenth. The music and the camera run on.

use bf_stagedive::kit::{Form, Shape};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Out, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::VIDEO;
use bf_stagedive::world::MoveEnd;

use super::banner::TOP_BAR;
use super::crowd::catch_inner;
use super::fighters::{Fighters, ring_radius, ring_width};
use super::places::Places;
use super::powers::own_shape;
use super::stage::{Geo, LED_TOP};
use crate::config::{H, SAFE, W, lerp};

/// One key of the camera: at time `t` (seconds), the world point `(cx, cy)` at the frame's middle at zoom `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CamKey {
    /// When.
    pub t: f64,
    /// The world point at the frame's middle.
    pub cx: f64,
    /// The world point at the frame's middle.
    pub cy: f64,
    /// The zoom: 1 is the whole stage.
    pub z: f64,
}

/// The lean toward the mover.
pub const Z_LEAN: f64 = 1.13;
/// The punch in on the one, added to the zoom.
pub const Z_PUNCH: f64 = 0.06;
/// The close-up on a fighter stopped on an edge square.
pub const Z_TEETER: f64 = 1.4;
/// The push in on the catching hands.
pub const Z_CATCH: f64 = 1.35;
/// The K.O. close-up on the winners.
pub const Z_KO: f64 = 2.0;
/// A special's name is on the LED wall from this long before its one (as [`super::banner`] draws it)...
pub(super) const LED_BEFORE: f64 = 1.2;
/// ...until this long after.
pub(super) const LED_AFTER: f64 = 1.6;
/// How much of the LED wall shows under the top bar, at least, while it speaks (Ruling 40).
pub(super) const WALL_SHOWN: f64 = 30.0;
/// How far the crowd's hands reach either side of a caught fighter's middle.
const HANDS: f64 = 32.0;
/// Dives of one turn landing this close in time (seconds) are held up together...
const TOGETHER: f64 = 1.0;
/// ...so they are caught this many ball radii apart: their rings never touch.
const APART: f64 = 2.4;
/// The last frame at 30 fps, where the glide back to the line-up view ends (at 60 fps the last frame is later).
const LOOP_END: f64 = (VIDEO * 30.0 - 1.0) / 30.0;

/// A view: the world point at the middle and the zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shot {
    x: f64,
    y: f64,
    z: f64,
}

/// The whole stage: the line-up view.
const WHOLE: Shot = Shot {
    x: W as f64 / 2.0,
    y: H as f64 / 2.0,
    z: 1.0,
};

impl Shot {
    /// The same zoom, moved so the frame shows nothing past the world's edges.
    fn kept_in(self) -> Shot {
        let (hw, hh) = (W as f64 / (2.0 * self.z), H as f64 / (2.0 * self.z));
        Shot {
            x: self.x.clamp(hw, W as f64 - hw),
            y: self.y.clamp(hh, H as f64 - hh),
            z: self.z,
        }
    }

    /// The same middle, zoomed out as far as it takes (down to the whole stage) to show every ball at `pts` whole,
    /// balls of radius `r`.
    fn framing(self, pts: &[(f64, f64)], r: f64) -> Shot {
        let z = pts.iter().fold(self.z, |z, &(x, y)| {
            z.min(W as f64 / (2.0 * ((x - self.x).abs() + r)))
                .min(H as f64 / (2.0 * ((y - self.y).abs() + r)))
        });
        Shot { z: z.max(1.0), ..self }
    }

    /// Part of the way from the whole stage toward the ball at `p`, at zoom `z`.
    fn toward(p: (f64, f64), z: f64) -> Shot {
        Shot {
            x: lerp(WHOLE.x, p.0, 0.42),
            y: lerp(WHOLE.y, p.1 + 20.0, 0.3),
            z,
        }
    }
}

/// A world box `(x0, y0, x1, y1)` a view must show whole.
type Bx = (f64, f64, f64, f64);

/// The box of a ball at `p`, `r` round its middle.
fn ball_box(p: (f64, f64), r: f64) -> Bx {
    (p.0 - r, p.1 - r, p.0 + r, p.1 + r)
}

/// The box of the hands holding up a fighter caught at `p` (a ball of radius `r`): the ball lifted as it lands, and
/// the arms under it ([`super::crowd`]'s `hands`).
fn hands_box(p: (f64, f64), r: f64) -> Bx {
    (p.0 - HANDS, p.1 - 10.0 - r, p.0 + HANDS, p.1 + 38.0)
}

/// What bounds a view along one axis: lower bounds `(a, b)` on its middle (at least `a - b / z` at zoom `z`) and
/// upper ones `(c, d)` (at most `c + d / z`).
struct Bounds {
    lo: Vec<(f64, f64)>,
    hi: Vec<(f64, f64)>,
}

impl Bounds {
    /// The bounds of a frame `size` long, the world as long, the view kept inside it.
    fn kept_in(size: f64) -> Bounds {
        Bounds {
            lo: vec![(0.0, -size / 2.0)],
            hi: vec![(size, -size / 2.0)],
        }
    }

    /// The largest zoom up to `z` where the bounds leave room for the middle.
    fn most(&self, z: f64) -> f64 {
        let mut z = z;
        for &(a, b) in &self.lo {
            for &(c, d) in &self.hi {
                if a - c > 1e-12 {
                    z = z.min((b + d) / (a - c));
                }
            }
        }
        z
    }

    /// Where the middle may be at zoom `z`: `None` when nowhere.
    fn room(&self, z: f64) -> Option<(f64, f64)> {
        let lo = self
            .lo
            .iter()
            .map(|&(a, b)| a - b / z)
            .fold(f64::NEG_INFINITY, f64::max);
        let hi = self.hi.iter().map(|&(c, d)| c + d / z).fold(f64::INFINITY, f64::min);
        (lo <= hi + 1e-9).then_some((lo, hi.max(lo)))
    }
}

/// What a view must keep whole besides the boxes it is about: boxes on the screen whole (`whole`: the divers), and
/// spans of the world's x (`live`: where each fighter on the stage goes over the view's time, its ring and all) each
/// either wholly in the frame or wholly out of it, never cut by the frame's sides (Ruling 46).
#[derive(Default)]
struct Keep {
    whole: Vec<Bx>,
    live: Vec<(f64, f64)>,
}

/// The steps a view's zoom comes down by while looking for one that keeps every fighter whole or out ([`fit`]).
const Z_STEP: f64 = 0.005;

/// The view nearest `want` (its zoom or less, never under the whole stage; then its middle moved as little as can
/// be) in which: every box in `boxes` shows whole, between the safe zone's sides and below the top bar, its foot
/// above the safe zone's foot where it can be; nothing at or below the world height `roof` (the highest fighter's
/// top) is behind the top bar or above it; with `wall` (the LED wall's bottom), [`WALL_SHOWN`] of the wall shows
/// under the bar; with `takeover`, the wall's top is at or above [`LED_TOP`] on the screen (Ruling 51); and what
/// `keep` holds is kept (each box whole on the screen below the bar, each span wholly in or wholly out, all in where
/// the zoom allows). Nothing shows past the world's edges. The whole stage is always such a view.
fn fit(want: Shot, boxes: &[Bx], roof: Option<f64>, wall: Option<f64>, takeover: bool, keep: &Keep) -> Shot {
    let (hw, hh) = (W as f64 / 2.0, H as f64 / 2.0);
    let (left, right, foot) = (f64::from(SAFE.0), f64::from(SAFE.2), f64::from(SAFE.3));
    let (mut xs, mut ys) = (Bounds::kept_in(W as f64), Bounds::kept_in(H as f64));
    if let Some(r) = roof {
        ys.hi.push((r.max(TOP_BAR), hh - TOP_BAR));
    }
    if let Some(w) = wall {
        ys.hi.push((w.max(TOP_BAR + WALL_SHOWN), hh - TOP_BAR - WALL_SHOWN));
    }
    if takeover {
        // the wall's top at or above LED_TOP on the screen: (LED_TOP - y) z + hh <= LED_TOP
        ys.lo.push((LED_TOP, LED_TOP - hh));
    }
    let mut feet = Vec::new();
    for &(x0, y0, x1, y1) in boxes {
        // a box the whole stage cannot show is taken in to where it can
        let (x0, x1) = (x0.clamp(left, right), x1.clamp(left, right));
        let (y0, y1) = (y0.clamp(TOP_BAR, H as f64), y1.clamp(TOP_BAR, H as f64));
        xs.hi.push((x0, hw - left));
        xs.lo.push((x1, right - hw));
        ys.hi.push((y0, hh - TOP_BAR));
        ys.lo.push((y1, hh));
        feet.push((y1, foot - hh));
    }
    for &(x0, y0, x1, y1) in &keep.whole {
        let (x0, x1) = (x0.clamp(0.0, W as f64), x1.clamp(0.0, W as f64));
        let (y0, y1) = (y0.clamp(TOP_BAR, H as f64), y1.clamp(TOP_BAR, H as f64));
        xs.hi.push((x0, hw));
        xs.lo.push((x1, hw));
        ys.hi.push((y0, hh - TOP_BAR));
        ys.lo.push((y1, hh));
    }
    let mut soft = Bounds {
        lo: ys.lo.clone(),
        hi: ys.hi.clone(),
    };
    soft.lo.extend(feet);
    let top = xs.most(ys.most(want.z)).max(1.0);
    // the largest zoom from there down where the fighters on the stage can be kept whole or out
    let steps = ((top - 1.0) / Z_STEP).ceil() as usize;
    let (z, x) = (0..=steps)
        .map(|i| (top - i as f64 * Z_STEP).max(1.0))
        .find_map(|z| {
            let (lo, hi) = xs.room(z)?;
            ys.room(z)?;
            Some((z, in_or_out(&keep.live, W as f64 / (2.0 * z), lo, hi, want.x)?))
        })
        .unwrap_or((1.0, hw));
    let place = |b: &Bounds, at: f64| b.room(z).map(|(lo, hi)| at.clamp(lo, hi));
    Shot {
        x,
        y: place(&soft, want.y).or_else(|| place(&ys, want.y)).unwrap_or(hh),
        z,
    }
}

/// The frame's middle nearest `want` between `lo` and `hi`, for a frame `h` either side of it, in which each span of
/// `live` is wholly in the frame (all of them, if that can be) or wholly out of it: `None` when there is none.
fn in_or_out(live: &[(f64, f64)], h: f64, lo: f64, hi: f64, want: f64) -> Option<f64> {
    // every span in: the middle no further than `h` from either end of any
    let (a, b) = live
        .iter()
        .fold((lo, hi), |(a, b), &(x0, x1)| (a.max(x1 - h), b.min(x0 + h)));
    if a <= b + 1e-9 {
        return Some(want.clamp(a, b.max(a)));
    }
    // else each span in or out: the middle never where the frame's side would cut one
    let cuts: Vec<(f64, f64)> = live
        .iter()
        .flat_map(|&(x0, x1)| {
            if x1 - x0 <= 2.0 * h {
                vec![(x0 - h, x1 - h), (x0 + h, x1 + h)]
            } else {
                vec![(x0 - h, x1 + h)]
            }
        })
        .collect();
    let free = |x: f64| x >= lo - 1e-9 && x <= hi + 1e-9 && cuts.iter().all(|&(a, b)| x <= a + 1e-9 || x >= b - 1e-9);
    std::iter::once(want.clamp(lo, hi))
        .chain([lo, hi])
        .chain(cuts.iter().flat_map(|&(a, b)| [a, b]))
        .filter(|&x| free(x))
        .min_by(|p, q| (p - want).abs().total_cmp(&(q - want).abs()))
}

/// The keys as they are laid, each move starting on the eighth-note grid, with the boxes each must show.
struct Keys {
    keys: Vec<CamKey>,
    shows: Vec<Vec<Bx>>,
    eighth: f64,
}

impl Keys {
    fn last(&self) -> Shot {
        let k = self.keys[self.keys.len() - 1];
        Shot {
            x: k.cx,
            y: k.cy,
            z: k.z,
        }
    }

    /// Arrive at `shot` at `t` (moved onto the grid), gliding from the last key. A time before the last key's is
    /// too late and is left out; the last key's own time takes the new shot.
    fn to(&mut self, t: f64, shot: Shot) {
        self.showing(t, shot, Vec::new());
    }

    /// As [`Keys::to`], the view showing `boxes` whole.
    fn showing(&mut self, t: f64, shot: Shot, boxes: Vec<Bx>) {
        let t = (t / self.eighth - 1e-9).ceil() * self.eighth;
        self.exact(t, shot, boxes);
    }

    fn exact(&mut self, t: f64, shot: Shot, boxes: Vec<Bx>) {
        let s = shot.kept_in();
        let key = CamKey {
            t,
            cx: s.x,
            cy: s.y,
            z: s.z,
        };
        let i = self.keys.len() - 1;
        let last = self.keys[i];
        if t > last.t + 1e-9 {
            self.keys.push(key);
            self.shows.push(boxes);
        } else if (t - last.t).abs() <= 1e-9 {
            // the same view held keeps what it shows; a new one shows its own
            if (last.cx, last.cy, last.z) != (key.cx, key.cy, key.z) {
                self.shows[i].clear();
            }
            self.shows[i].extend(boxes);
            self.keys[i] = CamKey { t: last.t, ..key };
        }
    }

    /// The last key's time.
    fn last_t(&self) -> f64 {
        self.keys[self.keys.len() - 1].t
    }

    /// Hold the last shot until `t`.
    fn hold(&mut self, t: f64) {
        let s = self.last();
        self.to(t, s);
    }

    /// Forget everything planned from `t` on, keeping where the camera is at `t`.
    fn cut(&mut self, t: f64) {
        let (x, y, z) = cam_at(&self.keys, t);
        let keep = self.keys.partition_point(|k| k.t < t - 1e-9);
        self.keys.truncate(keep);
        self.shows.truncate(keep);
        if self.keys.is_empty() {
            self.keys.push(CamKey { t, cx: x, cy: y, z });
            self.shows.push(Vec::new());
        } else {
            self.exact(t, Shot { x, y, z }, Vec::new());
        }
    }

    /// Every view made one that [`fit`]s: each run of keys holding one view, with what they show, kept clear of
    /// the top bar for the fighters on the stage from the key before the run to the key after it, showing the LED
    /// wall under the bar when that time meets one of `speaks` (when the wall has words on it), and with the wall's
    /// top up at [`LED_TOP`] when it meets one of `takeovers` (strictly: a view that only starts as a window ends,
    /// as the K.O. close-up does, is free of it). As the camera glides, every world point moves on the screen in a
    /// line from where one key has it to where the next does ([`cam_at`]), so the glides between such views keep to
    /// the same.
    ///
    /// Every fighter on the stage over that time (as [`Fighters`] draws it, at the picture's time) is kept whole in
    /// the view or wholly out of it, and a diver whole in it until it is past the edge and its swing out is done
    /// (Ruling 46). So a held view never cuts a fighter at the frame's sides; while the camera glides a fighter can
    /// slide in or out over the side.
    fn settle(&mut self, m: &Match, geo: &Geo, places: &Places, speaks: &[(f64, f64)], takeovers: &[(f64, f64)]) {
        let fighters = Fighters::new(m, geo);
        let n = self.keys.len();
        let view = |k: &CamKey| (k.cx, k.cy, k.z);
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j + 1 < n && view(&self.keys[j + 1]) == view(&self.keys[i]) {
                j += 1;
            }
            let from = self.keys[i.saturating_sub(1)].t;
            let until = self.keys.get(j + 1).map_or(self.keys[j].t, |k| k.t);
            let boxes: Vec<Bx> = self.shows[i..=j].concat();
            let wall = speaks.iter().any(|&(a, b)| a <= until + 1e-9 && b >= from - 1e-9);
            let takeover = takeovers.iter().any(|&(a, b)| a < until - 1e-9 && b > from + 1e-9);
            let k = self.keys[i];
            let shot = fit(
                Shot {
                    x: k.cx,
                    y: k.cy,
                    z: k.z,
                },
                &boxes,
                roof(geo, places, from, until),
                wall.then(|| geo.led_bottom()),
                takeover,
                &keep(m, geo, &fighters, (from, until), (self.keys[i].t, self.keys[j].t)),
            );
            for key in &mut self.keys[i..=j] {
                (key.cx, key.cy, key.z) = (shot.x, shot.y, shot.z);
            }
            i = j + 1;
        }
    }
}

/// The highest point of any fighter on the stage from `from` to `until`: the top of the ball on the furthest back
/// square any of them stands on (read every frame at 60 frames a second), or `None` when nobody is on it.
fn roof(geo: &Geo, places: &Places, from: f64, until: f64) -> Option<f64> {
    let steps = ((until - from) * 60.0).ceil().max(0.0) as usize;
    (0..=steps)
        .map(|i| (from + i as f64 / 60.0).min(until))
        .flat_map(|t| places.on_stage(t))
        .map(|(_, s)| ball(geo, s).1 - geo.ball_r())
        .reduce(f64::min)
}

/// How far round a fighter's ball middle the view keeps it whole: its ring, and a pixel of room.
fn whole_r(geo: &Geo) -> f64 {
    ring_radius(geo.ball_r(), geo.k()) + ring_width(geo.k()) / 2.0 + 1.0
}

/// What a view keeps ([`Keep`]), read from the fighters as they are drawn (at the picture's time, on a 1/120 s grid
/// that holds every frame at 30 and 60 frames a second): each fighter on the stage's span of x while the view is
/// held (`held`), and each diver's box while it dives from the key before the view to the key after it (`from` until
/// `until`), so it stays whole through the glides too.
fn keep(m: &Match, geo: &Geo, fighters: &Fighters, (from, until): (f64, f64), held: (f64, f64)) -> Keep {
    let r = whole_r(geo);
    let n = m.fighters.len();
    let mut live: Vec<Option<(f64, f64)>> = vec![None; n];
    let mut dive: Vec<Option<Bx>> = vec![None; n];
    let first = (from * 120.0 - 1e-9).ceil() as i64;
    let last = (until * 120.0 + 1e-9).floor() as i64;
    for i in first..=last.max(first) {
        let t = picture_time(m, (i as f64 / 120.0).clamp(from, until));
        for f in 0..n {
            let Some(p) = fighters.pose(f, t) else { continue };
            let (x, y) = fighters.at(&p);
            if fighters.diving(f, t) {
                let b = dive[f].get_or_insert((x, y, x, y));
                *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            } else if p.fall.is_none() && t >= picture_time(m, held.0) && t <= picture_time(m, held.1) {
                let s = live[f].get_or_insert((x, x));
                *s = (s.0.min(x), s.1.max(x));
            }
        }
    }
    Keep {
        whole: dive
            .into_iter()
            .flatten()
            .map(|b| (b.0 - r, b.1 - r, b.2 + r, b.3 + r))
            .collect(),
        live: live.into_iter().flatten().map(|(a, b)| (a - r, b + r)).collect(),
    }
}

/// Whether a turn's special is filmed wide: big rings, lines, waves, every-enemy and swarm specials, the big fan
/// and the fog bank.
fn wide(turn: &Turn) -> bool {
    match &turn.play {
        TurnPlay::Special { form, name, .. } => {
            matches!(
                form,
                Form::BigRing | Form::Line | Form::Wave | Form::EveryEnemy | Form::Swarm | Form::BigFan
            ) || name == "FOG BANK"
        }
        _ => false,
    }
}

/// The turn's pushes that land on someone other than the mover, on its one or after, in time order.
fn hits(turn: &Turn) -> impl Iterator<Item = (&TimedEvent, usize)> {
    turn.events
        .iter()
        .filter(move |e| e.t >= turn.t_one - 1e-9)
        .filter_map(move |e| {
            let who = match &e.what {
                What::Moved(m) | What::Thrown(m) => m.who,
                What::Swapped { b, .. } => *b,
                _ => return None,
            };
            (Some(who) != turn.mover).then_some((e, who))
        })
}

/// When a turn's first push lands on someone, for the turns a mover played.
fn first_hit(turn: &Turn) -> Option<f64> {
    match turn.play {
        TurnPlay::Move | TurnPlay::Special { .. } => hits(turn).next().map(|(e, _)| e.t),
        _ => None,
    }
}

/// The world point of the hands that catch the dive `o` (on the square itself when it fell into a hole): in the
/// front crowd, as deep as a dive off the front row lands, on the screen with the hands' reach inside the safe zone's
/// sides (Ruling 42), and in from the sides past the seated fallen ([`clear_of_seats`]), so a catch never lands on
/// one. A dive off the front lands below the column it went over, except off the columns near the sides, whose catch
/// is moved in past the seats; a dive off a side arcs over that edge into the front crowd as near its corner as the
/// seats allow, in past them. A dive landing where an earlier one of the turn landed a moment before (both still held
/// up) is caught a ball's width further toward the middle, so dives at once land apart.
pub(super) fn catch_spot(m: &Match, geo: &Geo, places: &Places, turn: &Turn, o: &Out) -> (f64, f64) {
    if o.hole {
        return geo.ball_at(f64::from(o.over.c), f64::from(o.over.r));
    }
    let (x, y) = landing(m, geo, places, turn, o);
    let room = APART * geo.ball_r();
    let before = turn
        .outs
        .iter()
        .take_while(|p| !std::ptr::eq(*p, o))
        .filter(|p| !p.hole && (p.t - o.t).abs() < TOGETHER)
        .filter(|p| (landing(m, geo, places, turn, p).0 - x).abs() < room)
        .count();
    let inward = if x < W as f64 / 2.0 { 1.0 } else { -1.0 };
    let x = x + inward * before as f64 * room;
    (clear_of_seats(geo, x), y)
}

/// `x` moved in, if need be, so the hands' reach is inside the safe zone's sides and the dive they hold up keeps
/// clear of the fallen seated at both sides ([`catch_inner`]).
fn clear_of_seats(geo: &Geo, x: f64) -> f64 {
    let inner = catch_inner(geo).max(f64::from(SAFE.0) + HANDS);
    x.clamp(inner, W as f64 - inner)
}

/// Where the dive `o` (over an edge) lands in the front crowd before it makes room for others ([`catch_spot`]).
fn landing(m: &Match, geo: &Geo, places: &Places, turn: &Turn, o: &Out) -> (f64, f64) {
    let (c, r) = (f64::from(o.over.c), f64::from(o.over.r));
    let d = out_dir(m, geo, places, turn, o);
    let y = geo.ball_at(c, f64::from(geo.n) - 0.1).1 + geo.face() + 18.0;
    let x = match d.dc {
        0 => geo.tc(c, r).0,
        dc if dc < 0 => geo.x0 - 0.4 * geo.cw - 6.0,
        _ => geo.x1() + 0.4 * geo.cw + 6.0,
    };
    (clear_of_seats(geo, x), y)
}

/// The way the fighter of the out `o` (over an edge, not into a hole) went off: the way the record shows it went
/// ([`went`]) when that leaves the stage, else the open edge it stood on (the front first).
pub(super) fn out_dir(m: &Match, geo: &Geo, places: &Places, turn: &Turn, o: &Out) -> Dir {
    let last = geo.n as i8 - 1;
    let edge = if o.over.r == last {
        Dir::S
    } else if o.over.c == 0 {
        Dir::W
    } else if o.over.c == last {
        Dir::E
    } else {
        Dir::S
    };
    went(m, places, turn, o)
        .filter(|d| d.dr >= 0 && past(geo, o.over, *d))
        .unwrap_or(edge)
}

/// The way the fighter of the out `o` went off its last square (over an edge or into a hole), as the record shows
/// it: its path's last step; for a throw whose path is only the square it was picked up from, over the thrower's
/// square (`over`), the throw's way; for a spin, from the square it fell from (`over`) to the one its notch round
/// the spinner would take it to (clockwise or not: the one off the stage, or onto a hole), or, sent off by the
/// spin's shove after its notch, straight away from the spinner. `None` when the record does not show it.
pub(super) fn went(m: &Match, places: &Places, turn: &Turn, o: &Out) -> Option<Dir> {
    let (e, mv, thrown) = turn.pops.iter().chain(&turn.events).find_map(|e| match &e.what {
        What::Moved(mv) if mv.who == o.who && matches!(mv.end, MoveEnd::Out { .. }) => Some((e, mv, false)),
        What::Thrown(mv) if mv.who == o.who && matches!(mv.end, MoveEnd::Out { .. }) => Some((e, mv, true)),
        _ => None,
    })?;
    let n = mv.path.len();
    if n >= 2 {
        return Dir::of(mv.path[n - 2], mv.path[n - 1]);
    }
    let from = *mv.path.first()?;
    if thrown {
        return Dir::of(from, o.over);
    }
    // a spin's: only in the turn's play, by a mover whose own move spins
    if !turn.events.iter().any(|x| std::ptr::eq(x, e)) {
        return None;
    }
    let i = m.turns.iter().position(|x| x.n == turn.n)?;
    let spinner = turn.mover.filter(|_| own_shape(m, i) == Some(Shape::Spin))?;
    let me = places.at(spinner, e.t_strike - 1e-6)?;
    let d = Dir::of(me, from).filter(|_| (from.c - me.c).abs().max((from.r - me.r).abs()) == 1)?;
    // its first move in this push is the notch; a second, the shove outward
    let first = turn.events.iter().find_map(|x| match &x.what {
        What::Moved(other) if other.who == o.who && x.t == e.t => Some(std::ptr::eq(x, e)),
        _ => None,
    });
    if first != Some(true) {
        return Some(d);
    }
    let n = m.stage as i8;
    let off = |s: Sq| s.c < 0 || s.c >= n || s.r >= n;
    let holes = |s: Sq| turn.floor.holes.contains(&s);
    let notches = [d.cw(), d.ccw()].map(|k| me + k);
    // which way it turned: as the others on the ring turned, if any did
    let cw = turn.events.iter().find_map(|x| match &x.what {
        What::Moved(other) if x.t == e.t && other.who != o.who && other.path.len() == 2 => {
            let (a, b) = (Dir::of(me, other.path[0])?, Dir::of(me, other.path[1])?);
            (a.cw() == b || a.ccw() == b).then_some(a.cw() == b)
        }
        _ => None,
    });
    let to = if o.hole {
        let open: Vec<Sq> = notches.into_iter().filter(|&s| holes(s)).collect();
        match (open.as_slice(), cw) {
            ([one], _) => *one,
            ([_, _], Some(cw)) => notches[usize::from(!cw)],
            _ => return None,
        }
    } else {
        *notches.iter().find(|&&s| off(s))?
    };
    Dir::of(from, to)
}

/// Whether a step from `s` along `d` leaves the stage.
fn past(geo: &Geo, s: Sq, d: Dir) -> bool {
    let n = geo.n as i8;
    let t = s + d;
    t.c < 0 || t.c >= n || t.r >= n
}

/// Where a ball stands on square `s`.
fn ball(geo: &Geo, s: Sq) -> (f64, f64) {
    geo.ball_at(f64::from(s.c), f64::from(s.r))
}

/// One glide of the camera through a turn's pushes: when it sets off (on the eighth-note grid), and the balls its
/// view must hold.
struct Hop {
    start: f64,
    framed: Vec<(f64, f64)>,
}

/// The glides that follow a turn's `pushed` (time order, from [`pushes`]): the first, the punch, sets off on the one
/// `t1`; a push that lands less than a beat after the last glide set off joins its view, and the next glide sets
/// off an eighth before its first push lands, but never less than a beat after the last. Each glide takes an
/// eighth, so every push is in view as it lands: one landing as a glide sets off is held in the glide before too.
fn hops(pushed: &[(f64, (f64, f64))], t1: f64, beat: f64) -> Vec<Hop> {
    let eighth = beat / 2.0;
    let mut hops: Vec<Hop> = Vec::new();
    for &(t, p) in pushed {
        let start = match hops.last() {
            None => t1,
            Some(h) if t < h.start + beat - 1e-9 => {
                let i = hops.len() - 1;
                hops[i].framed.push(p);
                continue;
            }
            Some(h) => (((t - eighth) / eighth - 1e-9).ceil() * eighth).max(h.start + beat),
        };
        if let Some(h) = hops.last_mut()
            && t <= start + 1e-9
        {
            h.framed.push(p);
        }
        hops.push(Hop { start, framed: vec![p] });
    }
    hops
}

/// The fighter that gets the teeter close-up, and its edge square: one that arrived on an edge square this turn and
/// teeters there at its end. First the last fighter pushed or thrown there on or after the one (with when it
/// landed), else the mover if its own walk took it there (`None`: after the play). Never a fighter that sat on its
/// square from before the turn.
fn teeter(turn: &Turn, places: &Places) -> Option<(Option<f64>, Sq)> {
    let end = |f: usize| places.at(f, turn.t_end - 1e-6);
    let arrived = |f: usize| turn.teetering.contains(&f) && end(f) != places.at(f, turn.t_start - 1e-6);
    let pushed = turn.events.iter().rev().find_map(|e| match &e.what {
        What::Moved(m) | What::Thrown(m)
            if e.t >= turn.t_one - 1e-9
                && Some(m.who) != turn.mover
                && m.path.len() >= 2
                && !matches!(m.end, MoveEnd::Out { .. })
                && arrived(m.who)
                && m.path.last().copied() == end(m.who) =>
        {
            m.path.last().map(|&s| (Some(e.t), s))
        }
        _ => None,
    });
    pushed.or_else(|| turn.mover.filter(|&f| arrived(f)).and_then(end).map(|s| (None, s)))
}

/// The turn's pushes that land on someone, in time order: when each lands, and where its fighter's ball stood when
/// it was hit (on the mover's square `at` when the record does not say).
fn pushes(turn: &Turn, places: &Places, geo: &Geo, at: Sq) -> Vec<(f64, (f64, f64))> {
    hits(turn)
        .map(|(e, who)| {
            let from = match &e.what {
                What::Moved(m) | What::Thrown(m) => m.path.first().copied(),
                _ => None,
            };
            let sq = from.or(places.at(who, e.t_strike - 1e-6)).unwrap_or(at);
            (e.t, ball(geo, sq))
        })
        .collect()
}

/// The camera's keys for the match, in time order: the line-up view at 0, the turns, the K.O. and the glide back.
pub fn cam_plan(m: &Match) -> Vec<CamKey> {
    let geo = Geo::new(m.stage);
    let places = Places::new(m);
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let r = geo.ball_r();
    let mut keys = Keys {
        keys: vec![CamKey {
            t: 0.0,
            cx: WHOLE.x,
            cy: WHOLE.y,
            z: WHOLE.z,
        }],
        shows: vec![Vec::new()],
        eighth: bar / 8.0,
    };
    for turn in &m.turns {
        let (ts, t1) = (turn.t_start, turn.t_one);
        keys.hold(ts - 2.0 * beat);
        let Some(mover) = turn
            .mover
            .filter(|_| matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody))
        else {
            // a round card, or a turn nobody plays: the whole stage
            keys.to(ts, WHOLE);
            continue;
        };
        let Some(at) = places.at(mover, ts + 2.5 * beat).or(places.at(mover, ts)) else {
            keys.to(ts, WHOLE);
            continue;
        };
        let wide = wide(turn);
        let lean = if wide {
            WHOLE
        } else {
            Shot::toward(ball(&geo, at), Z_LEAN)
        };
        let mover_box = vec![ball_box(ball(&geo, at), r)];
        keys.showing(ts, lean, if wide { Vec::new() } else { mover_box.clone() });
        if !wide {
            // the lean holds while the mover walks and winds up, whether its push hits anyone or not
            keys.showing(t1, lean, mover_box);
        }
        let pushed = pushes(turn, &places, &geo, at);
        // when the last push lands: the play is over
        let done = pushed.last().map_or(t1, |p| p.0);
        let dive = turn.outs.iter().find(|o| o.t >= t1 - 1e-9);
        // the balls pushed as a dive lands or after it, which the push-in on its hands frames too
        let mut after = Vec::new();
        if !wide && let Some(&(_, p)) = pushed.first() {
            let punch = Shot {
                x: lean.x + (p.0 - lean.x) * 0.2,
                y: lean.y + (p.1 - lean.y) * 0.2,
                z: lean.z + Z_PUNCH,
            };
            // the punch on the one, then one glide to each later group of pushes; the push-in on a dive's hands
            // takes the place of the glides that would set off as it lands or after
            let mut hops = hops(&pushed, t1, beat);
            if let Some(o) = dive {
                while hops.last().is_some_and(|h| h.start >= o.t - beat / 2.0 - 1e-9) {
                    after.extend(hops.pop().map_or(Vec::new(), |h| h.framed));
                }
            }
            for (k, hop) in hops.iter().enumerate() {
                let aim = if k == 0 {
                    punch
                } else {
                    let n = hop.framed.len() as f64;
                    let mx = hop.framed.iter().map(|p| p.0).sum::<f64>() / n;
                    let my = hop.framed.iter().map(|p| p.1).sum::<f64>() / n;
                    Shot::toward((mx, my), Z_LEAN + Z_PUNCH)
                };
                keys.hold(hop.start);
                let boxes = hop.framed.iter().map(|&p| ball_box(p, r)).collect();
                keys.showing(hop.start + beat / 2.0, aim.framing(&hop.framed, r), boxes);
            }
        }
        // after the play: the catch, else a teeter close-up, else back to the whole stage
        keys.hold(done);
        if let Some(o) = dive {
            // still until the dive is struck, then onto the hands as it lands, with every dive landing with it
            keys.hold(o.t - beat);
            let start = keys.last_t();
            let caught: Vec<&Out> = turn
                .outs
                .iter()
                .filter(|p| std::ptr::eq(*p, o) || (!p.hole && p.t >= o.t - 1e-9 && p.t < o.t + beat))
                .collect();
            let spots: Vec<(f64, f64)> = caught.iter().map(|p| catch_spot(m, &geo, &places, turn, p)).collect();
            let k = spots.len() as f64;
            let (x, y) = (
                spots.iter().map(|p| p.0).sum::<f64>() / k,
                spots.iter().map(|p| p.1).sum::<f64>() / k,
            );
            let boxes = caught
                .iter()
                .zip(&spots)
                .map(|(p, &at)| if p.hole { ball_box(at, r) } else { hands_box(at, r) })
                .chain(after.iter().map(|&p| ball_box(p, r)))
                .collect();
            let shot = Shot {
                x,
                y: y - 18.0,
                z: Z_CATCH,
            };
            keys.showing((o.t.max(done) + beat / 2.0).max(start + beat), shot, boxes);
        } else if let Some((t, s)) = teeter(turn, &places).map(|(t, s)| (t.unwrap_or(keys.last_t()), s)) {
            // a glide of a beat from the grid after the play, then held
            keys.hold(t.max(done));
            let start = keys.last_t();
            let (x, y) = ball(&geo, s);
            let close = Shot {
                x,
                y: y + 12.0,
                z: Z_TEETER,
            };
            keys.showing(start + beat, close, vec![ball_box((x, y), r)]);
            keys.to(start + 2.5 * beat, close);
        } else if !wide {
            keys.to((t1 + 2.0 * beat).max(done + beat), WHOLE);
        }
        if m.ko_turn == Some(turn.n) {
            break;
        }
    }
    match (m.t_ko, m.ko_turn, m.winner) {
        (Some(t_ko), Some(n), Some(side)) => {
            keys.cut(t_ko);
            let end_of_turn = m.turns.iter().find(|t| t.n == n).map_or(t_ko, |t| t.t_end) - 1e-6;
            let winners: Vec<(f64, f64)> = places
                .on_stage(end_of_turn)
                .into_iter()
                .filter(|&(f, _)| m.fighters[f].side == side)
                .map(|(_, s)| ball(&geo, s))
                .collect();
            let shot = if winners.is_empty() {
                WHOLE
            } else {
                let k = winners.len() as f64;
                let mx = winners.iter().map(|p| p.0).sum::<f64>() / k;
                let my = winners.iter().map(|p| p.1).sum::<f64>() / k;
                Shot {
                    x: mx,
                    y: my + 4.0,
                    z: Z_KO,
                }
            };
            // over the rest of the K.O.'s bar, as close as every winner whole below the bar and the LED wall's
            // strip under it let it be
            let boxes = winners.iter().map(|&p| ball_box(p, r + 0.25 * geo.cw)).collect();
            keys.showing(((t_ko / bar + 1e-9).floor() + 1.0) * bar, shot, boxes);
        }
        _ => {
            if let Some(last) = m.turns.last() {
                keys.hold(last.t_end - 2.0 * beat);
                keys.to(last.t_end, WHOLE);
            }
        }
    }
    // over the last bar, back to the line-up view
    keys.hold((f64::from(m.clock.bars) - 1.0) * bar);
    keys.exact(LOOP_END, WHOLE, Vec::new());
    keys.settle(m, &geo, &places, &speaks(m), &takeovers(m));
    keys.keys
}

/// When the LED wall has words on it: each special's name ([`LED_BEFORE`] before its one to [`LED_AFTER`] after),
/// and the K.O. and the winners' names from the K.O. on.
pub(super) fn speaks(m: &Match) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = m
        .turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
        .map(|t| (t.t_one - LED_BEFORE, t.t_one + LED_AFTER))
        .collect();
    if let (Some(k), Some(_)) = (m.t_ko, m.winner) {
        out.push((k, f64::INFINITY));
    }
    out
}

/// Each special's takeover window, the banner's: from [`LED_BEFORE`] before its one until [`LED_AFTER`] after it or
/// the K.O., whichever is first (Ruling 51).
pub(super) fn takeovers(m: &Match) -> Vec<(f64, f64)> {
    let ko = m.t_ko.unwrap_or(f64::INFINITY);
    m.turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
        .map(|t| (t.t_one - LED_BEFORE, (t.t_one + LED_AFTER).min(ko)))
        .filter(|&(a, b)| a < b)
        .collect()
}

/// The camera at `t`: `(cx, cy, z)`, eased between the keys around it (held before the first and after the last).
/// The zoom and the world's offset on the screen glide together, so each world point slides along a straight line
/// on the screen: what both keys show whole stays whole all the way between.
pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64) {
    let Some(first) = keys.first() else {
        return (WHOLE.x, WHOLE.y, WHOLE.z);
    };
    let i = keys.partition_point(|k| k.t <= t);
    if i == 0 {
        return (first.cx, first.cy, first.z);
    }
    let a = keys[i - 1];
    let Some(&b) = keys.get(i) else {
        return (a.cx, a.cy, a.z);
    };
    let u = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    if e <= 0.0 {
        return (a.cx, a.cy, a.z);
    }
    // the zoom and the world's place on the screen glide together, so every world point moves in a line
    let z = lerp(a.z, b.z, e);
    (
        lerp(a.cx * a.z, b.cx * b.z, e) / z,
        lerp(a.cy * a.z, b.cy * b.z, e) / z,
        z,
    )
}

/// The picture's time at the music's time `t`: the same, but for the hit stop on the first push of each turn that
/// pushes someone, where the picture holds for a sixteenth note and catches up over the next.
pub fn picture_time(m: &Match, t: f64) -> f64 {
    let s = m.clock.bar / 16.0;
    let behind: f64 = m
        .turns
        .iter()
        .filter_map(first_hit)
        .map(|h| {
            let x = t - h;
            if x > 0.0 && x < s {
                x
            } else if x >= s && x < 2.0 * s {
                2.0 * s - x
            } else {
                0.0
            }
        })
        .sum();
    t - behind
}

#[cfg(test)]
mod tests {
    use super::super::pen::View;
    use super::super::tests::matches;
    use super::*;

    /// The matches of the three still files (squads seed 65, Free For All seed 179, one on one seed 3), as their
    /// fight files set them up.
    pub(in super::super) fn still_matches() -> &'static [Match] {
        use bf_stagedive::lineup::{Formation, Kind};
        use bf_stagedive::play::{Setup, run};
        use bf_stagedive::time::Clock;
        use std::sync::OnceLock;
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let set = |kind: Kind, sides: &[&[&str]], start: Formation, bpm: f64, seed: u64| {
                let names: Vec<Vec<String>> = sides
                    .iter()
                    .map(|s| s.iter().map(|n| n.to_string()).collect())
                    .collect();
                run(
                    &Setup::new(kind, &names, None, None, start, Clock::of_tempo(bpm), seed).unwrap(),
                    true,
                )
            };
            vec![
                set(
                    Kind::Squads,
                    &[&["FLUTE"; 3], &["TROMBONE"; 3]],
                    Formation::Line,
                    132.0,
                    65,
                ),
                set(
                    Kind::FreeForAll,
                    &[&["FLUTE"], &["TROMBONE"], &["TRUMPET"], &["CLARINET"], &["TUBA"]],
                    Formation::Ring,
                    132.0,
                    179,
                ),
                set(Kind::Duel, &[&["EUPHONIUM"], &["TROMBONE"]], Formation::Line, 122.0, 3),
            ]
        })
    }

    #[test]
    fn fighters_are_whole_or_out_and_divers_whole() {
        // Ruling 46: a fighter on the stage is never cut by the frame's sides while the camera holds a view (it can
        // slide in or out while the camera glides), and a diver is whole on the screen until past the edge, its
        // swing out done; over the fixtures and the still files, every frame at 30 and 60 frames a second
        let (mut held, mut pushed, mut dives) = (0, 0, 0);
        for m in matches().iter().chain(still_matches()) {
            let keys = cam_plan(m);
            let geo = Geo::new(m.stage);
            let fs = Fighters::new(m, &geo);
            let r = whole_r(&geo) - 1.0;
            let (from, until) = (m.clock.bar, (f64::from(m.clock.bars) - 1.0) * m.clock.bar);
            for t in (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0) {
                if t < from || t >= until {
                    continue;
                }
                let cam = cam_at(&keys, t);
                let i = keys.partition_point(|k| k.t <= t);
                let gliding = i > 0
                    && keys
                        .get(i)
                        .is_some_and(|b| (b.cx, b.cy, b.z) != (keys[i - 1].cx, keys[i - 1].cy, keys[i - 1].z));
                let tp = picture_time(m, t);
                for f in 0..m.fighters.len() {
                    let Some(p) = fs.pose(f, tp) else { continue };
                    let (x, y) = fs.at(&p);
                    let (a, b) = (on_screen((x - r, y - r), cam), on_screen((x + r, y + r), cam));
                    if fs.diving(f, tp) {
                        assert!(
                            a.0 >= -1e-6 && b.0 <= W as f64 + 1e-6 && b.1 <= H as f64 + 1e-6,
                            "seed {} {:?} at {t:.3}: diver {f} cut, {:.1}..{:.1} {cam:?}",
                            m.seed,
                            m.kind,
                            a.0,
                            b.0
                        );
                        dives += 1;
                    } else if p.fall.is_none() && !gliding {
                        let whole = a.0 >= -1e-6 && b.0 <= W as f64 + 1e-6;
                        let out = b.0 <= 1e-6 || a.0 >= W as f64 - 1e-6;
                        assert!(
                            whole || out,
                            "seed {} {:?} at {t:.3}: fighter {f} cut, {:.1}..{:.1} {cam:?}",
                            m.seed,
                            m.kind,
                            a.0,
                            b.0
                        );
                        held += 1;
                        pushed += usize::from(cam.2 > 1.0 + 1e-9);
                    }
                }
            }
        }
        assert!(
            held > 10_000 && pushed > 1000 && dives > 100,
            "{held} held, {pushed} pushed in, {dives} diving"
        );
    }

    /// The K.O. close-up's least zoom (Ruling 40), where the winners and the LED wall's strip let it be.
    const Z_KO_LEAST: f64 = 1.4;

    /// The music's times of a whole video at 60 frames a second.
    fn times() -> impl Iterator<Item = f64> {
        (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0)
    }

    #[test]
    fn zoom_in_range() {
        let mut closed_in = 0;
        for m in matches() {
            let keys = cam_plan(m);
            for t in times() {
                let (cx, cy, z) = cam_at(&keys, t);
                let top = if m.t_ko.is_some_and(|k| t >= k) { Z_KO } else { Z_TEETER };
                assert!(
                    (1.0 - 1e-9..=top + 1e-9).contains(&z),
                    "seed {} at {t}: zoom {z}",
                    m.seed
                );
                // the frame never shows past the world's edges
                let (hw, hh) = (W as f64 / (2.0 * z), H as f64 / (2.0 * z));
                assert!(cx >= hw - 1e-6 && cx <= W as f64 - hw + 1e-6 && cy >= hh - 1e-6 && cy <= H as f64 - hh + 1e-6);
            }
            if let Some(t_ko) = m.t_ko {
                // closed in by the end of the K.O.'s bar, until the last bar
                let bar = m.clock.bar;
                let t = (((t_ko / bar + 1e-9).floor() + 1.0) * bar).min((f64::from(m.clock.bars) - 1.0) * bar);
                let z = cam_at(&keys, t).2;
                assert!(z >= Z_KO_LEAST - 1e-9, "seed {}: the K.O. close-up, {z}", m.seed);
                closed_in += 1;
            }
        }
        assert!(closed_in >= 3, "the matches must have K.O.s to check");
    }

    #[test]
    fn moves_start_on_beats() {
        for m in matches() {
            let keys = cam_plan(m);
            let eighth = m.clock.bar / 8.0;
            for w in keys.windows(2) {
                assert!(w[1].t > w[0].t, "keys in time order");
                let still = (w[0].cx, w[0].cy, w[0].z) == (w[1].cx, w[1].cy, w[1].z);
                if !still {
                    let k = w[0].t / eighth;
                    assert!(
                        (k - k.round()).abs() < 1e-6,
                        "seed {}: a move starts at {} off the grid",
                        m.seed,
                        w[0].t
                    );
                }
            }
        }
    }

    #[test]
    fn loop_view_matches() {
        for m in matches() {
            let keys = cam_plan(m);
            let first = cam_at(&keys, 0.0);
            assert_eq!(first, (WHOLE.x, WHOLE.y, WHOLE.z));
            for fps in [30.0, 60.0] {
                let last = cam_at(&keys, (VIDEO * fps - 1.0) / fps);
                assert_eq!(last, first, "seed {} at {fps} fps", m.seed);
            }
        }
    }

    #[test]
    fn no_bounce_between_moves() {
        for m in matches() {
            let keys = cam_plan(m);
            let beat = m.clock.bar / 4.0;
            // between two keys the zoom only goes one way
            for w in keys.windows(2) {
                let mut was = w[0].z;
                for i in 1..=50 {
                    let z = cam_at(&keys, w[0].t + (w[1].t - w[0].t) * f64::from(i) / 50.0).2;
                    assert!(
                        (z - was) * (w[1].z - w[0].z) >= -1e-12,
                        "seed {}: zoom turned between keys",
                        m.seed
                    );
                    was = z;
                }
            }
            // and, without holding still between, it never turns from in to out (or back) within a beat: nothing
            // pumps with the music
            let mut turns = Vec::new();
            let (mut was, mut way) = (cam_at(&keys, 0.0).2, 0.0f64);
            for t in times() {
                let z = cam_at(&keys, t).2;
                let d = z - was;
                if d == 0.0 {
                    way = 0.0;
                } else {
                    if way != 0.0 && d.signum() != way {
                        turns.push(t);
                    }
                    way = d.signum();
                }
                was = z;
            }
            for w in turns.windows(2) {
                assert!(
                    w[1] - w[0] >= beat - 1.0 / 60.0,
                    "seed {}: zoom turned at {} and {}",
                    m.seed,
                    w[0],
                    w[1]
                );
            }
        }
    }

    #[test]
    fn hit_stop_is_a_sixteenth() {
        let mut stops = 0;
        for m in matches() {
            let s = m.clock.bar / 16.0;
            let mut was = f64::NEG_INFINITY;
            for t in times() {
                let p = picture_time(m, t);
                assert!(
                    p >= was && (p - t).abs() <= s + 1e-9,
                    "the picture never runs back or far behind"
                );
                was = p;
            }
            for h in m.turns.iter().filter_map(first_hit) {
                stops += 1;
                assert_eq!(picture_time(m, h), h);
                assert_eq!(picture_time(m, h + s * 0.5), h, "held");
                assert!(
                    (picture_time(m, h + s - 1e-9) - h).abs() < 1e-6,
                    "held a whole sixteenth"
                );
                assert!((picture_time(m, h + 1.5 * s) - (h + s)).abs() < 1e-9, "catching up");
                assert_eq!(
                    picture_time(m, h + 2.0 * s),
                    h + 2.0 * s,
                    "caught up after two sixteenths"
                );
                assert_eq!(picture_time(m, h - 1e-3), h - 1e-3);
            }
        }
        assert!(stops > 20);
    }

    /// The turns a mover plays that the camera films, with the mover's square after its steps: up to the K.O. and
    /// before the last bar.
    fn filmed(m: &Match) -> impl Iterator<Item = (&Turn, Sq)> {
        let places = Places::new(m);
        let last_bar = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
        let ko = m.ko_turn.unwrap_or(u32::MAX);
        m.turns
            .iter()
            .filter(move |t| t.n <= ko && t.t_one < last_bar)
            .filter(|t| matches!(t.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody))
            .filter_map(move |t| {
                let beat = m.clock.bar / 4.0;
                let f = t.mover?;
                let at = places.at(f, t.t_start + 2.5 * beat).or(places.at(f, t.t_start))?;
                Some((t, at))
            })
    }

    /// Whether the ball at `p` is in the camera's view `(cx, cy, z)`.
    fn in_view(p: (f64, f64), (cx, cy, z): (f64, f64, f64)) -> bool {
        (p.0 - cx).abs() <= W as f64 / (2.0 * z) + 1e-6 && (p.1 - cy).abs() <= H as f64 / (2.0 * z) + 1e-6
    }

    #[test]
    fn the_lean_holds_until_the_one() {
        let (mut nobody, mut missed, mut full, mut less) = (0, 0, 0, 0);
        for m in matches() {
            let keys = cam_plan(m);
            for (turn, _) in filmed(m).filter(|(t, _)| !wide(t)) {
                let z = cam_at(&keys, turn.t_one).2;
                // the lean, held from its arrival; less only to keep a fighter whole or out of the frame (Ruling 46)
                assert!(
                    (1.0..=Z_LEAN + 1e-9).contains(&z) && (cam_at(&keys, turn.t_start).2 - z).abs() < 1e-9,
                    "seed {} turn {}: zoom {z} on the one",
                    m.seed,
                    turn.n
                );
                if (z - Z_LEAN).abs() < 1e-9 {
                    full += 1;
                } else {
                    less += 1;
                }
                nobody += usize::from(turn.play == TurnPlay::Nobody);
                missed += usize::from(turn.play != TurnPlay::Nobody && hits(turn).next().is_none());
            }
        }
        assert!(
            nobody > 0 && missed > 0,
            "turns at nobody: {nobody}, pushes that hit nobody: {missed}"
        );
        eprintln!("the whole lean on {full} turns, less on {less}");
        assert!(full >= 9 * less, "the whole lean on {full} turns, less on {less}");
    }

    #[test]
    fn pushes_are_followed_in_one_glide() {
        let mut several = 0;
        for m in matches() {
            let keys = cam_plan(m);
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            let beat = m.clock.bar / 4.0;
            for (turn, at) in filmed(m).filter(|(t, _)| !wide(t)) {
                // a wide special's pull-back holds the whole stage, so every push is in it
                let pushed: Vec<(f64, (f64, f64))> = pushes(turn, &places, &geo, at)
                    .into_iter()
                    .filter(|&(t, _)| m.t_ko.is_none_or(|k| t <= k + 1e-9))
                    .collect();
                let Some(&(done, _)) = pushed.last() else {
                    continue;
                };
                for &(t, p) in &pushed {
                    assert!(
                        in_view(p, cam_at(&keys, t)),
                        "seed {} turn {}: the push at {t} is out of view",
                        m.seed,
                        turn.n
                    );
                }
                let starts: Vec<f64> = keys
                    .windows(2)
                    .filter(|w| (w[0].cx, w[0].cy, w[0].z) != (w[1].cx, w[1].cy, w[1].z))
                    .map(|w| w[0].t)
                    .filter(|&t| t >= turn.t_one - 1e-9 && t < done - 1e-9)
                    .collect();
                for w in starts.windows(2) {
                    assert!(
                        w[1] - w[0] >= beat - 1e-9,
                        "seed {} turn {}: moves start at {} and {}",
                        m.seed,
                        turn.n,
                        w[0],
                        w[1]
                    );
                }
                several += usize::from(done > pushed[0].0 + 1e-9);
            }
        }
        assert!(several > 0, "the matches must have turns with several pushes");
    }

    /// The largest zoom over a turn's second bar, and the view it is at.
    fn closest(keys: &[CamKey], turn: &Turn) -> (f64, f64, f64) {
        (0..48)
            .map(|i| cam_at(keys, turn.t_one + (turn.t_end - turn.t_one) * f64::from(i) / 48.0))
            .fold((0.0, 0.0, 0.0), |a, b| if b.2 > a.2 { b } else { a })
    }

    /// The match `m` cut after a turn of its whose mover is rewritten to walk onto an empty edge square and push at
    /// nobody, the only fighter that arrives on an edge square that turn: the turn, and the square.
    fn walked_onto_the_edge(m: &Match) -> Option<(Match, u32, Sq)> {
        let places = Places::new(m);
        let n = m.stage as i8;
        let beat = m.clock.bar / 4.0;
        for turn in &m.turns {
            let (TurnPlay::Move | TurnPlay::Nobody, Some(f)) = (&turn.play, turn.mover) else {
                continue;
            };
            let on = places.on_stage(turn.t_start - 1e-6);
            let Some(&(_, from)) = on.iter().find(|&&(g, _)| g == f) else {
                continue;
            };
            let free = |s: Sq| on.iter().all(|&(_, t)| t != s);
            let Some(edge) = (0..n)
                .flat_map(|c| (0..n).map(move |r| Sq { c, r }))
                .filter(|s| (s.r == n - 1 || s.c == 0 || s.c == n - 1) && free(*s) && *s != from)
                .min_by_key(|s| (s.c - from.c).abs().max((s.r - from.r).abs()))
            else {
                continue;
            };
            let mut m = m.clone();
            let k = m.turns.iter().position(|t| t.n == turn.n)?;
            m.turns.truncate(k + 1);
            let t = &mut m.turns[k];
            t.play = TurnPlay::Nobody;
            t.steps = vec![(t.t_start + beat, edge)];
            t.events.clear();
            t.falls.clear();
            t.outs.clear();
            // the fighters already sitting on edge squares stay teetering; the mover joins them
            t.teetering.retain(|&g| g != f);
            t.teetering.push(f);
            (m.ko_turn, m.t_ko, m.winner) = (None, None, None);
            return Some((m, turn.n, edge));
        }
        None
    }

    #[test]
    fn a_teeter_close_up_goes_to_who_arrived_on_the_edge() {
        // a mover whose own walk ends on an edge square, nobody pushed onto one: the close-up on it after the one
        let mut walked = 0;
        for m in matches() {
            let Some((m, n, edge)) = walked_onto_the_edge(m) else {
                continue;
            };
            let keys = cam_plan(&m);
            let turn = &m.turns[m.turns.len() - 1];
            assert_eq!(turn.n, n);
            let top = closest(&keys, turn);
            let mover = ball(&Geo::new(m.stage), edge);
            assert!(
                (Z_TEETER - 0.1..=Z_TEETER + 1e-9).contains(&top.2) && in_view(mover, top),
                "seed {} turn {n}: no close-up on the mover on the edge, {top:?}",
                m.seed
            );
            assert!(cam_at(&keys, turn.t_one).2 < Z_TEETER - 1e-6, "after the one");
            walked += 1;
        }
        assert!(walked > 0);
        // fighters that sat on their edge squares all turn get none
        let mut sat = 0;
        for m in matches() {
            let keys = cam_plan(m);
            let places = Places::new(m);
            for (turn, _) in filmed(m).filter(|(t, _)| m.ko_turn != Some(t.n)) {
                let still = |f: &usize| places.at(*f, turn.t_end - 1e-6) == places.at(*f, turn.t_start - 1e-6);
                let caught = turn.outs.iter().any(|o| o.t >= turn.t_one - 1e-9);
                if caught || turn.teetering.is_empty() || !turn.teetering.iter().all(still) {
                    continue;
                }
                let top = closest(&keys, turn);
                assert!(
                    top.2 < Z_TEETER - 1e-6,
                    "seed {} turn {}: a close-up on a fighter that sat still",
                    m.seed,
                    turn.n
                );
                sat += 1;
            }
        }
        assert!(sat > 0);
    }

    /// Where world point `p` falls on the screen through the camera `(cx, cy, z)`.
    fn on_screen(p: (f64, f64), (cx, cy, z): (f64, f64, f64)) -> (f64, f64) {
        View::frame(cx, cy, z).at(p)
    }

    /// The times of a match while its fighters stand on the stage, every frame at 30 frames a second: from the end
    /// of the line-up card's bar to the last bar.
    fn on_stage_times(m: &Match) -> impl Iterator<Item = f64> {
        let (from, until) = (m.clock.bar, (f64::from(m.clock.bars) - 1.0) * m.clock.bar);
        (0..(VIDEO * 30.0) as usize)
            .map(|f| f as f64 / 30.0)
            .filter(move |&t| t >= from && t < until)
    }

    #[test]
    fn fighters_stay_below_the_top_bar() {
        // the bar is off limits: no fighter on the stage behind it or in the sky band above it (stills #6)
        for m in matches() {
            let keys = cam_plan(m);
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            for t in on_stage_times(m) {
                let cam = cam_at(&keys, t);
                for (f, s) in places.on_stage(t) {
                    let (x, y) = ball(&geo, s);
                    let top = on_screen((x, y - geo.ball_r()), cam).1;
                    assert!(
                        top >= TOP_BAR - 1e-6,
                        "seed {} at {t:.3}: fighter {f} on {s:?} under the bar, its top at {top:.1}",
                        m.seed
                    );
                }
            }
        }
    }

    /// The times the LED wall speaks: a special's name on it, and the K.O. and the winners' names until the last bar.
    fn wall_speaks(m: &Match, t: f64) -> bool {
        let last_bar = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
        let named = m
            .turns
            .iter()
            .filter(|turn| matches!(turn.play, TurnPlay::Special { .. }))
            .any(|turn| t >= turn.t_one - LED_BEFORE && t < turn.t_one + LED_AFTER);
        let ko = m.winner.is_some() && m.t_ko.is_some_and(|k| t >= k);
        t < last_bar && (named || ko)
    }

    #[test]
    fn the_led_wall_shows_under_the_bar_when_it_speaks() {
        // Ruling 40: at least 30 px of the wall below the bar during a takeover and at the K.O. (the still files too:
        // N2 saw a strip of ~15 px at FFA 18.7 and 36.9, where the side banner covered half of it)
        let mut spoke = 0;
        for m in matches().iter().chain(still_matches()) {
            let keys = cam_plan(m);
            let geo = Geo::new(m.stage);
            for t in (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0) {
                if !wall_speaks(m, t) {
                    continue;
                }
                let cam = cam_at(&keys, t);
                let (top, bottom) = (
                    on_screen((180.0, LED_TOP), cam).1,
                    on_screen((180.0, geo.led_bottom()), cam).1,
                );
                assert!(
                    bottom - top.max(TOP_BAR) >= WALL_SHOWN - 1e-6,
                    "seed {} at {t:.3}: {:.1} px of the wall under the bar",
                    m.seed,
                    bottom - top.max(TOP_BAR)
                );
                spoke += 1;
            }
        }
        assert!(spoke > 1000);
    }

    /// Ruling 51 (R1: squads and FFA 25.5-26.0, the strike push-in dropped the wall to y 210-265 under a ribbon over
    /// the sky): through every takeover window the wall's top is at or above LED_TOP on the screen, every frame at
    /// 30 and 60 frames a second, over the fixtures and the still files.
    #[test]
    fn the_walls_top_stays_up_through_every_takeover() {
        let (mut frames, mut pushed, mut zooms) = (0, 0, 0.0);
        for m in matches().iter().chain(still_matches()) {
            let keys = cam_plan(m);
            for (a, b) in takeovers(m) {
                for f in ((a * 60.0).ceil() as i64).max(0)..=((b * 60.0).ceil() as i64 - 1) {
                    let t = f as f64 / 60.0;
                    let cam = cam_at(&keys, t);
                    let top = on_screen((180.0, LED_TOP), cam).1;
                    assert!(
                        top <= LED_TOP + 1e-6,
                        "seed {} {:?} at {t:.3}: the wall's top at y {top:.1} (z {:.3})",
                        m.seed,
                        m.kind,
                        cam.2
                    );
                    frames += 1;
                    pushed += usize::from(cam.2 > 1.0 + 1e-9);
                    zooms += cam.2;
                }
            }
        }
        eprintln!(
            "takeover frames at 60 fps: {frames}, pushed in {pushed}, mean zoom {:.4}",
            zooms / f64::from(frames)
        );
        assert!(frames > 5000 && pushed > 500, "{frames} frames, {pushed} pushed in");
    }

    /// The takeover windows are the banner's: from LED_BEFORE before the one to LED_AFTER after it, cut at the K.O.
    #[test]
    fn takeovers_end_at_the_ko() {
        for m in matches().iter().chain(still_matches()) {
            let specials: Vec<&Turn> = m
                .turns
                .iter()
                .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
                .collect();
            let windows = takeovers(m);
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            assert_eq!(
                windows.len(),
                specials.iter().filter(|t| t.t_one - LED_BEFORE < ko).count()
            );
            for (w, t) in windows.iter().zip(&specials) {
                assert_eq!(*w, (t.t_one - LED_BEFORE, (t.t_one + LED_AFTER).min(ko)));
            }
        }
    }

    #[test]
    fn the_ko_close_up_frames_every_winner() {
        let mut closed = 0;
        for m in matches() {
            let (Some(t_ko), Some(n), Some(side)) = (m.t_ko, m.ko_turn, m.winner) else {
                continue;
            };
            let keys = cam_plan(m);
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            let bar = m.clock.bar;
            let t = (((t_ko / bar + 1e-9).floor() + 1.0) * bar).min((f64::from(m.clock.bars) - 1.0) * bar);
            let end = m.turns.iter().find(|x| x.n == n).unwrap().t_end - 1e-6;
            let winners: Vec<(f64, f64)> = places
                .on_stage(end)
                .into_iter()
                .filter(|&(f, _)| m.fighters[f].side == side)
                .map(|(_, s)| ball(&geo, s))
                .collect();
            let cam = cam_at(&keys, t);
            let r = geo.ball_r();
            for &(x, y) in &winners {
                let (a, b) = (on_screen((x - r, y - r), cam), on_screen((x + r, y + r), cam));
                assert!(
                    a.0 >= -1e-6 && b.0 <= W as f64 + 1e-6 && a.1 >= TOP_BAR - 1e-6 && b.1 <= H as f64 + 1e-6,
                    "seed {}: a winner at {:?} out of the close-up {cam:?}",
                    m.seed,
                    (x, y)
                );
            }
            // as close as 2.0; under 1.4 only where the wall's strip and the lowest winner cannot both show at 1.4
            let low = winners.iter().map(|p| p.1 + r).fold(0.0, f64::max);
            let can = (H as f64 - TOP_BAR - WALL_SHOWN) / (low - geo.led_bottom());
            assert!(cam.2 <= Z_KO + 1e-9, "seed {}: {}", m.seed, cam.2);
            assert!(
                cam.2 >= Z_KO_LEAST.min(can) - 1e-6,
                "seed {}: the close-up at {}, it could be {}",
                m.seed,
                cam.2,
                Z_KO_LEAST.min(can)
            );
            closed += 1;
        }
        assert!(closed >= 3);
    }

    #[test]
    fn every_dive_is_caught_on_screen() {
        // Ruling 42: in the front crowd, fully on screen, near its corner for a side dive; the camera pushes in on it
        let (mut sides, mut pushed) = (0, 0);
        for m in matches() {
            let keys = cam_plan(m);
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            let last_bar = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            for turn in &m.turns {
                for o in turn.outs.iter().filter(|o| !o.hole) {
                    let (x, y) = catch_spot(m, &geo, &places, turn, o);
                    assert!(
                        x - HANDS >= f64::from(SAFE.0) - 1e-9 && x + HANDS <= f64::from(SAFE.2) + 1e-9,
                        "seed {} turn {}: caught at x {x:.1}",
                        m.seed,
                        turn.n
                    );
                    assert!(
                        y > geo.front() + geo.face(),
                        "seed {} turn {}: in the front crowd",
                        m.seed,
                        turn.n
                    );
                    let d = out_dir(m, &geo, &places, turn, o);
                    if d.dc != 0 {
                        sides += 1;
                        // by its corner: the first spot in past the seats, or room further in for dives at once
                        let corner = if d.dc < 0 { geo.x0 } else { geo.x1() };
                        let near = clear_of_seats(&geo, corner);
                        assert!(
                            (x - near).abs() <= 2.0 * APART * geo.ball_r() + 1e-9 && (x < 180.0) == (d.dc < 0),
                            "seed {} turn {}: a side dive caught at x {x:.1}, its corner at {corner:.1}",
                            m.seed,
                            turn.n
                        );
                    }
                    // the push-in frames the hands, a beat after it lands (or after the last push, when later): every
                    // dive landing with it whole, and close in when it lands alone
                    let first = turn.outs.iter().find(|p| p.t >= turn.t_one - 1e-9);
                    if first.is_some_and(|p| std::ptr::eq(p, o)) && m.t_ko.is_none_or(|k| o.t < k) && o.t < last_bar {
                        let beat = m.clock.bar / 4.0;
                        let done = hits(turn).map(|(e, _)| e.t).fold(o.t, f64::max);
                        let cam = cam_at(&keys, done + beat);
                        let together: Vec<&Out> = turn
                            .outs
                            .iter()
                            .filter(|p| !p.hole && p.t >= o.t - 1e-9 && p.t < o.t + beat)
                            .collect();
                        for p in &together {
                            let (x, y) = catch_spot(m, &geo, &places, turn, p);
                            let (x0, y0, x1, y1) = hands_box((x, y), geo.ball_r());
                            let (a, b) = (on_screen((x0, y0), cam), on_screen((x1, y1), cam));
                            assert!(
                                a.0 >= -1e-6
                                    && b.0 <= W as f64 + 1e-6
                                    && a.1 >= TOP_BAR - 1e-6
                                    && b.1 <= H as f64 + 1e-6,
                                "seed {} turn {}: the hands out of view {cam:?}",
                                m.seed,
                                turn.n
                            );
                        }
                        if together.len() == 1 {
                            assert!(
                                cam.2 >= 1.25,
                                "seed {} {:?} turn {} at {:.3}: pushed in only to {}",
                                m.seed,
                                m.kind,
                                turn.n,
                                o.t,
                                cam.2
                            );
                            pushed += 1;
                        }
                    }
                }
            }
        }
        assert!(sides > 0 && pushed > 3, "side dives {sides}, push-ins {pushed}");
    }

    #[test]
    fn close_ups_glide_in() {
        // a close-up takes at least a beat to arrive (stills #9: the teeter close-up snapped in a quarter second)
        let mut glides = 0;
        let mut check = |m: &Match, keys: &[CamKey]| {
            let beat = m.clock.bar / 4.0;
            for w in keys.windows(2).filter(|w| m.t_ko.is_none_or(|k| w[0].t < k - 1e-9)) {
                if w[1].z - w[0].z >= 0.2 {
                    assert!(
                        w[1].t - w[0].t >= beat - 1e-9,
                        "seed {}: in from {} to {} between {:.3} and {:.3}",
                        m.seed,
                        w[0].z,
                        w[1].z,
                        w[0].t,
                        w[1].t
                    );
                    glides += 1;
                }
            }
        };
        for m in matches() {
            check(m, &cam_plan(m));
            if let Some((m, _, _)) = walked_onto_the_edge(m) {
                check(&m, &cam_plan(&m));
            }
        }
        assert!(glides > 10, "{glides} close-ups");
    }

    #[test]
    fn a_ko_close_up_keeps_the_wall_and_every_winner() {
        // Ruling 40 on a 7 x 7 stage: one winner gets a close-up of 1.4 or more (2.0 on the back row; on the front
        // row as close as the wall's strip above it allows); winners far apart are all kept whole, even under 1.4
        let geo = Geo::new(7);
        let r = geo.ball_r() + 0.25 * geo.cw;
        let wall = geo.led_bottom();
        let cases: [(&[(f64, f64)], f64); 3] = [
            (&[(3.0, 0.0)], Z_KO),
            (
                &[(3.0, 6.0)],
                (H as f64 - TOP_BAR - WALL_SHOWN) / (geo.ball_at(3.0, 6.0).1 + r - wall),
            ),
            (&[(0.0, 2.0), (6.0, 2.0)], 1.0),
        ];
        for (squares, z) in cases {
            let balls: Vec<(f64, f64)> = squares.iter().map(|&(c, row)| geo.ball_at(c, row)).collect();
            let k = balls.len() as f64;
            let want = Shot {
                x: balls.iter().map(|p| p.0).sum::<f64>() / k,
                y: balls.iter().map(|p| p.1).sum::<f64>() / k + 4.0,
                z: Z_KO,
            };
            let boxes: Vec<Bx> = balls.iter().map(|&p| ball_box(p, r)).collect();
            let roof = balls.iter().map(|p| p.1 - geo.ball_r()).reduce(f64::min);
            let shot = fit(want, &boxes, roof, Some(wall), false, &Keep::default());
            let cam = (shot.x, shot.y, shot.z);
            for p in &balls {
                let (a, b) = (on_screen((p.0 - r, p.1 - r), cam), on_screen((p.0 + r, p.1 + r), cam));
                assert!(
                    a.1 >= TOP_BAR - 1e-6 && b.1 <= H as f64 + 1e-6 && a.0 >= -1e-6 && b.0 <= W as f64 + 1e-6,
                    "{squares:?}: {cam:?}"
                );
            }
            assert!(
                on_screen((180.0, wall), cam).1 >= TOP_BAR + WALL_SHOWN - 1e-6,
                "{squares:?}: the wall"
            );
            if balls.len() == 1 {
                assert!(
                    z >= Z_KO_LEAST && (shot.z - z).abs() < 1e-9,
                    "{squares:?}: {} for {z}",
                    shot.z
                );
            } else {
                assert!(shot.z < Z_KO_LEAST, "{squares:?}: {}", shot.z);
            }
        }
    }

    #[test]
    fn a_view_keeps_its_action_above_the_safe_zones_foot_where_it_can() {
        let geo = Geo::new(7);
        let p = geo.ball_at(3.0, 6.0);
        let want = Shot {
            x: 180.0,
            y: 250.0,
            z: Z_LEAN,
        };
        let shot = fit(want, &[ball_box(p, geo.ball_r())], None, None, false, &Keep::default());
        let foot = on_screen((p.0, p.1 + geo.ball_r()), (shot.x, shot.y, shot.z)).1;
        assert!(foot <= f64::from(SAFE.3) + 1e-6, "its foot at {foot}");
        assert_eq!(shot.z, Z_LEAN);
    }

    #[test]
    fn dives_over_one_side_at_once_are_caught_apart() {
        // stills #2: two Flutes sent off the left side by one push land in the front crowd by the left corner,
        // apart, both on the screen
        use super::super::tests::{hand_made, hand_turn};
        use bf_core::dmath;
        use bf_stagedive::lineup::Kind;
        use bf_stagedive::world::Moved;
        let off = |who: usize, from: (i8, i8)| {
            What::Moved(Moved {
                who,
                path: vec![Sq::new(from.0 + 1, from.1), Sq::new(from.0, from.1)],
                end: MoveEnd::Out {
                    over: Sq::new(from.0, from.1),
                    hole: false,
                },
            })
        };
        let turn = hand_turn(
            1,
            0,
            0,
            vec![off(1, (0, 1)), off(2, (0, 3))],
            &[(1, 0, (0, 1)), (2, 0, (0, 3))],
        );
        let m = hand_made(
            Kind::Squads,
            &[("TUBA", 0, (2, 2)), ("FLUTE", 1, (0, 1)), ("FLUTE", 1, (0, 3))],
            vec![turn],
        );
        let (geo, places) = (Geo::new(m.stage), Places::new(&m));
        let turn = &m.turns[0];
        let spots: Vec<(f64, f64)> = turn
            .outs
            .iter()
            .map(|o| catch_spot(&m, &geo, &places, turn, o))
            .collect();
        for &(x, y) in &spots {
            assert!(
                x - HANDS >= f64::from(SAFE.0) && x <= clear_of_seats(&geo, geo.x0) + APART * geo.ball_r() + 1e-9,
                "by the left corner: {x}"
            );
            assert!(y > geo.front() + geo.face(), "in the front crowd: {y}");
        }
        let apart = dmath::hypot(spots[0].0 - spots[1].0, spots[0].1 - spots[1].1);
        let ring = super::super::fighters::ring_radius(geo.ball_r(), geo.k())
            + super::super::fighters::ring_width(geo.k()) / 2.0;
        assert!(apart >= 2.0 * ring, "caught {apart:.1} apart: {spots:?}");
    }
}
