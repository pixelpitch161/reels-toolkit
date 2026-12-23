//! The camera and the hit stop (design section 6), worked out from the cue sheet.
//!
//! The whole fight is known before its first frame, so the camera is planned as a whole ([`cam_plan`]) and is there before
//! anything happens. A turn has one view at most, and between two views there is one slow glide, from after a turn's hit
//! to before the next one's; nothing moves with the beat. After a knock-out the glide sets off with the ball and comes in
//! on the place in the crowd where it lands; after the last one that is a view of its own.
//!
//! What a view must show ([`Need`]): the fighter whose turn it is on its whole way, whomever it hits, before and after,
//! and whoever is knocked out until the crowd has it. Beside that it leans toward them and comes a little closer than the
//! whole stage, more on a big one, so that nobody looks tiny ([`Film::close`]); but it would rather keep everybody else in
//! the picture too, the squares that light up, and the strip of the LED wall that carries a special's name. All that
//! has a price ([`Wish`]); the cheapest view is found by trying ([`best_view`]). A glide has one too ([`Film::glide`]): how
//! fast it is and what is lost on the way. The plan is the cheapest way through the whole fight, and stays on one view for a
//! few turns where that is cheaper than to move.
//!
//! After the last knock-out the camera closes in on the winners ([`Film::winners`]) and drifts slowly back from them; over the
//! last bar it goes back to the whole stage, where the video starts again.
//!
//! Views are in floor points and the game's zoom ([`Geo::view`]): 1, the whole stage, is the widest.
//!
//! The hit stop ([`picture_time`]): at a knock-out and at the first hit of an LV3 or LOW special the picture holds for a
//! sixteenth note, then catches up over the next. The music and the camera run on.

use bf_core::dmath;
use bf_dive::kit::Slot;

use super::banner::TOP_BAR;
use super::cue::{Act, CellStyle, Cues, Deed, Did, Kind, Place, Plays, Sq};
use super::fighters::RING;
use super::geo::{BELOW, Geo};
use super::life::HOP;
use super::powers::slide_s;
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

/// The camera leaves a view this long after a turn's hit and is at the next one this long before the next hit, in beats.
const LEAVES: f64 = 0.4;
const COMES: f64 = 0.7;
/// Somebody knocked out: it leaves this long after the hit, and is there this long after the landing, or leaves only this
/// long after that; and a glide takes at least this long. In beats.
const WITH_IT: f64 = 0.1;
const THERE: f64 = 0.6;
const SEEN: f64 = 0.2;
const GLIDE: f64 = 2.2;
/// How many turns one view may stay.
const STAYS: usize = 3;
/// The fastest a point of the stage goes over the screen in a glide, pixels in a thirtieth of a second; and on the way to
/// the winners, and back from them behind the line-up card where the last bar is long enough.
const FASTEST: f64 = 5.0;
const TO_WINNERS: f64 = 9.0;
/// But the way to the winners takes no longer than this, in seconds, and they are up close for this long at least, in beats.
const LONGEST: f64 = 2.2;
const LOOK: f64 = 2.0;
/// How long somebody's hit is in view before it lands and after what it does, and somebody on the crowd's hands, in beats.
const BEFORE: f64 = 1.0;
const AFTER: f64 = 0.25;
const HELD: f64 = 0.75;
/// How long after its hit a special's name stands ([`super::banner`]), in beats; it comes as its turn starts.
const NAMED: f64 = 2.0;

/// How much of the LED wall shows under the top bar, at least, for a special's name or the K.O.
pub(super) const WALL_SHOWN: f64 = 30.0;
/// The foot of what a view is about: the phone app's words lie under it (the safe zone's foot)...
const FOOT: f64 = SAFE.3 as f64;
/// ...and how low somebody caught in front of the stage may lie, or a winner stand, where there is no other way.
const LOW_FOOT: f64 = 575.0;
/// Where the camera likes to have the play on the screen: a little over the middle of the part the phone app leaves free,
/// and how far it goes there from where the whole stage has it.
const PLAY: (f64, f64) = (176.0, 310.0);
const LEAN: f64 = 0.5;
/// The closest view of the play: how much closer than the whole stage at least, and than one in which a ball is as big
/// as on the plain 7 x 7 seen whole; and with somebody landing in the crowd.
const CLOSE: f64 = 1.18;
const AS_BIG: f64 = 1.1;
const PUSH_IN: f64 = 1.12;
/// How far off it goes for somebody who lands beside a stage as wide as the picture.
const FAR: f64 = 0.9;
/// The close-up on the winners, and the least it is where there is a way.
const Z_WIN: f64 = 2.0;
const Z_WIN_LEAST: f64 = 1.4;
/// How much of its zoom the drift back from the winners gives up a second, and at most.
const BACK_A_SECOND: f64 = 0.045;
const BACK_MOST: f64 = 0.2;
/// The winners' feet when their plate is under them, and how high the plate is ([`super::cards`]).
const OVER_PLATE: f64 = 360.0;
const PLATE_H: f64 = 100.0;
/// How far the crowd's hands reach round somebody they hold, floor units.
const HANDS: f64 = 56.0;

/// The prices of a view and a glide. A whole zoom further off than liked, a pixel off the place liked, and a pixel lower
/// than the app's words begin.
const FURTHER: f64 = 110.0;
const OFF: f64 = 0.25;
const LOWER: f64 = 0.6;
/// Somebody else out of the picture, or cut by its edge; the same for a square that lights up; no room for the wall's words.
const FIGHTER: (f64, f64) = (9.0, 15.0);
const SQUARE: (f64, f64) = (2.0, 1.0);
const NO_NAME: f64 = 120.0;
const NO_WALL: f64 = 5.0;
/// Something that must be in the picture and is not.
const MISSED: f64 = 300.0;
/// A glide, each pixel a thirtieth of a second it goes, and that it goes faster than the limit.
const MOVE: f64 = 12.0;
const PACE: f64 = 5.0;
const TOO_FAST: f64 = 2000.0;
/// How often a glide is looked at for what it loses ([`Why::price`]), and what it costs that a name stands without the wall
/// behind it at one look.
const LOOKS: i32 = 10;
const NAME_LOST: f64 = 50.0;

/// A view: the floor point it looks at and the game's zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shot {
    x: f64,
    y: f64,
    z: f64,
}

impl Shot {
    /// The whole stage: the line-up's view.
    fn whole(geo: &Geo) -> Shot {
        let (x, y, _) = geo.whole();
        Shot { x, y, z: 1.0 }
    }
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
    /// A fighter whose ball's middle is `at`, with its ring when it is on the boards.
    fn ball(at: P3) -> Body {
        Body {
            x: at.0,
            y: at.1,
            h: at.2,
            r: Geo::BALL_R,
            ring: at.2 >= Geo::BALL_R,
        }
    }

    /// Square `q`.
    fn square(geo: &Geo, q: Sq) -> Body {
        let (x, y) = geo.tc(f64::from(q.c), f64::from(q.r));
        Body {
            x,
            y,
            h: 0.0,
            r: 0.45 * Geo::SQ,
            ring: false,
        }
    }
}

/// A floor point and a height.
type P3 = (f64, f64, f64);

/// The camera at one zoom, worked out: over the floor's points `(y, h)` with `y` counted from the point looked at, a
/// floor unit's size on the screen and the screen row are quotients of straight lines. So a view's place can be
/// solved for.
#[derive(Clone, Copy, Debug)]
struct Lens {
    /// One over the pixels a floor unit has: at (0, 0), and its slope along `y` and `h`.
    q: [f64; 3],
    /// The screen row times that, likewise.
    p: [f64; 3],
}

/// Half the frame's width, and its foot.
const HALF: f64 = W as f64 / 2.0;
const BOTTOM: f64 = H as f64;
/// The room a view leaves between what it must show and the frame's sides, screen pixels.
const ROOM: f64 = 4.0;

/// Where a body stands on the screen at one zoom and one depth of the camera: its top and foot rows, how far to the side of
/// the point looked at it may be and be whole in the frame, and how far it must be to be out of it; and a floor unit's
/// size there.
#[derive(Clone, Copy, Debug)]
struct Stood {
    top: f64,
    foot: f64,
    whole: f64,
    out: f64,
    px: f64,
}

impl Stood {
    /// Whether it stands clear under the top bar and with its foot over `foot`.
    fn between(&self, foot: f64) -> bool {
        self.top >= TOP_BAR + 2.0 && self.foot <= foot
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
        let mut s = Stood {
            top: row - b.r * px,
            foot: row + b.r * px,
            whole: HALF / px - b.r,
            out: HALF / px + b.r,
            px,
        };
        if b.ring {
            let r = RING.1 * Geo::BALL_R;
            let on = self.at(b.y - cy, 0.0).0;
            s.foot = s.foot.max(self.at(b.y + r - cy, 0.0).1);
            s.whole = s.whole.min(HALF / on - r);
            s.out = s.out.max(HALF / on + r);
        }
        s
    }
}

