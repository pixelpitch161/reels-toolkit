//! ALTO CLARINET, the 56th fighter (Dec 22, 2026): MUSICAL CHAIRS. A player's place in a band is its "chair", and the
//! wind bands of the 1940s debated taking the alto clarinet's away, so it brought its own.
//!
//! Its standard attack is **take a seat**: on the beat it hits the enemy with a chair (WHACK: a swing when they are
//! near, a throw when they are not), a beat later the same chair has slid under them, wherever they are, and they
//! plop into it, and then the chair throws them out its own way. Every WHACK that lands gets it a better seat, and so
//! do two misses running, from LAST CHAIR up:
//!
//! | rank | seat | how it throws them out | beats after the WHACK |
//! |---|---|---|---|
//! | LAST CHAIR | a folding chair | folds up on them and spits them out | 2 |
//! | 4TH CHAIR | an office chair | rolls off with them; its castors stop dead by the ropes, they do not | 2 |
//! | 3RD CHAIR | a recliner | lies back, then its footrest fires them off in a high arc | 3 |
//! | 2ND CHAIR | a sofa | swallows them; the lump runs along under the cushions and the armrest spits it out | 2.5 |
//!
//! From then on it is mostly the sofa, with the recliner and the office chair between ([`ENCORE`]). FIRST CHAIR is its
//! low special.
//!
//! While a chair has the enemy it holds it (`Ball::held`: the fight does not move it and nothing clashes with it) and
//! dazes it, so it starts no attack of its own; anything else that takes hold of the enemy (a move of its own that
//! drives it, a grab, a rewind) wins: the chair lets go where it is and shuts on nothing.
//!
//! Its level 2 special is MUSICAL CHAIRS ([`chairs`]), its level 3 CHAIR REACTION ([`reaction`]), its low special FIRST
//! CHAIR ([`first`]). They go one at a time and never while a chair has the enemy; one that is due calls off a WHACK
//! that is still being wound up.
//!
//! Events (its own; the picture and the sound work everything out from them): `ac_wind` (which seat, its rank, when the
//! WHACK lands, 1 the first time it gets this rank), `ac_off` (the wind-up is called off), `ac_throw` (from x, y, to x,
//! y, when it lands), `ac_whack` (seat, x, y, the way it knocks x, y, 1 if it hit, 1 if thrown, when the enemy sits),
//! `ac_plop` (seat, the enemy's x, y, the way it will leave x, y, where the seat ends up x, y, when it throws them out),
//! `ac_out` (seat, x, y, way x, y, 1 if it hurt), `ac_shut` (seat, x, y: it shuts on nothing). Hits: `whack`, and by
//! seat `plop`, then `snap`, `castors`, `footrest`, `sofa`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod chairs;
pub mod first;
pub mod reaction;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "ALTO CLARINET";

/// The seats, in the order it gets them.
pub const FOLDING: usize = 0;
pub const OFFICE: usize = 1;
pub const RECLINER: usize = 2;
pub const SOFA: usize = 3;
/// What it takes once it has had the sofa, in turn.
pub const ENCORE: [usize; 4] = [RECLINER, SOFA, OFFICE, SOFA];

