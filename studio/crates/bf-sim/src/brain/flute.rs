//! FLUTE's second form, its rework of Dec 9, 2026 (design `docs/studio/2026-12-09-flute-rework-design.md`): the
//! snake charmer who traps. A FLUTE fights this way in a rework fight whose `forms` gives it form 2; form 1 (its
//! starter) and every fight without `rework` keep the `striker` kind and the roster's abilities untouched. A form
//! is frozen once it is merged: a later rework of the Flute is a form 3 beside this file.
//!
//! - **Style** ([`want`]): the trapper. It circles the enemy at a distance; in the beat and a half before each new
//!   basket it runs to cut the enemy off, then it slips away again.
//! - **The cobras** ([`tick`]): three baskets at most. On the beat every cobra with the enemy within its reach
//!   rears for a whole beat, its aim follows the enemy, locks a third of a beat before it goes, and it bites
//!   along that lane. A cobra rests two beats before it rears again.
//! - **Thrown baskets** ([`beat`]): every four beats a basket is thrown to where the enemy is heading, a beat in
//!   the air. When a fourth lands, the oldest goes.
//! - **The bodyguard**: a small cobra rides on the Flute and strikes whoever touches it, a quarter of a beat after
//!   it has seen them, at most once every three beats.
//! - **FLUTTER TONGUE, the blowpipe** (in place of the speed-up): half a beat of breath, then sixteen darts in
//!   four beats, one on every sixteenth, while the pipe swings slowly after the enemy and the Flute stands.
//! - **SNAKE DANCE, the dance done right** (in place of the old dance): the cobras leave their baskets and ring
//!   the enemy for three beats, then all strike inward at once and go home.
//! - **PICCOLO, the king cobra** (in place of the wave): every basket is taken back, one bursts out of the floor
//!   between the two fighters and a king cobra stands in it for eight and a half beats; it rears every two beats,
//!   reaches much further and bites much harder.
//!
//! The cobras stay the striker's own ([`Basket`]): they are dropped, drawn and recorded as form 1's are (`basket`,
//! `strike`). Events beyond those: `fx_toss` (from x, z, to x, z, seconds in the air), `fx_rear` (the basket,
//! seconds until it strikes, its reach), `fx_aim` (the basket, the cobra's x, z, the aim, the lane's length,
//! seconds until it strikes, the lane's half-width: the lock), `fx_bite` (the basket, 1 when it landed, where the
//! head ended), `fx_basket_gone` (the basket), `fx_size` (the basket, how many times a cobra's size),
//! `fx_guard_tell` (seconds) and `guard` (the aim, 1 when it landed), `blowpipe` (the breath's and the darts'
//! seconds), `dart` (its number, x, z, its direction, its speed, which of the sixteen), `dart_hit` (its number, x,
//! z, 1 when it landed), `dart_out` (its number, x, z) and `fx_pipe_end`, `dance` (seconds until they strike, and
//! in all), `dance_strike` (seconds until the bites) and `fx_dance_end`, `king` (the basket, seconds, x, z) and
//! `fx_king_end` (the basket). Hits: `fang`, `guard`, `dart`, `dance_fang`, `king`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, unit};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};
use crate::kinds::striker::{Basket, Strike};
use crate::roster::{AbilityCfg, AbilityKind};

#[cfg(test)]
mod tests;

/// The form of the Flute this file is.
pub const FORM: i64 = 2;

/// What its hits take, in the engine's HP before the fight's damage scale and handicap (a tenth of what the app
/// shows). They are this form's own (the roster's `dmg` numbers are form 1's): the try-outs' numbers (7, 5, 1.5,
/// 5, 16) times [`TUNE`], where the re-balance after the build put it inside the ground rules' band (rule 9, GH5:
/// 35% to 65% of its fights against the other 45 at even handicaps; `ballfight pairs --only FLUTE --dmg 0.45`).
const TUNE: f64 = 0.45;
const DMG_FANG: f64 = 7.0 * TUNE;
const DMG_GUARD: f64 = 5.0 * TUNE;
const DMG_DART: f64 = 1.5 * TUNE;
const DMG_DANCE: f64 = 5.0 * TUNE;
const DMG_KING: f64 = 16.0 * TUNE;