/// What a view is to show, and what it costs where it doesn't.
#[derive(Clone, Debug)]
struct Wish {
    /// Shown whole: each body, and the lowest row its foot may stand on.
    whole: Vec<(Body, f64)>,
    /// Better in the picture than not: what it costs that one is out of it, and that its edge cuts one.
    rather: Vec<(Body, (f64, f64))>,
    /// How much of the LED wall shows under the top bar, and what it costs where it doesn't (infinity: it must).
    wall: (f64, f64),
    /// The closest it comes, the furthest off it goes, and what a whole zoom less costs.
    z: f64,
    least: f64,
    further: f64,
    /// The floor point it is about, and where on the screen it likes to have that; `None`: it likes nothing.
    about: Option<(P3, (f64, f64))>,
    /// It may look there however near the stage's side that is.
    aside: Option<f64>,
}

/// What a view's rows are at one zoom and depth: everything that doesn't change from side to side.
struct Rows {
    /// What it costs so far, and how much that must show stands too high or too low.
    cost: f64,
    missed: usize,
    /// All that must show: where it is across, and how far from the point looked at it may be.
    whole: Vec<(f64, f64)>,
    /// All that had better show: where it is across, how it stands, and its prices.
    rather: Vec<(f64, Stood, (f64, f64))>,
}

impl Wish {
    /// The floor point a view with this `lens` looks at to have what it is about where it likes it.
    fn middle(&self, geo: &Geo, lens: &Lens) -> (f64, f64) {
        let Some((p, on)) = self.about else {
            let whole = geo.whole();
            return (whole.0, whole.1);
        };
        let y = lens.y_at(on.1, p.2);
        (p.0 - (on.0 - HALF) / lens.at(y, p.2).0, p.1 - y)
    }

    fn rows(&self, geo: &Geo, lens: &Lens, z: f64, cy: f64) -> Rows {
        let wall = geo.wall();
        let mut cost = self.further * (self.z - z).max(0.0);
        if lens.at(wall.y - cy, wall.h0).1 < TOP_BAR + self.wall.0 {
            cost += self.wall.1;
        }
        let mut missed = 0;
        let whole = self.whole.iter().map(|(b, foot)| {
            let s = lens.stood(b, cy);
            missed += usize::from(!s.between(*foot));
            cost += LOWER * (s.foot - FOOT).max(0.0);
            (b.x, s.whole - ROOM / s.px)
        });
        let whole = whole.collect();
        Rows {
            cost,
            missed,
            whole,
            rather: self.rather.iter().map(|(b, k)| (b.x, lens.stood(b, cy), *k)).collect(),
        }
    }

    /// What the view `s` costs, one that must show something and doesn't included.
    fn price(&self, geo: &Geo, s: Shot) -> f64 {
        let lens = Lens::new(geo, s.z);
        let (rows, mid) = (self.rows(geo, &lens, s.z, s.y), self.middle(geo, &lens));
        let missed = rows.missed + rows.whole.iter().filter(|w| (w.0 - s.x).abs() > w.1).count();
        let off = if self.about.is_some() { OFF } else { 0.0 };
        let px = lens.at(0.0, 0.0).0;
        rows.at(s.x) + off * px * ((s.x - mid.0).abs() + 0.7 * (s.y - mid.1).abs()) + MISSED * missed as f64
    }
}

impl Rows {
    /// What they cost with the camera looking at `cx`.
    fn at(&self, cx: f64) -> f64 {
        let price = |&(x, s, (out, cut)): &(f64, Stood, (f64, f64))| {
            let far = (x - cx).abs();
            if far >= s.out || s.foot <= TOP_BAR || s.top >= BOTTOM {
                out
            } else if far > s.whole || !s.between(FOOT) {
                cut
            } else {
                0.0
            }
        };
        self.cost + self.rather.iter().map(price).sum::<f64>()
    }
}

/// The steps in which views are tried: their zoom, and where they look, to and from the crowd and to the sides.
const STEP: (f64, f64, f64) = (0.03, 8.0, 12.0);

/// The cheapest view for `w` that shows all it must, and what it costs; `None` where there is none.
fn best_view(geo: &Geo, w: &Wish) -> Option<(f64, Shot)> {
    let whole = geo.whole();
    let bottom = whole.1 + Lens::new(geo, 1.0).y_at(BOTTOM, Geo::FIELD_H) + BELOW;
    let wall = geo.wall();
    let off = if w.about.is_some() { OFF } else { 0.01 };
    let mut best: Option<(f64, Shot)> = None;
    for i in 0..=((w.z - w.least) / STEP.0).ceil().max(0.0) as i32 {
        let z = (w.z - STEP.0 * f64::from(i)).max(w.least);
        if best.is_some_and(|b| b.0 <= w.further * (w.z - z)) {
            break;
        }
        let lens = Lens::new(geo, z);
        let (px, (wx, wy)) = (lens.at(0.0, 0.0).0, w.middle(geo, &lens));
        // the LED wall's top stays behind the top bar, and nothing shows under the field's foot
        let lo = wall.y - lens.y_at(TOP_BAR + 3.0, wall.h1);
        let hi = bottom - lens.y_at(BOTTOM - 0.5, Geo::FIELD_H);
        let hi = match w.wall.1.is_infinite() {
            true => hi.min(wall.y - lens.y_at(TOP_BAR + w.wall.0 + 0.5, wall.h0)),
            false => hi,
        };
        if lo > hi {
            continue;
        }
        // to the sides no more than a little beside the stage
        let side = geo.sway(z);
        let sides = match w.aside {
            Some(x) => ((whole.0 - side).min(x), (whole.0 + side).max(x)),
            None => (whole.0 - side, whole.0 + side),
        };
        for cy in outward(wy.clamp(lo, hi), lo, hi, STEP.1) {
            let aside = off * px * 0.7 * (cy - wy).abs();
            let cheaper = |cost: f64| best.is_none_or(|b| cost < b.0);
            if !cheaper(w.further * (w.z - z) + aside) {
                break;
            }
            let rows = w.rows(geo, &lens, z, cy);
            let reach = |r: (f64, f64), b: &(f64, f64)| (r.0.max(b.0 - b.1), r.1.min(b.0 + b.1));
            let (l, r) = rows.whole.iter().fold(sides, reach);
            if rows.missed > 0 || l > r || !cheaper(rows.cost + aside) {
                continue;
            }
            for cx in outward(wx.clamp(l, r), l, r, STEP.2) {
                let far = aside + off * px * (cx - wx).abs();
                if best.is_some_and(|b| rows.cost + far >= b.0) {
                    break;
                }
                let cost = rows.at(cx) + far;
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, Shot { x: cx, y: cy, z }));
                }
            }
        }
    }
    best
}

/// `mid`, then the places round it `step` by `step` outward, between `lo` and `hi`.
fn outward(mid: f64, lo: f64, hi: f64, step: f64) -> impl Iterator<Item = f64> {
    let most = ((hi - mid).max(mid - lo) / step).max(0.0) as i32;
    let both = move |k: i32| [mid + f64::from(k) * step, mid - f64::from(k) * step];
    (0..=most)
        .flat_map(move |k| both(k).into_iter().take(if k == 0 { 1 } else { 2 }))
        .filter(move |v| (lo..=hi).contains(v))
}

/// Where a fighter is over the fight, its ball's middle: what the camera follows. (What lifts it off its feet on the way is
/// left out: a high throw may go over the top bar.)
#[derive(Clone, Debug)]
struct Track {
    start: P3,
    /// Its ways, one after the other: from when until when, from where, and to where.
    ways: Vec<((f64, f64), P3, P3)>,
}

