//! The camera (design 6.1) and the hit stop, played from the record.
//!
//! The camera makes [`Stop`]s: views it comes to, holds, and leaves on the music's eighth-note grid; nothing moves with
//! the beat. Between two it glides, eased, and through a view it does not hold it keeps moving ([`CamKey::flows`]). A turn:
//! - As the mover gets going the camera leans in on it and on who it will hit, and holds the lean until the strike.
//! - On the one it punches in a touch ([`PUNCH`]), and follows the later pushes of a special in glides of their own, at
//!   least a beat apart. A wide special is filmed from the whole stage.
//! - As a dive is struck it goes with the diver to the hands that catch it in the crowd, and stays on them until the next
//!   mover gets going; one that falls into a hole is shown with the place where the crowd picks it up. A fighter that
//!   arrived on an edge square gets a close-up, held as long.
//! - After any other push it goes home: the closest view that shows everyone left with a square of stage round them
//!   ([`Z_HOME`] at most), so the fighters get bigger as the stage empties.
//!
//! At the K.O. the camera stays until the last diver is in the hands, then closes in on the winners ([`Z_KO`],
//! [`on_winners`]) with room for the team photo's plate, and glides slowly back from them through the victory
//! ([`Watch::back`]): it never stands still there. Over the last bar it glides back to
//! the line-up view, the whole stage, and waits there, so the video loops.
//!
//! Views are in floor points and the game's zoom ([`Geo::view`]); 1, the whole stage, is the widest. Each is worked out
//! ([`fit`]) on the camera's own projection as the nearest to the one wanted in which: what it is about is whole, under the
//! top bar and over the phone app's words; while it is held no fighter on the stage and no seated fallen is cut by the
//! frame (whole or out of it, Rulings 46 and 49); a diver is whole until it is in the hands; no fighter is behind the
//! top bar, nor under the side banner; and the LED wall's strip shows while the wall speaks (Rulings 40 and 51). Where the
//! way to a view is too long for the time there is, the glide gets more time or goes less far ([`Watch::views`]).
//!
//! A push shakes the picture a little, a dive's or a special's a little more, a special that hits nobody less ([`Shakes`]).
//!
//! The hit stop ([`picture_time`]): on the first push of each turn that pushes someone, the picture holds for a
//! sixteenth note, then catches up over the next sixteenth. The music and the camera run on.

use bf_core::dmath;
use bf_stagedive::kit::{Form, Shape};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Out, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::VIDEO;
use bf_stagedive::world::MoveEnd;

use super::banner::TOP_BAR;
use super::crowd::{CATCH, Catch, Crowd, OUT_HELD, catch_inner};
use super::fighters::{Fighters, RING};
use super::geo::{BELOW, Geo};
use super::life::HOP;
use super::people::{FIRST_ROW, HEAD_H};
use super::places::Places;
use super::powers::own_shape;
use crate::config::{H, SAFE, W, lerp};

/// One key of the camera: at time `t` (seconds), the floor point it looks at and the game's zoom `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CamKey {
    /// When.
    pub t: f64,
    /// The floor point it looks at.
    pub x: f64,
    /// The floor point it looks at.
    pub y: f64,
    /// The zoom: 1 is the whole stage.
    pub z: f64,
    /// Whether the camera passes through without stopping.
    pub flows: bool,
}

impl CamKey {
    /// The key of the view `s` at `t`, the camera stopping there.
    fn stop(t: f64, s: Shot) -> CamKey {
        CamKey {
            t,
            x: s.x,
            y: s.y,
            z: s.z,
            flows: false,
        }
    }
}

/// The lean toward the mover, at least...
pub const Z_LEAN: f64 = 1.13;
/// ...and this many times as close as home, when home is close already.
const LEAN_IN: f64 = 1.06;
/// The punch in on the one, this many times as close as the lean.
pub const PUNCH: f64 = 1.05;
/// The closest home: every fighter left, whole, with a square of stage round it.
pub const Z_HOME: f64 = 1.35;
/// The close-up on a fighter stopped on an edge square, and the closest view of all but the K.O.'s.
pub const Z_TEETER: f64 = 1.4;
/// The push in on the catching hands.
pub const Z_CATCH: f64 = 1.35;
/// How long a close-up on a catch or a teeter is held at least, seconds.
const HOLD: f64 = 0.5;
/// The K.O. close-up on the winners, and the least it is unless they stand too far apart for that (Ruling 44).
pub const Z_KO: f64 = 2.0;
const Z_KO_LEAST: f64 = 1.4;
/// How much of its zoom the camera's slow glide back from the winners gives up a second, and at most: about 2 to 1.6.
const BACK_A_SECOND: f64 = 0.045;
const BACK_MOST: f64 = 0.2;
/// ...or this much, where that brings the crowd into the frame.
const BACK_CROWD: f64 = 0.32;
/// A special's name is on the LED wall from this long before its one (as [`super::banner`] draws it)...
pub(super) const LED_BEFORE: f64 = 1.2;
/// ...until this long after.
pub(super) const LED_AFTER: f64 = 1.6;
/// How much of the LED wall shows under the top bar, at least, while it speaks (Ruling 40).
pub(super) const WALL_SHOWN: f64 = 30.0;
/// The foot of what a view is about: the phone app's words lie under it (the safe zone's foot).
const FOOT: f64 = SAFE.3 as f64;
/// ...and how low that may come where nothing else will do ([`fitted`]).
const LOW_FOOT: f64 = 575.0;
/// The foot of the winners in their close-up when the team photo's plate is under them.
const OVER_PLATE: f64 = 360.0;
/// How far the crowd's hands reach round a caught fighter's middle, floor units.
const HANDS: f64 = 62.0;
/// How far past the stage's front edge the hands catch a dive, and how high over the field they hold it.
pub(super) const CATCH_AT: (f64, f64) = (130.0, 95.0);
/// Dives of one turn landing this close in time (seconds) are held up together...
const TOGETHER: f64 = 1.0;
/// ...so they are caught this many ball radii apart: their rings never touch.
const APART: f64 = 2.4;
/// The last frame at 30 fps, where the glide back to the line-up view ends (at 60 fps the last frame is later).
const LOOP_END: f64 = (VIDEO * 30.0 - 1.0) / 30.0;

/// A view: the floor point it looks at and the game's zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shot {
    x: f64,
    y: f64,
    z: f64,
}

/// A round thing in the picture: its middle (floor point and height) and its radius, floor units, and whether it has a
/// fighter's ring under it on the boards.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Body {
    x: f64,
    y: f64,
    h: f64,
    r: f64,
    ring: bool,
}

impl Body {
    /// A fighter standing at floor point `p`, with its ring.
    fn standing(p: (f64, f64)) -> Body {
        Body {
            x: p.0,
            y: p.1,
            h: Geo::BALL_R,
            r: Geo::BALL_R,
            ring: true,
        }
    }

    /// The hands holding up a fighter caught at floor point `p`.
    fn hands(p: (f64, f64)) -> Body {
        Body {
            x: p.0,
            y: p.1,
            h: Geo::FIELD_H + CATCH_AT.1,
            r: HANDS,
            ring: false,
        }
    }

    /// A point on the boards.
    fn point(p: (f64, f64)) -> Body {
        Body {
            x: p.0,
            y: p.1,
            h: 0.0,
            r: 0.0,
            ring: false,
        }
    }
}

/// What a view shows whole: a body, and the screen row its foot stays over.
type Show = (Body, f64);

/// The camera at one zoom, worked out: over the floor's points `(y, h)` with `y` counted from the point looked at, a
/// floor unit's size on the screen and the screen row are quotients of straight lines. So a view's place can be
/// solved for instead of searched ([`fit`]).
struct Lens {
    /// One over the pixels a floor unit has: at (0, 0), and its slope along `y` and `h`.
    q: [f64; 3],
    /// The screen row times that, likewise.
    p: [f64; 3],
}

/// Where a body stands on the screen at one zoom and one depth of the camera: its top and foot rows, and across, each of
/// its circles (the ball's, and its ring's on the boards) as the pixels a floor unit has there and its radius.
struct Stood {
    top: f64,
    foot: f64,
    round: [(f64, f64); 2],
}

/// Half the frame's width.
const HALF: f64 = W as f64 / 2.0;

impl Stood {
    /// How far to the side of the point looked at the body may stand and be whole in the frame, `room` pixels in from its
    /// side (below 0: it is wider than the frame).
    fn whole(&self, room: f64) -> f64 {
        let [a, b] = self.round.map(|(px, r)| (HALF - room) / px - r);
        a.min(b)
    }

    /// How far to the side it must stand to be wholly out of the frame, `room` pixels past its side.
    fn out(&self, room: f64) -> f64 {
        let [a, b] = self.round.map(|(px, r)| (HALF + room) / px + r);
        a.max(b)
    }
}

impl Lens {
    fn new(geo: &Geo, z: f64) -> Lens {
        let view = geo.view((0.0, 0.0, z), (0.0, 0.0));
        let at = |y: f64, h: f64| {
            let q = 1.0 / view.px_per_unit(0.0, y, h);
            (q, q * view.to_screen(0.0, y, h).1)
        };
        let (o, y, h) = (at(0.0, 0.0), at(100.0, 0.0), at(0.0, 100.0));
        Lens {
            q: [o.0, (y.0 - o.0) / 100.0, (h.0 - o.0) / 100.0],
            p: [o.1, (y.1 - o.1) / 100.0, (h.1 - o.1) / 100.0],
        }
    }

    /// The pixels a floor unit has at `(y, h)`, and its screen row.
    fn at(&self, y: f64, h: f64) -> (f64, f64) {
        let px = 1.0 / (self.q[0] + self.q[1] * y + self.q[2] * h);
        (px, (self.p[0] + self.p[1] * y + self.p[2] * h) * px)
    }

    /// How far toward the crowd from the point looked at a point `h` high stands that shows on screen row `row`.
    fn y_at(&self, row: f64, h: f64) -> f64 {
        (row * (self.q[0] + self.q[2] * h) - self.p[0] - self.p[2] * h) / (self.p[1] - row * self.q[1])
    }

    /// Where `b` stands with the camera looking at depth `cy`.
    fn stood(&self, b: &Body, cy: f64) -> Stood {
        let (px, row) = self.at(b.y - cy, b.h);
        let (mut ring, mut foot) = ((px, b.r), row + b.r * px);
        if b.ring {
            let r = RING.1 * Geo::BALL_R;
            ring = (self.at(b.y - cy, 0.0).0, r);
            foot = foot.max(self.at(b.y + r - cy, 0.0).1);
        }
        Stood {
            top: row - b.r * px,
            foot,
            round: [(px, b.r), ring],
        }
    }
}

/// The room a view leaves between what it shows and the frame's sides, screen pixels.
const ROOM: f64 = 3.0;
/// The steps a view's zoom comes down by, and its middle moves by toward or away from the crowd (floor units), while
/// looking for one that shows all it must ([`fit`]).
const Z_STEP: f64 = 0.02;
const Y_STEP: f64 = 4.0;
/// How far it moves at most (steps each way).
const Y_STEPS: i32 = 100;

/// What a view must do.
#[derive(Clone, Debug, Default)]
struct Must {
    /// Shown whole under the top bar, each over its own foot row.
    whole: Vec<Show>,
    /// Whole, or wholly out of the frame: the fighters on the stage and the seated fallen while the view is held (Rulings
    /// 46 and 49).
    either: Vec<Body>,
    /// Never higher than `roof`: the fighters on the stage from the view before to the view after.
    under: Vec<Body>,
    roof: f64,
    /// Whether those out of the frame to the sides count too: a glide would bring one in under the bar.
    strict: bool,
    /// Whether the LED wall's strip shows ([`WALL_SHOWN`], Ruling 40).
    wall: bool,
    /// ...and how much more of it than that, for the winners' name: screen pixels.
    more: f64,
    /// Where the winners stand, across: their close-up may look there however near the stage's side that is.
    winners: Option<f64>,
}

/// How far a view may be from the one wanted: what a pixel to the side or up costs is 1, and `z` is what a whole zoom
/// costs.
const DEAR_ZOOM: f64 = 300.0;
/// ...and where the way there is what matters.
const CHEAP_ZOOM: f64 = 100.0;