/// Beats: the wind-up before the WHACK, the WHACK to the enemy sitting, the WHACK to being thrown out (by seat), and
/// the least from there to the next wind-up.
pub const WIND: f64 = 1.0;
pub const PLOP: f64 = 1.0;
pub const OUT: [f64; 4] = [2.0, 2.0, 3.0, 2.5];
pub const REST: f64 = 1.0;
/// Beats before the WHACK at which it lets go of the seat when the enemy is out of its swing.
pub const LET_GO: f64 = 0.35;
/// How far its swing reaches, centre to centre; how near a thrown seat must land to hit.
pub const SWING_R: f64 = 2.15;
const THROW_R: f64 = 1.2;
/// How near it wants to be when it swings.
const CLOSE: f64 = 1.45;
/// Damage: the WHACK, landing in the seat, and being thrown out, by seat (after the first sofa no seat does less than
/// [`DMG_ENCORE`]).
const DMG_WHACK: f64 = 6.6;
const DMG_PLOP: f64 = 3.0;
const DMG_OUT: [f64; 4] = [6.6, 7.4, 8.2, 11.0];
const DMG_ENCORE: f64 = 9.6;
/// The speed boost the WHACK gives them, and being thrown out, by seat.
const KNOCK_WHACK: f64 = 1.7;
const KNOCK_OUT: [f64; 4] = [1.6, 0.9, 1.1, 1.6];
/// How far the office chair rolls at most, and how far short of the ropes its castors stop.
const ROLL: f64 = 4.0;
const SHORT: f64 = 0.75;
/// Half the way the enemy travels inside the sofa, armrest to armrest, and how near a rope the sofa's middle stands.
pub const SOFA_HALF: f64 = 0.85;
const SOFA_LIM: f64 = 1.7;
/// Seconds of daze a seat gives each step it holds them (so it ends just after it lets go).
const DAZE: f64 = 0.05;
/// How far from the enemy it circles between its attacks.
const STALK: f64 = 2.35;
/// How much of a hit lands on it (its balance: `ballfight pairs --only "ALTO CLARINET" --dmg 0.45 --seeds 12`).
pub(crate) const FRAIL: f64 = 2.2;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub const U: V2 = [S2, -S2];
pub const D: V2 = [S2, S2];

/// How a seat has the enemy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    /// Where the enemy sat down, where the seat takes it to, and the way it leaves.
    from: V2,
    to: V2,
    way: V2,
    /// When it sat down and when it is thrown out.
    t_in: f64,
    t_out: f64,
}

/// One attack: the wind-up, the WHACK, the seat sliding under them, the ride, the way out.
#[derive(Clone, Debug)]
pub struct Shot {
    seat: usize,
    t_whack: f64,
    /// Thrown: where at.
    thrown: Option<V2>,
    whacked: bool,
    hit: bool,
    ride: Option<Ride>,
}

/// What an ALTO CLARINET remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// How many ranks it has climbed (0 LAST CHAIR); past the sofa it goes round [`ENCORE`].
    rank: usize,
    /// The highest rank it has shown its tag for, plus one.
    shown: usize,
    /// Misses running.
    misses: usize,
    /// The earliest its next wind-up may start.
    next: f64,
    shot: Option<Shot>,
    /// Where a chair put the enemy on the last step it held it.
    put: Option<V2>,
    /// Since when each of its specials has been due while the enemy could not be taken hold of (0 level 2, 1 level 3,
    /// 2 low).
    due: [Option<f64>; 3],
    /// Specials fired that wait for another move of its own to end.
    asked: [bool; 3],
    /// No special starts before this: [`BREATH`] after the last one.
    calm: f64,
    chairs: Option<chairs::Chairs>,
    reaction: Option<reaction::Reaction>,
    first: Option<first::First>,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is an ALTO CLARINET.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// The seat of rank `rank`.
pub fn seat_of(rank: usize) -> usize {
    if rank <= SOFA {
        rank
    } else {
        ENCORE[(rank - SOFA - 1) % ENCORE.len()]
    }
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or
/// a flight of its own, anchored, smashed or rewinding.
fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether fighter `o` can be sat down now: nothing has it and nothing else drives it.
fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o) && !super::accordion::busy(f, o) && !super::piano::special(f, o)
}

/// Whether something has taken the enemy of fighter `k` out of the chair that holds it: it is not held any more, a
/// move drives it, or another rule has moved it from where the chair put it (a fighter's own fall, a teleport).
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[1 - k];
    let moved = f.brain.altcl[k]
        .put
        .is_some_and(|p| geom::norm(geom::sub(b.p, p)) > 0.03);
    !b.held || moved || driven(f, 1 - k)
}

/// Takes hold of fighter `o`: the fight does not move it until [`let_go`].
fn grab(f: &mut Fight, o: usize) {
    f.brain.altcl[1 - o].put = None;
    let b = &mut f.balls[o];
    b.held = true;
    b.boost = 0.0;
    b.v = geom::scale(unit(b.v), 1e-3);
    if geom::norm(b.v) < 1e-9 {
        b.v = geom::scale(U, 1e-3);
    }
}

