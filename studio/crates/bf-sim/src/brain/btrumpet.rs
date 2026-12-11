//! BASS TRUMPET, a new fighter on the try-out workbench (brainstorm of Dec 10, 2026): a developer fighter until its
//! move set is picked. Its standard attack is round 2's pick, CH13 **hammer throw** (the SW22 chain blade with
//! physics): the blade spins round the horn on a short chain, out of the enemy's reach; the motif's three rising
//! notes, one a beat, each spin it faster (a note that comes while the blade is out counts once it is back); at full speed it lets the chain run the moment the blade's way points at
//! the enemy, so the blade flies straight on at them, cuts, and bounces off them (or off the ropes); then the horn
//! reels it back in and spins it up again. A spinning blade that meets them (they came in close) cuts a little and
//! bounces back the other way. Its footwork keeps the enemy just outside the spinning blade's reach.
//!
//! The pair rule `lab` picks the theme the picture draws (`CH13S` or `SW22S` polished steel, `CH13T`/`SW22T` storm,
//! `CH13B`/`SW22B` bronze age, `CH13E`/`SW22E` ember; steel when none) and may scale its damage (`SWD<n>`: times
//! n/10, for tuning).
//!
//! The blade moves in pieces the picture can work out from the events alone, each from the event that starts it:
//! `bt_spin` (blade angle, way round (+1/-1), spin from, spin to, seconds the change takes, theme): round the horn
//! at [`SPIN_R`], the spin changing evenly; `bt_throw` and `bt_bounce` (blade's middle x, y, velocity x, y, theme or
//! what it bounced off: 0 the enemy, 1 a rope): flying straight, slowed by [`DRAG`]; `bt_reel` (distance, angle,
//! seconds, way round, spin at the end, the blade's way x, y): pulled straight back to [`SPIN_R`] while it starts
//! to turn again. Also `bt_note` (which note, whether it spun the blade up, theme) and `bt_hit` (x, y, the blade's
//! way minus a quarter turn, theme, 0 spinning or 1 thrown). Hits: `chain` (spinning) and `throw`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::AbilityCfg;

pub mod anvil;
pub mod charge;
pub mod ride;

/// The fighter.
pub const NAME: &str = "BASS TRUMPET";

/// The chain while it spins (horn's centre to the blade's grip), and the blade, grip to point.
pub const CHAIN: f64 = 0.9;
pub const BLADE: f64 = 0.95;
/// How far from the horn's centre the blade's middle turns.
pub const SPIN_R: f64 = CHAIN + 0.5 * BLADE;
/// Radians a second it spins: idle, then after each of the motif's notes.
pub const SPIN: [f64; 4] = [4.5, 6.5, 8.5, 10.5];
/// How many notes spin it fast enough to throw.
const THROW_AT: usize = 2;
/// Beats a note takes to spin it up.
const GROW: f64 = 0.3;
/// How much a thrown blade slows, per second (its speed falls as e to the minus this times the time).
pub const DRAG: f64 = 0.6;
/// The longest the chain runs out (horn's centre to the blade's middle), and the most seconds a throw flies.
const CHAIN_OUT: f64 = 4.4;
const FLY_MAX: f64 = 0.6;
/// Seconds it flies on after it bounced off the enemy, before the reel starts.
const AFTER: f64 = 0.16;
/// How much speed a bounce keeps: off the enemy, off a rope.
const BOUNCE: f64 = 0.5;
const ROPE: f64 = 0.6;
/// The reel: units a second, and the shortest it takes.
const REEL_V: f64 = 8.0;
const REEL_MIN: f64 = 0.22;
/// Where it throws from: the blade's middle at most this far from the enemy's centre.
const THROW_RANGE: f64 = 4.6;
/// ... and at least this far (closer, it is a spinning cut, not a throw).
const THROW_MIN: f64 = 1.0;
/// Cuts: a spinning blade's, a thrown blade's, and their knocks.
const DMG_SPIN: f64 = 2.4;
const DMG_THROW: f64 = 11.3;
const KNOCK_SPIN: f64 = 1.2;
const KNOCK_THROW: f64 = 1.0;
/// Its footwork: how far from the enemy's centre it stands (the spinning point reaches CHAIN + BLADE), and how
/// much further back it steps once the blade is nearly spun up, to give the throw room.
pub const STAND: f64 = 2.85;
const ROOM: f64 = 0.6;
/// How far ahead round the circle (radians) its spot is, and how many spots it weighs.
const AHEAD: f64 = 0.55;
const SPOTS: usize = 24;