/// The view nearest `want` that does what it `must`: its zoom or less, never under the whole stage; for each zoom the
/// nearest middle that will do is found, and the cheapest of all wins (a pixel moved costs 1, a whole zoom `dear`).
/// `want` gives the point to look at for each zoom. None when nothing will do.
///
/// Worked out on the camera's own projection ([`Lens`]).
fn fit(geo: &Geo, z_want: f64, want: &dyn Fn(&Lens) -> (f64, f64), must: &Must, dear: f64) -> Option<Shot> {
    let whole = geo.whole();
    let bottom = {
        let lens = Lens::new(geo, 1.0);
        whole.1 + lens.y_at(H as f64, Geo::FIELD_H) + BELOW
    };
    let wall = geo.wall();
    // the wall's top behind the top bar (Ruling 51), its strip in view, and nothing under the field's foot
    let upright = |lens: &Lens, cy: f64| {
        let row = |y: f64, h: f64| lens.at(y - cy, h).1;
        row(wall.y, wall.h1) <= TOP_BAR + 3.0
            && (!must.wall || row(wall.y, wall.h0) >= TOP_BAR + WALL_SHOWN + must.more + 0.5)
            && row(bottom, Geo::FIELD_H) >= H as f64 - 0.5
            && !(must.strict && must.under.iter().any(|b| lens.stood(b, cy).top < must.roof))
    };
    let mut best: Option<(f64, Shot)> = None;
    let mut z = z_want.max(1.0);
    loop {
        let zoom_cost = (z_want - z) * dear;
        if best.as_ref().is_some_and(|b| b.0 <= zoom_cost) {
            break;
        }
        let lens = Lens::new(geo, z);
        let (wx, wy) = want(&lens);
        let px = lens.at(0.0, 0.0).0;
        // no more to the sides than the whole-stage view shows, but to have the winners in the middle
        let (side, mid) = (geo.sway(z), must.winners.unwrap_or(whole.0));
        let range = ((whole.0 - side).min(mid), (whole.0 + side).max(mid));
        for k in 0..=2 * Y_STEPS {
            let step = if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 };
            let cy = wy + f64::from(step) * Y_STEP;
            let cost = zoom_cost + f64::from(step).abs() * Y_STEP * px * 0.7;
            if best.as_ref().is_some_and(|b| b.0 <= cost) {
                break;
            }
            if !upright(&lens, cy) {
                continue;
            }
            if let Some(cx) = across(&lens, must, cy, range, wx) {
                let cost = cost + (cx - wx).abs() * px;
                if best.as_ref().is_none_or(|b| cost < b.0) {
                    best = Some((cost, Shot { x: cx, y: cy, z }));
                }
            }
        }
        if z <= 1.0 {
            // the whole stage's own middle may lie between two steps
            let (dx, dy) = (whole.0 - wx, whole.1 - wy);
            let cost = zoom_cost + (dx.abs() + 0.7 * dy.abs()) * px;
            if best.as_ref().is_none_or(|b| cost < b.0)
                && upright(&lens, whole.1)
                && across(&lens, must, whole.1, (whole.0, whole.0), whole.0).is_some()
            {
                best = Some((cost, Shot::whole(geo)));
            }
            break;
        }
        z = (z - Z_STEP).max(1.0);
    }
    best.map(|b| b.1)
}

/// The view that [`fit`]s. Where none does, what it is about may come lower, down to [`LOW_FOOT`]: the LED wall's strip and a
/// catch in the crowd cannot both show over the app's words on a small stage. The whole stage when that will not do either.
fn fitted(geo: &Geo, z_want: f64, want: &dyn Fn(&Lens) -> (f64, f64), must: &Must, dear: f64) -> Shot {
    fit(geo, z_want, want, must, dear)
        .or_else(|| {
            let mut must = must.clone();
            for w in &mut must.whole {
                w.1 = w.1.max(LOW_FOOT);
            }
            fit(geo, z_want, want, &must, dear)
        })
        .unwrap_or_else(|| Shot::whole(geo))
}

/// The close-up on the winners ([`close_on`]) with as much of the LED wall over them for their name as it can have ([`NAME_WALL`])
/// without going much further off.
fn on_winners(geo: &Geo, p: (f64, f64), z: f64, must: &Must) -> Shot {
    let closest = close_on(geo, p, z, must);
    let near = |s: &Shot| s.z >= (KEEPS * closest.z).max(1.5);
    let had = plate_fits(geo, closest, must);
    NAME_WALL
        .into_iter()
        .map(|more| Must { more, ..must.clone() })
        .map(|must| (close_on(geo, p, z, &must), must))
        .find(|(s, must)| near(s) && (!had || plate_fits(geo, *s, must)))
        .map_or(closest, |s| s.0)
}

/// How much more of the LED wall than its strip the winners' close-up shows for their name, most liked first, screen pixels; and
/// how much of its zoom it keeps at least for that.
const NAME_WALL: [f64; 5] = [50.0, 42.0, 34.0, 26.0, 18.0];
const KEEPS: f64 = 0.85;

/// The close-up on the winners at zoom `z`, their middle at the floor point `p`: over the team photo's plate, or, where that
/// brings them clearly closer, under it, at the foot of the free part of the picture (the plate looks for a place clear of
/// them); not so close that they leave no room for it. Lower still only where they would be too small ([`Z_KO_LEAST`]).
fn close_on(geo: &Geo, p: (f64, f64), z: f64, must: &Must) -> Shot {
    let close = |z: f64, foot: f64, row: f64| {
        let mut must = must.clone();
        must.winners = Some(p.0);
        for w in must.whole.iter_mut().filter(|w| w.0.ring) {
            w.1 = foot;
        }
        let want = |lens: &Lens| (p.0, p.1 - lens.y_at(row, Geo::BALL_R));
        fit(geo, z, &want, &must, 10.0 * DEAR_ZOOM)
    };
    let big = |s: &Shot| s.z >= Z_KO_LEAST - 1e-9;
    let mut best = close(
        z,
        OVER_PLATE,
        0.5 * (TOP_BAR + WALL_SHOWN + must.more + OVER_PLATE) + 10.0,
    );
    if let Some(over) = best.filter(|b| b.z >= 0.9 * z) {
        return over;
    }
    let mut foot = FOOT;
    while foot <= LOW_FOOT {
        let mut shot = close(z, foot, foot - 60.0);
        let mut less = shot;
        while let Some(s) = less.filter(big) {
            if plate_fits(geo, s, must) {
                shot = less;
                break;
            }
            less = close(s.z - 0.06, foot, foot - 60.0);
        }
        let better = |s: &Shot| best.is_none_or(|b| s.z > b.z + 0.1 || big(s) && !big(&b));
        best = shot.filter(better).or(best);
        if best.as_ref().is_some_and(big) {
            break;
        }
        foot += 15.0;
    }
    best.unwrap_or_else(|| Shot::whole(geo))
}

/// How high the team photo's plate is without its title (the LED wall has the winners' names too).
const PLATE_H: f64 = 96.0;

/// Whether the team photo's plate has a place through the view `s`, under the LED wall's words and over the app's, clear
/// of every winner.
fn plate_fits(geo: &Geo, s: Shot, must: &Must) -> bool {
    let lens = Lens::new(geo, s.z);
    // (at the top of a hop too)
    let stood = must.whole.iter().map(|w| lens.stood(&w.0, s.y));
    let mut rows: Vec<(f64, f64)> = stood.map(|b| (b.top - 5.0, b.foot + 22.0)).collect();
    rows.push((FOOT - 4.0, FOOT));
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut from = TOP_BAR + WALL_SHOWN + must.more + 4.0;
    rows.iter().any(|&(top, foot)| {
        let fits = top - from >= PLATE_H;
        from = from.max(foot);
        fits
    })
}

/// The middle nearest `want` between `lo` and `hi` at depth `cy` in which everything `must` show is whole and everything
/// else whole or out; `None` when there is none.
fn across(lens: &Lens, must: &Must, cy: f64, (mut lo, mut hi): (f64, f64), want: f64) -> Option<f64> {
    for (b, foot) in &must.whole {
        let s = lens.stood(b, cy);
        if s.top < TOP_BAR + 2.0 || s.foot > *foot {
            return None;
        }
        let room = s.whole(ROOM);
        lo = lo.max(b.x - room);
        hi = hi.min(b.x + room);
    }
    if lo > hi {
        return None;
    }
    // where the middle would cut something
    let mut cuts: Vec<(f64, f64)> = Vec::with_capacity(2 * must.either.len());
    for b in &must.either {
        let s = lens.stood(b, cy);
        // under the frame's foot; the winners' close-up may cut a seated fallen there rather than have them aside
        if s.top >= H as f64 || must.winners.is_some() && s.foot > H as f64 {
            continue;
        }
        let (whole, out) = (s.whole(1.0), s.out(1.0));
        if whole < 0.0 || s.top < must.roof || s.foot > H as f64 - 1.0 {
            cuts.push((b.x - out, b.x + out));
        } else {
            cuts.push((b.x - out, b.x - whole));
            cuts.push((b.x + whole, b.x + out));
        }
    }
    for b in &must.under {
        let s = lens.stood(b, cy);
        if s.top < must.roof {
            let out = s.out(1.0);
            cuts.push((b.x - out, b.x + out));
        }
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let want = want.clamp(lo, hi);
    let mut right = want;
    for &(a, b) in &cuts {
        if a < right && right < b {
            right = b;
        }
    }
    // the same from the other side
    cuts.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.total_cmp(&a.0)));
    let mut left = want;
    for &(a, b) in &cuts {
        if a < left && left < b {
            left = a;
        }
    }
    [left, right]
        .into_iter()
        .filter(|x| (lo..=hi).contains(x))
        .min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()))
}

impl Shot {
    /// The whole stage: the line-up view.
    fn whole(geo: &Geo) -> Shot {
        let (x, y, _) = geo.whole();
        Shot { x, y, z: 1.0 }
    }
}

/// What a stop of the camera is after.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Aim {
    /// The whole stage.
    Whole,
    /// At zoom `z`, the point `p` (its height last) moved `pull` of the way from where the whole-stage view has it
    /// to the point `to` on the screen.
    At {
        p: (f64, f64, f64),
        z: f64,
        pull: f64,
        to: (f64, f64),
        /// What a whole zoom costs ([`DEAR_ZOOM`]).
        dear: f64,
    },
    /// The view before, [`PUNCH`] times as close, a little toward the floor point.
    Punch((f64, f64)),
    /// The view before, moved only as far as it must.
    Stay,
    /// Everyone left on the stage, with their middle.
    Home((f64, f64)),
    /// A close-up on the fighter that arrived on an edge square, standing at the floor point.
    Teeter((f64, f64)),
    /// The winners, as [`Aim::At`] with their middle.
    Winners((f64, f64)),
}

impl Aim {
    /// The lean toward a fighter standing at `p`.
    fn toward(p: (f64, f64), z: f64) -> Aim {
        Aim::At {
            p: (p.0, p.1, Geo::BALL_R),
            z,
            pull: 0.35,
            to: PLAY,
            dear: DEAR_ZOOM,
        }
    }
}

/// Where the camera likes to have the play on the screen: a little over the middle of the part the phone app leaves free.
const PLAY: (f64, f64) = (180.0, 310.0);

/// A view the camera comes to a stop at (or passes through): from when until when, what it is after and what it shows whole.
struct Stop {
    from: f64,
    until: f64,
    /// The latest the camera may come to it.
    latest: f64,
    aim: Aim,
    shows: Vec<Show>,
    /// [`Must::strict`].
    strict: bool,
    /// How much of the way from the view before to the one it is after it goes: 1, or less where that is too far for
    /// the time there is (at the winners: how much of the way from [`Z_KO_LEAST`] to [`Z_KO`]).
    near: f64,
    /// How many eighths sooner than planned the camera leaves it, for the same reason.
    early: u8,
    /// How long it is held at least, seconds: a close-up shorter than that is not made ([`HOLD`]).
    hold: f64,
}

impl Stop {
    fn new(t: f64, aim: Aim, shows: Vec<Show>) -> Stop {
        Stop {
            from: t,
            until: t,
            latest: t,
            aim,
            shows,
            strict: false,
            near: 1.0,
            early: 0,
            hold: 0.0,
        }
    }

    /// Whether the camera only goes home here between two turns: with no time for that it may as well go straight on.
    fn through(&self) -> bool {
        matches!(self.aim, Aim::Home(_))
    }

    /// Whether the camera can do without it when nothing else gives it the time.
    fn spare(&self) -> bool {
        matches!(self.aim, Aim::Teeter(_) | Aim::Punch(_))
    }
}

/// The camera's stops as they are laid, in time order, every glide between them starting and ending on the eighth-note
/// grid.
struct Stops {
    stops: Vec<Stop>,
    eighth: f64,
}

impl Stops {
    fn grid(&self, t: f64) -> f64 {
        (t / self.eighth - 1e-6).ceil() * self.eighth
    }

    /// Stay at the last stop until `t`.
    fn leave(&mut self, t: f64) {
        let t = self.grid(t);
        let hold = self.stops.last().map_or(0.0, |s| self.grid(s.hold));
        if let Some(last) = self.stops.last_mut() {
            last.until = last.until.max(t);
            last.latest = last.from.max(last.until - self.eighth.max(hold));
        }
    }