/// Puts a held fighter at `p` for this step, too dazed to start an attack.
fn carry(f: &mut Fight, o: usize, p: V2) {
    f.brain.altcl[1 - o].put = Some(p);
    let b = &mut f.balls[o];
    b.p = p;
    b.stun = b.stun.max(DAZE);
}

/// Lets a held fighter go: the fight moves it again, along `way`, with speed boost `boost`.
fn let_go(f: &mut Fight, o: usize, way: V2, boost: f64) {
    let v = f.rules.v;
    let way = if geom::norm(way) > 1e-9 { unit(way) } else { U };
    let b = &mut f.balls[o];
    b.held = false;
    b.v = geom::scale(way, v);
    b.boost = boost;
}

/// Sends fighter `o` flying along `way` with speed boost `boost`, whatever it was doing (a heavy knock: it counts for
/// the pacing rules as one). Not one that cannot be knocked.
fn send(f: &mut Fight, o: usize, way: V2, boost: f64) {
    let b = &f.balls[o];
    if b.walking || b.swan.is_some() || b.strut.is_some() || b.dive.is_some() {
        return;
    }
    f.knock(o, way, super::pacing::KNOCK_HEAVY);
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.v = geom::scale(unit(way), v);
    b.boost = b.boost.max(boost);
}

/// How far a ball at `p` can go along `way` before its centre is `lim` from the middle on some axis.
fn room(p: V2, way: V2, lim: f64) -> f64 {
    let mut r = f64::INFINITY;
    for ax in 0..2 {
        if way[ax] > 1e-9 {
            r = r.min((lim - p[ax]) / way[ax]);
        } else if way[ax] < -1e-9 {
            r = r.min((-lim - p[ax]) / way[ax]);
        }
    }
    r.max(0.0)
}

/// How far fighter `o`'s centre may be from the middle.
fn lim_of(f: &Fight, o: usize) -> f64 {
    f.rules.a - radius(f, o) - 0.05
}

/// Whether one of its specials is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.altcl[k];
    s.chairs.is_some() || s.reaction.is_some() || s.first.is_some()
}

/// Whether a seat of its standard attack is past the wind-up: a WHACK landed or a seat has them.
fn seated(f: &Fight, k: usize) -> bool {
    f.brain.altcl[k]
        .shot
        .as_ref()
        .is_some_and(|s| s.whacked || s.thrown.is_some())
}

/// Whether its special of kind `ab` cannot start now: they go one at a time and never while a chair of its standard
/// attack is out, and one that needs the enemy on its feet waits for it, [`DUE`] beats at most.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    let Some(slot) = slot_of(ab) else {
        return false;
    };
    on(f, k)
        && (special(f, k) || f.t < f.brain.altcl[k].calm || seated(f, k) || seized(f, k) || {
            let late = f.brain.altcl[k].due[slot].is_some_and(|since| f.t - since > DUE * f.rules.beat);
            slot != 1 && !free(f, 1 - k) && !late
        })
}

/// Beats a special waits for the enemy to be on its feet.
const DUE: f64 = 8.0;
/// Beats from the end of one special to the next one at the earliest.
const BREATH: f64 = 2.0;

/// Which of its specials `ab` is: 0 level 2, 1 level 3, 2 low.
fn slot_of(ab: &AbilityCfg) -> Option<usize> {
    match ab.kind {
        AbilityKind::MusicalChairs => Some(0),
        AbilityKind::ChairReaction => Some(1),
        AbilityKind::FirstChair => Some(2),
        _ => None,
    }
}

/// `fire`'s branch for the ALTO CLARINET: MUSICAL CHAIRS ([`chairs`]), CHAIR REACTION ([`reaction`]) and FIRST CHAIR
/// ([`first`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(ab) else {
        return false;
    };
    ready(f, k);
    f.brain.altcl[k].asked[slot] = true;
    asked(f, k);
    true
}