/// The baskets it keeps on the floor.
const MAX_BASKETS: usize = 3;
/// A lunge: the seconds it takes to be fully out, and how many times that the whole strike lasts.
const LUNGE: f64 = 0.11;
const LUNGE_WHOLE: f64 = 2.6;
/// The strike: how far it reaches from the cobra to the enemy's centre, how much further the enemy may be for it
/// to rear, the beats of the rear, how many beats before the strike its lane locks (the enemy's brain reads the
/// danger from then on), how far past the enemy the lane goes, its shortest lane, its knock, its head's
/// half-width, and the beats a cobra rests after it.
const REACH: f64 = 2.6;
const REACH_SLACK: f64 = 0.2;
const REAR_BEATS: f64 = 1.0;
const LOCK_BEATS: f64 = 0.3;
const LANE_PAST: f64 = 0.45;
const LANE_MIN: f64 = 0.8;
const FANG_KNOCK: f64 = 1.4;
const FANG_HEAD: f64 = 0.2;
const REST_BEATS: f64 = 2.0;
/// Thrown baskets: one every so many beats, its beats in the air, how many beats ahead of the enemy it is aimed,
/// how far from another basket it must land, and how far inside the ropes.
const TOSS_EVERY: i64 = 4;
const TOSS_BEATS: f64 = 1.0;
const TOSS_AHEAD_BEATS: f64 = 1.5;
const TOSS_APART: f64 = 0.9;
const TOSS_INSET: f64 = 0.5;
/// The bodyguard: how much further than touching the enemy may be for it to see them, the beats between seeing
/// and striking, the beats before it strikes again, how much further than touching its strike reaches, and its
/// knock.
const GUARD_NEAR: f64 = 0.5;
const GUARD_TELL_BEATS: f64 = 0.25;
const GUARD_REST_BEATS: f64 = 3.0;
const GUARD_REACH: f64 = 0.95;
const GUARD_KNOCK: f64 = 2.4;
/// The blowpipe: the beats of the breath, the beats the darts last (one a sixteenth), how far each dart in turn
/// is off the pipe's aim, a dart's speed, radius and knock, how fast the pipe swings after the enemy in degrees a
/// second (while it breathes in, and while it blows), and the beats after the last dart before the Flute moves.
const PIPE_BREATH_BEATS: f64 = 0.5;
const PIPE_BEATS: f64 = 4.0;
const DART_FAN: [f64; 4] = [-0.07, 0.05, -0.03, 0.07];
const DART_SPEED: f64 = 10.0;
const DART_R: f64 = 0.14;
const DART_KNOCK: f64 = 0.25;
const PIPE_TURN_BREATH: f64 = 720.0;
const PIPE_TURN: f64 = 80.0;
const PIPE_AFTER_BEATS: f64 = 0.25;
/// The dance: the beats the cobras take their places, the beats until it is over, the ring's radius round the
/// enemy and how far it is turned from the Flute's side, how fast a cobra goes over the floor, the beats of the
/// rear and of its lock, the strike's reach, knock and head.
const DANCE_GATHER_BEATS: f64 = 3.0;
const DANCE_BEATS: f64 = 4.0;
const DANCE_RING: f64 = 1.45;
const DANCE_TURN: f64 = 0.5;
const DANCE_PACE: f64 = 4.4;
const DANCE_REAR_BEATS: f64 = 0.5;
const DANCE_LOCK_BEATS: f64 = 0.25;
const DANCE_REACH: f64 = 2.3;
const DANCE_KNOCK: f64 = 0.8;
const DANCE_HEAD: f64 = 0.2;
/// The king cobra: the beats it stands, the beats before its first rear and between rears, how far inside the
/// ropes its basket comes up, how many times a cobra's size it is, its reach, knock and head.
const KING_BEATS: f64 = 8.5;
const KING_FIRST_BEATS: f64 = 1.0;
const KING_EVERY_BEATS: f64 = 2.0;
const KING_INSET: f64 = 0.6;
const KING_SIZE: f64 = 2.3;
const KING_REACH: f64 = 3.7;
const KING_KNOCK: f64 = 2.6;
const KING_HEAD: f64 = 0.36;
/// The trapper: from which beat of the four between two baskets it runs to cut the enemy off, how close to the
/// spot the enemy is heading for it stops and how fast it runs; and the distance and pace of its circling
/// otherwise.
const TRAP_FROM: f64 = 2.3;
const TRAP_REACH: f64 = 0.2;
const TRAP_PACE: f64 = 1.35;
const CIRCLE: f64 = 2.4;
const CIRCLE_PACE: f64 = 1.0;