impl Track {
    fn at(&self, t: f64) -> P3 {
        let i = self.ways.partition_point(|w| w.0.0 <= t);
        let Some(&((a, b), from, to)) = i.checked_sub(1).and_then(|i| self.ways.get(i)) else {
            return self.start;
        };
        let u = ((t - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        (lerp(from.0, to.0, e), lerp(from.1, to.1, e), lerp(from.2, to.2, e))
    }

    /// Where it is once all its ways so far are done.
    fn end(&self) -> P3 {
        self.ways.last().map_or(self.start, |w| w.2)
    }

    fn go(&mut self, t: (f64, f64), to: P3) {
        let from = self.at(t.0);
        self.ways.push((t, from, to));
    }
}

/// From when until when somebody goes: who, and where to, or with whom it changes places.
type Way = ((f64, f64), usize, Result<P3, usize>);

/// Every fighter's track through what `cues` play.
fn tracks(cues: &Cues, geo: &Geo) -> Vec<Track> {
    let stand = |(c, r): (f64, f64)| {
        let (x, y) = geo.tc(c, r);
        (x, y, Geo::BALL_R)
    };
    let on = |q: Sq| stand((f64::from(q.c), f64::from(q.r)));
    let mut all: Vec<Track> = (cues.fighters.iter())
        .map(|f| Track {
            start: on(f.start),
            ways: Vec::new(),
        })
        .collect();
    // who goes where, or changes places with whom
    let mut ways: Vec<Way> = Vec::new();
    for a in &cues.acts {
        ways.extend(a.steps.iter().map(|s| (s.t, a.who, Ok(on(s.to)))));
        for d in &a.does {
            let t = (d.t, d.t + takes(d, cues.beat()));
            match &d.what {
                Did::Hit { who, path, .. } | Did::Threw { who, path } if path.len() > 1 => {
                    ways.extend(path.last().map(|&q| (t, *who, Ok(on(q)))));
                }
                Did::Swapped(with) => ways.push((t, a.who, Err(*with))),
                Did::Rewound(back) => ways.extend(back.iter().map(|&(f, _, to)| (t, f, Ok(on(to))))),
                _ => {}
            }
        }
    }
    for j in &cues.extras.jumps {
        let (x, y, h) = stand(j.to);
        ways.push((j.t, j.who, Ok((x, y, h + j.h.1))));
    }
    ways.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    for (t, who, to) in ways {
        match to {
            Ok(to) => all[who].go(t, to),
            Err(with) => {
                let (mine, its) = (all[who].end(), all[with].end());
                all[who].go(t, its);
                all[with].go(t, mine);
            }
        }
    }
    all
}

/// How long what `d` does to whom it moves takes ([`super::fighters`] plays it so).
fn takes(d: &Deed, beat: f64) -> f64 {
    match &d.what {
        Did::Hit { path, .. } if path.len() > 1 => slide_s(path.len(), beat),
        Did::Threw { .. } | Did::Swapped(_) | Did::Rewound(_) => beat / 2.0,
        _ => 0.0,
    }
}

/// Whom `d` strikes, if anybody.
fn struck(d: &Deed) -> Option<usize> {
    match &d.what {
        Did::Hit { who, .. } | Did::Threw { who, .. } | Did::Swapped(who) => Some(*who),
        _ => None,
    }
}

/// Something the picture must show, from when until when.
#[derive(Clone, Copy, Debug)]
struct Need {
    t: (f64, f64),
    what: Subject,
    why: Why,
}

/// Why the picture must show something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// It strikes, or is struck.
    Hit,
    /// It is knocked out, on its way into the crowd.
    Out,
    /// It walks, or something happens to the floor.
    Walk,
}

impl Why {
    /// What it costs a glide to lose it for one look.
    fn price(self) -> f64 {
        match self {
            Why::Hit => 100.0,
            Why::Out => 60.0,
            Why::Walk => 60.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Subject {
    /// A fighter, wherever it goes.
    Fighter(usize),
    /// A square.
    Square(Sq),
}

/// The time between two turns' hits in which the camera may glide from one view to the next.
#[derive(Clone, Copy, Debug)]
struct Gap {
    from: f64,
    to: f64,
    /// Whether somebody lands in the crowd meanwhile: then it may wait for that and only glide from here to there.
    lands: Option<(f64, f64)>,
}

/// The fight as the camera sees it.
struct Film<'a> {
    cues: &'a Cues,
    geo: &'a Geo,
    beat: f64,
    tracks: Vec<Track>,
    needs: Vec<Need>,
    /// When a special's name stands on the LED wall or before it, or K.O. does.
    named: Vec<(f64, f64)>,
    /// When which squares light up.
    lit: Vec<(f64, Sq)>,
    /// The closest view of the play.
    close: f64,
}

impl<'a> Film<'a> {
    fn new(cues: &'a Cues, geo: &'a Geo) -> Film<'a> {
        let beat = cues.beat();
        let mut needs = Vec::new();
        let mut need = |from: f64, to: f64, what: Subject, why: Why| {
            let t = (from, to);
            needs.push(Need { t, what, why });
        };
        for a in &cues.acts {
            let over = a.does.iter().map(|d| d.t + takes(d, beat)).fold(a.t_one, f64::max);
            let walked = a.steps.last().map_or(a.t_start, |s| s.t.1);
            let until = if a.plays == Plays::Nothing { walked } else { over };
            let strikes = (a.t_one - BEFORE * beat).max(a.t_start);
            need(a.t_start - AFTER * beat, strikes, Subject::Fighter(a.who), Why::Walk);
            need(strikes, until + AFTER * beat, Subject::Fighter(a.who), Why::Hit);
            for d in &a.does {
                let t = (d.t.min(d.struck) - BEFORE * beat, d.t + takes(d, beat) + AFTER * beat);
                let whom: Vec<usize> = match &d.what {
                    Did::Guarded(w) | Did::Froze(w) => w.clone(),
                    Did::Stuck(f) => vec![*f],
                    Did::Rewound(back) => back.iter().map(|b| b.0).collect(),
                    _ => struck(d).into_iter().collect(),
                };
                whom.into_iter()
                    .for_each(|f| need(t.0, t.1, Subject::Fighter(f), Why::Hit));
                if let Did::Raised(sq) | Did::Broke(sq) | Did::Wet(sq) | Did::Marked(sq) = &d.what {
                    sq.iter().for_each(|&q| need(d.t, t.1, Subject::Square(q), Why::Walk));
                }
            }
        }
        for o in &cues.outs {
            let who = Subject::Fighter(o.who);
            need(o.t - BEFORE * beat, o.lands + HELD * beat, who, Why::Out);
        }
        // a kettle drum somebody set up a while ago, as it booms
        for thing in &cues.extras.things {
            if let (Kind::Kettle { boom: Some(t) }, Place::At(c, r)) = (&thing.what, &thing.at) {
                let q = Sq::new(c.at(*t).round() as i8, r.at(*t).round() as i8);
                need(t - 0.5 * beat, t + 0.5 * beat, Subject::Square(q), Why::Out);
            }
        }
        let peak = |k: &[(f64, f64)]| {
            k.iter()
                .copied()
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.total_cmp(&a.0)))
        };
        let lit = (cues.extras.cells.iter())
            .filter(|c| c.style == CellStyle::Lit)
            .filter_map(|c| Some((peak(&c.k.0).filter(|k| k.1 >= 0.5)?.0, c.sq)))
            .collect();
        let special = |a: &&Act| matches!(a.plays, Plays::Special { .. });
        // the size of a ball in the middle of the whole stage, and of the plain 7 x 7
        let size = |g: &Geo| {
            let (x, y, _) = g.whole();
            let view = g.view((x, y, 1.0), (0.0, 0.0));
            view.px_per_unit(x, 0.5 * g.depth(), Geo::BALL_R)
        };
        Film {
            cues,
            geo,
            beat,
            tracks: tracks(cues, geo),
            needs,
            named: (cues.acts.iter().filter(special))
                .map(|a| (a.t_one - 3.0 * beat, a.t_one + NAMED * beat))
                .chain(cues.ko().map(|o| (o.t, f64::INFINITY)))
                .collect(),
            lit,
            close: (AS_BIG * size(&Geo::new(7)) / size(geo)).max(CLOSE),
        }
    }

    /// When the last bar starts, over which the line-up comes back.
    fn last_bar(&self) -> f64 {
        (f64::from(self.cues.clock.bars) - 1.0) * self.cues.clock.bar
    }

    /// The body of `n` at `t`, and the lowest row its foot may stand on.
    fn body(&self, n: &Need, t: f64) -> (Body, f64) {
        match n.what {
            Subject::Square(q) => (Body::square(self.geo, q), FOOT + 20.0),
            Subject::Fighter(f) => {
                let body = Body::ball(self.tracks[f].at(t));
                match self.cues.out(f) {
                    // (in the crowd's hands)
                    Some(o) if t >= o.lands - 1e-6 => (Body { r: HANDS, ..body }, LOW_FOOT),
                    Some(o) if t > o.t => (body, LOW_FOOT),
                    _ => (body, FOOT),
                }
            }
        }
    }

    /// Whether a name stands on the wall or before it at any time between `t.0` and `t.1`.
    fn named(&self, t: (f64, f64)) -> bool {
        self.named.iter().any(|n| n.0 < t.1 && n.1 > t.0)
    }