/// Starts a special that was fired, once nothing of its own is in the way (from the second edition of the ground rules
/// on the roster's wait already sees to that, see [`taken`]; an older fight and a stage direction can fire one at any
/// time). The low one first.
fn asked(f: &mut Fight, k: usize) {
    if special(f, k) || f.t < f.brain.altcl[k].calm || seated(f, k) || seized(f, k) || f.winner.is_some() {
        return;
    }
    let Some(slot) = [2, 0, 1].into_iter().find(|&i| f.brain.altcl[k].asked[i]) else {
        return;
    };
    f.brain.altcl[k].asked[slot] = false;
    f.brain.altcl[k].due[slot] = None;
    call_off(f, k);
    match slot {
        0 => chairs::start(f, k),
        1 => reaction::start(f, k),
        _ => first::start(f, k),
    }
}

/// Whether something else has hold of fighter `k` itself (swallowed, grabbed, in pieces, rewinding).
fn seized(f: &Fight, k: usize) -> bool {
    (f.balls[k].held && !sits(f, k)) || driven(f, k)
}

/// Whether fighter `k` is held by its own special: it sits on a chair.
fn sits(f: &Fight, k: usize) -> bool {
    let s = &f.brain.altcl[k];
    s.chairs.as_ref().is_some_and(|c| c.sits)
        || s.reaction.as_ref().is_some_and(|r| r.sits)
        || s.first.as_ref().is_some_and(|x| x.sits)
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    let s = &mut f.brain.altcl[k];
    if !s.ready {
        s.ready = true;
        s.next = f64::NEG_INFINITY;
    }
}

/// Ends its attack, whatever it was doing: a wind-up is called off, a seat that has the enemy lets go of it.
fn call_off(f: &mut Fight, k: usize) {
    let Some(shot) = f.brain.altcl[k].shot.take() else {
        return;
    };
    if shot.ride.is_some() {
        let o = 1 - k;
        let p = f.balls[o].p;
        let_go(f, o, geom::scale(p, -1.0), 0.0);
        f.ev("ac_shut", k as i64, vec![iv(shot.seat as i64), fv(p[0]), fv(p[1])]);
    } else {
        f.ev("ac_off", k as i64, Vec::<Value>::new());
    }
}

/// The fighter's beat: on every second beat (so that the WHACK is on the bar's first or third) it winds up the next
/// seat, once the last one has thrown them out and a beat has passed.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    if kb.rem_euclid(2) != 1 || special(f, k) || seized(f, k) || f.winner.is_some() {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.altcl[k];
    if s.shot.is_some() || t + 1e-6 < s.next {
        return;
    }
    let seat = seat_of(s.rank);
    let new = s.rank >= s.shown && s.rank <= SOFA;
    s.shown = s.shown.max(s.rank + 1);
    let rank = s.rank.min(SOFA + 1);
    let t_whack = t + WIND * beat;
    s.shot = Some(Shot {
        seat,
        t_whack,
        thrown: None,
        whacked: false,
        hit: false,
        ride: None,
    });
    f.ev(
        "ac_wind",
        k as i64,
        vec![iv(seat as i64), iv(rank as i64), fv(t_whack), iv(i64::from(new))],
    );
}

/// The way a seat throws them: of eight ways, the one with the most open floor ahead (up to `want`), away from the
/// fighter rather than back at it, and across the screen or toward the camera rather than away from it.
fn way_out(p: V2, me: V2, lim: f64, want: f64) -> V2 {
    let away = unit(geom::sub(p, me));
    let mut best = (f64::NEG_INFINITY, U);
    for i in 0..8 {
        let a = dmath::TAU * (f64::from(i) + 0.5) / 8.0;
        let w = [dmath::cos(a), dmath::sin(a)];
        let score = room(p, w, lim).min(want) + 0.5 * geom::dot(w, away) + 0.3 * geom::dot(w, D);
        if score > best.0 + 1e-9 {
            best = (score, w);
        }
    }
    best.1
}