/// What a strike does when it lands, and how its lane is drawn.
#[derive(Clone, Copy, Debug)]
struct Fang {
    reach: f64,
    dmg: f64,
    knock: f64,
    head: f64,
    kind: &'static str,
    /// Beats the cobra rests after the strike.
    rest: f64,
}

const FANG: Fang = Fang {
    reach: REACH,
    dmg: DMG_FANG,
    knock: FANG_KNOCK,
    head: FANG_HEAD,
    kind: "fang",
    rest: REST_BEATS,
};
const DANCE_FANG: Fang = Fang {
    reach: DANCE_REACH,
    dmg: DMG_DANCE,
    knock: DANCE_KNOCK,
    head: DANCE_HEAD,
    kind: "dance_fang",
    rest: REST_BEATS,
};
const KING_FANG: Fang = Fang {
    reach: KING_REACH,
    dmg: DMG_KING,
    knock: KING_KNOCK,
    head: KING_HEAD,
    kind: "king",
    rest: 0.0,
};

/// A cobra reared up before it strikes.
#[derive(Clone, Copy, Debug)]
struct Rear {
    id: i64,
    t_lock: f64,
    t_go: f64,
    aim: f64,
    len: f64,
    locked: bool,
    fang: Fang,
}

/// A lunge on its way out: the bite is tested at `t_hit`.
#[derive(Clone, Copy, Debug)]
struct Bite {
    id: i64,
    t_hit: f64,
    aim: f64,
    len: f64,
    fang: Fang,
}

/// A dart in flight.
#[derive(Clone, Copy, Debug)]
struct Dart {
    id: i64,
    p: V2,
    u: V2,
}

/// The blowpipe while it is out.
#[derive(Clone, Copy, Debug)]
struct Pipe {
    /// When the darts start and end.
    t0: f64,
    t1: f64,
    /// Where it points.
    aim: f64,
    /// The darts blown so far.
    n: i64,
}

/// What a FLUTE in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The beat it is on, and when that beat fell.
    kb: i64,
    t_kb: f64,
    /// When each cobra may rear again.
    ready: Vec<(i64, f64)>,
    rears: Vec<Rear>,
    bites: Vec<Bite>,
    /// Baskets in the air: where they land, and when.
    toss: Vec<(V2, f64)>,
    /// The bodyguard: when it is ready again, and its strike on its way.
    guard_ready: f64,
    guard: Option<f64>,
    pipe: Option<Pipe>,
    darts: Vec<Dart>,
    next_dart: i64,
    /// The dance: when it began, the turn of the ring, whether the cobras have reared.
    dance: Option<(f64, f64, bool)>,
    /// Cobras held away from their baskets: the cobra and where.
    away: Vec<(i64, V2)>,
    /// The king cobra: its basket, until when, its next rear.
    king: Option<(i64, f64, f64)>,
}

impl State {
    fn ready_at(&self, id: i64) -> f64 {
        self.ready.iter().find(|r| r.0 == id).map_or(0.0, |r| r.1)
    }

    fn set_ready(&mut self, id: i64, t: f64) {
        match self.ready.iter_mut().find(|r| r.0 == id) {
            Some(r) => r.1 = t,
            None => self.ready.push((id, t)),
        }
    }

    fn rearing(&self, id: i64) -> bool {
        self.rears.iter().any(|r| r.id == id) || self.bites.iter().any(|b| b.id == id)
    }

    /// A special move has the cobras: no baskets are thrown and no cobra rears by itself.
    fn busy(&self) -> bool {
        self.dance.is_some() || self.king.is_some()
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a FLUTE in its second form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == "FLUTE" && f.striker[k].is_some()
}

fn baskets<'f>(f: &'f Fight, k: usize) -> &'f [Basket] {
    f.striker[k].as_ref().map_or(&[], |s| s.baskets.as_slice())
}

fn basket_mut<'f>(f: &'f mut Fight, k: usize, id: i64) -> Option<&'f mut Basket> {
    f.striker[k].as_mut()?.baskets.iter_mut().find(|b| b.id == id)
}

