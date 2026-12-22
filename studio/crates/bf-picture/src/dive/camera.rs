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
//! in on the winners (1.4) over the rest of its bar and holds through the victory; over the last bar the camera
//! glides back to the line-up view, the whole stage, so the video loops.
//!
//! Views are in floor points and the game's zoom ([`Geo::view`]), from 1, the whole stage, to 1.4. Every view keeps
//! what it is about whole on the screen, below the top bar, zooming out where it must ([`fit`]), and is held to the
//! stage ([`Geo::kept`]): the LED wall's strip always shows under the top bar with the stage's back edge under it.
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
use super::fighters::Fighters;
use super::geo::Geo;
use super::places::Places;
use super::powers::own_shape;
use crate::boxlook::View;
use crate::config::{H, W, lerp};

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
pub const Z_KO: f64 = 1.4;
/// A special's name is on the LED wall from this long before its one (as [`super::banner`] draws it)...
pub(super) const LED_BEFORE: f64 = 1.2;
/// ...until this long after.
pub(super) const LED_AFTER: f64 = 1.6;
/// How much of the LED wall shows under the top bar, at least (Ruling 40).
pub(super) const WALL_SHOWN: f64 = 30.0;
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

/// Something a view shows whole: a ball's middle (floor point and height) and the room round it, floor units.
type Show = (f64, f64, f64, f64);

/// A fighter standing at floor point `p`, its ring and a little room round it.
fn standing(p: (f64, f64)) -> Show {
    (p.0, p.1, Geo::BALL_R, 1.25 * Geo::BALL_R)
}

/// The hands holding up a fighter caught at floor point `p`.
fn hands(p: (f64, f64)) -> Show {
    (p.0, p.1, Geo::FIELD_H + CATCH_AT.1, HANDS)
}

impl Shot {
    /// The whole stage: the line-up view.
    fn whole(geo: &Geo) -> Shot {
        let (x, y, _) = geo.whole();
        Shot { x, y, z: 1.0 }
    }

    /// Part of the way from the whole stage toward the floor point `p`, at zoom `z`.
    fn toward(geo: &Geo, p: (f64, f64), z: f64) -> Shot {
        let whole = Shot::whole(geo);
        Shot {
            x: lerp(whole.x, p.0, 0.6),
            y: lerp(whole.y, p.1, 0.3),
            z,
        }
    }

    /// The view the picture is drawn through.
    fn seen(self, geo: &Geo) -> View {
        geo.view((self.x, self.y, self.z), (0.0, 0.0))
    }
}

/// The room a view leaves between what it shows and the frame's sides and foot, screen pixels.
const ROOM: f64 = 3.0;
/// The steps a view's zoom comes down by while looking for one that shows all it must ([`fit`]).
const Z_STEP: f64 = 0.02;

/// How far everything in `shows` lies outside the frame below the top bar as `view` has it: past its left side, its
/// right side, and the top bar's foot or the frame's foot (0: inside).
fn outside(view: &View, shows: &[Show]) -> (f64, f64, f64) {
    let mut out = (0.0f64, 0.0f64, 0.0f64);
    for &(x, y, h, r) in shows {
        let (sx, sy) = view.to_screen(x, y, h);
        let rp = r * view.px_per_unit(x, y, h);
        out.0 = out.0.max(ROOM - (sx - rp));
        out.1 = out.1.max(sx + rp - (W as f64 - ROOM));
        out.2 = out.2.max(TOP_BAR - (sy - rp)).max(sy + rp - (H as f64 - ROOM));
    }
    out
}

/// The view nearest `want` (its zoom or less, never under the whole stage; moved across as little as need be) that
/// shows everything in `shows` whole below the top bar, held to the stage ([`Geo::kept`]). The whole stage when none
/// closer does.
fn fit(geo: &Geo, want: Shot, shows: &[Show]) -> Shot {
    let mut z = want.z.clamp(1.0, Z_KO);
    loop {
        let held = |x: f64| {
            let (x, y, z) = geo.kept((x, want.y, z));
            Shot { x, y, z }
        };
        let mut shot = held(want.x);
        for _ in 0..4 {
            let view = shot.seen(geo);
            let (left, right, _) = outside(&view, shows);
            let px = view.px_per_unit(shot.x, shot.y, 0.0);
            shot = held(shot.x + (right - left) / px);
        }
        let (left, right, up) = outside(&shot.seen(geo), shows);
        if z <= 1.0 || left.max(right).max(up) <= 0.05 {
            return shot;
        }
        z = (z - Z_STEP).max(1.0);
    }
}