/// What the blade is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Spin,
    Fly,
    Reel,
}

/// What a BASS TRUMPET remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    phase: Phase,
    /// The spin: the blade's angle when this piece began and when, which way round, the spin from and to and how
    /// long the change takes; how many notes have spun it up.
    t_spin: f64,
    phi_spin: f64,
    sgn: f64,
    w_from: f64,
    w_to: f64,
    w_secs: f64,
    level: usize,
    /// The flight: where the blade's middle was and how fast it went when this piece began, and when; when it was
    /// thrown and when it bounced off the enemy.
    t_fly: f64,
    p_fly: V2,
    v_fly: V2,
    t_throw: f64,
    t_bounced: Option<f64>,
    /// The reel: when it began, from how far and what angle, how long it takes.
    t_reel: f64,
    r_reel: f64,
    th_reel: f64,
    reel_secs: f64,
    /// When its last cut landed.
    t_cut: f64,
    /// The theme (0 steel, 1 storm, 2 bronze, 3 ember) and the damage knob.
    theme: i64,
    dmg_x: f64,
    /// The level 2 special (VALKYRIE RIDE), while its riders come.
    ride: Option<ride::Ride>,
    /// The level 3 special (SHIELD CHARGE), while it winds up and charges.
    charge: Option<charge::Charge>,
    /// The low special (SPLITTING THE ANVIL), from the anvil's fall to its last burst.
    anvil: Option<anvil::Anvil>,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

/// Whether fighter `k` is a BASS TRUMPET.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// `fire`'s branch for the BASS TRUMPET: its level 2 special, VALKYRIE RIDE ([`ride`]), its level 3 special,
/// SHIELD CHARGE ([`charge`]), and its low special, SPLITTING THE ANVIL ([`anvil`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    if ab.name == ride::NAME {
        ride::start(f, k);
    } else if ab.name == charge::NAME {
        charge::start(f, k);
    } else if ab.name == anvil::NAME {
        anvil::start(f, k);
    } else {
        return false;
    }
    true
}

/// Keeps special `slot` (0 unlock 1, 1 unlock 2) from firing before the next beat: the other one is under way.
fn hold(f: &mut Fight, k: usize, slot: usize) {
    let next = f.t + f.rules.beat;
    if let Some(r) = f.balls[k].ready[slot]
        && r < next
    {
        f.balls[k].ready[slot] = Some(next);
    }
}

/// How far a spin that changes evenly from `w0` to `w1` over `secs` has turned after `tau` seconds.
pub fn turned(w0: f64, w1: f64, secs: f64, tau: f64) -> f64 {
    let s = secs.max(1e-6);
    let a = tau.clamp(0.0, s);
    w0 * a + (w1 - w0) * a * a / (2.0 * s) + w1 * (tau - s).max(0.0)
}

/// The spin after `tau` seconds of a change from `w0` to `w1` over `secs`.
pub fn spin_at(w0: f64, w1: f64, secs: f64, tau: f64) -> f64 {
    w0 + (w1 - w0) * (tau / secs.max(1e-6)).clamp(0.0, 1.0)
}

/// Where a blade thrown from `p` at `v` is after `tau` seconds, and how fast it goes then.
pub fn flown(p: V2, v: V2, tau: f64) -> (V2, V2) {
    let e = dmath::exp(-DRAG * tau);
    let s = (1.0 - e) / DRAG;
    ([p[0] + v[0] * s, p[1] + v[1] * s], [v[0] * e, v[1] * e])
}

/// The reel after `tau` of `secs`: how far out the blade's middle is and how far round it has turned (it starts
/// turning again as it comes in, reaching `w` at the end).
pub fn reeled(r0: f64, secs: f64, w: f64, tau: f64) -> (f64, f64) {
    let u = (tau / secs.max(1e-6)).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let a = tau.clamp(0.0, secs);
    (r0 + (SPIN_R - r0) * e, w * a * a / (2.0 * secs.max(1e-6)))
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.btrumpet[k].ready {
        return;
    }
    let has = |a: &str, b: &str| super::lab::has(f, a) || super::lab::has(f, b);
    let theme = if has("CH13T", "SW22T") {
        1
    } else if has("CH13B", "SW22B") {
        2
    } else if has("CH13E", "SW22E") {
        3
    } else {
        0
    };
    let dmg_x = f
        .rules
        .lab
        .iter()
        .find_map(|c| c.strip_prefix("SWD").and_then(|n| n.parse::<f64>().ok()))
        .map_or(1.0, |n| n / 10.0);
    let (t, th) = (f.t, f.balls[k].th);
    let s = &mut f.brain.btrumpet[k];
    s.ready = true;
    s.t_cut = f64::NEG_INFINITY;
    s.theme = theme;
    s.dmg_x = dmg_x;
    s.sgn = 1.0;
    spin_from(f, k, t, th, SPIN[0], SPIN[0], 0.0);
}