    /// Everything that must be in the picture between `seen.0` and `seen.1`, wherever it goes; and whoever is knocked out,
    /// between `outs.0` and `outs.1`.
    fn must(&self, seen: (f64, f64), outs: (f64, f64)) -> Vec<(Body, f64)> {
        let mut all: Vec<(Body, f64)> = Vec::new();
        for n in &self.needs {
            let (from, until) = if n.why == Why::Out { outs } else { seen };
            let (a, b) = (n.t.0.max(from), n.t.1.min(until));
            if a > b {
                continue;
            }
            let steps = ((b - a) / (0.25 * self.beat)).ceil().max(1.0) as i32;
            for k in 0..=steps {
                let body = self.body(n, lerp(a, b, f64::from(k) / f64::from(steps)));
                if !all.contains(&body) {
                    all.push(body);
                }
            }
        }
        all
    }

    /// What a view held from `held.0` to `held.1` is to do that shows all that must be seen between `seen.0` and `seen.1`, and
    /// whoever is knocked out between `outs.0` and `outs.1`; `z` at the closest.
    fn wish(&self, held: (f64, f64), seen: (f64, f64), outs: (f64, f64), z: f64) -> Wish {
        let whole = self.must(seen, outs);
        // everybody else who stands there, as it comes and as it goes
        let mut rather: Vec<(Body, (f64, f64))> = Vec::new();
        for (f, track) in self.tracks.iter().enumerate() {
            for t in [held.0, 0.5 * (held.0 + held.1), held.1] {
                let body = Body::ball(track.at(t));
                let new = !whole.iter().any(|w| w.0 == body) && !rather.iter().any(|r| r.0 == body);
                if new && self.cues.out(f).is_none_or(|o| t < o.t) {
                    rather.push((body, FIGHTER));
                }
            }
        }
        let lit = self.lit.iter().filter(|l| (held.0..=held.1).contains(&l.0));
        for q in lit.map(|l| Body::square(self.geo, l.1)) {
            if !rather.iter().any(|r| r.0 == q) {
                rather.push((q, SQUARE));
            }
        }
        let named = self.named(held);
        let about = (!whole.is_empty()).then(|| {
            let across = |b: &Body| b.x;
            let p = (
                middle(whole.iter().map(|w| across(&w.0))),
                middle(whole.iter().map(|w| w.0.y)),
            );
            let w = Shot::whole(self.geo);
            let home = self
                .geo
                .view((w.x, w.y, w.z), (0.0, 0.0))
                .to_screen(p.0, p.1, Geo::BALL_R);
            let on = (lerp(home.0, PLAY.0, LEAN), lerp(home.1, PLAY.1, LEAN));
            ((p.0, p.1, Geo::BALL_R), on)
        });
        Wish {
            wall: (WALL_SHOWN, if named { NO_NAME } else { NO_WALL }),
            z,
            least: 1.0,
            further: if whole.is_empty() { 0.0 } else { FURTHER },
            about,
            aside: None,
            whole,
            rather,
        }
    }