fn cobra_pos(f: &Fight, k: usize, id: i64) -> Option<V2> {
    baskets(f, k).iter().find(|b| b.id == id).map(|b| b.cp)
}

/// Whether a basket's cobra has come up: a beat after the basket was set down.
fn risen(f: &Fight, bk: &Basket) -> bool {
    f.t >= bk.t_drop + f.rules.beat - 1e-9
}

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Sets a basket down at `p`; with `max` on the floor the oldest is taken back first. Returns its number.
fn drop_basket(f: &mut Fight, k: usize, p: V2, max: usize) -> i64 {
    let t = f.t;
    let Some(st) = f.striker[k].as_mut() else {
        return -1;
    };
    let mut gone = -1;
    if st.baskets.len() >= max {
        gone = st.baskets.remove(0).id;
    }
    let id = st.next_bk;
    st.next_bk += 1;
    st.baskets.push(Basket {
        id,
        home: p,
        cp: p,
        t_drop: t,
        strike: None,
        down: None,
    });
    f.ev("basket", k as i64, vec![iv(id), fv(p[0]), fv(p[1]), iv(gone)]);
    id
}

/// Takes basket `id` back.
fn take_basket(f: &mut Fight, k: usize, id: i64) {
    if let Some(st) = f.striker[k].as_mut() {
        st.baskets.retain(|b| b.id != id);
    }
    f.ev("fx_basket_gone", k as i64, vec![iv(id)]);
}

/// Where the enemy will be `secs` from now, as the rework aims.
fn ahead(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    geom::add(f.balls[o].p, lead(f, from, o, secs))
}

/// A cobra rears: it strikes `secs` from now, and its aim follows the enemy until `lock` seconds before that.
fn rear(f: &mut Fight, k: usize, st: &mut State, id: i64, secs: f64, lock: f64, fang: Fang) {
    st.rears.push(Rear {
        id,
        t_lock: f.t + secs - lock,
        t_go: f.t + secs,
        aim: 0.0,
        len: fang.reach,
        locked: false,
        fang,
    });
    f.ev("fx_rear", k as i64, vec![iv(id), fv(secs), fv(fang.reach)]);
}

/// The Flute's beat `kb`, in place of the striker's basket drop: every fourth beat it throws a basket to where
/// the enemy is going.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    f.brain.flute[k].kb = kb;
    f.brain.flute[k].t_kb = f.t;
    let (t, beat) = (f.t, f.rules.beat);
    if f.brain.flute[k].busy() || kb % TOSS_EVERY != 0 {
        return;
    }
    let me = f.balls[k].p;
    let mut to = in_ring(f, ahead(f, k, me, TOSS_AHEAD_BEATS * beat), TOSS_INSET);
    for b in baskets(f, k) {
        // a step clear of the baskets already down
        let d = geom::sub(to, b.home);
        if geom::norm(d) < TOSS_APART {
            let away = unit(if geom::norm(d) > 1e-3 { d } else { [1.0, 0.0] });
            to = in_ring(f, geom::add(b.home, geom::scale(away, TOSS_APART)), TOSS_INSET);
        }
    }
    f.brain.flute[k].toss.push((to, t + TOSS_BEATS * beat));
    f.ev(
        "fx_toss",
        k as i64,
        vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(TOSS_BEATS * beat)],
    );
}