/// Starts a piece of spin at `t`: the blade at `phi`, spin changing from `w0` to `w1` over `secs`.
fn spin_from(f: &mut Fight, k: usize, t: f64, phi: f64, w0: f64, w1: f64, secs: f64) {
    let s = &mut f.brain.btrumpet[k];
    s.phase = Phase::Spin;
    s.t_spin = t;
    s.phi_spin = phi;
    s.w_from = w0;
    s.w_to = w1;
    s.w_secs = secs;
    let data = vec![fv(phi), fv(s.sgn), fv(w0), fv(w1), fv(secs), iv(s.theme)];
    f.ev("bt_spin", k as i64, data);
}

/// The spinning blade's angle and spin now.
fn spin_now(s: &State, t: f64) -> (f64, f64) {
    let tau = t - s.t_spin;
    (
        s.phi_spin + s.sgn * turned(s.w_from, s.w_to, s.w_secs, tau),
        spin_at(s.w_from, s.w_to, s.w_secs, tau),
    )
}

/// The fighter's beat: the first three beats of every bar are the motif's three notes; each spins a spinning blade
/// up a step.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let which = kb.rem_euclid(4);
    if which > 2 {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let s = &f.brain.btrumpet[k];
    let up = s.level < 3;
    // while it waits to split the anvil the blade stays at full spin: the note is kept for later
    let spinning = s.phase == Phase::Spin && !anvil::busy(s);
    let theme = s.theme;
    if up && spinning {
        let (phi, w) = spin_now(s, t);
        let level = s.level + 1;
        f.brain.btrumpet[k].level = level;
        spin_from(f, k, t, phi, w, SPIN[level], GROW * beat);
    } else if up {
        // flying or reeling in: the note is kept for when it spins again
        f.brain.btrumpet[k].level += 1;
    }
    f.ev("bt_note", k as i64, vec![iv(which), iv(i64::from(up)), iv(theme)]);
}

/// The blade's middle and its way (a unit vector) while it flies.
fn flying(s: &State, t: f64) -> (V2, V2) {
    let (p, v) = flown(s.p_fly, s.v_fly, t - s.t_fly);
    (p, v)
}

/// The closest point to `c` on the blade whose middle is `p` and way is `u`.
fn closest(p: V2, u: V2, c: V2) -> V2 {
    let a = clamp(geom::dot(geom::sub(c, p), u), -0.5 * BLADE, 0.5 * BLADE);
    geom::add(p, geom::scale(u, a))
}

/// Starts the reel at `t` from the blade's middle at `p`, flying along `u`.
fn reel_from(f: &mut Fight, k: usize, t: f64, p: V2, u: V2) {
    let me = f.balls[k].p;
    let q = geom::sub(p, me);
    let r0 = geom::norm(q).max(SPIN_R);
    let th = ang(q);
    let secs = ((r0 - SPIN_R) / REEL_V).max(REEL_MIN);
    let s = &mut f.brain.btrumpet[k];
    s.phase = Phase::Reel;
    s.t_reel = t;
    s.r_reel = r0;
    s.th_reel = th;
    s.reel_secs = secs;
    s.level = 0;
    let data = vec![fv(r0), fv(th), fv(secs), fv(s.sgn), fv(SPIN[0]), fv(u[0]), fv(u[1])];
    f.ev("bt_reel", k as i64, data);
}

/// A cut by fighter `k` at `at` with the blade going along `way`.
#[allow(clippy::too_many_arguments)]
fn cut(f: &mut Fight, k: usize, at: V2, way: V2, kind: i64, dmg: f64, knock: V2, kk: f64) {
    let o = 1 - k;
    let s = &mut f.brain.btrumpet[k];
    s.t_cut = f.t;
    let data = vec![
        fv(at[0]),
        fv(at[1]),
        fv(ang(way) - 0.5 * dmath::PI),
        iv(s.theme),
        iv(kind),
    ];
    let dmg = dmg * s.dmg_x;
    f.ev("bt_hit", k as i64, data);
    let what = if kind == 1 { "throw" } else { "chain" };
    if f.damage(k, o, dmg, what, at, 0) {
        f.knock(o, knock, kk);
    }
}