    /// What it costs to go from view `p` to view `q` in the gap `g`: that it moves, how fast, and what it loses on the way;
    /// and from when until when it goes best.
    fn glide(&self, p: &(Shot, Lens), q: &(Shot, Lens), g: &Gap) -> (f64, (f64, f64)) {
        let until = g.lands.map_or(g.to, |l| l.1.max(g.to));
        let wall = self.geo.wall();
        let foot = |v: &(Shot, Lens)| v.1.at(wall.y - v.0.y, wall.h0).1;
        let feet = (foot(p), foot(q));
        let price = |way: (f64, f64)| {
            let mut cost = 0.0;
            if p.0 != q.0 {
                let pace = fastest(self.geo, p.0, q.0, way.1 - way.0);
                cost += MOVE + PACE * pace;
                if pace > FASTEST {
                    cost += TOO_FAST * pace / FASTEST;
                }
            }
            // (each point goes straight over the screen from where one view has it to where the other has it)
            for k in 0..=LOOKS {
                let t = lerp(g.from, until, f64::from(k) / f64::from(LOOKS));
                let u = ((t - way.0) / (way.1 - way.0)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                if lerp(feet.0, feet.1, e) < TOP_BAR + WALL_SHOWN - 0.5 && self.named((t, t)) {
                    cost += NAME_LOST;
                }
                for n in self.needs.iter().filter(|n| n.t.0 <= t && t <= n.t.1) {
                    let (b, foot) = self.body(n, t);
                    let seen = |(shot, lens): &(Shot, Lens)| {
                        let s = lens.stood(&b, shot.y);
                        (s.px * (b.x - shot.x), s.px * s.whole, s.top, s.foot)
                    };
                    let (a, z) = (seen(p), seen(q));
                    let on = lerp(a.0, z.0, e).abs() <= lerp(a.1, z.1, e);
                    let between = lerp(a.2, z.2, e) >= TOP_BAR && lerp(a.3, z.3, e) <= foot + 2.0;
                    if !on || !between {
                        cost += n.why.price();
                    }
                }
            }
            (cost, way)
        };
        let ways = [Some((g.from, g.to)), g.lands.filter(|_| p.0 != q.0)];
        let ways = ways.into_iter().flatten().map(price);
        ways.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, (g.from, g.to)))
    }

    /// The gaps between the turns' hits, bar by bar: before each, and after the last one.
    fn gaps(&self) -> Vec<Gap> {
        let clock = &self.cues.clock;
        let last = self.cues.acts.last().map_or(0.0, |a| a.t_one);
        let turns = (clock.beat_of(last) / 4.0 - 0.5).ceil().max(0.0) as u32;
        let (bar, beat, last_bar) = (clock.bar, self.beat, self.last_bar());
        let mut before = bar;
        let mut gaps = Vec::new();
        // (what is played as the line-up comes back is behind it)
        for hit in (1..turns).map(|n| clock.t_hit(n)).filter(|&t| t < last_bar - 1e-6) {
            let (mut from, mut to) = (before + LEAVES * beat, hit - COMES * beat);
            let outs = || (self.cues.outs.iter()).filter(|o| o.t > before - 1.5 * beat && o.lands < hit - 0.5 * beat);
            let last = outs().map(|o| o.lands).fold(f64::NEG_INFINITY, f64::max);
            let mut lands = None;
            if last.is_finite() {
                let first = outs().map(|o| o.t).fold(f64::INFINITY, f64::min);
                from = (first.max(before) + WITH_IT * beat).min(from);
                to = (last + THERE * beat).max(from + GLIDE * beat).min(to);
                lands = Some((last + SEEN * beat, hit - 0.5 * COMES * beat));
            }
            gaps.push(Gap { from, to, lands });
            before = hit;
        }
        if let Some(o) = self.cues.ko().filter(|o| o.lands + beat < last_bar) {
            // with the last one into the crowd, and then on to the winners
            let to = o.lands + 0.4 * beat;
            gaps.push(Gap {
                from: o.t.max(before) + WITH_IT * beat,
                to,
                lands: None,
            });
            let (from, close) = (to + 0.4 * beat, ((o.t / bar + 1e-9).floor() + 1.0) * bar);
            gaps.push(Gap {
                from,
                to: close.max(from + 1.6 * beat),
                lands: None,
            });
        } else {
            let from = self.needs.iter().map(|n| n.t.1).fold(before, f64::max).min(last_bar);
            gaps.push(Gap {
                from,
                to: from + 3.0 * beat,
                lands: None,
            });
        }
        gaps
    }

    /// The cheapest way through the turns between the gaps: each view, and from when until when the camera glides there.
    fn turns(&self, gaps: &[Gap]) -> Vec<(Shot, (f64, f64))> {
        /// A view that stays for some turns, with the cheapest way there.
        struct Take {
            view: (Shot, Lens),
            way: (f64, f64),
            cost: f64,
            before: Option<usize>,
        }
        let n = gaps.len() - 1;
        let whole = Shot::whole(self.geo);
        let seen = |s: Shot| (s, Lens::new(self.geo, s.z));
        let mut takes = vec![Take {
            view: seen(whole),
            way: (0.0, 0.0),
            cost: 0.0,
            before: None,
        }];
        // the takes that end just before each turn
        let mut ends: Vec<Vec<usize>> = vec![vec![0]];
        for last in 0..n {
            let mut here = Vec::new();
            for first in (last + 1).saturating_sub(STAYS)..=last {
                let held = (gaps[first].to, gaps[last + 1].from);
                let round = (gaps[first].from, gaps[last + 1].to);
                let z = self.close * if gaps[first].lands.is_some() { PUSH_IN } else { 1.0 };
                let wish = self.wish(held, held, held, z);
                let mut views = vec![(wish.price(self.geo, whole), whole)];
                // the best one for the turns themselves, one that has whoever is knocked out before and after them in view too, and
                // one that has everything there; moved aside or a little further off than the whole stage where it must be
                let best = |wish: Wish| {
                    let beside = |w: Wish| {
                        let (z, least) = (1.0, FAR);
                        best_view(self.geo, &Wish { z, least, ..w })
                    };
                    best_view(self.geo, &wish).or_else(|| beside(wish))
                };
                let view = |seen: (f64, f64), outs: (f64, f64)| best(self.wish(held, seen, outs, z));
                let (before, after) = (gaps[first].lands.is_some(), gaps[last + 1].lands.is_some());
                let more = [
                    view(held, held),
                    before.then(|| view(held, (round.0, held.1))).flatten(),
                    after.then(|| view(held, (held.0, round.1))).flatten(),
                    (before && after).then(|| view(held, round)).flatten(),
                    view(round, round),
                    // (the wall behind a name that stands as it comes or goes)
                    (self.named(round) && !self.named(held))
                        .then(|| {
                            let wall = (WALL_SHOWN, NO_NAME);
                            best(Wish {
                                wall,
                                ..self.wish(held, held, held, z)
                            })
                        })
                        .flatten(),
                ];
                for (_, shot) in more.into_iter().flatten() {
                    if !views.iter().any(|v| v.1 == shot) {
                        views.push((wish.price(self.geo, shot), shot));
                    }
                }
                for (price, shot) in views {
                    let view = seen(shot);
                    let from = |&p: &usize| {
                        let (cost, way) = self.glide(&takes[p].view, &view, &gaps[first]);
                        (takes[p].cost + cost, way, p)
                    };
                    let Some((cost, way, before)) = ends[first].iter().map(from).min_by(|a, b| a.0.total_cmp(&b.0))
                    else {
                        continue;
                    };
                    here.push(Take {
                        view,
                        way,
                        cost: cost + price * (last - first + 1) as f64,
                        before: Some(before),
                    });
                }
            }
            ends.push((takes.len()..takes.len() + here.len()).collect());
            takes.extend(here);
        }
        let mut at = (ends[n].iter().copied()).min_by(|&a, &b| takes[a].cost.total_cmp(&takes[b].cost));
        let mut out = Vec::new();
        while let Some(take) = at.map(|i| &takes[i]).filter(|t| t.before.is_some()) {
            out.push((take.view.0, take.way));
            at = take.before;
        }
        out.reverse();
        out
    }

    /// The floor points the winners stand on at the end.
    fn standing(&self) -> Vec<(f64, f64)> {
        let won = |f: &usize| self.cues.winner == Some(self.cues.fighters[*f].side) && self.cues.out(*f).is_none();
        let all = (0..self.tracks.len()).filter(won).map(|f| self.tracks[f].end());
        all.map(|p| (p.0, p.1)).collect()
    }

    /// The close-up on the winners standing at `at`: each of them whole and big, a place for their plate, and their name on
    /// the LED wall over them. Far from the wall, on a deep stage, it does without that: their name is on the plate.
    fn winners(&self, at: &[(f64, f64)]) -> Shot {
        let without = f64::NEG_INFINITY;
        let away = self.winners_under(at, without);
        // (and the same a little further up or down, for the wall not to end in the sliver)
        let (lens, wall) = (Lens::new(self.geo, away.z), self.geo.wall());
        let ending = |row: f64| Shot {
            y: wall.y - lens.y_at(row, wall.h0),
            ..away
        };
        let least = SLIVER.1 - TOP_BAR - WALL_SHOWN;
        let near = [(away, without), (ending(SLIVER.0), without), (ending(SLIVER.1), least)];
        let with = NAME_WALL.map(|more| (self.winners_under(at, more), more));
        let priced = |(s, more): (Shot, f64)| (self.winners_price(s, at, more), s);
        let ways = with.into_iter().chain(near).map(priced);
        ways.min_by(|a, b| a.0.total_cmp(&b.0)).map_or(away, |best| best.1)
    }

    /// What the view `s` of the winners standing at `at` costs, their plate `more` pixels under the LED wall's strip: a
    /// whole zoom further off than the closest is 1.
    fn winners_price(&self, s: Shot, at: &[(f64, f64)], more: f64) -> f64 {
        let (lens, wall) = (Lens::new(self.geo, s.z), self.geo.wall());
        let foot = lens.at(wall.y - s.y, wall.h0).1;
        let name = if foot <= SLIVER.0 {
            NAMELESS
        } else if foot < SLIVER.1 {
            TINY
        } else {
            (NAME_FOOT - foot).max(0.0) * NAME_ROW
        };
        let free = |b: Stood| b.top >= f64::from(SAFE.1) && b.foot <= FOOT;
        let whole = whole_winners(at).all(|b| free(lens.stood(&b, s.y)));
        let plate = plate_fits(self.geo, s, at, more);
        Z_WIN - s.z + name + if whole { 0.0 } else { CUT_WINNER } + if plate { 0.0 } else { NO_PLATE }
    }

    /// The same with `more` pixels of the LED wall than its strip (minus infinity: with none of it): over the plate, or,
    /// where that brings them clearly closer, at the foot of the free part of the picture with the plate above them.
    fn winners_under(&self, at: &[(f64, f64)], more: f64) -> Shot {
        let mid = (middle(at.iter().map(|p| p.0)), middle(at.iter().map(|p| p.1)));
        let close = |z: f64, foot: f64, row: f64| {
            let wish = Wish {
                whole: whole_winners(at).map(|b| (b, foot)).collect(),
                rather: Vec::new(),
                wall: (WALL_SHOWN + more, if more.is_finite() { f64::INFINITY } else { 0.0 }),
                z,
                least: 1.0,
                further: 40.0 * FURTHER,
                about: Some(((mid.0, mid.1, Geo::BALL_R), (HALF, row))),
                aside: Some(mid.0),
            };
            best_view(self.geo, &wish).map(|b| b.1)
        };
        let big = |s: &Shot| s.z >= Z_WIN_LEAST - 1e-9;
        let mut best = close(
            Z_WIN,
            OVER_PLATE,
            0.5 * (TOP_BAR + WALL_SHOWN + more.max(0.0) + OVER_PLATE) + 10.0,
        );
        if let Some(over) = best.filter(|b| b.z >= 0.9 * Z_WIN) {
            return over;
        }
        let mut foot = FOOT;
        while foot <= LOW_FOOT {
            let mut shot = close(Z_WIN, foot, foot - 60.0);
            let mut less = shot;
            while let Some(s) = less.filter(big) {
                if plate_fits(self.geo, s, at, more) {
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
        best.unwrap_or_else(|| Shot::whole(self.geo))
    }

    /// Where the camera has drifted back to from the winners' view `close` after `long` seconds: they stay where they are
    /// on the screen, and more of the stage comes in round them.
    fn back(&self, close: Shot, at: &[(f64, f64)], long: f64) -> Shot {
        let z = (close.z * (1.0 - (BACK_A_SECOND * long).min(BACK_MOST))).max(1.0);
        let y = middle(at.iter().map(|p| p.1));
        let (near, far) = (Lens::new(self.geo, close.z), Lens::new(self.geo, z));
        let row = near.at(y - close.y, Geo::BALL_R).1;
        let to = Shot {
            y: y - far.y_at(row, Geo::BALL_R),
            z,
            ..close
        };
        // (no further than the LED wall's top stays behind the top bar)
        let wall = self.geo.wall();
        let top = far.at(wall.y - to.y, wall.h1).1;
        if top <= TOP_BAR + 3.0 { to } else { close }
    }
}

/// How much more of the LED wall than its strip the winners' close-up shows for their name, most liked first, screen
/// pixels: less than the strip does too, for the top bar has gone by then and the name stands where it was.
const NAME_WALL: [f64; 8] = [50.0, 42.0, 34.0, 26.0, 18.0, 8.0, -2.0, -12.0];
/// Where the LED wall doesn't end over the winners, screen rows: words on it would be tiny there.
const SLIVER: (f64, f64) = (104.0, 170.0);
/// What the winners' view costs ([`Film::winners_price`]): no name on the wall, a tiny one, and each row that the wall ends
/// over the one that leaves room enough; a winner who isn't whole over the phone app's words; no place for the plate.
const NAMELESS: f64 = 0.55;
const TINY: f64 = 0.9;
const NAME_FOOT: f64 = 232.0;
const NAME_ROW: f64 = 0.002;
const CUT_WINNER: f64 = 1.0;
const NO_PLATE: f64 = 0.7;

/// Every winner standing at `at` as it must be whole: on the boards, and at the top of a hop.
fn whole_winners(at: &[(f64, f64)]) -> impl Iterator<Item = Body> + '_ {
    at.iter().flat_map(|&(x, y)| {
        let stands = Body::ball((x, y, Geo::BALL_R));
        let hops = Body {
            h: Geo::BALL_R + HOP.0,
            ring: false,
            ..stands
        };
        [stands, hops]
    })
}

/// Whether the winners' plate has a place through the view `s`, under the LED wall's words and over the app's, clear of
/// every winner standing at `at`.
fn plate_fits(geo: &Geo, s: Shot, at: &[(f64, f64)], more: f64) -> bool {
    let lens = Lens::new(geo, s.z);
    let stood = whole_winners(at).map(|b| lens.stood(&b, s.y));
    let mut rows: Vec<(f64, f64)> = stood.map(|b| (b.top - 5.0, b.foot + 22.0)).collect();
    rows.push((FOOT - 4.0, FOOT));
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut from = TOP_BAR + (WALL_SHOWN + more).max(0.0) + 4.0;
    rows.iter().any(|&(top, foot)| {
        let fits = top - from >= PLATE_H;
        from = from.max(foot);
        fits
    })
}

/// Halfway between the least and the most of `v`.
fn middle(v: impl Iterator<Item = f64>) -> f64 {
    let (a, b) = v.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
    0.5 * (a + b)
}

/// How far the fastest point of the stage on the screen goes in a thirtieth of a second in a glide from `p` to `q` over
/// `len` seconds.
fn fastest(geo: &Geo, p: Shot, q: Shot, len: f64) -> f64 {
    let view = |s: Shot| geo.view((s.x, s.y, s.z), (0.0, 0.0));
    let (p, q) = (view(p), view(q));
    let seen = |at: (f64, f64)| (0.0..=W as f64).contains(&at.0) && (TOP_BAR..=BOTTOM).contains(&at.1);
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
    let (w, d) = (geo.side() / 4.0, geo.depth() / 4.0);
    let far = (0..25)
        .map(|k| (f64::from(k % 5) * w, f64::from(k / 5) * d))
        .map(|(x, y)| swiftest((p.to_screen(x, y, 0.0), q.to_screen(x, y, 0.0))))
        .fold(0.0, f64::max);
    far / (len * 30.0)
}

/// The camera's keys over the whole fight `cues` play on the stage `geo`.
pub fn cam_plan(cues: &Cues, geo: &Geo) -> Vec<CamKey> {
    let film = Film::new(cues, geo);
    let whole = Shot::whole(geo);
    let gaps = film.gaps();
    let mut keys = vec![CamKey::stop(0.0, whole)];
    // the camera leaves the view it has at `from` and is at `shot` at `to`
    let go = |keys: &mut Vec<CamKey>, from: f64, to: f64, shot: Shot| {
        let Some(&at) = keys.last() else { return };
        if (at.x, at.y, at.z) != (shot.x, shot.y, shot.z) {
            keys.push(CamKey {
                t: from,
                flows: false,
                ..at
            });
            keys.push(CamKey::stop(to, shot));
        }
    };
    for (shot, (from, to)) in film.turns(&gaps) {
        go(&mut keys, from, to, shot);
    }
    let (beat, last_bar) = (film.beat, film.last_bar());
    // how long it takes from `p` to `q` at the least
    let takes = |p: &CamKey, q: Shot| {
        let p = Shot { x: p.x, y: p.y, z: p.z };
        fastest(geo, p, q, 1.0) / TO_WINNERS
    };
    if let (Some(end), Some(&at)) = (gaps.last(), keys.last()) {
        let winners = film.standing();
        if winners.is_empty() || end.from >= last_bar {
            go(&mut keys, end.from, end.to, whole);
        } else {
            let close = film.winners(&winners);
            let latest = last_bar - LOOK * beat;
            let to = (end.from + takes(&at, close).min(LONGEST)).min(latest).max(end.to);
            // (with no time to look at them it stays where it is)
            if to <= latest + 1e-6 {
                go(&mut keys, end.from, to, close);
                if let Some(k) = keys.last_mut() {
                    k.flows = true;
                }
                keys.push(CamKey::stop(last_bar, film.back(close, &winners, last_bar - to)));
            }
        }
    }
    // behind the line-up card, and there before the video ends, for the loop
    let long = keys.last().map_or(0.0, |k| takes(k, whole));
    let to = last_bar + long.clamp(2.5 * beat, 3.5 * beat);
    go(&mut keys, last_bar, to, whole);
    keys.dedup_by(|b, a| b.t <= a.t);
    keys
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

/// How the picture shakes: a little as a hit lands, more as one knocks somebody out and as a special strikes; still
/// otherwise, and over the last bar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shakes {
    /// Each one's time, how far it goes (screen pixels) and how long it lasts (seconds).
    all: Vec<(f64, f64, f64)>,
}

/// A hit's shake, and a knock-out's or a special's: how far, screen pixels, and how long, seconds.
const SHAKE: (f64, f64) = (3.0, 0.25);
const SHAKE_HARD: (f64, f64) = (5.0, 0.35);
/// ...and a special's that strikes nobody.
const SHAKE_MISS: (f64, f64) = (2.2, 0.28);

impl Shakes {
    /// The shakes of the fight `cues` play.
    pub fn new(cues: &Cues) -> Shakes {
        let last = (f64::from(cues.clock.bars) - 1.0) * cues.clock.bar;
        let hard = |t: f64| (t, SHAKE_HARD.0, SHAKE_HARD.1);
        let mut all: Vec<(f64, f64, f64)> = cues.outs.iter().map(|o| hard(o.t)).collect();
        for act in &cues.acts {
            let special = matches!(act.plays, Plays::Special { .. });
            match first_hit(act) {
                Some(t) if special => all.push(hard(t)),
                // it strikes at nobody: its weight still comes down
                None if special => all.push((act.t_one, SHAKE_MISS.0, SHAKE_MISS.1)),
                _ => {}
            }
            let hits = act.does.iter().filter(|d| struck(d).is_some());
            all.extend(hits.map(|d| (d.t, SHAKE.0, SHAKE.1)));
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

/// When the first hit of `act` lands on somebody.
fn first_hit(act: &Act) -> Option<f64> {
    let hits = act.does.iter().filter(|d| struck(d).is_some());
    hits.map(|d| d.t).min_by(f64::total_cmp)
}

/// The picture's time at the music's time `t`: the same, but for the hit stop at every knock-out and every LV3 or LOW
/// special's first hit, where the picture holds for a sixteenth note and catches up over the next.
pub fn picture_time(cues: &Cues, t: f64) -> f64 {
    let s = cues.clock.bar / 16.0;
    let big = |a: &&Act| {
        matches!(
            a.plays,
            Plays::Special {
                slot: Slot::Lv3 | Slot::Low,
                ..
            }
        )
    };
    let stops = (cues.outs.iter().map(|o| o.t)).chain(cues.acts.iter().filter(big).filter_map(first_hit));
    let behind = stops.map(|h| (t - h).min(2.0 * s - (t - h))).fold(0.0, f64::max);
    t - behind
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use bf_dive::clock::{Clock, KO_WINDOW, VIDEO};
    use bf_dive::kit::KITS;
    use bf_dive::lineup::{Kind as MatchKind, Start};
    use bf_dive::play::run;
    use bf_dive::record::{How, Match, What};
    use bf_dive::setup::{Pick, Setup};
    use bf_dive::stage::READY;

    use super::super::cue::{Exit, Extras, Jump, Step};
    use super::super::geo::tests::own;
    use super::*;

    /// What the picture plays of `m`, as far as the camera asks: the steps, the hits with their ways, the knock-outs.
    /// (Until [`super::super::director`] is here, which does it properly.)
    fn direct(m: &Match, geo: &Geo) -> Cues {
        let clock = m.clock;
        let mut here: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
        let mut cues = Cues {
            clock,
            fighters: m.fighters.clone(),
            acts: Vec::new(),
            extras: Extras::default(),
            outs: Vec::new(),
            winner: m.winner,
            late: Vec::new(),
        };
        for turn in &m.turns {
            let (me, one) = (turn.who, turn.hit());
            let log: Vec<_> = m.log.iter().filter(|e| e.sn == turn.sn).collect();
            let strike = log.iter().find_map(|e| match e.what {
                What::Strike { slot, .. } => Some(slot),
                _ => None,
            });
            let mut act = Act {
                sn: turn.sn,
                who: me,
                t_start: clock.at(turn.start()),
                t_one: clock.at(one),
                plays: match strike {
                    None => Plays::Nothing,
                    Some(Slot::Ability) => Plays::Ability,
                    Some(slot) => Plays::Special { slot, of: None },
                },
                steps: Vec::new(),
                does: Vec::new(),
                face: None,
            };
            let hit = |t: f64, who: usize, path: Vec<Sq>| Deed {
                t,
                struck: t,
                what: Did::Hit { who, path, wall: false },
            };
            for e in &log {
                let t = clock.at(e.beat);
                match e.what {
                    What::Move { who, to, how } if who == me && how == How::Step && e.beat < one => {
                        act.steps.push(Step {
                            t: (t - 0.4 * clock.beat(), t),
                            to,
                        });
                        here[who] = to;
                    }
                    What::Move { who, to, .. } if to != here[who] => {
                        act.does.push(hit(t, who, vec![here[who], to]));
                        here[who] = to;
                    }
                    What::Hurt { who, by, .. } if by == Some(me) && who != me => {
                        act.does.push(hit(t, who, vec![here[who]]));
                    }
                    What::Out { who, by } => {
                        let from = (f64::from(here[who].c), f64::from(here[who].r));
                        let to = off_the_stage(geo, from, &cues.extras.jumps);
                        let lands = t + 1.5 * clock.beat();
                        cues.extras.jumps.push(Jump {
                            who,
                            t: (t + 0.12 * clock.beat(), lands),
                            from,
                            to,
                            lift: 1.2,
                            turns: 1.0,
                            h: (0.0, -27.0),
                        });
                        cues.outs.push(Exit { who, by, t, lands });
                    }
                    _ => {}
                }
            }
            if act.plays != Plays::Nothing || !act.steps.is_empty() {
                cues.acts.push(act);
            }
        }
        cues
    }

    /// The nearest place in the crowd to square `q` where nobody lies yet, rather not in front of the stage.
    fn off_the_stage(geo: &Geo, q: (f64, f64), lie: &[Jump]) -> (f64, f64) {
        let (w, h) = (i32::from(geo.cols), i32::from(geo.rows));
        let round = (0..=h).flat_map(|r| (-1..=w).map(move |c| (c, r)));
        let free = round.filter(|&(c, r)| !geo.on(c, r) && (r < h || (0..w).contains(&c)));
        let places = free.map(|(c, r)| {
            let aside = if c < 0 {
                -0.35
            } else {
                0.35 * f64::from(u8::from(c >= w))
            };
            let to = (f64::from(c) + aside, f64::from(r) + if r >= h { 0.35 } else { 0.1 });
            let far = |p: (f64, f64)| dmath::hypot(p.0 - to.0, p.1 - to.1);
            let taken = lie.iter().any(|j| far(j.to) < 1.2);
            (
                far(q) + if taken { 4.0 } else { 0.0 } + if r >= h { 1.2 } else { 0.0 },
                to,
            )
        });
        places.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
    }

    /// A fight, with its stage and its camera.
    struct Filmed {
        name: String,
        geo: Geo,
        cues: Cues,
        keys: Vec<CamKey>,
    }

    impl Filmed {
        fn at(&self, t: f64) -> (Shot, Lens) {
            let (x, y, z) = cam_at(&self.keys, t);
            (Shot { x, y, z }, Lens::new(&self.geo, z))
        }

        fn last_bar(&self) -> f64 {
            (f64::from(self.cues.clock.bars) - 1.0) * self.cues.clock.bar
        }
    }

    /// Fights of every kind, on every ready stage, the plain one and one's own at the limits, at slow, usual and fast tempos.
    fn fights() -> &'static [Filmed] {
        static ALL: OnceLock<Vec<Filmed>> = OnceLock::new();
        ALL.get_or_init(|| {
            let kinds = [
                (MatchKind::Duel, vec![1, 1]),
                (MatchKind::Teams, vec![2, 2]),
                (MatchKind::FreeForAll, vec![1; 4]),
                (MatchKind::Teams, vec![4, 4]),
                (MatchKind::FreeForAll, vec![1; 6]),
                (MatchKind::Teams, vec![3, 3]),
            ];
            let stages: Vec<Pick> = (READY.iter().map(|r| Pick::Ready(r.key)))
                .chain(own().into_iter().map(Pick::Own))
                .chain([Pick::Plain])
                .collect();
            let mut out = Vec::new();
            let mut next = 0usize;
            for (i, stage) in stages.iter().enumerate() {
                let slow = if i % 2 == 0 { 94.0 } else { 80.0 };
                for (j, bpm) in [118.0, 173.0, slow].into_iter().enumerate() {
                    let (kind, sides) = &kinds[(i + 2 * j) % kinds.len()];
                    let names: Vec<Vec<String>> = (sides.iter())
                        .map(|&n| {
                            let kits = (0..n).map(|k| KITS[(next + 7 * k) % KITS.len()].key.to_string());
                            let kits = kits.collect();
                            next += 5;
                            kits
                        })
                        .collect();
                    let clock = Clock::of_tempo(bpm);
                    let start = Start::usual(*kind);
                    let set = Setup::new(*kind, &names, stage.clone(), start, None, clock, 40 + i as u64);
                    let m = run(&set.unwrap());
                    let geo = Geo::of(&m.stage);
                    let cues = direct(&m, &geo);
                    out.push(Filmed {
                        name: format!("{names:?} on {} at {bpm}", stage.word()),
                        keys: cam_plan(&cues, &geo),
                        cues,
                        geo,
                    });
                }
            }
            out
        })
    }

    /// Fails with every broken case counted and the first few told.
    fn none_of(what: &str, bad: &[String], of: usize) {
        let first: Vec<&str> = bad.iter().take(12).map(String::as_str).collect();
        assert!(
            bad.is_empty(),
            "{what}: {} of {of}, as\n{}",
            bad.len(),
            first.join("\n")
        );
    }

    /// Whether `b` is whole in the picture under the top bar and over row `foot`, a pixel or two aside.
    fn shows(view: &(Shot, Lens), b: &Body, foot: f64) -> bool {
        let s = view.1.stood(b, view.0.y);
        (b.x - view.0.x).abs() <= s.whole + 1.0 / s.px && s.top >= TOP_BAR - 1.0 && s.foot <= foot + 2.0
    }

    #[test]
    fn the_lens_is_the_cameras() {
        for (_, geo) in READY.map(|r| (r.key, Geo::of(&r.map()))) {
            for z in [1.0, 1.3, 2.0] {
                let lens = Lens::new(&geo, z);
                let cy = 0.4 * geo.depth();
                let view = geo.view((120.0, cy, z), (0.0, 0.0));
                let front = (geo.depth() + 300.0, Geo::FIELD_H);
                for (y, h) in [(0.0, 0.0), (geo.depth(), 42.0), front, (-14.0, 250.0)] {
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
    fn the_mover_and_whom_it_hits_are_in_the_picture() {
        let (mut all, mut bad) = (0, Vec::new());
        for f in fights() {
            let tracks = tracks(&f.cues, &f.geo);
            for a in f.cues.acts.iter().filter(|a| a.t_one < f.last_bar()) {
                let hits = a.does.iter().filter_map(|d| Some((d.t, struck(d)?)));
                let hits = hits.flat_map(|(t, v)| [(t, a.who), (t, v)]);
                for (t, who) in hits.chain([(a.t_start, a.who), (a.t_one, a.who)]) {
                    if f.cues.out(who).is_some_and(|o| t > o.t) {
                        continue;
                    }
                    all += 1;
                    let b = Body::ball(tracks[who].at(t));
                    if !shows(&f.at(t), &b, FOOT) {
                        bad.push(format!("{} at {t:.2}: {who} {b:.0?}, {:.2?}", f.name, f.at(t).0));
                    }
                }
            }
        }
        none_of("not in the picture", &bad, all);
        assert!(all > 3000, "{all}");
    }

    #[test]
    fn whoever_is_knocked_out_lands_in_the_picture() {
        let (mut all, mut bad) = (0, Vec::new());
        for f in fights() {
            let tracks = tracks(&f.cues, &f.geo);
            for o in f.cues.outs.iter().filter(|o| o.lands < f.last_bar()) {
                all += 1;
                let b = Body::ball(tracks[o.who].at(o.lands));
                let view = f.at(o.lands);
                if !shows(&view, &b, LOW_FOOT) {
                    let s = view.1.stood(&b, view.0.y);
                    let over = ((b.x - view.0.x).abs() - s.whole) * s.px;
                    bad.push(format!(
                        "{} at {:.2}: {} at {:.0?}, {over:.0} px over the side, rows {:.0} to {:.0}, {:.2?}",
                        f.name,
                        o.lands,
                        o.who,
                        (b.x, b.y),
                        s.top,
                        s.foot,
                        view.0
                    ));
                }
            }
        }
        // (two at once off both sides of a stage as wide as the picture can't both be in it)
        assert!(
            all > 60 && 12 * bad.len() <= all,
            "{} of {all}:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    /// Nothing on the screen moves faster than the limit but as the camera closes in on the winners and, behind the line-up
    /// card, goes back from them; one glide is over before the next begins, and the video ends as it starts.
    #[test]
    fn the_camera_is_calm() {
        let (mut glides, mut turns, mut bad) = (0, 0, Vec::new());
        for f in fights() {
            let ko = f.cues.ko().map_or(f64::INFINITY, |o| o.lands);
            let end = ko.min(f.last_bar());
            let moves: Vec<_> = f
                .keys
                .windows(2)
                .filter(|w| (w[0].x, w[0].y, w[0].z) != (w[1].x, w[1].y, w[1].z))
                .collect();
            for w in &moves {
                let [p, q] = [w[0], w[1]].map(|k| Shot { x: k.x, y: k.y, z: k.z });
                let pace = fastest(&f.geo, p, q, w[1].t - w[0].t);
                let most = match w[0].t {
                    t if t < end => FASTEST,
                    // (a fight that isn't decided in time is never filmed: it may hurry to its winners)
                    t if t < f.last_bar() - 1e-6 && ko <= KO_WINDOW.1 + 1.0 => 15.0,
                    _ => f64::INFINITY,
                };
                if pace > most + 1e-6 {
                    bad.push(format!("{} at {:.2}: {pace:.1} px a frame", f.name, w[0].t));
                }
            }
            let play: Vec<f64> = moves.iter().map(|w| w[0].t).filter(|&t| t < end).collect();
            let soon = play.windows(2).filter(|w| w[1] - w[0] < GLIDE * f.cues.beat());
            bad.extend(soon.map(|w| format!("{}: glides at {:.2} and {:.2}", f.name, w[0], w[1])));
            glides += play.len();
            turns += f.cues.acts.len();
            let whole = Shot::whole(&f.geo);
            for t in [0.0, f.cues.clock.bar, VIDEO - 1.0 / 30.0, VIDEO - 1.0 / 60.0] {
                assert_eq!(f.at(t).0, whole, "{} at {t:.2}", f.name);
            }
        }
        eprintln!("{glides} glides in {turns} turns");
        none_of("not calm", &bad, glides);
        assert!(glides * 4 > turns && glides < turns, "{glides} glides in {turns} turns");
    }

    /// A special's name never stands over the boards: the strip of the LED wall it needs under the top bar is in the picture
    /// from its turn's start until it goes.
    #[test]
    fn names_have_the_wall_behind_them() {
        let (mut all, mut bad) = (0, Vec::new());
        for f in fights() {
            let (beat, wall) = (f.cues.beat(), f.geo.wall());
            let end = f.cues.ko().map_or(f.last_bar(), |o| o.lands.min(f.last_bar()));
            for a in f.cues.acts.iter().filter(|a| matches!(a.plays, Plays::Special { .. })) {
                let (from, until) = (a.t_one - 3.0 * beat, (a.t_one + NAMED * beat).min(end));
                let times = (0..).map(|k| from + f64::from(k) / 15.0).take_while(|&t| t < until);
                let shown = times.map(|t| {
                    let (shot, lens) = f.at(t);
                    lens.at(wall.y - shot.y, wall.h0).1 - TOP_BAR
                });
                let least = shown.fold(f64::INFINITY, f64::min);
                all += 1;
                if least < WALL_SHOWN - 1.0 {
                    bad.push(format!("{} at {:.2}: {least:.0} px of the wall", f.name, a.t_one));
                }
            }
        }
        none_of("names over the boards", &bad, all);
        assert!(all > 300, "{all}");
    }

    /// Nobody looks tiny on the big field: at most hits a ball in its middle is no smaller than on the plain 7 x 7 seen whole.
    #[test]
    fn balls_on_the_big_field_are_as_big_as_on_the_plain_stage() {
        let size = |g: &Geo, s: Shot| {
            let view = g.view((s.x, s.y, s.z), (0.0, 0.0));
            view.px_per_unit(s.x, 0.5 * g.depth(), Geo::BALL_R)
        };
        let plain = Geo::new(7);
        let least = size(&plain, Shot::whole(&plain));
        let field = Geo::of(&bf_dive::stage::ready("field").unwrap().map());
        assert!(
            size(&field, Shot::whole(&field)) < 0.8 * least,
            "seen whole they are tiny"
        );
        let (mut hits, mut big) = (0, 0);
        for f in fights().iter().filter(|f| f.geo == field) {
            for a in f.cues.acts.iter().filter(|a| a.t_one < f.last_bar()) {
                hits += 1;
                big += usize::from(size(&f.geo, f.at(a.t_one).0) >= 0.98 * least);
            }
        }
        assert!(hits > 30 && 3 * big >= 2 * hits, "{big} of {hits}");
    }

    /// One winner is big wherever it stands, in the middle, with a place for its plate.
    #[test]
    fn a_winner_is_seen_up_close() {
        for (key, geo) in READY.map(|r| (r.key, Geo::of(&r.map()))) {
            let film = Film::new(&fights()[0].cues, &geo);
            for (c, r) in geo.squares() {
                let p = geo.tc(f64::from(c), f64::from(r));
                let shot = film.winners(&[p]);
                let view = (shot, Lens::new(&geo, shot.z));
                let front = !geo.on(c, r + 1);
                let foot = if front { FOOT + 45.0 } else { FOOT };
                assert!(
                    shot.z >= Z_WIN_LEAST - 1e-9 && shows(&view, &Body::ball((p.0, p.1, Geo::BALL_R)), foot),
                    "{key}, square {c} {r}: {shot:.2?}"
                );
                assert!(
                    plate_fits(&geo, shot, &[p], 0.0),
                    "{key}, square {c} {r}: no place for the plate"
                );
                assert!((shot.x - p.0).abs() < 1e-9, "in the middle");
            }
        }
    }

    /// Every fight that is decided in time shows its winners up close, from a bar or two after the last knock-out on.
    #[test]
    fn the_camera_closes_in_on_the_winners() {
        let (mut all, mut named) = (0, 0);
        for f in fights() {
            let Some(o) = f.cues.ko().filter(|o| o.t <= KO_WINDOW.1) else {
                continue;
            };
            all += 1;
            let on = f.keys.iter().find(|k| k.flows).expect("a view of the winners");
            assert!(on.z >= Z_WIN_LEAST.min(1.2 * CLOSE), "{}: {on:?}", f.name);
            // the LED wall has room for their name, or none of it is where it could stand
            let foot = f.geo.wall_box(&f.geo.view((on.x, on.y, on.z), (0.0, 0.0))).3;
            let sliver = SLIVER.0 + 1.0..SLIVER.1 - 1.0;
            assert!(!sliver.contains(&foot), "{}: the LED wall ends at {foot:.0}", f.name);
            named += usize::from(foot >= SLIVER.1 - 1.0);
            let after = on.t - o.t;
            assert!(
                (o.lands - o.t..=2.0 * f.cues.clock.bar + 2.0).contains(&after),
                "{}: {after:.1} s",
                f.name
            );
        }
        assert!(all > 20 && 3 * named > 2 * all, "{named} names on the wall of {all}");
    }

    #[test]
    fn the_picture_holds_at_knock_outs_and_the_big_specials() {
        let mut stops = 0;
        for f in fights() {
            let s = f.cues.clock.bar / 16.0;
            let at = |t: f64| picture_time(&f.cues, t);
            let big = |a: &&Act| {
                matches!(
                    a.plays,
                    Plays::Special {
                        slot: Slot::Lv3 | Slot::Low,
                        ..
                    }
                )
            };
            let mut hits: Vec<f64> = f.cues.outs.iter().map(|o| o.t).collect();
            hits.extend(f.cues.acts.iter().filter(big).filter_map(first_hit));
            for &h in &hits {
                assert!((at(h + s) - h).abs() < 0.5 * s + 1e-9, "{}: it holds at {h:.2}", f.name);
                stops += 1;
            }
            let mut was = f64::NEG_INFINITY;
            for t in (0..3660).map(|k| f64::from(k) / 60.0) {
                let tp = at(t);
                assert!(tp >= was - 1e-9 && tp <= t && t - tp <= s + 1e-9);
                if !hits.iter().any(|&h| (h..h + 2.0 * s).contains(&t)) {
                    assert_eq!(tp, t, "{} at {t:.2}: it runs on", f.name);
                }
                was = tp;
            }
        }
        assert!(stops > 100, "{stops}");
    }

    #[test]
    fn shakes_only_when_struck() {
        for f in fights() {
            let shakes = Shakes::new(&f.cues);
            let does = f
                .cues
                .acts
                .iter()
                .flat_map(|a| a.does.iter().map(|d| d.t).chain([a.t_one]));
            let struck: Vec<f64> = does.chain(f.cues.outs.iter().map(|o| o.t)).collect();
            for t in (0..3660).map(|k| f64::from(k) / 60.0) {
                let (x, y) = shakes.shake_at(t);
                assert!(dmath::hypot(x, y) <= SHAKE_HARD.0 + 1.0);
                let still = !struck.iter().any(|&s| t >= s && t < s + SHAKE_HARD.1) || t >= f.last_bar();
                assert!(!still || (x, y) == (0.0, 0.0), "{} at {t}", f.name);
            }
        }
    }
}