/// The keys as they are laid, each move starting on the eighth-note grid, with what each must show.
struct Keys {
    keys: Vec<CamKey>,
    shows: Vec<Vec<Show>>,
    eighth: f64,
}

impl Keys {
    fn last(&self) -> Shot {
        let k = self.keys[self.keys.len() - 1];
        Shot { x: k.x, y: k.y, z: k.z }
    }

    /// Arrive at `shot` at `t` (moved onto the grid), gliding from the last key. A time before the last key's is
    /// too late and is left out; the last key's own time takes the new shot.
    fn to(&mut self, t: f64, shot: Shot) {
        self.showing(t, shot, Vec::new());
    }

    /// As [`Keys::to`], the view showing `shows` whole.
    fn showing(&mut self, t: f64, shot: Shot, shows: Vec<Show>) {
        let t = (t / self.eighth - 1e-9).ceil() * self.eighth;
        self.exact(t, shot, shows);
    }

    fn exact(&mut self, t: f64, shot: Shot, shows: Vec<Show>) {
        let key = CamKey {
            t,
            x: shot.x,
            y: shot.y,
            z: shot.z,
        };
        let i = self.keys.len() - 1;
        let last = self.keys[i];
        if t > last.t + 1e-9 {
            self.keys.push(key);
            self.shows.push(shows);
        } else if (t - last.t).abs() <= 1e-9 {
            // the same view held keeps what it shows; a new one shows its own
            if (last.x, last.y, last.z) != (key.x, key.y, key.z) {
                self.shows[i].clear();
            }
            self.shows[i].extend(shows);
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
            self.keys.push(CamKey { t, x, y, z });
            self.shows.push(Vec::new());
        } else {
            self.exact(t, Shot { x, y, z }, Vec::new());
        }
    }

    /// Every view made one that [`fit`]s: each run of keys holding one view shows what its keys were laid to show, and
    /// every diver on its way over an edge from the key before the run to the key after it.
    fn settle(&mut self, m: &Match, geo: &Geo) {
        let fighters = Fighters::new(m, geo);
        let n = self.keys.len();
        let view = |k: &CamKey| (k.x, k.y, k.z);
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j + 1 < n && view(&self.keys[j + 1]) == view(&self.keys[i]) {
                j += 1;
            }
            let from = self.keys[i.saturating_sub(1)].t;
            let until = self.keys.get(j + 1).map_or(self.keys[j].t, |k| k.t);
            let mut shows: Vec<Show> = self.shows[i..=j].concat();
            shows.extend(divers(m, &fighters, from, until));
            let k = self.keys[i];
            let want = Shot { x: k.x, y: k.y, z: k.z };
            let shot = fit(geo, want, &shows);
            for key in &mut self.keys[i..=j] {
                (key.x, key.y, key.z) = (shot.x, shot.y, shot.z);
            }
            i = j + 1;
        }
    }
}