/// The fighter's step: the blade spins, flies or reels in; the horn faces it.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let o = 1 - k;
    let t = f.t;
    // one special at a time: while the riders come the charge waits, and while it charges the riders wait
    if f.brain.btrumpet[k].ride.is_some() {
        hold(f, k, 1);
    }
    if f.brain.btrumpet[k].charge.is_some() {
        hold(f, k, 0);
    }
    // and while the anvil is under way, both wait
    if f.brain.btrumpet[k].anvil.is_some() {
        hold(f, k, 0);
        hold(f, k, 1);
    }
    ride::step(f, k);
    charge::step(f, k, dt);
    anvil::step(f, k, dt);
    let busy = charge::busy(&f.brain.btrumpet[k]) || anvil::busy(&f.brain.btrumpet[k]);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r_o = radius(f, o);
    let held = f.balls[o].held;
    let lim = f.rules.a - 0.12;
    let s = f.brain.btrumpet[k].clone();
    match s.phase {
        Phase::Spin => {
            let (phi, w) = spin_now(&s, t);
            f.balls[k].th = phi.rem_euclid(dmath::TAU);
            let u = dirv(phi);
            let way = geom::scale([-u[1], u[0]], s.sgn);
            let mid = geom::add(me, geom::scale(u, SPIN_R));
            let q = geom::sub(foe, me);
            let d = geom::norm(q);
            // they came inside its reach: the blade cuts and bounces back the other way
            let rel = geom::wrap(ang(q) - phi) * s.sgn;
            let wide = dmath::asin(((r_o + 0.08) / d.max(1e-6)).min(1.0));
            let inside = d - r_o < CHAIN + BLADE && d + r_o > CHAIN + 0.12;
            if inside && rel > 0.0 && rel < wide && t - s.t_cut > 0.15 && !held && !busy {
                let at = closest(mid, u, foe);
                let knock = geom::add(geom::scale(way, 0.6), unit(q));
                cut(f, k, at, way, 0, DMG_SPIN, knock, KNOCK_SPIN);
                f.brain.btrumpet[k].sgn = -s.sgn;
                spin_from(f, k, t, phi, 0.6 * w, SPIN[s.level], 0.35);
                return;
            }
            // at full spin, it lets go the moment the blade's way points at them
            let full = s.level >= THROW_AT && w >= SPIN[THROW_AT] - 1e-9;
            let to = geom::sub(foe, mid);
            let dd = geom::norm(to);
            if full && dd < THROW_RANGE && dd > THROW_MIN && !held && !busy {
                let on_line = geom::dot(way, geom::scale(to, 1.0 / dd));
                let tol = dmath::cos((w * dt * 0.6).max(0.035));
                if on_line >= tol {
                    let v = geom::scale(way, w * SPIN_R);
                    let st = &mut f.brain.btrumpet[k];
                    st.phase = Phase::Fly;
                    st.t_fly = t;
                    st.p_fly = mid;
                    st.v_fly = v;
                    st.t_throw = t;
                    st.t_bounced = None;
                    st.level = 0;
                    let theme = st.theme;
                    f.ev(
                        "bt_throw",
                        k as i64,
                        vec![fv(mid[0]), fv(mid[1]), fv(v[0]), fv(v[1]), iv(theme)],
                    );
                }
            }
        }
        Phase::Fly => {
            let (p, v) = flying(&s, t);
            let u = unit(v);
            f.balls[k].th = ang(geom::sub(p, me)).rem_euclid(dmath::TAU);
            // done: the chain ran out, it flew long enough, or it is a moment past bouncing off them
            let out = geom::norm(geom::sub(p, me)) > CHAIN_OUT;
            let long = t - s.t_throw > FLY_MAX;
            let past = s.t_bounced.is_some_and(|tb| t - tb > AFTER);
            if out || long || past {
                reel_from(f, k, t, p, u);
                return;
            }
            // it meets them: a cut, and it bounces off
            let c = closest(p, u, foe);
            let n = geom::sub(c, foe);
            let dn = geom::norm(n);
            if s.t_bounced.is_none() && dn < r_o + 0.06 && !held {
                let nn = if dn > 1e-6 {
                    geom::scale(n, 1.0 / dn)
                } else {
                    geom::scale(u, -1.0)
                };
                let vn = geom::dot(v, nn);
                if vn < 0.0 {
                    cut(f, k, c, u, 1, DMG_THROW, u, KNOCK_THROW);
                    let v2 = geom::sub(v, geom::scale(nn, (1.0 + BOUNCE) * vn));
                    let p2 = geom::add(p, geom::scale(nn, (r_o + 0.06 - dn).max(0.0)));
                    let st = &mut f.brain.btrumpet[k];
                    st.t_fly = t;
                    st.p_fly = p2;
                    st.v_fly = v2;
                    st.t_bounced = Some(t);
                    f.ev(
                        "bt_bounce",
                        k as i64,
                        vec![fv(p2[0]), fv(p2[1]), fv(v2[0]), fv(v2[1]), iv(0)],
                    );
                    return;
                }
            }
            // the ropes
            for ax in 0..2 {
                if p[ax].abs() > lim && v[ax] * p[ax] > 0.0 {
                    let mut v2 = v;
                    v2[ax] = -v[ax] * ROPE;
                    let mut p2 = p;
                    p2[ax] = lim * p[ax].signum();
                    let st = &mut f.brain.btrumpet[k];
                    st.t_fly = t;
                    st.p_fly = p2;
                    st.v_fly = v2;
                    f.ev(
                        "bt_bounce",
                        k as i64,
                        vec![fv(p2[0]), fv(p2[1]), fv(v2[0]), fv(v2[1]), iv(1)],
                    );
                    return;
                }
            }
        }
        Phase::Reel => {
            let tau = t - s.t_reel;
            let (_, turn) = reeled(s.r_reel, s.reel_secs, SPIN[0], tau);
            let phi = s.th_reel + s.sgn * turn;
            f.balls[k].th = phi.rem_euclid(dmath::TAU);
            if tau >= s.reel_secs {
                let lv = s.level;
                spin_from(f, k, t, phi, SPIN[0], SPIN[lv], GROW * f.rules.beat);
            }
        }
    }
}