/// The sixteenth `k16` of the striker's grid, in place of its nips: the cobras rear on the beat, the bodyguard
/// keeps watch, and the blowpipe blows a dart.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let o = 1 - k;
    let mut st = std::mem::take(&mut f.brain.flute[k]);
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    // ---- the strike: on the beat, every cobra with the enemy in reach rears
    if k16 % 4 == 0 && !st.busy() && !stunned(f, k) {
        for b in baskets(f, k).to_vec() {
            if risen(f, &b)
                && b.strike.is_none()
                && !st.rearing(b.id)
                && t >= st.ready_at(b.id)
                && geom::norm(geom::sub(foe, b.cp)) <= REACH + REACH_SLACK
            {
                rear(f, k, &mut st, b.id, REAR_BEATS * beat, LOCK_BEATS * beat, FANG);
            }
        }
    }
    // ---- the bodyguard: whoever stands on the Flute is struck off it
    if st.guard.is_none()
        && t >= st.guard_ready
        && geom::norm(geom::sub(foe, me)) < 2.0 * r + GUARD_NEAR
        && !f.balls[o].held
    {
        st.guard = Some(t + GUARD_TELL_BEATS * beat);
        st.guard_ready = t + GUARD_REST_BEATS * beat;
        f.ev("fx_guard_tell", k as i64, vec![fv(GUARD_TELL_BEATS * beat)]);
    }
    // ---- the blowpipe: a dart on every 16th
    if let Some(pipe) = st.pipe.as_mut()
        && t >= pipe.t0 - 1e-9
        && t < pipe.t1
    {
        let a = pipe.aim + DART_FAN[(pipe.n % 4) as usize];
        let u = [dmath::cos(a), dmath::sin(a)];
        let p = geom::add(me, geom::scale(u, r + 0.1));
        let id = st.next_dart;
        st.next_dart += 1;
        st.darts.push(Dart { id, p, u });
        f.ev(
            "dart",
            k as i64,
            vec![
                iv(id),
                fv(p[0]),
                fv(p[1]),
                fv(u[0]),
                fv(u[1]),
                fv(DART_SPEED),
                iv(pipe.n),
            ],
        );
        pipe.n += 1;
    }
    f.brain.flute[k] = st;
}

/// Tests a lunge that is fully out.
fn bite(f: &mut Fight, k: usize, st: &mut State, b: Bite) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(cp) = cobra_pos(f, k, b.id) else {
        return;
    };
    let foe = f.balls[o].p;
    let u = [dmath::cos(b.aim), dmath::sin(b.aim)];
    let along = clamp(geom::dot(geom::sub(foe, cp), u), 0.0, b.len);
    let c = geom::add(cp, geom::scale(u, along));
    let dd = geom::norm(geom::sub(foe, c));
    let ro = radius(f, o);
    let mut landed = false;
    if dd < ro + b.fang.head && !f.balls[o].held {
        let h = geom::add(foe, geom::scale(geom::sub(c, foe), ro / dd.max(1e-6)));
        landed = f.damage(k, o, b.fang.dmg, b.fang.kind, h, b.id);
        if landed {
            f.knock(o, u, b.fang.knock);
        }
    }
    f.ev(
        "fx_bite",
        k as i64,
        vec![iv(b.id), iv(i64::from(landed)), fv(c[0]), fv(c[1])],
    );
    st.set_ready(b.id, t + b.fang.rest * beat);
}