/// Every fighter diving over an edge from `from` until `until` (the music's times), where it is as it goes, read
/// thirty times a second.
fn divers(m: &Match, fighters: &Fighters, from: f64, until: f64) -> Vec<Show> {
    let first = (from * 30.0).ceil() as i64;
    let last = (until * 30.0).floor() as i64;
    (first..=last)
        .map(|i| picture_time(m, i as f64 / 30.0))
        .flat_map(|t| (0..m.fighters.len()).map(move |f| (f, t)))
        .filter(|&(f, t)| fighters.diving(f, t))
        .filter_map(|(f, t)| fighters.ball3(f, t))
        .map(|((x, y, h), r)| (x, y, h, r))
        .collect()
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
    let whole = Shot::whole(geo);
    let places = Places::new(m);
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let mut keys = Keys {
        keys: vec![CamKey {
            t: 0.0,
            x: whole.x,
            y: whole.y,
            z: whole.z,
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
            keys.to(ts, whole);
            continue;
        };
        let Some(at) = places.at(mover, ts + 2.5 * beat).or(places.at(mover, ts)) else {
            keys.to(ts, whole);
            continue;
        };
        let wide = wide(turn);
        let lean = if wide {
            whole
        } else {
            Shot::toward(geo, ball(geo, at), Z_LEAN)
        };
        let mover_box = vec![standing(ball(geo, at))];
        keys.showing(ts, lean, if wide { Vec::new() } else { mover_box.clone() });
        if !wide {
            // the lean holds while the mover walks and winds up, whether its push hits anyone or not
            keys.showing(t1, lean, mover_box);
        }
        let pushed = pushes(turn, &places, geo, at);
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
                    Shot::toward(geo, (mx, my), Z_LEAN + Z_PUNCH)
                };
                keys.hold(hop.start);
                let boxes = hop.framed.iter().map(|&p| standing(p)).collect();
                keys.showing(hop.start + beat / 2.0, aim, boxes);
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
            let spots: Vec<(f64, f64)> = caught.iter().map(|p| catch_spot(m, geo, &places, turn, p)).collect();
            let k = spots.len() as f64;
            let (x, y) = (
                spots.iter().map(|p| p.0).sum::<f64>() / k,
                spots.iter().map(|p| p.1).sum::<f64>() / k,
            );
            let boxes = caught
                .iter()
                .zip(&spots)
                .map(|(p, &at)| if p.hole { standing(at) } else { hands(at) })
                .chain(after.iter().map(|&p| standing(p)))
                .collect();
            let shot = Shot { x, y, z: Z_CATCH };
            keys.showing((o.t.max(done) + beat / 2.0).max(start + beat), shot, boxes);
        } else if let Some((t, s)) = teeter(turn, &places).map(|(t, s)| (t.unwrap_or(keys.last_t()), s)) {
            // a glide of a beat from the grid after the play, then held
            keys.hold(t.max(done));
            let start = keys.last_t();
            let (x, y) = ball(geo, s);
            let close = Shot { x, y, z: Z_TEETER };
            keys.showing(start + beat, close, vec![standing((x, y))]);
            keys.to(start + 2.5 * beat, close);
        } else if !wide {
            keys.to((t1 + 2.0 * beat).max(done + beat), whole);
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
                .map(|(_, s)| ball(geo, s))
                .collect();
            let shot = if winners.is_empty() {
                whole
            } else {
                let k = winners.len() as f64;
                let mx = winners.iter().map(|p| p.0).sum::<f64>() / k;
                let my = winners.iter().map(|p| p.1).sum::<f64>() / k;
                Shot { x: mx, y: my, z: Z_KO }
            };
            // over the rest of the K.O.'s bar, as close as every winner whole below the bar lets it be
            let boxes = winners.iter().map(|&p| standing(p)).collect();
            keys.showing(((t_ko / bar + 1e-9).floor() + 1.0) * bar, shot, boxes);
        }
        _ => {
            if let Some(last) = m.turns.last() {
                keys.hold(last.t_end - 2.0 * beat);
                keys.to(last.t_end, whole);
            }
        }
    }
    // over the last bar, back to the line-up view
    keys.hold((f64::from(m.clock.bars) - 1.0) * bar);
    keys.exact(LOOP_END, whole, Vec::new());
    keys.settle(m, geo);
    keys.keys
}