/// What a BASS TRUMPET wants for this step (`None`: the fighter is not one): a spot on the circle [`STAND`] round
/// the enemy (further once the blade is nearly spun up), a little ahead of where it is now along its strafing hand,
/// kept inside the ropes. So it stays just outside its spinning blade's reach, drifts round them, and steps back to
/// throw.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.btrumpet[k];
    // the anvil first: it stands at it, facing it, until the blow
    if let Some((dir, pace)) = anvil::stand(s, v.me) {
        return Some(Want {
            dir,
            pace,
            turn: 720.0,
            accel: 10.0,
            ropes: true,
        });
    }
    // its charge next: it backs away to wind up, then stands and aims
    if let Some((dir, pace)) = charge::want_dir(s, v.me, v.foe, v.lim) {
        return Some(Want {
            dir,
            pace,
            turn: 720.0,
            accel: 10.0,
            ropes: true,
        });
    }
    // while its riders come, it first steps out of any lane it stands in
    if let Some(out) = ride::clear_of_lanes(s, v.me, f.t, v.lim) {
        return Some(Want {
            dir: out,
            pace: 1.3,
            turn: 720.0,
            accel: 10.0,
            ropes: true,
        });
    }
    let d = if s.phase == Phase::Spin && s.level + 1 >= THROW_AT {
        STAND + ROOM
    } else {
        STAND
    };
    let b = ang(geom::sub(v.me, v.foe));
    let side = if v.tg[1] * -v.u[0] - v.tg[0] * -v.u[1] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let aim = b + side * AHEAD;
    let mut best: Option<(f64, V2)> = None;
    for i in 0..SPOTS {
        let a = aim + dmath::TAU * i as f64 / SPOTS as f64;
        let raw = geom::add(v.foe, geom::scale([dmath::cos(a), dmath::sin(a)], d));
        let spot = [clamp(raw[0], -v.lim, v.lim), clamp(raw[1], -v.lim, v.lim)];
        let score = geom::wrap(a - aim).abs() + 3.0 * geom::norm(geom::sub(raw, spot));
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((score, spot));
        }
    }
    let spot = best.map_or(v.me, |(_, q)| q);
    let to = geom::sub(spot, v.me);
    let gap = geom::norm(to);
    let dir = if gap > 0.05 { unit(to) } else { v.tg };
    Some(Want {
        dir,
        pace: clamp(0.4 + gap * 0.9, 0.4, 1.3),
        turn: 540.0,
        accel: 8.0,
        ropes: true,
    })
}