    /// The close-up `aim`, come to at `t` as [`Stops::come`] does and left at `leaves`, if it can be held for [`HOLD`] there;
    /// whether it is made.
    fn close_up(&mut self, t: f64, leaves: f64, aim: Aim, shows: &[Show]) -> bool {
        let t = self.grid(t);
        if self.grid(leaves) < t + HOLD - 1e-6 || t < self.left() + self.eighth - 1e-6 {
            return false;
        }
        self.come(t, aim, shows.to_vec());
        if let Some(s) = self.stops.last_mut() {
            s.hold = HOLD;
        }
        true
    }

    /// When the camera leaves the last stop.
    fn left(&self) -> f64 {
        self.stops.last().map_or(0.0, |s| s.until)
    }

    /// Come to `aim` at `t` from the last stop, the view showing `shows` whole. A stop the camera has no time to come to
    /// (less than an eighth) is left out.
    fn come(&mut self, t: f64, aim: Aim, shows: Vec<Show>) {
        let t = self.grid(t);
        if t >= self.left() + self.eighth - 1e-6 {
            self.stops.push(Stop::new(t, aim, shows));
        }
    }
}

/// What the camera has to keep in the picture over the match: read from the fighters and the crowd as they are drawn.
struct Watch<'a> {
    m: &'a Match,
    geo: &'a Geo,
    places: Places,
    fighters: Fighters,
    crowd: Crowd,
    speaks: Vec<(f64, f64)>,
    takeovers: Vec<(f64, f64)>,
}

/// The fastest a point of the stage may go across the screen as the camera glides, pixels a frame at 30 a second.
const FASTEST: f64 = 8.5;

/// How often the watch looks, times a second: every frame at 30 and at 60.
const LOOK: f64 = 60.0;

impl<'a> Watch<'a> {
    fn new(m: &'a Match, geo: &'a Geo) -> Watch<'a> {
        let fighters = Fighters::new(m, geo);
        Watch {
            m,
            geo,
            places: Places::new(m),
            crowd: Crowd::new(m, geo, &fighters),
            fighters,
            speaks: speaks(m),
            takeovers: takeovers(m),
        }
    }

    /// Fighter `f` as it stands on the stage at the music's time `t`, or as it dives (`true`), until it is in the hands.
    fn body(&self, f: usize, t: f64) -> Option<(Body, bool)> {
        let tp = picture_time(self.m, t);
        let p = self.fighters.pose(f, tp)?;
        let ((x, y, h), r) = self.fighters.ball3(f, tp)?;
        let diving = p.fall.is_some() || self.fighters.diving(f, tp);
        let ring = !diving;
        // (on the stage: as the record has it)
        (diving || self.places.at(f, tp).is_some()).then_some((Body { x, y, h, r, ring }, diving))
    }

    /// When the fighter of the dive `o` is in the crowd's hands, as it is drawn: a dive struck late, or one with a long way
    /// round, lands a moment after the record's time.
    fn landed(&self, o: &Out) -> f64 {
        let flies = |t: f64| {
            let p = self.fighters.pose(o.who, picture_time(self.m, t));
            p.is_some_and(|p| p.fall.is_some())
        };
        // (as the hit stop holds the picture it may not have set off yet at the record's time)
        (0..2 * LOOK as i64)
            .rev()
            .map(|k| o.t + k as f64 / LOOK)
            .find(|&t| flies(t))
            .map_or(o.t, |t| t + 1.0 / LOOK)
    }

    /// Where the crowd picks up the fighter of the out `o`.
    fn picked_up(&self, o: &Out) -> Option<(f64, f64)> {
        let late = |c: &&Catch| (c.t - o.t).abs();
        let its = self.crowd.catches.iter().filter(|c| c.who == o.who);
        its.min_by(|a, b| late(a).total_cmp(&late(b))).map(|c| c.spot)
    }

    /// The seated fallen at `t`: those the crowd is not carrying.
    fn seated(&self, t: f64) -> Vec<Body> {
        let before = self.crowd.balls(t - 0.05);
        self.crowd
            .balls(t)
            .into_iter()
            .filter(|(who, b)| {
                before
                    .iter()
                    .find(|a| a.0 == *who)
                    .is_some_and(|a| (a.1.at.0 - b.at.0).abs() + (a.1.at.1 - b.at.1).abs() < 0.5)
            })
            .map(|(_, b)| Body {
                x: b.at.0,
                y: b.at.1,
                h: b.at.2,
                r: Geo::BALL_R * b.scale,
                ring: false,
            })
            .collect()
    }

    /// What the view held from `held.0` to `held.1` must do, the camera leaving the view before at `from` and coming to the
    /// next at `until`: a picture between two views shows every point on the straight way between where the two have it
    /// ([`cam_at`]), so what both keep, the glide keeps.
    fn must(&self, (from, until): (f64, f64), held: (f64, f64), shows: &[Show], strict: bool) -> Must {
        let meets = |w: &(f64, f64)| w.0 < until - 1e-9 && w.1 > from + 1e-9;
        let mut must = Must {
            whole: shows.to_vec(),
            // the wall's strip is the side banner's while a special stands in it: the back row keeps under it
            roof: if self.takeovers.iter().any(meets) {
                TOP_BAR + WALL_SHOWN
            } else {
                TOP_BAR + 2.0
            },
            wall: self.speaks.iter().any(meets),
            strict,
            ..Must::default()
        };
        let mut seen: Vec<[i64; 5]> = Vec::new();
        let mut fresh = |kind: i64, b: &Body| {
            let key = [kind, b.x.round() as i64, b.y.round() as i64, b.h.round() as i64, 0];
            let new = !seen.contains(&key);
            if new {
                seen.push(key);
            }
            new
        };
        let first = (from.max(self.m.clock.bar) * LOOK).ceil() as i64;
        let last = (until.min(self.last_bar()) * LOOK).floor() as i64;
        // one that comes out from under the stage: whole until the hands have it
        let out = |t: f64| self.crowd.coming_out(picture_time(self.m, t));
        let holds = |t: f64| held.1 > held.0 + 1e-9 && t >= held.0 - 1e-9 && t <= held.1 + 1e-9;
        for i in first..=last {
            let t = i as f64 / LOOK;
            for (b, diving) in (0..self.m.fighters.len()).filter_map(|f| self.body(f, t)) {
                if diving {
                    // its whole flight counts only when the way there or from it would cut it
                    if (strict || holds(t)) && fresh(0, &b) {
                        must.whole.push((b, H as f64 - 2.0));
                    }
                    continue;
                }
                let stood = Body {
                    h: b.h.min(Geo::BALL_R),
                    ..b
                };
                if fresh(1, &stood) {
                    must.under.push(stood);
                }
                if holds(t) && fresh(2, &b) {
                    must.either.push(b);
                }
            }
            if strict || holds(t) {
                for ((x, y, h), r) in out(t) {
                    let ring = false;
                    let b = Body { x, y, h, r, ring };
                    if fresh(4, &b) {
                        must.whole.push((b, H as f64 - 2.0));
                    }
                }
            }
            // (one that sits down as the view is held is there at its end)
            if holds(t) && (i % 6 == 0 || !holds(t + 1.0 / LOOK)) {
                for b in self.seated(t) {
                    if fresh(3, &b) {
                        must.either.push(b);
                    }
                }
            }
        }
        must
    }

    fn last_bar(&self) -> f64 {
        (f64::from(self.m.clock.bars) - 1.0) * self.m.clock.bar
    }

    /// Every stop's view, the first `stops` as they are. A glide that would be too fast for the eye ([`FASTEST`]) is given
    /// longer, out of the time the camera would have held the views it goes between, or goes less far, or straight on past a
    /// view that can be spared; one that would lose something on the way ([`Watch::proper`]) has both its views see to that.
    fn views(&self, stops: &mut Vec<Stop>, eighth: f64) -> Vec<Shot> {
        for s in stops.iter_mut() {
            s.strict = false;
        }
        let mut views = self.looked(stops);
        for _ in 0..60 {
            let mut done = true;
            let mut i = 1;
            while i < stops.len() {
                let (a, b) = (stops[i - 1].until, stops[i].from);
                let (p, q) = (views[i - 1], views[i]);
                let of_winners = |s: &Stop| matches!(s.aim, Aim::Winners(_));
                let (ko, winners) = (of_winners(&stops[i]), of_winners(&stops[i - 1]));
                // the winners are held for a bar at least, and the camera may leave them a bar sooner
                let (least, sooner) = if winners {
                    (8, 8)
                } else {
                    ((stops[i - 1].hold / eighth - 1e-6).ceil() as i32, 4)
                };
                if !ko && self.fastest(p, q, b - a) > FASTEST {
                    if b + eighth <= stops[i].latest + 1e-6 {
                        stops[i].from += eighth;
                        stops[i].until = stops[i].until.max(stops[i].from);
                        done = false;
                    } else if stops[i].through() {
                        stops.remove(i);
                        views.remove(i);
                        done = false;
                        continue;
                    } else if stops[i - 1].through() {
                        stops.remove(i - 1);
                        views.remove(i - 1);
                        done = false;
                        continue;
                    } else if stops[i].aim != Aim::Whole && stops[i].near > 0.2 {
                        stops[i].near *= 0.85;
                        done = false;
                    } else if a - eighth >= stops[i - 1].from + f64::from(least) * eighth - 1e-6
                        && stops[i - 1].early < sooner
                    {
                        // off a little sooner
                        stops[i - 1].until -= eighth;
                        stops[i - 1].early += 1;
                        done = false;
                    } else if winners && stops[i - 1].near > 0.1 {
                        // a K.O. too late for that: not as close
                        stops[i - 1].near *= 0.85;
                        done = false;
                    } else if let Some(k) = [i, i - 1].into_iter().find(|&k| stops[k].spare()) {
                        // no time for the close-up or the punch, or no room (the LED wall speaks): straight on
                        stops.remove(k);
                        views.remove(k);
                        done = false;
                        continue;
                    } else if stops[i - 1].aim != Aim::Whole && stops[i - 1].near > 0.2 {
                        // what comes before goes less far as well
                        stops[i - 1].near *= 0.85;
                        done = false;
                    }
                }
                // how many pictures on the way lose something, the camera setting off at `a`
                let lost = |a: f64| {
                    let glide = [CamKey::stop(a, p), CamKey::stop(b, q)];
                    let (first, last) = ((a * 30.0).ceil() as i64, (b * 30.0).floor() as i64);
                    let times = (first..=last).map(|k| k as f64 / 30.0);
                    times.filter(|&t| !self.proper(cam_at(&glide, t), t)).count()
                };
                // (the last view is the line-up's and stays as it is, for the loop)
                let last = i + 1 == stops.len();
                if !(stops[i - 1].strict && (last || stops[i].strict)) {
                    if lost(a) > 0 {
                        (stops[i - 1].strict, stops[i].strict) = (true, !last);
                        done = false;
                    }
                } else if stops[i - 1].early < 2 && a - eighth >= stops[i - 1].from + f64::from(least) * eighth - 1e-6 {
                    // a diver the view it leaves cannot hold: off a little sooner, if that helps
                    let now = lost(a);
                    if now > 0 && lost(a - eighth) < now {
                        stops[i - 1].until -= eighth;
                        stops[i - 1].early += 1;
                        done = false;
                    }
                }
                i += 1;
            }
            if done {
                break;
            }
            views = self.looked(stops);
        }
        views
    }

    /// How far the fastest point of the stage on the screen goes in a thirtieth of a second in a glide from `p` to `q`
    /// over `len` seconds.
    fn fastest(&self, p: Shot, q: Shot, len: f64) -> f64 {
        let view = |s: Shot| self.geo.view((s.x, s.y, s.z), (0.0, 0.0));
        let (p, q) = (view(p), view(q));
        let seen = |at: (f64, f64)| (0.0..=W as f64).contains(&at.0) && (TOP_BAR..=H as f64).contains(&at.1);
        let side = self.geo.side();
        // each point goes straight, eased, and counts while it is on the screen
        let swiftest = |(a, b): ((f64, f64), (f64, f64))| {
            let most = (1..16)
                .map(|k| f64::from(k) / 16.0)
                .filter(|u| {
                    let e = u * u * (3.0 - 2.0 * u);
                    seen((lerp(a.0, b.0, e), lerp(a.1, b.1, e)))
                })
                .map(|u| 6.0 * u * (1.0 - u))
                .fold(0.0, f64::max);
            most * dmath::hypot(a.0 - b.0, a.1 - b.1)
        };
        let far = (0..25)
            .map(|k| (f64::from(k % 5) * side / 4.0, f64::from(k / 5) * side / 4.0))
            .map(|(x, y)| swiftest((p.to_screen(x, y, 0.0), q.to_screen(x, y, 0.0))))
            .fold(0.0, f64::max);
        far / (len * 30.0)
    }

    /// Every stop's view as the stops stand.
    fn looked(&self, stops: &[Stop]) -> Vec<Shot> {
        let mut out: Vec<Shot> = Vec::new();
        for (i, s) in stops.iter().enumerate() {
            let from = if i == 0 { s.from } else { stops[i - 1].until };
            let until = stops.get(i + 1).map_or(s.until, |n| n.from);
            let before = out.last().copied().unwrap_or_else(|| Shot::whole(self.geo));
            let shot = if s.aim == Aim::Whole && !s.strict {
                Shot::whole(self.geo)
            } else {
                // one that may stay where the view before is keeps what is held from the moment it sets off
                let held = (if s.aim == Aim::Stay { from } else { s.from }, s.until);
                let must = self.must((from, until), held, &s.shows, s.strict);
                let shot = self.view(s, before, &must);
                if s.near < 1.0 && !matches!(s.aim, Aim::Winners(_)) {
                    let go = |a: f64, b: f64| lerp(a, b, s.near);
                    let (x, y) = (go(before.x, shot.x), go(before.y, shot.y));
                    fitted(
                        self.geo,
                        go(before.z, shot.z).min(shot.z),
                        &|_| (x, y),
                        &must,
                        CHEAP_ZOOM,
                    )
                } else {
                    shot
                }
            };
            out.push(shot);
        }
        out
    }

    /// The view of stop `s`, the camera coming from `before`.
    fn view(&self, s: &Stop, before: Shot, must: &Must) -> Shot {
        let geo = self.geo;
        let at = |p: (f64, f64, f64), z: f64, pull: f64, to: (f64, f64), must: &Must, dear: f64| {
            let w = geo.whole();
            let home = geo.view((w.0, w.1, 1.0), (0.0, 0.0)).to_screen(p.0, p.1, p.2);
            let on = (lerp(home.0, to.0, pull), lerp(home.1, to.1, pull));
            let want = |lens: &Lens| {
                let y = lens.y_at(on.1, p.2);
                (p.0 - (on.0 - W as f64 / 2.0) / lens.at(y, p.2).0, p.1 - y)
            };
            fitted(geo, z, &want, must, dear)
        };
        match s.aim {
            // the whole stage, a little aside where a diver would be cut
            Aim::Whole => {
                let w = Shot::whole(geo);
                fitted(geo, 1.0, &|_| (w.x, w.y), must, DEAR_ZOOM)
            }
            Aim::At { p, z, pull, to, dear } => at(p, z, pull, to, must, dear),
            Aim::Home(p) => at((p.0, p.1, 0.0), Z_HOME, 0.5, PLAY, must, DEAR_ZOOM),
            Aim::Teeter(p) => at((p.0, p.1, Geo::BALL_R), Z_TEETER, 0.6, PLAY, must, 3.0 * DEAR_ZOOM),
            Aim::Stay => fitted(geo, before.z, &|_| (before.x, before.y), must, DEAR_ZOOM),
            Aim::Punch(p) => {
                let z = (before.z * PUNCH).min(Z_TEETER);
                let want = (lerp(before.x, p.0, 0.2), lerp(before.y, p.1, 0.12));
                let shot = fitted(geo, z, &|_| want, must, 3.0 * DEAR_ZOOM);
                if shot.z > before.z && (shot.x - before.x).abs() < 0.8 * Geo::SQ {
                    return shot;
                }
                // no room to come closer there: better still than aside
                fitted(geo, before.z, &|_| (before.x, before.y), must, CHEAP_ZOOM)
            }
            Aim::Winners(p) => on_winners(geo, p, lerp(Z_KO_LEAST, Z_KO, s.near), must),
        }
    }

    /// Where the camera has glided back to by the time it leaves the winners (stop `s`, `close` its view, their middle at `p`):
    /// they stay where they are on the screen and more of the stage comes in round them, the crowd too where they stand far
    /// enough forward. None where there is no such view, or no time for it.
    fn back(&self, s: &Stop, close: Shot, p: (f64, f64)) -> Option<Shot> {
        let long = s.until - s.from;
        let to = |most: f64| (close.z * (1.0 - (BACK_A_SECOND * long).min(most))).max(1.0);
        if long < 0.5 || to(BACK_MOST) > 0.985 * close.z {
            return None;
        }
        let mut must = self.must((s.from, s.until), (0.0, -1.0), &s.shows, true);
        must.winners = Some(p.0);
        let lens = Lens::new(self.geo, close.z);
        let foot = |b: &Body| lens.stood(b, close.y).foot + 4.0;
        for w in &mut must.whole {
            w.1 = foot(&w.0).max(OVER_PLATE);
        }
        let row = lens.at(p.1 - close.y, Geo::BALL_R).1;
        let at = |z: f64| {
            let want = |l: &Lens| (p.0, p.1 - l.y_at(row, Geo::BALL_R));
            fit(self.geo, z, &want, &must, 6.0 * DEAR_ZOOM).filter(|b| b.z < close.z)
        };
        // a little further where that brings the crowd's first rows in under them
        let crowd = |b: &Shot| {
            let front = self.geo.front() + FIRST_ROW - b.y;
            Lens::new(self.geo, b.z).at(front, Geo::FIELD_H + HEAD_H).1 < H as f64 - 45.0
        };
        at(to(BACK_CROWD)).filter(crowd).or_else(|| at(to(BACK_MOST)))
    }

    /// Home for the fighters standing on `on`: the closest view that shows each whole with a square of stage round it
    /// where there is one, with its shows.
    fn home(&self, on: &[(f64, f64)]) -> (Aim, Vec<Show>, f64) {
        if on.is_empty() {
            return (Aim::Whole, Vec::new(), 1.0);
        }
        let reach = 1.5 * Geo::SQ;
        let edge = |v: f64| v.clamp(0.0, self.geo.side());
        let (mut a, mut b) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        let mut shows: Vec<Show> = Vec::new();
        for &p in on {
            shows.push((Body::standing(p), FOOT));
            for x in [edge(p.0 - reach), edge(p.0 + reach)] {
                shows.push((Body::point((x, edge(p.1 + reach))), FOOT));
            }
            a = (a.0.min(p.0), a.1.min(p.1));
            b = (b.0.max(p.0), b.1.max(p.1));
        }
        let aim = Aim::Home((0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1)));
        let stop = Stop::new(0.0, aim, Vec::new());
        let must = Must {
            whole: shows.clone(),
            roof: TOP_BAR + 2.0,
            ..Must::default()
        };
        let z = self.view(&stop, Shot::whole(self.geo), &must).z;
        (aim, shows, z)
    }

    /// Whether the picture through `view` at `t`, in the middle of a glide, keeps what every picture must: the fighters on
    /// the stage under the bar, divers whole, and the LED wall in view while it speaks.
    fn proper(&self, cam: (f64, f64, f64), t: f64) -> bool {
        let lens = Lens::new(self.geo, cam.2);
        let must = self.must((t - 1e-3, t + 1e-3), (t, t), &[], true);
        let wall = self.geo.wall();
        let foot = lens.at(wall.y - cam.1, wall.h0).1;
        let diver = |b: &Body| {
            let s = lens.stood(b, cam.1);
            s.top >= TOP_BAR && s.foot <= H as f64 && (b.x - cam.0).abs() <= s.whole(0.0)
        };
        (!must.wall || foot >= TOP_BAR + WALL_SHOWN)
            && lens.at(wall.y - cam.1, wall.h1).1 <= TOP_BAR + 3.9
            && must.under.iter().all(|b| {
                let s = lens.stood(b, cam.1);
                s.top >= must.roof - 1.0 || (b.x - cam.0).abs() >= s.out(0.0)
            })
            && must.whole.iter().all(|(b, _)| diver(b))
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

/// The floor point of the hands that catch the dive `o` (on the square itself when it fell into a hole): in the
/// front crowd ([`CATCH_AT`]), and in from the sides past the seated fallen ([`clear_of_seats`]), so a catch never lands on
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
    let inward = if x < geo.side() / 2.0 { 1.0 } else { -1.0 };
    let x = x + inward * before as f64 * room;
    (clear_of_seats(geo, x), y)
}