/// Where a seat takes the enemy that sat down at `p`: from, to, and the way it leaves.
fn plan(seat: usize, p: V2, me: V2, lim: f64) -> (V2, V2, V2) {
    match seat {
        OFFICE => {
            // the longest way across the floor, as far as its castors go
            let way = way_out(p, me, lim, ROLL + SHORT);
            let len = (room(p, way, lim) - SHORT).clamp(0.0, ROLL);
            (p, geom::add(p, geom::scale(way, len)), way)
        }
        SOFA => {
            // across the screen if it can, else along a rope: the way with floor beyond it that starts nearest to them
            let mid = |w: V2| {
                let c = geom::add(p, geom::scale(w, SOFA_HALF));
                [clamp(c[0], -SOFA_LIM, SOFA_LIM), clamp(c[1], -SOFA_LIM, SOFA_LIM)]
            };
            let away = unit(geom::sub(p, me));
            let mut best = (f64::NEG_INFINITY, U);
            for (w, rank) in [
                (U, 0.6),
                (geom::scale(U, -1.0), 0.6),
                ([1.0, 0.0], 0.0),
                ([-1.0, 0.0], 0.0),
                ([0.0, 1.0], 0.0),
                ([0.0, -1.0], 0.0),
            ] {
                let half = geom::scale(w, SOFA_HALF);
                let slide = geom::norm(geom::sub(geom::sub(mid(w), half), p));
                let beyond = room(geom::add(mid(w), half), w, lim).min(1.5);
                let score = rank + 1.6 * beyond - 1.2 * slide + 0.3 * geom::dot(w, away);
                if score > best.0 + 1e-9 {
                    best = (score, w);
                }
            }
            let way = best.1;
            let c = mid(way);
            let half = geom::scale(way, SOFA_HALF);
            (geom::sub(c, half), geom::add(c, half), way)
        }
        _ => (p, p, way_out(p, me, lim, 2.5)),
    }
}

/// Where the seat has the enemy at `t`.
fn ridden(seat: usize, r: &Ride, beat: f64, t: f64) -> V2 {
    let u = clamp((t - r.t_in) / (r.t_out - r.t_in).max(1e-6), 0.0, 1.0);
    let e = match seat {
        // the office chair is pushed off and keeps rolling
        OFFICE => 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - 0.35 * u),
        // the sofa swallows them first, then the lump hops a cushion every half beat
        SOFA => {
            let n = ((t - r.t_in) / beat - 0.35) / 0.45;
            let i = n.floor().clamp(0.0, 2.0);
            let w = clamp((n - i) * 1.6, 0.0, 1.0);
            if n <= 0.0 {
                0.0
            } else {
                (i + w * w * (3.0 - 2.0 * w)).min(2.0) / 2.0
            }
        }
        _ => 0.0,
    };
    geom::add(r.from, geom::scale(geom::sub(r.to, r.from), e))
}

/// The hit's kind when a seat throws them out.
fn out_kind(seat: usize) -> &'static str {
    match seat {
        FOLDING => "snap",
        OFFICE => "castors",
        RECLINER => "footrest",
        _ => "sofa",
    }
}

/// The WHACK: a swing at an enemy in reach, or the thrown seat landing. The seat's flat sends them flying, away from
/// the fighter and to the side with more floor.
fn whack(f: &mut Fight, k: usize, shot: &mut Shot) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let gap = geom::sub(foe, me);
    let dist = geom::norm(gap);
    let to = if dist > 1e-6 { unit(gap) } else { D };
    let r_o = radius(f, o);
    let in_reach = match shot.thrown {
        Some(at) => geom::norm(geom::sub(foe, at)) < THROW_R,
        None => dist < SWING_R + r_o - f.rules.r,
    };
    let lim = lim_of(f, o);
    let turn = |s: f64| {
        let (c, sn) = (dmath::cos(0.45), s * dmath::sin(0.45));
        [c * to[0] - sn * to[1], sn * to[0] + c * to[1]]
    };
    let (a, b) = (turn(1.0), turn(-1.0));
    let way = if room(foe, a, lim) >= room(foe, b, lim) { a } else { b };
    let at = geom::sub(foe, geom::scale(to, r_o));
    let held = f.balls[o].held;
    let hit = in_reach && !held && !stunned(f, k) && f.damage(k, o, DMG_WHACK, "whack", at, 0);
    if hit {
        send(f, o, way, KNOCK_WHACK);
    }
    shot.whacked = true;
    shot.hit = hit;
    let s = &mut f.brain.altcl[k];
    if hit {
        s.rank += 1;
        s.misses = 0;
    } else {
        s.misses += 1;
        if s.misses >= 2 {
            s.rank += 1;
            s.misses = 0;
        }
    }
    let spot = if hit {
        at
    } else {
        shot.thrown.unwrap_or(geom::add(me, geom::scale(to, 1.2)))
    };
    f.ev(
        "ac_whack",
        k as i64,
        vec![
            iv(shot.seat as i64),
            fv(spot[0]),
            fv(spot[1]),
            fv(way[0]),
            fv(way[1]),
            iv(i64::from(hit)),
            iv(i64::from(shot.thrown.is_some())),
            fv(shot.t_whack + PLOP * f.rules.beat),
        ],
    );
}