/// Everything in flight and under way, every step (after the striker's own step).
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let mut st = std::mem::take(&mut f.brain.flute[k]);
    // ---- thrown baskets land
    let (down, up): (Vec<_>, Vec<_>) = st.toss.iter().partition(|b| t >= b.1);
    st.toss = up;
    for (to, _) in down {
        drop_basket(f, k, to, MAX_BASKETS);
    }
    // ---- the king cobra rears every two beats
    if let Some((id, until, next)) = st.king {
        if t >= until {
            take_basket(f, k, id);
            f.ev("fx_king_end", k as i64, vec![iv(id)]);
            st.king = None;
        } else if t >= next {
            if !st.rearing(id) {
                rear(f, k, &mut st, id, REAR_BEATS * beat, LOCK_BEATS * beat, KING_FANG);
            }
            st.king = Some((id, until, next + KING_EVERY_BEATS * beat));
        }
    }
    // ---- the dance: they ring the enemy, sway, and strike together
    if let Some((t0, turn, reared)) = st.dance {
        let foe = f.balls[o].p;
        let mine: Vec<Basket> = baskets(f, k).to_vec();
        let n = mine.len().max(1) as f64;
        if t < t0 + DANCE_GATHER_BEATS * beat {
            for (i, b) in mine.iter().enumerate() {
                let ang = turn + dmath::TAU * i as f64 / n;
                let slot = in_ring(
                    f,
                    geom::add(foe, [DANCE_RING * dmath::cos(ang), DANCE_RING * dmath::sin(ang)]),
                    0.2,
                );
                let at = st.away.iter().find(|w| w.0 == b.id).map_or(b.cp, |w| w.1);
                let d = geom::sub(slot, at);
                let m = geom::norm(d);
                let p = if m > 1e-6 {
                    geom::add(at, geom::scale(d, (DANCE_PACE * dt).min(m) / m))
                } else {
                    at
                };
                st.away.retain(|w| w.0 != b.id);
                st.away.push((b.id, p));
            }
        } else if !reared {
            for b in &mine {
                rear(
                    f,
                    k,
                    &mut st,
                    b.id,
                    DANCE_REAR_BEATS * beat,
                    DANCE_LOCK_BEATS * beat,
                    DANCE_FANG,
                );
            }
            f.ev("dance_strike", k as i64, vec![fv(DANCE_REAR_BEATS * beat)]);
            st.dance = Some((t0, turn, true));
        } else if t >= t0 + DANCE_BEATS * beat {
            st.dance = None;
            st.away.clear();
            f.ev("fx_dance_end", k as i64, vec![]);
        }
    }
    // ---- the cobras held away from their baskets stand where the dance put them
    for &(id, p) in &st.away {
        if let Some(b) = basket_mut(f, k, id)
            && b.strike.is_none()
        {
            b.cp = p;
        }
    }
    // ---- rears: the aim follows, locks, and the cobra goes
    let mut go = Vec::new();
    let mut rears = std::mem::take(&mut st.rears);
    rears.retain_mut(|q| {
        let Some(cp) = cobra_pos(f, k, q.id) else {
            return false;
        };
        if !q.locked {
            let to = ahead(f, k, cp, (q.t_go - t).max(0.0) + LUNGE);
            let d = geom::sub(to, cp);
            q.aim = dmath::atan2(d[1], d[0]);
            q.len = clamp(geom::norm(d) + LANE_PAST, LANE_MIN, q.fang.reach);
            if t >= q.t_lock {
                q.locked = true;
                let u = [dmath::cos(q.aim), dmath::sin(q.aim)];
                let data = vec![
                    iv(q.id),
                    fv(cp[0]),
                    fv(cp[1]),
                    fv(q.aim),
                    fv(q.len),
                    fv(q.t_go - t),
                    fv(q.fang.head),
                ];
                f.ev("fx_aim", k as i64, data);
                let lane = Shape::Line {
                    p0: cp,
                    u,
                    len: q.len,
                    half: q.fang.head,
                };
                tells::publish(f, k, lane, q.t_go + LUNGE);
            }
        }
        if t >= q.t_go {
            go.push(*q);
            return false;
        }
        true
    });
    st.rears = rears;
    for q in go {
        if let Some(b) = basket_mut(f, k, q.id) {
            b.strike = Some(Strike {
                t0: t,
                t_hit: t + LUNGE,
                t_end: t + LUNGE * LUNGE_WHOLE,
                aim: q.aim,
                len: q.len,
                // this form tests its own bites
                done: true,
            });
            f.ev("strike", k as i64, vec![iv(q.id), fv(q.aim), fv(q.len), fv(LUNGE)]);
            st.bites.push(Bite {
                id: q.id,
                t_hit: t + LUNGE,
                aim: q.aim,
                len: q.len,
                fang: q.fang,
            });
        }
    }
    let (due, later): (Vec<_>, Vec<_>) = st.bites.iter().partition(|b| t >= b.t_hit);
    st.bites = later;
    for b in due {
        bite(f, k, &mut st, b);
    }
    // ---- the bodyguard strikes
    if let Some(t_go) = st.guard
        && t >= t_go
    {
        st.guard = None;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let d = geom::sub(foe, me);
        let u = unit(d);
        let mut landed = false;
        if geom::norm(d) < 2.0 * r + GUARD_REACH && !f.balls[o].held {
            landed = f.damage(k, o, DMG_GUARD, "guard", geom::add(me, geom::scale(u, r)), 0);
            if landed {
                f.knock(o, u, GUARD_KNOCK);
            }
        }
        f.ev(
            "guard",
            k as i64,
            vec![fv(dmath::atan2(u[1], u[0])), iv(i64::from(landed))],
        );
    }
    // ---- darts fly
    let mut darts = std::mem::take(&mut st.darts);
    darts.retain_mut(|g| {
        g.p = geom::add(g.p, geom::scale(g.u, DART_SPEED * dt));
        let foe = f.balls[o].p;
        if geom::norm(geom::sub(foe, g.p)) < radius(f, o) + DART_R && !f.balls[o].held {
            let landed = f.damage(k, o, DMG_DART, "dart", g.p, 0);
            if landed {
                f.knock(o, g.u, DART_KNOCK);
            }
            f.ev(
                "dart_hit",
                k as i64,
                vec![iv(g.id), fv(g.p[0]), fv(g.p[1]), iv(i64::from(landed))],
            );
            return false;
        }
        if g.p[0].abs() > a || g.p[1].abs() > a {
            f.ev("dart_out", k as i64, vec![iv(g.id), fv(g.p[0]), fv(g.p[1])]);
            return false;
        }
        true
    });
    st.darts = darts;
    // ---- the blowpipe swings after the enemy
    if let Some(pipe) = st.pipe.as_mut() {
        if t >= pipe.t1 + PIPE_AFTER_BEATS * beat {
            st.pipe = None;
            f.ev("fx_pipe_end", k as i64, vec![]);
        } else {
            let d = geom::sub(f.balls[o].p, f.balls[k].p);
            let want = dmath::atan2(d[1], d[0]);
            let turn = geom::radians(if t < pipe.t0 { PIPE_TURN_BREATH } else { PIPE_TURN }) * dt;
            pipe.aim += clamp(geom::wrap(want - pipe.aim), -turn, turn);
        }
    }
    f.brain.flute[k] = st;
}