/// The camera at `t`: `(x, y, z)`, a floor point and the game's zoom, eased between the keys around it (held before the first and after the last).
/// The zoom and the world's offset on the screen glide together, so each floor point slides along very nearly
/// a straight line on the screen.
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
    let e = u * u * (3.0 - 2.0 * u);
    if e <= 0.0 {
        return (a.x, a.y, a.z);
    }
    // the zoom and the world's place on the screen glide together, so every world point moves in a line
    let z = lerp(a.z, b.z, e);
    (lerp(a.x * a.z, b.x * b.z, e) / z, lerp(a.y * a.z, b.y * b.z, e) / z, z)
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
    use super::super::tests::matches;
    use super::*;

    /// The camera of `m`.
    fn plan(m: &Match) -> Vec<CamKey> {
        cam_plan(m, &Geo::new(m.stage))
    }

    /// The music's times of a whole video at 60 frames a second.
    fn times() -> impl Iterator<Item = f64> {
        (0..(VIDEO * 60.0) as usize).map(|f| f as f64 / 60.0)
    }

    #[test]
    fn zoom_in_range() {
        let mut closed_in = 0;
        for m in matches() {
            let keys = plan(m);
            for t in times() {
                let (x, y, z) = cam_at(&keys, t);
                assert!(
                    (1.0 - 1e-9..=Z_KO + 1e-9).contains(&z),
                    "seed {} at {t}: zoom {z}",
                    m.seed
                );
                // the stage and the wall's strip stay in the frame
                let geo = Geo::new(m.stage);
                let foot = geo
                    .view((x, y, z), (0.0, 0.0))
                    .to_screen(x, geo.wall().y, geo.wall().h0)
                    .1;
                assert!(
                    foot >= TOP_BAR + WALL_SHOWN && (0.0..=geo.side()).contains(&x),
                    "seed {} at {t}: the wall's foot on row {foot}",
                    m.seed
                );
            }
            if let Some(t_ko) = m.t_ko {
                // closed in by the end of the K.O.'s bar, until the last bar
                let bar = m.clock.bar;
                let t = (((t_ko / bar + 1e-9).floor() + 1.0) * bar).min((f64::from(m.clock.bars) - 1.0) * bar);
                closed_in += usize::from(cam_at(&keys, t).2 > 1.2);
            }
        }
        assert!(closed_in >= 3, "the matches must have K.O.s to check");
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
        for m in matches() {
            let keys = plan(m);
            let first = cam_at(&keys, 0.0);
            let whole = Geo::new(m.stage).whole();
            assert_eq!(first, (whole.0, whole.1, 1.0));
            for fps in [30.0, 60.0] {
                let last = cam_at(&keys, (VIDEO * fps - 1.0) / fps);
                assert_eq!(last, first, "seed {} at {fps} fps", m.seed);
            }
        }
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

    /// Whether everything in `shows` is whole in the frame, below the top bar, as the camera `cam` has it.
    fn whole_in(geo: &Geo, shows: &[Show], (x, y, z): (f64, f64, f64)) -> bool {
        let (left, right, up) = outside(&geo.view((x, y, z), (0.0, 0.0)), shows);
        left.max(right).max(up) <= ROOM
    }

    #[test]
    fn the_lean_holds_until_the_one() {
        let (mut nobody, mut missed, mut full, mut less) = (0, 0, 0, 0);
        for m in matches() {
            let keys = plan(m);
            for (turn, _) in filmed(m).filter(|(t, _)| !wide(t)) {
                let z = cam_at(&keys, turn.t_one).2;
                // the lean, held from its arrival; less only to keep its mover or a diver whole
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
                        whole_in(&geo, &[standing(p)], cam_at(&keys, t)),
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
                    && whole_in(&Geo::new(m.stage), &[standing(mover)], top),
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
            let keys = plan(m);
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

    #[test]
    fn the_ko_close_up_frames_every_winner() {
        let mut closed = 0;
        for m in matches() {
            let (Some(t_ko), Some(n), Some(side)) = (m.t_ko, m.ko_turn, m.winner) else {
                continue;
            };
            let keys = plan(m);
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
            let shows: Vec<Show> = winners.iter().map(|&p| standing(p)).collect();
            assert!(
                whole_in(&geo, &shows, cam),
                "seed {}: a winner out of the close-up {cam:?}",
                m.seed
            );
            if winners.len() == 1 {
                assert!(cam.2 > 1.3, "seed {}: one winner, only {}", m.seed, cam.2);
            }
            closed += 1;
        }
        assert!(closed >= 3);
    }

    #[test]
    fn every_dive_is_caught_on_screen() {
        // Ruling 42: in the front crowd, fully on screen, near its corner for a side dive; the camera pushes in on it
        let (mut sides, mut pushed) = (0, 0);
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
                                whole_in(&geo, &[hands(at)], cam),
                                "seed {} turn {}: the hands out of view {cam:?}",
                                m.seed,
                                turn.n
                            );
                        }
                        if together.len() == 1 {
                            assert!(
                                cam.2 >= 1.12,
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