/// The seat is under them: they plop into it if nothing else has them, and it shuts on nothing if something does.
/// Says whether they sat down.
fn plop(f: &mut Fight, k: usize, shot: &mut Shot) -> bool {
    let o = 1 - k;
    let p = f.balls[o].p;
    if !free(f, o) {
        f.ev("ac_shut", k as i64, vec![iv(shot.seat as i64), fv(p[0]), fv(p[1])]);
        return false;
    }
    let beat = f.rules.beat;
    let (from, to, way) = plan(shot.seat, p, f.balls[k].p, lim_of(f, o));
    let ride = Ride {
        from,
        to,
        way,
        t_in: f.t,
        t_out: shot.t_whack + OUT[shot.seat] * beat,
    };
    f.damage(k, o, DMG_PLOP, "plop", p, 0);
    grab(f, o);
    shot.ride = Some(ride);
    f.ev(
        "ac_plop",
        k as i64,
        vec![
            iv(shot.seat as i64),
            fv(from[0]),
            fv(from[1]),
            fv(way[0]),
            fv(way[1]),
            fv(to[0]),
            fv(to[1]),
            fv(ride.t_out),
        ],
    );
    true
}

/// Its attack's step. Says whether the attack goes on.
fn shot_step(f: &mut Fight, k: usize, shot: &mut Shot) -> bool {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if !shot.whacked {
        if seized(f, k) && shot.thrown.is_none() {
            f.ev("ac_off", k as i64, Vec::<Value>::new());
            return false;
        }
        // too far for the swing by then: it throws the seat where they will be
        if shot.thrown.is_none() && t + 1e-9 >= shot.t_whack - LET_GO * beat {
            let me = f.balls[k].p;
            let secs = (shot.t_whack - t).max(0.0);
            let aim = geom::add(f.balls[o].p, super::lead(f, me, o, secs));
            let near = geom::norm(geom::sub(f.balls[o].p, me)).min(geom::norm(geom::sub(aim, me)));
            if near > SWING_R + 0.25 {
                let lim = lim_of(f, o);
                let aim = [clamp(aim[0], -lim, lim), clamp(aim[1], -lim, lim)];
                shot.thrown = Some(aim);
                f.ev(
                    "ac_throw",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(aim[0]), fv(aim[1]), fv(shot.t_whack)],
                );
            }
        }
        if t + 1e-9 >= shot.t_whack {
            whack(f, k, shot);
        }
        return true;
    }
    let Some(r) = shot.ride else {
        if t + 1e-9 < shot.t_whack + PLOP * beat {
            return true;
        }
        return shot.hit && plop(f, k, shot);
    };
    let p = f.balls[o].p;
    if lost(f, k) {
        // a move of its own (or another fighter's) has it: the seat lets go and shuts on nothing
        f.balls[o].held = false;
        if geom::norm(f.balls[o].v) < 0.1 {
            let v = f.rules.v;
            f.balls[o].v = geom::scale(r.way, v);
        }
        f.ev("ac_shut", k as i64, vec![iv(shot.seat as i64), fv(p[0]), fv(p[1])]);
        return false;
    }
    if t + 1e-9 < r.t_out {
        // the first moment it slides under them, so nobody jumps
        let q = ridden(shot.seat, &r, beat, t);
        let step = 0.35;
        let to = geom::sub(q, p);
        let d = geom::norm(to);
        let q = if d > step {
            geom::add(p, geom::scale(to, step / d))
        } else {
            q
        };
        carry(f, o, q);
        return true;
    }
    carry(f, o, r.to);
    let_go(f, o, r.way, KNOCK_OUT[shot.seat]);
    let encore = f.brain.altcl[k].rank > SOFA + 1;
    let dmg = if encore {
        DMG_OUT[shot.seat].max(DMG_ENCORE)
    } else {
        DMG_OUT[shot.seat]
    };
    let hurt = f.damage(k, o, dmg, out_kind(shot.seat), r.to, 0);
    // (a big hit knocks them away from the fighter by itself: the seat's own way counts)
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.v = geom::scale(r.way, v);
    b.boost = KNOCK_OUT[shot.seat];
    f.ev(
        "ac_out",
        k as i64,
        vec![
            iv(shot.seat as i64),
            fv(r.to[0]),
            fv(r.to[1]),
            fv(r.way[0]),
            fv(r.way[1]),
            iv(i64::from(hurt)),
        ],
    );
    false
}