/// Whether `ab` is one of the three special moves this form replaces.
fn takes(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k) && matches!(ab.kind, AbilityKind::Haste | AbilityKind::Dance | AbilityKind::Wave)
}

/// Whether the form's own special `ab` cannot start now: one at a time, and the cobras or the Flute are taken.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, ab) && (f.brain.flute[k].busy() || f.brain.flute[k].pipe.is_some())
}

/// One of the three special moves this form replaces; `false`: not one of its own, the roster's goes ahead.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, ab) {
        return false;
    }
    if taken(f, k, ab) {
        return true;
    }
    let o = 1 - k;
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    match ab.kind {
        AbilityKind::Haste => {
            let d = geom::sub(foe, me);
            f.brain.flute[k].pipe = Some(Pipe {
                t0: t + PIPE_BREATH_BEATS * beat,
                t1: t + (PIPE_BREATH_BEATS + PIPE_BEATS) * beat,
                aim: dmath::atan2(d[1], d[0]),
                n: 0,
            });
            f.ev(
                "blowpipe",
                k as i64,
                vec![fv(PIPE_BREATH_BEATS * beat), fv(PIPE_BEATS * beat)],
            );
        }
        AbilityKind::Dance => {
            let d = geom::sub(me, foe);
            f.brain.flute[k].dance = Some((t, dmath::atan2(d[1], d[0]) + DANCE_TURN, false));
            f.ev(
                "dance",
                k as i64,
                vec![fv(DANCE_GATHER_BEATS * beat), fv(DANCE_BEATS * beat)],
            );
        }
        _ => {
            for b in baskets(f, k).to_vec() {
                take_basket(f, k, b.id);
            }
            let st = &mut f.brain.flute[k];
            st.rears.clear();
            st.bites.clear();
            st.away.clear();
            st.toss.clear();
            let at = in_ring(
                f,
                geom::add(me, geom::scale(unit(geom::sub(foe, me)), 2.0 * r)),
                KING_INSET,
            );
            let id = drop_basket(f, k, at, 99);
            f.ev("fx_size", k as i64, vec![iv(id), fv(KING_SIZE)]);
            f.ev(
                "king",
                k as i64,
                vec![iv(id), fv(KING_BEATS * beat), fv(at[0]), fv(at[1])],
            );
            f.brain.flute[k].king = Some((id, t + KING_BEATS * beat, t + KING_FIRST_BEATS * beat));
        }
    }
    true
}

/// What the Flute wants for this step (`None`: not a FLUTE in this form).
pub fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let st = &f.brain.flute[k];
    if st.pipe.is_some() {
        // it stands and blows
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 720.0,
            accel: 30.0,
            ropes: true,
        });
    }
    // the trapper: before each basket it runs to where the enemy is going, then it slips away
    let ph = (st.kb.rem_euclid(TOSS_EVERY)) as f64 + (f.t - st.t_kb) / v.beat;
    if ph >= TRAP_FROM {
        return Some(blocks::cut_off(v, TRAP_REACH, TRAP_PACE));
    }
    Some(blocks::circle(v, CIRCLE, CIRCLE_PACE))
}