/// `x` moved in, if need be, so the dive the hands hold up keeps clear of the fallen seated at both sides
/// ([`catch_inner`]).
fn clear_of_seats(geo: &Geo, x: f64) -> f64 {
    let inner = catch_inner(geo).min(geo.side() / 2.0);
    x.clamp(inner, geo.side() - inner)
}

/// Where the dive `o` (over an edge) lands in the front crowd before it makes room for others ([`catch_spot`]).
fn landing(m: &Match, geo: &Geo, places: &Places, turn: &Turn, o: &Out) -> (f64, f64) {
    let (c, r) = (f64::from(o.over.c), f64::from(o.over.r));
    let d = out_dir(m, geo, places, turn, o);
    let y = geo.front() + CATCH_AT.0;
    let x = match d.dc {
        0 => geo.tc(c, r).0,
        dc if dc < 0 => geo.x0 - 0.5 * geo.cw,
        _ => geo.x1() + 0.5 * geo.cw,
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

/// Halfway between the least and the most of `v`.
fn middle(v: impl Iterator<Item = f64>) -> f64 {
    let (a, b) = v.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
    0.5 * (a + b)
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

/// The camera's keys for the match on the stage `geo`, in time order: the line-up view at 0, the turns, the K.O. and
/// the glide back.
pub fn cam_plan(m: &Match, geo: &Geo) -> Vec<CamKey> {
    let places = Places::new(m);
    let watch = Watch::new(m, geo);
    let mut stops = stops(m, geo, &places, &watch);
    let views = watch.views(&mut stops, m.clock.bar / 8.0);
    let mut keys: Vec<CamKey> = Vec::new();
    // which key the camera has glided slowly back to from the winners, by when it leaves them
    let mut back = None;
    for (s, v) in stops.iter().zip(&views) {
        if let Aim::Winners(p) = s.aim
            && let Some(wide) = watch.back(s, *v, p)
        {
            keys.push(CamKey::stop(s.from, *v));
            back = Some(keys.len());
            keys.push(CamKey {
                flows: true,
                ..CamKey::stop(s.until, wide)
            });
        } else if s.until > s.from + 1e-9 {
            keys.extend([CamKey::stop(s.from, *v), CamKey::stop(s.until, *v)]);
        } else {
            keys.push(CamKey {
                flows: true,
                ..CamKey::stop(s.from, *v)
            });
        }
    }
    // a view passed through without a stop: one move flows into the next, unless that would lose something on the way
    for i in 1..keys.len().saturating_sub(1) {
        if !keys[i].flows {
            continue;
        }
        let (a, b) = (keys[i - 1].t, keys[i + 1].t);
        let first = (a * LOOK).ceil() as i64;
        let last = (b * LOOK).floor() as i64;
        let fine = (first..=last)
            .map(|k| k as f64 / LOOK)
            .all(|t| watch.proper(cam_at(&keys, t), t));
        keys[i].flows = fine;
    }
    // (the winners' slow glide is given up where something would be lost on it)
    if let Some(i) = back {
        let (a, b) = (keys[i - 1].t, keys.get(i + 1).map_or(keys[i].t, |k| k.t));
        let mut times = ((a * 30.0).ceil() as i64..=(b * 30.0).floor() as i64).map(|k| k as f64 / 30.0);
        if !times.all(|t| watch.proper(cam_at(&keys, t), t)) {
            keys[i] = CamKey::stop(
                keys[i].t,
                Shot {
                    ..views[views.len() - 2]
                },
            );
        }
    }
    keys
}

/// The camera's stops through the match ([`cam_plan`]).
fn stops(m: &Match, geo: &Geo, places: &Places, watch: &Watch) -> Vec<Stop> {
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let mut stops = Stops {
        stops: vec![Stop::new(0.0, Aim::Whole, Vec::new())],
        eighth: bar / 8.0,
    };
    let standing = |p: (f64, f64)| (Body::standing(p), FOOT);
    let on_stage = |t: f64| -> Vec<(f64, f64)> { places.on_stage(t).into_iter().map(|(_, s)| ball(geo, s)).collect() };
    let last_bar = watch.last_bar();
    let closing = m.turns.last().filter(|_| m.t_ko.is_none()).map(|t| t.n);
    // when the camera is back at the whole stage, if that is before the last bar
    let mut back = None;
    for turn in m.turns.iter().take_while(|t| t.t_start < last_bar - 1e-6) {
        let (ts, t1) = (turn.t_start, turn.t_one);
        stops.leave(ts - beat);
        // when the camera is off to the next turn, or to the line-up
        let end = if closing.is_some() { last_bar - beat } else { last_bar };
        let next = m.turns.iter().find(|t| t.t_start > ts + 1e-6);
        let leaves = next.map_or(end, |t| (t.t_start - beat).min(end));
        let playing = matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody);
        let at = turn
            .mover
            .filter(|_| playing)
            .and_then(|f| places.at(f, ts + 2.5 * beat).or(places.at(f, ts)));
        let Some(at) = at else {
            // a round card, or a turn nobody plays: the whole stage
            stops.come(ts, Aim::Whole, Vec::new());
            if m.ko_turn == Some(turn.n) {
                // the last one fell before anyone could: on to the winners
                break;
            }
            stops.leave(turn.t_end - beat);
            continue;
        };
        let wide = wide(turn);
        let home = watch.home(&on_stage(ts - 1e-6)).2;
        let z_lean = Z_LEAN.max(home * LEAN_IN).min(Z_TEETER / PUNCH + 0.03);
        let pushed = pushes(turn, places, geo, at);
        let mut hops = hops(&pushed, t1, beat);
        if wide {
            stops.come(ts + beat, Aim::Whole, Vec::new());
        } else {
            // the mover, and who it is about to hit
            let shows = std::iter::once(ball(geo, at))
                .chain(hops.first().map_or(Vec::new(), |h| h.framed.clone()))
                .map(standing)
                .collect();
            stops.come(ts + beat, Aim::toward(ball(geo, at), z_lean), shows);
        }
        // when the last push lands: the play is over
        let done = pushed.last().map_or(t1, |p| p.0);
        let dive = turn.outs.iter().find(|o| o.t >= t1 - 1e-9);
        let ko = m.ko_turn == Some(turn.n);
        // the lean (or the whole stage) holds while the mover walks and winds up, until a dive is struck or the one,
        // whether its push hits anyone or not
        stops.leave(dive.map_or(t1, |o| (o.t - beat).min(t1)));
        // a play that starts as the line-up's card comes back is behind it, all but who dives on its one
        let hidden = t1 >= last_bar - 1e-6;
        if hidden && dive.is_none() {
            break;
        }
        // the balls pushed as a dive lands or after it, which the push-in on its hands frames too
        let mut after = Vec::new();
        if !wide && !hidden {
            // the punch on the one, then one glide to each later group of pushes; the push-in on a dive's hands
            // takes the place of the glides that would set off as it is struck or after
            if let Some(o) = dive {
                while hops.last().is_some_and(|h| h.start >= o.t - beat - 1e-9) {
                    after.extend(hops.pop().map_or(Vec::new(), |h| h.framed));
                }
            }
            for (k, hop) in hops.iter().enumerate() {
                let n = hop.framed.len() as f64;
                let mid = (
                    hop.framed.iter().map(|p| p.0).sum::<f64>() / n,
                    hop.framed.iter().map(|p| p.1).sum::<f64>() / n,
                );
                let aim = if k == 0 {
                    Aim::Punch(mid)
                } else {
                    Aim::toward(mid, (z_lean * PUNCH).min(Z_TEETER))
                };
                stops.leave(hop.start);
                let shows = hop.framed.iter().map(|&p| standing(p)).collect();
                stops.come(hop.start + beat / 2.0, aim, shows);
            }
        }
        if let Some(o) = dive {
            // off with the diver as it is struck, and onto the hands as it lands, with every dive landing with it
            stops.leave(o.t - beat);
            let caught: Vec<&Out> = turn
                .outs
                .iter()
                .filter(|p| std::ptr::eq(*p, o) || (!p.hole && p.t >= o.t - 1e-9 && p.t < o.t + beat))
                .collect();
            let landed = caught.iter().map(|p| watch.landed(p)).fold(o.t, f64::max);
            let mut spots: Vec<(f64, f64)> = caught.iter().map(|p| catch_spot(m, geo, places, turn, p)).collect();
            let mut shows = caught
                .iter()
                .zip(&spots)
                .map(|(p, &at)| if p.hole { standing(at) } else { (Body::hands(at), FOOT) })
                .chain(after.iter().map(|&p| standing(p)))
                .collect::<Vec<Show>>();
            if ko || hidden {
                // the last one: seen into the hands from where the camera is, and on to the winners
                let shows = shows.into_iter().map(|(b, _)| (b, H as f64 - 2.0)).collect();
                stops.come(landed, Aim::Stay, shows);
                break;
            }
            // one that fell into a hole: with the place where it comes out and the crowd picks it up
            for up in caught.iter().filter(|p| p.hole).filter_map(|p| watch.picked_up(p)) {
                spots.push(up);
                shows.push((Body::hands(up), FOOT));
            }
            let k = spots.len() as f64;
            let mid = (
                spots.iter().map(|p| p.0).sum::<f64>() / k,
                spots.iter().map(|p| p.1).sum::<f64>() / k,
            );
            let aim = Aim::At {
                p: (mid.0, mid.1, 0.0),
                z: Z_CATCH.max(home),
                pull: 0.7,
                to: (PLAY.0, 420.0),
                dear: 6.0 * DEAR_ZOOM,
            };
            // (with no time to look at them close: only as far as brings them into the picture)
            let at = (landed.max(done) + beat / 2.0).max(stops.left() + beat);
            if !stops.close_up(at, leaves, aim, &shows) {
                stops.come(at, Aim::Stay, shows);
            }
        } else if ko {
            break;
        } else if let Some((t, p)) = teeter(turn, places)
            .map(|(t, s)| (t.unwrap_or(done).max(done), ball(geo, s)))
            .filter(|(t, _)| stops.grid(leaves) >= stops.grid(*t) + beat + HOLD - 1e-6)
        {
            // a glide of a beat from the grid after the play, then held
            stops.leave(t);
            stops.close_up(stops.left() + beat, leaves, Aim::Teeter(p), &[standing(p)]);
        } else if closing == Some(turn.n) {
            // the last play of a match nobody wins: the whole stage again before the line-up's flights
            stops.leave(done);
            back = Some(turn.t_end);
        } else {
            // the play is over: home, everyone left in view
            stops.leave(done);
            let (aim, shows, _) = watch.home(&on_stage(turn.t_end - 1e-6));
            stops.come((t1 + 2.0 * beat).max(done + 1.5 * beat), aim, shows);
        }
    }
    if let (Some(t_ko), Some(n), Some(side)) = (m.t_ko, m.ko_turn, m.winner) {
        let turn = m.turns.iter().find(|t| t.n == n);
        // (one that fell into a hole: until it is out of it and in the hands)
        let landed = turn.iter().flat_map(|t| &t.outs);
        let landed = landed.map(|o| watch.landed(o) + if o.hole { CATCH + OUT_HELD } else { 0.0 });
        stops.leave(landed.fold(t_ko, f64::max));
        let end_of_turn = turn.map_or(t_ko, |t| t.t_end) - 1e-6;
        let winners: Vec<(f64, f64)> = places
            .on_stage(end_of_turn)
            .into_iter()
            .filter(|&(f, _)| m.fighters[f].side == side)
            .map(|(_, s)| ball(geo, s))
            .collect();
        // over the rest of the K.O.'s bar, as close as every winner whole over the team photo lets it be
        let aim = if winners.is_empty() {
            Aim::Whole
        } else {
            Aim::Winners((middle(winners.iter().map(|p| p.0)), middle(winners.iter().map(|p| p.1))))
        };
        // (whole at the top of a hop too)
        let hopping = |p: (f64, f64)| {
            let mut b = Body::standing(p);
            (b.h, b.ring) = (b.h + HOP.0, false);
            (b, FOOT)
        };
        let shows = winners.iter().flat_map(|&p| [standing(p), hopping(p)]).collect();
        let t = (((t_ko / bar + 1e-9).floor() + 1.0) * bar).max(stops.left() + 2.0 * beat);
        // with no time to look at them the camera stays where it is until the line-up's card comes back
        if t + 2.0 * beat <= last_bar + 1e-6 {
            stops.come(t, aim, shows);
        }
    }
    // over the last bar, in half of it where that is not too fast, back to the line-up view: still there as the video
    // starts again
    if back.is_none() {
        stops.leave(if closing.is_some() { last_bar - beat } else { last_bar });
    }
    let t = stops.grid(back.unwrap_or(last_bar + 2.0 * beat).max(stops.left() + 2.0 * beat));
    let by = last_bar + 3.5 * beat;
    let mut stops = stops.stops;
    stops.push(Stop {
        until: LOOP_END.max(t),
        latest: by,
        ..Stop::new(t, Aim::Whole, Vec::new())
    });
    stops
}

/// When the LED wall has words on it: each special's name ([`LED_BEFORE`] before its one to [`LED_AFTER`] after),
/// and the K.O. and the winners' names from the K.O. to the last bar.
fn speaks(m: &Match) -> Vec<(f64, f64)> {
    let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
    let mut out = takeovers(m);
    if let (Some(k), Some(_)) = (m.t_ko, m.winner) {
        out.push((k, last));
    }
    out
}

/// Each special's takeover window, the banner's: from [`LED_BEFORE`] before its one until [`LED_AFTER`] after it or
/// the K.O., whichever is first (Ruling 51).
fn takeovers(m: &Match) -> Vec<(f64, f64)> {
    let ko = m.t_ko.unwrap_or(f64::INFINITY);
    m.turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
        .map(|t| (t.t_one - LED_BEFORE, (t.t_one + LED_AFTER).min(ko)))
        .filter(|&(a, b)| a < b)
        .collect()
}

/// The camera at `t`: `(x, y, z)`, a floor point and the game's zoom, eased between the keys around it (held before the
/// first and after the last). The zoom and the world's place on the screen glide together, so between two stops each
/// floor point slides along a straight line on the screen; through a key that `flows` the camera keeps moving, and the
/// two lines join in a curve.
pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64) {
    let Some(first) = keys.first() else {
        return (0.0, 0.0, 1.0);
    };
    let i = keys.partition_point(|k| k.t <= t);
    if i == 0 {
        return (first.x, first.y, first.z);
    }
    let a = keys[i - 1];
    let Some(&b) = keys.get(i) else {
        return (a.x, a.y, a.z);
    };
    let u = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
    if u <= 0.0 || (a.x, a.y, a.z) == (b.x, b.y, b.z) {
        return (a.x, a.y, a.z);
    }
    let (from, to) = (speed(keys, i - 1), speed(keys, i));
    let (p, q) = (placed(&a), placed(&b));
    let d = b.t - a.t;
    let e = u * u * (3.0 - 2.0 * u);
    let at = |k: usize| {
        let (v, w) = (from[k] * d, to[k] * d);
        lerp(p[k], q[k], e) + v * u * (1.0 - u) * (1.0 - u) - w * u * u * (1.0 - u)
    };
    let z = at(0);
    (at(1) / z, at(2) / z, z)
}

/// A key as the glides take it: the zoom, and the point looked at times the zoom.
fn placed(k: &CamKey) -> [f64; 3] {
    [k.z, k.x * k.z, k.y * k.z]
}

/// How fast the camera goes through key `i`, a second: still where it stops; through a key that `flows`, the mean (the
/// harmonic one, so it never swings past a key) of the ways in and out, and still in what turns round there.
fn speed(keys: &[CamKey], i: usize) -> [f64; 3] {
    let k = &keys[i];
    if !k.flows || i == 0 || i + 1 >= keys.len() {
        return [0.0; 3];
    }
    let (a, b) = (&keys[i - 1], &keys[i + 1]);
    let (pa, p, pb) = (placed(a), placed(k), placed(b));
    std::array::from_fn(|j| {
        let (v, w) = ((p[j] - pa[j]) / (k.t - a.t), (pb[j] - p[j]) / (b.t - k.t));
        if v * w <= 0.0 { 0.0 } else { 2.0 * v * w / (v + w) }
    })
}

/// How the picture shakes: a little as a push lands on someone, more as one sends a fighter off the stage and as a
/// special strikes; still otherwise, and over the last bar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shakes {
    /// Each one's time, how far it goes (screen pixels) and how long it lasts (seconds).
    all: Vec<(f64, f64, f64)>,
}