/// The fighter's step: its specials, then its attack.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    // how much of a hit lands on it
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    if f.winner.is_some() {
        call_off(f, k);
    }
    dues(f, k);
    asked(f, k);
    let was = special(f, k);
    chairs::step(f, k);
    reaction::step(f, k, dt);
    first::step(f, k);
    if was && !special(f, k) {
        f.brain.altcl[k].calm = f.t + BREATH * f.rules.beat;
    }
    let Some(mut shot) = f.brain.altcl[k].shot.take() else {
        return;
    };
    let goes_on = shot_step(f, k, &mut shot);
    if goes_on {
        f.brain.altcl[k].shot = Some(shot);
    } else {
        f.brain.altcl[k].next = f.t + (REST - 0.25) * f.rules.beat;
    }
}

/// Keeps count of how long each special that is due has waited for the enemy to be on its feet.
fn dues(f: &mut Fight, k: usize) {
    let t = f.t;
    let b = &f.balls[k];
    let is_due = [
        b.ready[0].is_some_and(|r| t >= r),
        b.ready[1].is_some_and(|r| t >= r),
        !b.low_done && b.hp < f.rules.low_hp,
    ];
    for (since, due) in f.brain.altcl[k].due.iter_mut().zip(is_due) {
        if due {
            since.get_or_insert(t);
        } else {
            *since = None;
        }
    }
}

/// What an ALTO CLARINET wants for this step (`None`: the fighter is not one): what its special asks for, a dash in to
/// swing while it winds up, and otherwise a circle round the enemy just outside its reach, stepping out of what the
/// enemy announces.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.altcl[k];
    if let Some((spot, pace)) = chairs::spot(s, f.t, f.rules.beat) {
        return Some(go(v, spot, pace));
    }
    if let Some(shot) = &s.shot
        && !shot.whacked
    {
        if shot.thrown.is_some() {
            return Some(blocks::circle(v, STALK, 0.6));
        }
        // in time for the beat, from where it stands to a swing's length of where they will be
        let left = (shot.t_whack - f.t).max(0.05);
        let lead = super::lead(f, v.me, 1 - k, left);
        let aim = geom::add(v.foe, lead);
        let to = geom::sub(aim, v.me);
        let d = geom::norm(to);
        let dir = if d > CLOSE {
            unit(geom::add(unit(to), geom::scale(v.tg, 0.15)))
        } else {
            unit(perp(unit(to)))
        };
        return Some(Want {
            dir,
            pace: clamp((d - CLOSE) / left / v.v, 0.35, 2.4),
            turn: 900.0,
            accel: 16.0,
            ropes: true,
        });
    }
    let w = blocks::circle(v, STALK, 1.15);
    Some(blocks::dodge(f, k, v, w))
}

/// Straight to `spot` at up to `pace`, easing in.
fn go(v: &View, spot: V2, pace: f64) -> Want {
    let to = geom::sub(spot, v.me);
    let d = geom::norm(to);
    Want {
        dir: if d > 0.05 { unit(to) } else { v.u },
        pace: clamp(d / (v.v * 0.15), 0.02, pace),
        turn: 900.0,
        accel: 16.0,
        ropes: true,
    }
}