/// A push's shake, and a dive's or a special's: how far, screen pixels, and how long, seconds.
const SHAKE: (f64, f64) = (3.0, 0.25);
const SHAKE_HARD: (f64, f64) = (5.0, 0.35);
/// ...and a special's that strikes nobody.
const SHAKE_MISS: (f64, f64) = (2.2, 0.28);

impl Shakes {
    /// The shakes of the match `m`.
    pub fn new(m: &Match) -> Shakes {
        let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
        let mut all: Vec<(f64, f64, f64)> = Vec::new();
        for turn in &m.turns {
            if matches!(turn.play, TurnPlay::Special { .. }) && hits(turn).next().is_none() {
                // it strikes at nobody: its weight still comes down
                all.push((turn.t_one, SHAKE_MISS.0, SHAKE_MISS.1));
            }
            for (k, (e, who)) in hits(turn).enumerate() {
                let off = turn.outs.iter().any(|o| o.who == who && o.t >= e.t - 1e-9);
                let special = k == 0 && matches!(turn.play, TurnPlay::Special { .. });
                let (px, len) = if off || special { SHAKE_HARD } else { SHAKE };
                all.push((e.t_strike, px, len));
            }
        }
        all.retain(|s| s.0 + s.2 <= last);
        Shakes { all }
    }

    /// How far the picture is moved at `t` (the music's time), screen pixels: the strongest shake then, dying away.
    pub fn shake_at(&self, t: f64) -> (f64, f64) {
        let Some((age, k)) = self
            .all
            .iter()
            .filter(|s| t >= s.0 && t < s.0 + s.2)
            .map(|&(at, px, len)| (t - at, px * (1.0 - (t - at) / len) * (1.0 - (t - at) / len)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return (0.0, 0.0);
        };
        // up and down first, the way a stage jolts
        (
            0.6 * k * dmath::sin(dmath::TAU * 11.0 * age),
            k * dmath::cos(dmath::TAU * 9.0 * age),
        )
    }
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
    use super::super::geo::on_screen;
    use super::super::tests::matches;
    use super::*;
    use crate::boxlook::View;

    /// The camera of `m`.
    fn plan(m: &Match) -> Vec<CamKey> {
        cam_plan(m, &Geo::new(m.stage))
    }

    fn watch<'a>(m: &'a Match, geo: &'a Geo) -> Watch<'a> {
        Watch::new(m, geo)
    }

    /// Whether everything in `shows` is whole in the frame, below the top bar, as the camera `cam` has it.
    fn whole_in(geo: &Geo, shows: &[Body], cam: (f64, f64, f64)) -> bool {
        let view = geo.view(cam, (0.0, 0.0));
        shows
            .iter()
            .all(|b| whole(&box_of(&view, (b.x, b.y, b.h), b.r, b.ring), TOP_BAR, H as f64))
    }

    /// The music's times of a whole video at 60 frames a second.
    fn times() -> impl Iterator<Item = f64> {
        (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0)
    }

    /// The matches of the three still files (squads seed 65, Free For All seed 179, one on one seed 3), as their
    /// fight files set them up.
    fn still_matches() -> &'static [Match] {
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
                let setup = Setup::new(kind, &names, None, None, start, Clock::of_tempo(bpm), seed).unwrap();
                run(&setup, true)
            };
            let all: [&[&str]; 5] = [&["FLUTE"], &["TROMBONE"], &["TRUMPET"], &["CLARINET"], &["TUBA"]];
            vec![
                set(
                    Kind::Squads,
                    &[&["FLUTE"; 3], &["TROMBONE"; 3]],
                    Formation::Line,
                    132.0,
                    65,
                ),
                set(Kind::FreeForAll, &all, Formation::Ring, 132.0, 179),
                set(Kind::Duel, &[&["EUPHONIUM"], &["TROMBONE"]], Formation::Line, 122.0, 3),
                // the four fights that come with the app
                set(
                    Kind::Squads,
                    &[&["FLUTE"; 3], &["EUPHONIUM"; 3]],
                    Formation::Line,
                    118.0,
                    39,
                ),
                set(
                    Kind::FreeForAll,
                    &[&["FLUTE"], &["TRUMPET"], &["VIOLIN"], &["TUBA"]],
                    Formation::Ring,
                    126.0,
                    526,
                ),
                set(
                    Kind::Pairs,
                    &[&["FLUTE", "CLARINET"], &["TRUMPET", "TUBA"]],
                    Formation::Line,
                    157.4,
                    977,
                ),
                set(Kind::Duel, &[&["TRUMPET"], &["TUBA"]], Formation::Line, 141.6, 38),
            ]
        })
    }

    /// Every match the rulings are checked over, each with its camera: [`matches`], the cracking floor, the still files'
    /// and every kit's.
    fn filmed_matches() -> &'static [(&'static Match, Vec<CamKey>)] {
        use super::super::tests::{cracking, every_kit};
        use std::sync::OnceLock;
        static ALL: OnceLock<Vec<(&'static Match, Vec<CamKey>)>> = OnceLock::new();
        ALL.get_or_init(|| {
            let all: Vec<&'static Match> = matches()
                .iter()
                .chain([cracking()])
                .chain(still_matches())
                .chain(every_kit())
                .collect();
            let part = all.len().div_ceil(4);
            std::thread::scope(|s| {
                let runs: Vec<_> = all
                    .chunks(part)
                    .map(|c| s.spawn(move || c.iter().map(|&m| (m, plan(m))).collect::<Vec<_>>()))
                    .collect();
                runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
            })
        })
    }

    /// The times of a match while its fighters stand on the stage, every frame at 30 a second: from the end of the
    /// line-up card's bar to the last bar.
    fn on_stage_times(m: &Match) -> impl Iterator<Item = f64> {
        let (from, until) = (m.clock.bar, (f64::from(m.clock.bars) - 1.0) * m.clock.bar);
        (0..(VIDEO * 30.0) as usize)
            .map(|f| f as f64 / 30.0)
            .filter(move |&t| t >= from && t < until)
    }

    /// Fails with every broken case counted and the first few told.
    fn none_of(what: &str, bad: &[String]) {
        assert!(
            bad.is_empty(),
            "{what}: {} cases, as\n{}",
            bad.len(),
            bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
        );
    }

    fn name(m: &Match) -> String {
        format!("{} {:?} seed {}", m.fighters[0].name, m.kind, m.seed)
    }

    /// A ball's box on the screen `(x0, y0, x1, y1)`, with its fighter's ring on the boards under it when `ring`.
    fn box_of(view: &View, (x, y, h): (f64, f64, f64), r: f64, ring: bool) -> [f64; 4] {
        let ((sx, sy), rp) = on_screen(view, (x, y, h), r);
        let mut b = [sx - rp, sy - rp, sx + rp, sy + rp];
        if ring {
            let q = RING.1 * Geo::BALL_R;
            b[0] = b[0].min(view.to_screen(x - q, y, 0.0).0);
            b[2] = b[2].max(view.to_screen(x + q, y, 0.0).0);
            b[3] = b[3].max(view.to_screen(x, y + q, 0.0).1);
        }
        b
    }

    fn whole(b: &[f64; 4], top: f64, foot: f64) -> bool {
        b[0] >= 0.0 && b[2] <= W as f64 && b[1] >= top && b[3] <= foot
    }

    /// Whether the camera holds still at `t`.
    fn held(keys: &[CamKey], t: f64) -> bool {
        cam_at(keys, t - 0.004) == cam_at(keys, t) && cam_at(keys, t + 0.004) == cam_at(keys, t)
    }

    #[test]
    fn the_lens_is_the_cameras() {
        for n in 5..=8 {
            let geo = Geo::new(n);
            for z in [1.0, 1.3, 2.0] {
                let lens = Lens::new(&geo, z);
                let cy = 0.4 * geo.side();
                let view = geo.view((120.0, cy, z), (0.0, 0.0));
                for (y, h) in [
                    (0.0, 0.0),
                    (geo.side(), 42.0),
                    (geo.side() + 300.0, Geo::FIELD_H),
                    (-14.0, 250.0),
                ] {
                    let (px, row) = lens.at(y - cy, h);
                    assert!((px - view.px_per_unit(300.0, y, h)).abs() < 1e-9);
                    let at = view.to_screen(300.0, y, h);
                    assert!((row - at.1).abs() < 1e-6 && (HALF + 180.0 * px - at.0).abs() < 1e-6);
                    assert!((lens.y_at(row, h) - (y - cy)).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn fighters_are_whole_or_out_and_divers_whole() {
        // Rulings 46 and 49: while the camera holds a view no fighter on the stage and no seated fallen is cut by the
        // frame (but one of those by its foot under the winners), and a diver is whole until it is past the stage's edge
        // (the whole stage's own view has no room beside it for that); nearly always until it is in the hands
        let (mut still, mut close, mut dives, mut seats, mut past, mut under) = (0, 0, 0, 0, 0, 0);
        let mut bad = Vec::new();
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let (fs, crowd, places) = (Fighters::new(m, &geo), Crowd::of(m, &geo), Places::new(m));
            for t in on_stage_times(m) {
                let cam = cam_at(keys, t);
                let view = geo.view(cam, (0.0, 0.0));
                let (tp, hold) = (picture_time(m, t), held(keys, t));
                let foot = H as f64;
                let out = |b: &[f64; 4]| b[2] <= 0.0 || b[0] >= W as f64 || b[1] > foot - 0.5;
                for f in 0..m.fighters.len() {
                    let (Some(p), Some((at, r))) = (fs.pose(f, tp), fs.ball3(f, tp)) else {
                        continue;
                    };
                    if fs.diving(f, tp) || p.fall.is_some() {
                        let b = box_of(&view, at, r, false);
                        dives += 1;
                        if fs.diving(f, tp) && cam.2 > 1.06 && !whole(&b, 0.0, foot) {
                            bad.push(format!("{} at {t:.3}: diver {f} cut, {b:.0?} {cam:.2?}", name(m)));
                        }
                        past += usize::from(!whole(&b, 0.0, foot));
                    } else if hold && places.at(f, tp).is_some() {
                        let b = box_of(&view, at, r, true);
                        still += 1;
                        close += usize::from(cam.2 > 1.05);
                        if !whole(&b, 0.0, foot) && !out(&b) {
                            bad.push(format!("{} at {t:.3}: fighter {f} cut, {b:.0?} {cam:.2?}", name(m)));
                        }
                    }
                }
                if hold && t > m.clock.bar {
                    for c in crowd.catches.iter().filter(|c| crowd.place(c, t).is_some_and(|p| !p.1)) {
                        let Some((_, ball)) = crowd.balls(t).into_iter().find(|b| b.0 == c.who) else {
                            continue;
                        };
                        let b = box_of(&view, ball.at, Geo::BALL_R * ball.scale, false);
                        seats += 1;
                        if m.t_ko.is_some_and(|k| t > k) && b[3] > foot && b[1] < foot {
                            under += 1;
                        } else if !whole(&b, 0.0, foot) && !out(&b) {
                            bad.push(format!(
                                "{} at {t:.3}: fallen {} cut, {b:.0?} {cam:.2?}",
                                name(m),
                                c.who
                            ));
                        }
                    }
                }
            }
        }
        none_of("cut by the frame", &bad);
        eprintln!(
            "{still} held ({close} close in), {dives} diving ({past} not whole), {seats} seated ({under} at the foot under the winners)"
        );
        assert!(still > 10_000 && close > 5000 && dives > 200 && seats > 1000);
        // (two going off opposite sides of a big stage at once, or one off the side of a stage whose fighters stand all
        // across it, no view of the whole stage can hold)
        assert!(past * 25 <= dives, "{past} of {dives} frames of a dive not whole");
    }

    #[test]
    fn fighters_stay_below_the_top_bar() {
        // in every picture, and under the side banner's strip while a special stands in it
        let (mut stood, mut bad) = (0, Vec::new());
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let fighters = Fighters::new(m, &geo);
            let windows = takeovers(m);
            for t in on_stage_times(m) {
                let view = geo.view(cam_at(keys, t), (0.0, 0.0));
                let banner = windows.iter().any(|w| t >= w.0 && t < w.1);
                let roof = if banner { TOP_BAR + 28.0 } else { TOP_BAR };
                let tp = picture_time(m, t);
                for f in 0..m.fighters.len() {
                    // (a hop may reach over it, a dive is another test's)
                    let (Some(p), Some(((x, y, _), _))) = (fighters.pose(f, tp), fighters.ball3(f, tp)) else {
                        continue;
                    };
                    let b = box_of(&view, (x, y, Geo::BALL_R), Geo::BALL_R, true);
                    stood += usize::from(p.fall.is_none());
                    if p.fall.is_none() && b[1] < roof && b[2] > 0.0 && b[0] < W as f64 {
                        bad.push(format!("{} at {t:.3}: fighter {f}, {b:.0?} over {roof}", name(m)));
                    }
                }
            }
        }
        none_of("under the top bar", &bad);
        assert!(stood > 10_000);
    }

    #[test]
    fn the_led_wall_shows_while_it_speaks() {
        // Rulings 40 and 51: at least 30 px of the wall under the top bar through every takeover, the K.O. and the
        // winners' names, and never its top under the bar
        let (mut spoke, mut close, mut bad) = (0, 0, Vec::new());
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let windows = speaks(m);
            for t in times().filter(|t| windows.iter().any(|w| *t >= w.0 && *t < w.1)) {
                let cam = cam_at(keys, t);
                let (_, top, _, foot) = geo.wall_box(&geo.view(cam, (0.0, 0.0)));
                spoke += 1;
                close += usize::from(cam.2 > 1.05);
                if foot < TOP_BAR + WALL_SHOWN || top > TOP_BAR + 4.0 {
                    bad.push(format!(
                        "{} at {t:.3}: the wall from {top:.1} to {foot:.1}, {cam:.2?}",
                        name(m)
                    ));
                }
            }
        }
        none_of("the wall out of view", &bad);
        assert!(spoke > 5000 && close > 1000, "{spoke} frames, {close} close in");
    }

    #[test]
    fn takeovers_end_at_the_ko() {
        for (m, _) in filmed_matches() {
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            let specials = m
                .turns
                .iter()
                .filter(|t| matches!(t.play, TurnPlay::Special { .. }) && t.t_one - LED_BEFORE < ko);
            let want: Vec<(f64, f64)> = specials
                .map(|t| (t.t_one - LED_BEFORE, (t.t_one + LED_AFTER).min(ko)))
                .collect();
            assert_eq!(takeovers(m), want);
        }
    }

    #[test]
    fn zoom_in_range() {
        for (m, keys) in filmed_matches() {
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            for t in times() {
                let z = cam_at(keys, t).2;
                let most = if t > ko { Z_KO } else { Z_TEETER };
                assert!((1.0 - 1e-9..=most + 1e-9).contains(&z), "{} at {t}: zoom {z}", name(m));
            }
        }
    }

    #[test]
    fn glides_have_no_jump() {
        // no point of the stage on the screen moves over 9 px from one frame to the next at 30 a second, but as the
        // camera closes in on the winners
        let (mut most, mut cutting, mut bad) = (0.0f64, 0.0f64, Vec::new());
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            // the first glide that sets off once the last dive has landed
            let cut_in = m
                .t_ko
                .and_then(|k| {
                    let moves = |w: &&[CamKey]| (w[0].x, w[0].y, w[0].z) != (w[1].x, w[1].y, w[1].z);
                    keys.windows(2).filter(|w| w[0].t >= k - 1e-6).find(moves)
                })
                .map_or((0.0, 0.0), |w| (w[0].t, w[1].t));
            let pts: Vec<(f64, f64, f64)> = (0..=4)
                .flat_map(|a| (0..=4).map(move |b| (a, b)))
                .map(|(a, b)| (f64::from(a) * geo.side() / 4.0, f64::from(b) * geo.side() / 4.0, 0.0))
                .collect();
            let mut was: Option<Vec<(f64, f64)>> = None;
            for t in (0..(VIDEO * 30.0) as usize).map(|f| f as f64 / 30.0) {
                let now = geo.view(cam_at(keys, t), (0.0, 0.0)).to_screen_all(&pts);
                if let Some(was) = &was {
                    let far = was
                        .iter()
                        .zip(&now)
                        .filter(|(p, _)| (0.0..=W as f64).contains(&p.0) && (TOP_BAR..=H as f64).contains(&p.1))
                        .map(|(p, q)| dmath::hypot(p.0 - q.0, p.1 - q.1))
                        .fold(0.0, f64::max);
                    if t <= cut_in.0 || t > cut_in.1 + 1.0 / 30.0 {
                        most = most.max(far);
                        if far > 9.0 {
                            bad.push(format!(
                                "{} at {t:.3} of {:.3}: {far:.1} px",
                                name(m),
                                m.clock.bar * f64::from(m.clock.bars)
                            ));
                        }
                    } else {
                        cutting = cutting.max(far);
                    }
                }
                was = Some(now);
            }
        }
        eprintln!("the fastest glide: {most:.1} px a frame, the K.O.'s cut-in {cutting:.1}");
        none_of("a jump", &bad);
        assert!(
            cutting <= 30.0,
            "the cut-in on the winners goes {cutting:.1} px in a frame"
        );
    }

    #[test]
    fn moves_never_halt_and_start_in_one_place() {
        // where two moves follow each other without a stop, the camera keeps moving through the key between them, unless
        // it turns round there (or one flowing past the winners' last view would lose something on the way)
        let (mut through, mut halts) = (0, 0);
        for (_, keys) in filmed_matches() {
            for i in 1..keys.len() - 1 {
                let still = |a: &CamKey, b: &CamKey| (a.x, a.y, a.z) == (b.x, b.y, b.z);
                if still(&keys[i - 1], &keys[i]) || still(&keys[i], &keys[i + 1]) {
                    continue;
                }
                if keys[i].flows {
                    through += 1;
                } else {
                    halts += 1;
                }
            }
        }
        eprintln!("flowing through {through} keys, halting at {halts}");
        assert!(
            through > 300 && halts * 15 <= through,
            "{through} through, {halts} halts"
        );
    }

    #[test]
    fn home_comes_closer_as_the_stage_empties() {
        // between turns the camera rests on everyone left: closer in, over the match, the fewer they are and the nearer
        // they stand
        let (mut full, mut few) = (Vec::new(), Vec::new());
        for (m, _) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let places = Places::new(m);
            let watch = watch(m, &geo);
            for t in &m.turns {
                let on: Vec<(f64, f64)> = places
                    .on_stage(t.t_start - 1e-6)
                    .into_iter()
                    .map(|(_, s)| ball(&geo, s))
                    .collect();
                let z = watch.home(&on).2;
                assert!((1.0..=Z_HOME).contains(&z));
                if on.len() >= 4 {
                    full.push(z);
                } else if on.len() == 2 {
                    few.push(z);
                }
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        eprintln!("home with four or more {:.3}, with two {:.3}", mean(&full), mean(&few));
        assert!(mean(&few) > mean(&full) + 0.05);
    }

    #[test]
    fn shakes_only_when_struck() {
        let (mut shook, mut missed) = (0, 0);
        for (m, _) in filmed_matches() {
            let shakes = Shakes::new(m);
            let mut struck: Vec<f64> = m.turns.iter().flat_map(|t| hits(t).map(|h| h.0.t_strike)).collect();
            // a special at nobody shakes it too, less
            for t in m.turns.iter().filter(|t| matches!(t.play, TurnPlay::Special { .. })) {
                if hits(t).next().is_none() && t.t_one + SHAKE_HARD.1 < (f64::from(m.clock.bars) - 1.0) * m.clock.bar {
                    let (x, y) = shakes.shake_at(t.t_one + 1e-6);
                    let hard = dmath::hypot(x, y);
                    assert!((1.0..=SHAKE.0 + 0.1).contains(&hard) || struck.iter().any(|s| (s - t.t_one).abs() < 0.4));
                    struck.push(t.t_one);
                    missed += 1;
                }
            }
            let mut was = (0.0, 0.0);
            for t in times() {
                let (x, y) = shakes.shake_at(t);
                assert!(dmath::hypot(x, y) <= SHAKE_HARD.0 + 1.0, "{} at {t}: {x} {y}", name(m));
                if !struck.iter().any(|&s| t >= s && t < s + SHAKE_HARD.1) {
                    assert_eq!((x, y), (0.0, 0.0), "{} at {t}", name(m));
                }
                shook += usize::from((x, y) != (0.0, 0.0) && was == (0.0, 0.0));
                was = (x, y);
            }
        }
        eprintln!("{shook} shakes, {missed} specials at nobody");
        assert!(shook > 300 && missed > 3, "{shook} shakes, {missed} specials at nobody");
    }

    #[test]
    fn one_winner_is_big_wherever_it_stands() {
        // Ruling 44: at 1.4 or more, over the app's words but for the front row's ring, with room for the team photo's plate
        for n in 5..=8 {
            let geo = Geo::new(n);
            for (c, r) in (0..n).flat_map(|c| (0..n).map(move |r| (c, r))) {
                let p = geo.ball_at(f64::from(c), f64::from(r));
                let must = Must {
                    whole: vec![(Body::standing(p), FOOT)],
                    under: vec![Body::standing(p)],
                    roof: TOP_BAR + 2.0,
                    wall: true,
                    ..Must::default()
                };
                let shot = on_winners(&geo, p, Z_KO, &must);
                let view = geo.view((shot.x, shot.y, shot.z), (0.0, 0.0));
                let b = box_of(&view, (p.0, p.1, Geo::BALL_R), Geo::BALL_R, true);
                let (least, foot) = if r + 1 == n { (1.4, FOOT + 40.0) } else { (1.5, FOOT) };
                assert!(
                    shot.z >= least - 1e-9 && whole(&b, TOP_BAR + 2.0, foot) && has_room(&[b]),
                    "stage {n}, square {c} {r}: {b:.0?} at {:.2}",
                    shot.z
                );
                assert!((shot.x - p.0).abs() < 1e-9, "in the middle");
            }
        }
    }

    /// Whether the team photo's plate has a place clear of the winners' boxes `all`, under the LED wall's words and over the
    /// app's.
    fn has_room(all: &[[f64; 4]]) -> bool {
        let clear = |y: f64| all.iter().all(|b| b[1] - 4.0 >= y + PLATE_H || b[3] + 20.0 <= y);
        let (first, last) = ((TOP_BAR + WALL_SHOWN + 4.0) as i32, (FOOT - 4.0 - PLATE_H) as i32);
        (first..=last).any(|y| clear(f64::from(y)))
    }

    #[test]
    fn the_ko_close_up_frames_every_winner() {
        // Rulings 40 and 44: every winner whole and in the middle, about twice as close as the whole stage; under 1.4 only where
        // the wall's strip and the winners cannot both show any closer; room for the team photo's plate, but where they
        // stand one behind the other from the back to the front of the stage
        let (mut far, mut late, mut full, mut zooms, mut bad) = (0, 0, 0, Vec::new(), Vec::new());
        for (m, keys) in filmed_matches() {
            let (Some(t_ko), Some(n), Some(side)) = (m.t_ko, m.ko_turn, m.winner) else {
                continue;
            };
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            let bar = m.clock.bar;
            let t = ((t_ko / bar + 1e-9).floor() + 1.5) * bar;
            if t > (f64::from(m.clock.bars) - 1.0) * bar {
                late += 1;
                continue;
            }
            let end = m.turns.iter().find(|x| x.n == n).unwrap().t_end - 1e-6;
            let winners: Vec<(f64, f64)> = places
                .on_stage(end)
                .into_iter()
                .filter(|&(f, _)| m.fighters[f].side == side)
                .map(|(_, s)| ball(&geo, s))
                .collect();
            if winners.is_empty() {
                continue;
            }
            let cam = cam_at(keys, t);
            zooms.push(cam.2);
            // in the middle of the picture, wherever on the stage they stand
            let mid = middle(winners.iter().map(|p| p.0));
            let off = geo.view(cam, (0.0, 0.0)).to_screen(mid, cam.1, 0.0).0 - W as f64 / 2.0;
            if off.abs() > if winners.len() == 1 { 12.0 } else { 24.0 } {
                bad.push(format!("{}: {off:.0} px off the middle", name(m)));
            }
            let boxes = |cam: (f64, f64, f64)| -> Vec<[f64; 4]> {
                let view = geo.view(cam, (0.0, 0.0));
                winners
                    .iter()
                    .map(|&(x, y)| box_of(&view, (x, y, Geo::BALL_R), Geo::BALL_R, true))
                    .collect()
            };
            let all = boxes(cam);
            if !all.iter().all(|b| whole(b, TOP_BAR + 2.0, LOW_FOOT)) {
                bad.push(format!("{}: a winner out of the close-up {all:.0?} {cam:.2?}", name(m)));
            }
            full += usize::from(!has_room(&all));
            if cam.2 < Z_KO_LEAST - 1e-9 {
                far += 1;
                // could any view a little closer do? the wall's foot at the top of its strip, the middle on the winners
                let z = (cam.2 + 0.06).min(Z_KO_LEAST);
                let (mut lo, mut hi) = (-geo.side(), 2.0 * geo.side());
                for _ in 0..50 {
                    let y = 0.5 * (lo + hi);
                    let foot = geo.wall_box(&geo.view((0.0, y, z), (0.0, 0.0))).3;
                    if foot > TOP_BAR + WALL_SHOWN { lo = y } else { hi = y }
                }
                if boxes((mid, lo, z)).iter().all(|b| whole(b, 0.0, LOW_FOOT)) {
                    bad.push(format!("{}: only {:.2}, {z:.2} would do", name(m), cam.2));
                }
            }
        }
        zooms.sort_by(f64::total_cmp);
        let closed = zooms.len();
        eprintln!(
            "{closed} close-ups, {far} under 1.4, {full} with no room for the plate, {late} K.O.s too late for one, the middle one \
             {:.2}: {zooms:.2?}",
            zooms[closed / 2]
        );
        none_of("the winners", &bad);
        assert!(closed > 20 && 10 * far <= closed && 20 * full <= closed);
    }

    /// The winners' shot is never still: the camera glides slowly back all through it, never as fast as a glide elsewhere,
    /// and they stay in the same place on the screen.
    #[test]
    fn the_camera_glides_back_from_the_winners() {
        let (mut gone, mut all, mut crowds) = (0, 0, 0);
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let Some(i) = keys
                .iter()
                .position(|k| m.t_ko.is_some_and(|ko| k.t > ko + 0.3) && k.z > 1.2)
            else {
                continue;
            };
            let (Some(a), Some(b)) = (keys.get(i), keys.get(i + 1)) else {
                continue;
            };
            if b.t - a.t < 2.0 {
                continue;
            }
            all += 1;
            gone += usize::from(b.z < 0.96 * a.z);
            let far =
                geo.view(cam_at(keys, b.t), (0.0, 0.0))
                    .to_screen(b.x, geo.front() + FIRST_ROW, Geo::FIELD_H + HEAD_H);
            crowds += usize::from(far.1 < H as f64);
            let mut was = cam_at(keys, a.t + 0.3).2;
            let mut t = a.t + 0.4;
            while b.z < a.z && t < b.t {
                let z = cam_at(keys, t).2;
                assert!(z < was && was - z < 0.05, "{} at {t:.2}: {was} to {z}", name(m));
                (was, t) = (z, t + 0.1);
            }
        }
        eprintln!("back from the winners in {gone} of {all}, the crowd in the frame in {crowds}");
        assert!(all > 20 && gone * 10 >= all * 8, "{gone} of {all}");
    }

    #[test]
    fn moves_start_on_beats() {
        for m in matches() {
            let keys = plan(m);
            let eighth = m.clock.bar / 8.0;
            for w in keys.windows(2) {
                assert!(w[1].t > w[0].t, "keys in time order");
                let still = (w[0].x, w[0].y, w[0].z) == (w[1].x, w[1].y, w[1].z);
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
        for (m, keys) in filmed_matches() {
            let whole = Geo::new(m.stage).whole();
            let first = cam_at(keys, 0.0);
            assert_eq!(first, (whole.0, whole.1, 1.0));
            for fps in [30.0, 60.0] {
                let last = cam_at(keys, (VIDEO * fps - 1.0) / fps);
                assert_eq!(last, first, "{} at {fps} fps", name(m));
            }
        }
    }

    #[test]
    fn the_last_bar_ends_on_the_whole_stage() {
        // there an eighth before its end at the latest, for the loop; most matches nobody wins are there as the last bar
        // starts, for the line-up's flights (not those whose last play runs late or ends in a close-up)
        let (mut nobody, mut later, mut bad) = (0, 0, Vec::new());
        for (m, keys) in filmed_matches() {
            let last_bar = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            let whole = cam_at(keys, 0.0);
            if cam_at(keys, last_bar + 0.875 * m.clock.bar + 1e-6) != whole {
                bad.push(name(m));
            }
            if m.t_ko.is_none() {
                nobody += 1;
                later += usize::from(cam_at(keys, last_bar) != whole);
            }
        }
        eprintln!("{nobody} matches nobody wins, {later} of them back only in the last bar");
        none_of("not back at the whole stage", &bad);
        assert!(nobody > 0 && 2 * later <= nobody, "{later} of {nobody} late");
    }

    #[test]
    fn no_bounce_between_moves() {
        for m in matches() {
            let keys = plan(m);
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

    #[test]
    fn the_lean_holds_until_the_one() {
        let (mut nobody, mut missed, mut full, mut less) = (0, 0, 0, 0);
        let (mut still, mut all) = (0, 0);
        for m in matches() {
            let keys = plan(m);
            for (turn, _) in filmed(m).filter(|(t, _)| !wide(t)) {
                // the lean, held from its arrival until a dive is struck or the one; less only to keep everyone whole
                let beat = m.clock.bar / 4.0;
                let dive = turn.outs.iter().find(|o| o.t >= turn.t_one - 1e-9);
                let until = dive.map_or(turn.t_one, |o| (o.t - beat).min(turn.t_one));
                let z = cam_at(&keys, until - beat / 2.0).2;
                assert!((1.0..=Z_TEETER).contains(&z));
                still += usize::from((cam_at(&keys, until).2 - z).abs() < 1e-9);
                all += 1;
                if z >= Z_LEAN - 1e-9 {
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
        // (off a little sooner now and then, where the way to the next view is long)
        assert!(20 * still >= 19 * all, "held to the strike on {still} of {all} turns");
        assert!(full >= 4 * less, "the whole lean on {full} turns, less on {less}");
    }

    #[test]
    fn pushes_are_followed_in_one_glide() {
        let mut several = 0;
        for m in matches() {
            let keys = plan(m);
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
                        whole_in(&geo, &[Body::standing(p)], cam_at(&keys, t)),
                        "seed {} turn {}: the push at {t} is out of view",
                        m.seed,
                        turn.n
                    );
                }
                let starts: Vec<f64> = keys
                    .windows(2)
                    .filter(|w| (w[0].x, w[0].y, w[0].z) != (w[1].x, w[1].y, w[1].z))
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
            let keys = plan(&m);
            let turn = &m.turns[m.turns.len() - 1];
            assert_eq!(turn.n, n);
            let top = closest(&keys, turn);
            let mover = ball(&Geo::new(m.stage), edge);
            assert!(
                (Z_TEETER - 0.1..=Z_TEETER + 1e-9).contains(&top.2)
                    && whole_in(&Geo::new(m.stage), &[Body::standing(mover)], top),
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
            let places = Places::new(m);
            for (turn, _) in filmed(m).filter(|(t, _)| m.ko_turn != Some(t.n)) {
                let still = |f: &usize| places.at(*f, turn.t_end - 1e-6) == places.at(*f, turn.t_start - 1e-6);
                let caught = turn.outs.iter().any(|o| o.t >= turn.t_one - 1e-9);
                if caught || turn.teetering.is_empty() || !turn.teetering.iter().all(still) {
                    continue;
                }
                assert_eq!(teeter(turn, &places), None, "{} turn {}", name(m), turn.n);
                sat += 1;
            }
        }
        assert!(sat > 0);
    }

    #[test]
    fn every_dive_is_caught_on_screen() {
        // Ruling 42: in the front crowd, fully on screen, near its corner for a side dive; the camera pushes in on it
        let (mut sides, mut pushed, mut closer) = (0, 0, 0);
        let (mut zooms, mut slack) = (Vec::new(), 0);
        for m in matches() {
            let keys = plan(m);
            let (geo, places) = (Geo::new(m.stage), Places::new(m));
            let last_bar = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            for turn in &m.turns {
                for o in turn.outs.iter().filter(|o| !o.hole) {
                    let (x, y) = catch_spot(m, &geo, &places, turn, o);
                    assert!(y > geo.front(), "seed {} turn {}: in the front crowd", m.seed, turn.n);
                    let d = out_dir(m, &geo, &places, turn, o);
                    if d.dc != 0 {
                        sides += 1;
                        // by its corner: the first spot in past the seats, or room further in for dives at once
                        let corner = if d.dc < 0 { geo.x0 } else { geo.x1() };
                        let near = clear_of_seats(&geo, corner);
                        assert!(
                            (x - near).abs() <= 2.0 * APART * geo.ball_r() + 1e-9
                                && (x < geo.side() / 2.0) == (d.dc < 0),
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
                            let at = catch_spot(m, &geo, &places, turn, p);
                            assert!(
                                whole_in(&geo, &[Body::hands(at)], cam),
                                "seed {} turn {}: the hands out of view {cam:?}",
                                m.seed,
                                turn.n
                            );
                        }
                        if together.len() == 1 {
                            closer += usize::from(cam.2 >= 1.12);
                            // as close as the frame lets it: what holds it back is the LED wall's strip or a fighter at
                            // the back, which stay in the picture with the hands over the app's words
                            let at = done + beat;
                            let wall = speaks(m).iter().any(|w| w.0 < at && w.1 > o.t - beat);
                            pushed += 1;
                            zooms.push(cam.2);
                            // could a view a little closer do? the hands over the app's words, whoever is left and the
                            // wall's strip, if it speaks, in it
                            let z = cam.2 + 0.06;
                            let hands = catch_spot(m, &geo, &places, turn, o);
                            let stay: Vec<Body> = (places.on_stage(at).iter())
                                .map(|&(_, s)| Body::standing(ball(&geo, s)))
                                .collect();
                            let would = z <= Z_CATCH
                                && (0..80).any(|i| {
                                    let y = geo.side() * f64::from(i) / 60.0;
                                    let foot = |c| {
                                        let view = geo.view(c, (0.0, 0.0));
                                        box_of(&view, (hands.0, hands.1, Body::hands(hands).h), HANDS, false)[3]
                                    };
                                    (0..40).any(|j| {
                                        let c = (geo.side() * f64::from(j) / 39.0, y, z);
                                        foot(c) <= FOOT
                                            && whole_in(&geo, &[Body::hands(hands)], c)
                                            && whole_in(&geo, &stay, c)
                                            && (!wall
                                                || geo.wall_box(&geo.view(c, (0.0, 0.0))).3 >= TOP_BAR + WALL_SHOWN)
                                    })
                                });
                            slack += usize::from(would);
                        }
                    }
                }
            }
        }
        zooms.sort_by(f64::total_cmp);
        eprintln!(
            "catches: the middle zoom {:.2}, {slack} of {pushed} could be closer: {zooms:.2?}",
            zooms[zooms.len() / 2]
        );
        // (a catch is as close as what must stay in the picture lets it be)
        assert!(10 * slack <= pushed, "{slack} of {pushed} catches could be closer");
        // less where the LED wall's strip, the back row or the seated fallen must stay in the picture too
        assert!(
            sides > 0 && pushed > 3 && closer > 3,
            "side dives {sides}, catches {pushed}, {closer} of them close in"
        );
    }

    #[test]
    fn one_out_of_a_hole_is_picked_up_on_screen() {
        // it falls in on the screen, and is on it again as it comes out at the stage's foot
        let mut holes = 0;
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let w = watch(m, &geo);
            let (beat, last_bar) = (m.clock.bar / 4.0, w.last_bar());
            for turn in m
                .turns
                .iter()
                .filter(|t| m.ko_turn != Some(t.n) && t.t_one < last_bar - 1e-6)
            {
                let Some(o) = turn.outs.iter().find(|o| o.t >= turn.t_one - 1e-9).filter(|o| o.hole) else {
                    continue;
                };
                let hole = ball(&geo, o.over);
                assert!(
                    whole_in(&geo, &[Body::standing(hole)], cam_at(keys, o.t)),
                    "{} turn {}: the fall out of view",
                    name(m),
                    turn.n
                );
                let done = hits(turn).map(|(e, _)| e.t).fold(w.landed(o), f64::max);
                let up = w.picked_up(o).unwrap();
                assert!(
                    whole_in(&geo, &[Body::hands(up)], cam_at(keys, done + beat)),
                    "{} turn {}: picked up out of view",
                    name(m),
                    turn.n
                );
                holes += 1;
            }
        }
        assert!(holes > 3, "{holes} falls");
    }

    #[test]
    fn close_ups_are_held() {
        // R1: a close-up on a catch or a teeter stands for half a second at least, or is not made
        let (mut held, mut least) = (0, f64::INFINITY);
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let (places, w) = (Places::new(m), watch(m, &geo));
            let mut all = stops(m, &geo, &places, &w);
            w.views(&mut all, m.clock.bar / 8.0);
            for s in all.iter().filter(|s| s.hold > 0.0) {
                assert!(
                    s.until - s.from >= HOLD - 1e-6,
                    "{} at {:.2}: {:.2} s",
                    name(m),
                    s.from,
                    s.until - s.from
                );
                assert_eq!(
                    cam_at(keys, s.from),
                    cam_at(keys, s.until),
                    "{} at {:.2}",
                    name(m),
                    s.from
                );
                (held, least) = (held + 1, least.min(s.until - s.from));
            }
        }
        eprintln!("{held} close-ups, {least:.2} s the shortest");
        assert!(held > 100, "{held} close-ups");
    }

    #[test]
    fn one_out_of_a_hole_stays_on_screen_until_it_is_held() {
        // R2: from the fall until the hands have it, no part of it leaves the frame
        let (mut seen, mut lost, mut outs) = (0, Vec::new(), 0);
        for (m, keys) in filmed_matches() {
            let geo = Geo::new(m.stage);
            let w = watch(m, &geo);
            outs += m.turns.iter().flat_map(|t| &t.outs).filter(|o| o.hole).count();
            for t in on_stage_times(m) {
                let view = geo.view(cam_at(keys, t), (0.0, 0.0));
                for (at, r) in w.crowd.coming_out(picture_time(m, t)) {
                    seen += 1;
                    let b = box_of(&view, at, r, false);
                    if !whole(&b, 0.0, H as f64) {
                        lost.push(format!("{} at {t:.2}: {b:.0?}", name(m)));
                    }
                }
            }
        }
        eprintln!("{outs} falls, {seen} frames of coming out");
        none_of("one out of a hole cut by the frame", &lost);
        assert!(outs > 3 && seen > 60, "{outs} falls, {seen} frames");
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
            check(m, &plan(m));
            if let Some((m, _, _)) = walked_onto_the_edge(m) {
                check(&m, &plan(&m));
            }
        }
        assert!(glides > 10, "{glides} close-ups");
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
                x <= clear_of_seats(&geo, geo.x0) + APART * geo.ball_r() + 1e-9,
                "by the left corner: {x}"
            );
            assert!(y > geo.front(), "in the front crowd: {y}");
        }
        let apart = dmath::hypot(spots[0].0 - spots[1].0, spots[0].1 - spots[1].1);
        assert!(apart >= 2.0 * geo.ball_r(), "caught {apart:.1} apart: {spots:?}");
    }
}
