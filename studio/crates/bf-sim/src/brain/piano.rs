//! PIANO's second form, its rework of Dec 23, 2026 (`docs/studio/2026-12-23-piano-rework-design.md`): a crazy little grand
//! piano that wants to play *Für Elise* to its end and does not dare to, because the last key, the A, is wired to a
//! bundle of dynamite. A PIANO fights this way in a rework fight whose `forms` gives it form 2; form 1 (the PIANO ROLL
//! and its three abilities) stays as it was.
//!
//! **The rows and the road.** Its teeth unfold into a row of giant keys along each of the two back ropes: seen from the top
//! corner the red A (outside the ring, on the corner post), then B C D E F G. For every tune one of them comes off its rope
//! and rolls out through the ring as a road under its feet ([`road`]), and that always ends at the red key. Every note it
//! steps on throws a felt hammer ([`hammer`]).
//!
//! - **WRONG NOTE** ([`tune`]): it dances E D# E D# E B D C, eight hammers; then the A is missing. Its foot hangs over the
//!   red key, it does not dare, leaps through the ring to the enemy and stamps a wrong key there instead: the sour hammer, the
//!   big one, which throws the enemy into the ropes.
//! - **The keylid** ([`lid`]): whoever stands on the keys or clings to it gets the lid.
//! - **CHOPSTICKS** ([`sticks`], level 2, form 1's SUSTAIN), **INSIDE JOB** ([`job`], level 3, form 1's GLISSANDO) and
//!   **RIGHT NOTE** ([`right`], below a quarter of its health, form 1's 88 KEYS): the roster keeps form 1's names, and
//!   `bf_core::roster::shown_move` shows these from form 2 on.
//!
//! **Its clock is the band's**: everything is counted in beats from the first beat of the fight ([`now`]).
//!
//! It is a hopper to the engine (`Ball::hopper`): its steps are its own, and it only slides when it is knocked. Whoever it
//! throws or holds is [`Ball::carried`](crate::ball::Ball) along a [`Leg`], put there after every step ([`hold`]).
//!
//! Events of this file: `pn_pose` 30 a second (what it does ([`Does`]), how high it is itself, how high the enemy is, how
//! far the enemy has turned, what the enemy does ([`Is`]), how big it is itself: 0 small, 1 the grand of INSIDE JOB,
//! whether it is bound: 1 dazed, 2 in somebody's hands; which note of its road it is at, -1 without one);
//! `pn_leg` (the enemy's way: from x, y, to x, y, when it starts and ends, the heights at both ends and of the arc
//! between); `pn_rope` (x, y, where it hits the ropes; along the lane x, y). The rest is described in the parts: `pn_*` in
//! [`tune`], [`hammer`] and [`lid`], `pnc_*`, `pnj_*`, `pnr_*` in the specials'.

use bf_core::dmath;
use bf_core::event::Value;

use super::{clamp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod hammer;
pub mod job;
pub mod lid;
pub mod right;
pub mod road;
pub mod sticks;
#[cfg(test)]
mod tests;
pub mod tune;

/// The fighter, and the form of it this is.
pub const NAME: &str = "PIANO";
pub const FORM: i64 = 2;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen to the right, and down the screen toward the camera, in the ring's axes.
pub const X: V2 = [S2, -S2];
pub const Z: V2 = [S2, S2];

/// The balance: what every hit of its own is multiplied by, and how much of a hit lands on it.
pub(crate) const TUNE: f64 = 3.3;
const FRAIL: f64 = 1.3;
/// Some beats a knock dents it more than others: by up to this share either way.
const DENT: f64 = 0.25;
/// One roll of the dice for a whole tune, and one for a big blow: the least and the most of its share it does.
pub(crate) const DICE: [f64; 2] = [0.75, 1.25];

/// How deep in the ring it stands on its row (its middle from the rope line), and how far from the enemy it likes to be.
pub const DEEP: f64 = 0.62;
const APART: f64 = 2.6;
/// How high it stands on the enemy's head.
pub(crate) const HEAD: f64 = 1.05;
/// This much of a knock reaches it, and this much while it has the enemy in a special.
const POISE: f64 = 0.5;
const BOLTED: f64 = 0.2;
/// Its pace (units a second): at the keys, on the way to its other row.
pub(crate) const STEP: f64 = 4.6;
pub(crate) const TRAVEL: f64 = 6.2;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// How much of a fight the enemy may be in its hands, how many beats a special that is due holds up the tune at most, and
/// how many beats of its next special it keeps free for the last one.
const SHARE: f64 = 0.28;
const HOPES: i64 = 4;
const KEPT: f64 = 6.0;
/// The knock out of the ropes, back into the ring.
const REBOUND: f64 = 0.55;
/// What the ropes do to an enemy it has thrown.
const DMG_ROPE: f64 = 2.0 * TUNE;

/// The keys of a row, by their place from the red one: the white ones, then the black ones.
pub mod key {
    pub const A: i64 = 0;
    pub const B: i64 = 1;
    pub const C: i64 = 2;
    pub const D: i64 = 3;
    pub const E: i64 = 4;
    pub const F: i64 = 5;
    pub const G: i64 = 6;
    pub const CS: i64 = 7;
    pub const DS: i64 = 8;
    pub const FS: i64 = 9;
}

/// Where a key's middle is along its row, from the top corner, in keys.
pub fn along(key: i64) -> f64 {
    match key {
        key::CS => 2.0,
        key::DS => 3.0,
        key::FS => 5.0,
        n => n as f64 - 0.5,
    }
}

/// What it is doing (`pn_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    /// Stands or walks.
    #[default]
    Walks = 0,
    /// Dances its tune.
    Plays = 1,
    /// Its foot is over the red key.
    Hole = 2,
    /// In the air, on the way to the enemy's lane.
    Leaps = 3,
    /// Has stamped the wrong key.
    Stamps = 4,
    /// Taps with its two sticks.
    Sticks = 5,
    /// Is the grand of INSIDE JOB.
    Grand = 6,
    /// Waits for the A of RIGHT NOTE, its lid shut.
    Hides = 7,
    /// Is black with soot and plays on.
    Black = 8,
}

/// What the enemy does, as far as that is its doing (`pn_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Is {
    /// Its own thing.
    #[default]
    Free = 0,
    /// Flying from a blow.
    Flies = 1,
    /// Between the sticks.
    Pinched = 2,
    /// Inside the piano.
    Inside = 3,
    /// On the red key, or on its way there.
    Seat = 4,
    /// Blown out of the corner.
    Blown = 5,
}

/// A way the enemy is taken: from `a` to `b`, from `t0` to `t1`, at the heights `z0` to `z1` with an arc `h` high between.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub a: V2,
    pub b: V2,
    pub t0: f64,
    pub t1: f64,
    pub z0: f64,
    pub z1: f64,
    pub h: f64,
}

impl Leg {
    fn share(&self, t: f64) -> f64 {
        if self.t1 - self.t0 < 1e-9 {
            return if t < self.t0 { 0.0 } else { 1.0 };
        }
        clamp((t - self.t0) / (self.t1 - self.t0), 0.0, 1.0)
    }

    /// Where that is at `t`.
    pub fn at(&self, t: f64) -> V2 {
        between(self.a, self.b, self.share(t))
    }

    /// How high.
    pub fn height(&self, t: f64) -> f64 {
        let u = self.share(t);
        self.z0 + (self.z1 - self.z0) * u + 4.0 * self.h * u * (1.0 - u)
    }
}

/// How the enemy's leg ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// They stay where they are: a special of its own goes on with them.
    Stay,
    /// They are let go.
    Off,
    /// In the ropes, which do this much.
    Ropes(f64),
}

/// The enemy in its hands: its leg, how that ends, and whether its weapon sleeps too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    leg: Leg,
    whole: bool,
    end: End,
}

/// What a PIANO in this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat, and the ring's half side as it began.
    zero: Option<f64>,
    ring: f64,
    /// Its row (0 the upper left rope, 1 the upper right one), and which rows lie open.
    pub row: usize,
    open: [bool; 2],
    /// The road under its feet, which way the last one went, which note of it it is at, and how high it is because the enemy
    /// is under it.
    road: Option<road::Road>,
    figure: Option<road::Figure>,
    on: f64,
    on_foe: f64,
    /// Which way round the enemy it struts (1 or -1).
    around: f64,
    /// The tune under way, how many there were, how those that ended at the red key did not dare, whether the long one has been
    /// played, and the last way out of the hole.
    round: Option<tune::Round>,
    pub rounds: i64,
    pub holes: Vec<i64>,
    long: bool,
    /// The beat the next tune starts on at the earliest, and since when a special that is due has kept it from doing so.
    next: i64,
    hopes: Option<i64>,
    hammers: Vec<hammer::Hammer>,
    ids: i64,
    lid: lid::Lid,
    foe: Option<Pin>,
    foe_is: Is,
    foe_up: f64,
    foe_turn: f64,
    /// Beats the enemy was in its hands so far.
    pub helpless: f64,
    guard: f64,
    /// Its boost a step ago.
    boost: f64,
    does: Does,
    up: f64,
    big: f64,
    t_pose: f64,
    /// How high the picture shows it: nobody falls faster than this.
    shown: f64,
    sticks: Option<sticks::Sticks>,
    job: Option<job::Job>,
    right: Option<right::Right>,
    /// The A has been played: from now on it is not afraid of it.
    pub brave: bool,
    /// Tunes since its last special, how often each of the two came, and which of them has been given back once.
    since: i64,
    times: [i64; 2],
    back: [bool; 2],
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn between(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn dist(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Whether fighter `k` is a PIANO in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// The time in beats since the fight's first beat.
pub(super) fn now(f: &Fight, k: usize) -> f64 {
    (f.t - f.brain.piano[k].zero.unwrap_or(f.t) + 1e-9) / f.rules.beat
}

/// The time of beat `x` of the fight.
pub(super) fn when(f: &Fight, k: usize, x: f64) -> f64 {
    f.brain.piano[k].zero.unwrap_or(f.t) + x * f.rules.beat
}

/// The next eighth at least `least` beats from now, as a time.
fn eighth(f: &Fight, k: usize, least: f64) -> f64 {
    let x = now(f, k);
    when(f, k, ((x + least) * 2.0 - 1e-6).ceil() / 2.0)
}

// ------------------------------------------------------------------ the rows

/// The point `s` keys along row `row` from the top corner, `d` into the ring.
pub fn place(a: f64, row: usize, s: f64, d: f64) -> V2 {
    let (s, d) = (-a + s * a / 3.0, -a + d);
    if row == 0 { [d, s] } else { [s, d] }
}

/// How far along row `row` (in keys) and into the ring a point is.
pub fn on_row(a: f64, row: usize, p: V2) -> (f64, f64) {
    let (s, d) = if row == 0 { (p[1], p[0]) } else { (p[0], p[1]) };
    ((s + a) * 3.0 / a, d + a)
}

/// The way a hammer flies from row `row`.
pub fn lane(row: usize) -> V2 {
    if row == 0 { [1.0, 0.0] } else { [0.0, 1.0] }
}

/// Where the enemy sits on the red key.
pub fn seat(a: f64) -> V2 {
    [-a - 0.5, -a - 0.5]
}

/// Its teeth lie on row `row` now.
fn unfold(f: &mut Fight, k: usize, row: usize) {
    if !std::mem::replace(&mut f.brain.piano[k].open[row], true) {
        f.ev("pn_open", k as i64, vec![iv(row as i64)]);
    }
}

// ------------------------------------------------------------------ the enemy in its hands

/// Whether something has hold of fighter `o` that nothing may take it from.
fn gripped(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor. Its weapon sleeps while it is held.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of. In the middle of a big move of its own it can't: that is seen through first.
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried && !moving(f, o)
}

/// Whether a special of fighter `o` that takes its body along is under way.
fn moving(f: &Fight, o: usize) -> bool {
    super::harp::moving(f, o)
        || super::cfagott::special(f, o)
        || super::cello::busy(f, o)
        || super::bdrum::special(f, o)
        || super::baritone::holds(f, o)
        || super::tenor::holds(f, o)
        || super::timpani::busy(f, o)
        || super::acoustic::holds(f, o)
        || super::trombone::busy(f, o)
        || super::cbclar::special(f, o)
        || super::drumkit::special(f, o)
}

/// Whether something else has it: held, grabbed, pinned, in pieces, rewinding.
fn snatched(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || b.shadow > 0.0 || rewinding(f, k)
}

/// Whether something keeps it from moving or acting.
fn hindered(f: &Fight, k: usize) -> bool {
    snatched(f, k) || f.balls[k].carried || stunned(f, k)
}

/// Whether anybody has gone down.
fn over(f: &Fight) -> bool {
    f.winner.is_some() || f.balls.iter().any(|b| b.hp <= 0.0)
}

/// Takes the enemy along `leg`; `whole`: its weapon sleeps meanwhile.
fn take(f: &mut Fight, k: usize, leg: Leg, whole: bool, is: Is, end: End) {
    let o = 1 - k;
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "key");
    }
    let whole = whole || footloose(f, o);
    let t = f.t;
    let s = &mut f.brain.piano[k];
    s.foe = Some(Pin { leg, whole, end });
    s.foe_is = is;
    let b = &mut f.balls[o];
    b.carried = true;
    b.p = leg.at(t);
    b.boost = 0.0;
    f.ev(
        "pn_leg",
        k as i64,
        vec![
            fv(leg.a[0]),
            fv(leg.a[1]),
            fv(leg.b[0]),
            fv(leg.b[1]),
            fv(leg.t0),
            fv(leg.t1),
            fv(leg.z0),
            fv(leg.z1),
            fv(leg.h),
        ],
    );
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    if f.brain.piano[k].foe.take().is_none() {
        return;
    }
    let s = &mut f.brain.piano[k];
    s.foe_is = Is::Free;
    s.foe_up = 0.0;
    let o = 1 - k;
    let (v, lim) = (f.rules.v, f.rules.a - radius(f, o));
    let b = &mut f.balls[o];
    b.carried = false;
    b.p = [clamp(b.p[0], -lim, lim), clamp(b.p[1], -lim, lim)];
    b.v = geom::scale(if geom::norm(way) > 1e-9 { unit(way) } else { Z }, v);
    b.boost = boost;
}

/// After every step's weapons: whoever it has hold of is on its leg, whatever their own weapon did; and a throw that is over
/// ends in the ropes.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        let Some(pin) = f.brain.piano[k].foe else { continue };
        let (t, o) = (f.t, 1 - k);
        // (something took them all the same: its next step lets go)
        if f.balls[o].held || f.balls[o].grabbed {
            continue;
        }
        let b = &mut f.balls[o];
        b.p = pin.leg.at(t);
        let n = geom::norm(b.v);
        if n > 1e-9 {
            b.v = geom::scale(b.v, 1e-3 / n);
        }
        b.boost = 0.0;
        if pin.whole || footloose(f, o) {
            f.balls[o].stun = f.balls[o].stun.max(DAZE);
        }
        let s = &mut f.brain.piano[k];
        s.foe_up = pin.leg.height(t);
        if pin.whole {
            s.helpless += f.rules.dt / f.rules.beat;
        }
        if f.balls[k].hp <= 0.0 {
            // it goes down with the enemy in its hands: the winner is back in the ring
            release(f, k, geom::scale(f.balls[o].p, -1.0), 0.0);
        }
    }
}

/// Whether it has the enemy in hand in a special: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.piano[k].foe.is_some_and(|p| p.whole)
}

/// The enemy's flight ends.
fn flown(f: &mut Fight, k: usize) {
    let Some(pin) = f.brain.piano[k].foe else { return };
    let o = 1 - k;
    if f.balls[o].held || f.balls[o].grabbed {
        // something of its own has it again
        f.brain.piano[k].foe = None;
        f.brain.piano[k].foe_is = Is::Free;
        f.balls[o].carried = false;
        return;
    }
    if pin.end == End::Stay || f.t + 1e-9 < pin.leg.t1 {
        return;
    }
    let way = unit(geom::sub(pin.leg.b, pin.leg.a));
    let p = pin.leg.b;
    let End::Ropes(dmg) = pin.end else {
        release(f, k, way, 0.3);
        return;
    };
    f.ev("pn_rope", k as i64, vec![fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1])]);
    land(f, k, dmg, "ropes", p, 0);
    // back toward the middle, a little to one side
    let back = unit(geom::sub(geom::scale(p, 0.2), p));
    let turn = f.rng.uniform(-0.4, 0.4);
    let (c, s) = (dmath::cos(turn), dmath::sin(turn));
    let back = [c * back[0] - s * back[1], s * back[0] + c * back[1]];
    release(f, k, back, REBOUND);
}

/// The way from `p` along `u` to the ropes, for the enemy's middle: where it ends, and how far that is.
fn to_ropes(f: &Fight, o: usize, p: V2, u: V2) -> (V2, f64) {
    let lim = f.rules.a - radius(f, o);
    let mut far = 12.0_f64;
    for c in 0..2 {
        if u[c].abs() > 1e-9 {
            far = far.min(((lim * u[c].signum() - p[c]) / u[c]).max(0.0));
        }
    }
    (geom::add(p, geom::scale(u, far)), far)
}

/// A hit of its on the enemy; a shield is no help against what already has hold of them.
fn land(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2, sub: i64) -> bool {
    let o = 1 - k;
    let held = f.brain.piano[k].foe.is_some();
    let shield = f.balls[o].shield;
    if held {
        f.balls[o].shield = 0.0;
    }
    let hurt = f.damage(k, o, dmg, how, at, sub);
    if held {
        f.balls[o].shield = shield;
        // (a hit this big makes the engine throw them: they are on their leg)
        f.balls[o].boost = 0.0;
    }
    hurt
}

/// The most a blow may do that leaves them on their feet.
fn spares(f: &Fight, k: usize) -> f64 {
    let b = &f.balls[1 - k];
    let guard = if b.resting { b.guard } else { 1.0 };
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * guard;
    (b.hp - 0.6) / scale.max(1e-9)
}

/// [`land`], but it leaves them on their feet: nobody goes down out of the picture, a beat before the blow that shows it.
fn land_light(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2, sub: i64) -> bool {
    let most = spares(f, k);
    most > 0.0 && land(f, k, dmg.min(most), how, at, sub)
}

/// Where the enemy will be `secs` from now, kept in the ring (a guess: most of its way, straight on).
fn guess(f: &Fight, o: usize, secs: f64) -> V2 {
    let b = &f.balls[o];
    let still = b.stun > 0.0 || b.held || b.carried || b.hopper;
    let part = if still { 0.0 } else { 0.7 };
    let p = geom::add(b.p, geom::scale(b.v, part * secs.min(0.6)));
    let lim = f.rules.a - radius(f, o);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// One roll of the dice.
fn roll(f: &mut Fight) -> f64 {
    f.rng.uniform(DICE[0], DICE[1])
}

// ------------------------------------------------------------------ its feet

/// Moves itself toward `to` at `speed`. How far is left.
fn go(f: &mut Fight, k: usize, to: V2, speed: f64, dt: f64) -> f64 {
    let lim = f.rules.a - radius(f, k);
    let to = [clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)];
    let me = f.balls[k].p;
    let left = dist(me, to);
    if left < 1e-6 {
        return 0.0;
    }
    let step = (speed * dt).min(left);
    f.balls[k].p = between(me, to, step / left);
    left - step
}

/// Its place `s` keys along its row.
fn spot(f: &Fight, k: usize, s: f64) -> V2 {
    place(f.rules.a, f.brain.piano[k].row, s, DEEP)
}

/// Struts round the enemy, out of their reach: it is never in one place for long.
fn roam(f: &mut Fight, k: usize, dt: f64) {
    let lim = f.rules.a - radius(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let away = geom::sub(me, foe);
    let u = if geom::norm(away) > 0.1 { unit(away) } else { Z };
    let one = |way: f64| {
        let (c, s) = (dmath::cos(0.8 * way), dmath::sin(0.8 * way));
        let v = [c * u[0] - s * u[1], s * u[0] + c * u[1]];
        let to = geom::add(foe, geom::scale(v, APART));
        [clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)]
    };
    let mut to = one(f.brain.piano[k].around);
    let deep = |p: V2| on_row(f.rules.a, 0, p).1.min(on_row(f.rules.a, 1, p).1);
    if dist(to, foe) < 1.75 || dist(to, me) < 0.35 || deep(to) < 1.6 && deep(to) < deep(me) {
        // (the ropes are in the way there, or it would only be back at its keys)
        let s = &mut f.brain.piano[k];
        s.around = -s.around;
        to = one(s.around);
    }
    go(f, k, to, STEP, dt);
}

// ------------------------------------------------------------------ the fight's side

/// Whether one of its specials is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.piano[k];
    s.sticks.is_some() || s.job.is_some() || s.right.is_some()
}

/// Whether nothing of its own is under way.
fn idle(f: &Fight, k: usize) -> bool {
    f.brain.piano[k].round.is_none() && !special(f, k)
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(kind: &AbilityKind) -> bool {
    matches!(kind, AbilityKind::Sustain | AbilityKind::Arc | AbilityKind::Runoff)
}

/// Whether the enemy has drawn the ring in (the SOPRILLO SAX's SMALL WORLD): its rows are too short for its specials.
fn cramped(f: &Fight, k: usize) -> bool {
    f.rules.a < f.brain.piano[k].ring - 1e-6
}

/// Whether the special of slot `slot` (none: its last one) may start on this beat, as far as the tune is not in its way.
fn open_for(f: &Fight, k: usize, slot: Option<usize>) -> bool {
    let ready = free(f, 1 - k) && !hindered(f, k) && f.balls[k].boost <= super::STAGGER;
    ready && turn_of(f, k, slot)
}

/// Whether it is that one's turn, whatever anybody is in the middle of on this beat.
fn turn_of(f: &Fight, k: usize, slot: Option<usize>) -> bool {
    let s = &f.brain.piano[k];
    if over(f) || special(f, k) || cramped(f, k) || s.zero.is_none() || s.rounds == 0 || s.foe.is_some() {
        return false;
    }
    let Some(slot) = slot else { return true };
    let (held, long) = match slot {
        0 => (sticks::HELD, sticks::LONG),
        _ if s.times[1] > 0 => (job::HELD_SHORT, job::LONG_SHORT),
        _ => (job::HELD, job::LONG),
    };
    // a tune between two specials; and the enemy is not in its hands for more than a share of the fight
    let again = s.times[slot] > 0;
    let kept = if again && !s.brave { KEPT } else { 0.0 };
    s.since >= 1
        && s.helpless + held + if again { kept } else { 0.0 } <= SHARE * (now(f, k) + long as f64 + 24.0)
        && !(again && s.times[1 - slot] == 0 && ripe(f, k, 1 - slot))
}

fn ripe(f: &Fight, k: usize, slot: usize) -> bool {
    f.balls[k].ready[slot].is_some_and(|at| f.t >= at - 1e-6)
}

/// Whether one of its specials is due.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp {
        return turn_of(f, k, None);
    }
    (0..2).any(|slot| ripe(f, k, slot) && turn_of(f, k, Some(slot)))
}

/// Whether its special `ab` must wait for a later beat: they start between two tunes, on every other beat.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !takes(&ab.kind) {
        return false;
    }
    if !idle(f, k) || (now(f, k) + 0.02).rem_euclid(2.0) > 0.1 {
        return true;
    }
    !match ab.kind {
        AbilityKind::Runoff => open_for(f, k, None),
        AbilityKind::Arc => open_for(f, k, Some(1)),
        _ => open_for(f, k, Some(0)),
    }
}

/// `fire`'s branch for this form: says whether it took the ability.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    if special(f, k) || f.brain.piano[k].zero.is_none() {
        // (only a stage direction of the workbench asks for a second one)
        return true;
    }
    tune::give_way(f, k);
    let s = &mut f.brain.piano[k];
    s.hopes = None;
    s.since = 0;
    f.balls[k].boost = 0.0;
    s.boost = 0.0;
    match ab.kind {
        AbilityKind::Sustain => sticks::start(f, k),
        AbilityKind::Arc => job::start(f, k),
        AbilityKind::Runoff => right::start(f, k),
        _ => {}
    }
    true
}

/// A special is over: the next tune starts on beat `x` at the earliest.
fn done(f: &mut Fight, k: usize, x: f64) {
    road::gone(f, k);
    let s = &mut f.brain.piano[k];
    s.next = (x / 2.0).round() as i64 * 2;
    s.up = 0.0;
    s.big = 0.0;
    f.balls[k].carried = false;
}

/// A special came to nothing: it is given again, once.
fn give_back(f: &mut Fight, k: usize, slot: usize) {
    if !std::mem::replace(&mut f.brain.piano[k].back[slot], true) {
        f.balls[k].ready[slot] = Some(f.t);
        f.brain.piano[k].times[slot] -= 1;
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.piano[k].ready {
        return;
    }
    let b = &mut f.balls[k];
    b.hopper = true;
    // it is heavy: a clash moves the other one
    b.mass = Some(2.0);
    let a = f.rules.a;
    let me = f.balls[k].p;
    // the nearer of its two rows
    let row = usize::from(on_row(a, 1, me).1 < on_row(a, 0, me).1);
    let s = &mut f.brain.piano[k];
    s.ready = true;
    s.on = -1.0;
    s.around = if k == 0 { 1.0 } else { -1.0 };
    s.ring = a;
    s.row = row;
    s.guard = FRAIL;
}

/// The fighter's beat.
pub fn beat(f: &mut Fight, k: usize, _kb: i64) {
    ready(f, k);
    let t = f.t;
    let first = f.brain.piano[k].zero.is_none();
    if first {
        f.brain.piano[k].zero = Some(t);
        let row = f.brain.piano[k].row;
        unfold(f, k, row);
    }
    f.brain.piano[k].guard = FRAIL * f.rng.uniform(1.0 - DENT, 1.0 + DENT);
    if !idle(f, k) || over(f) {
        return;
    }
    let n = now(f, k).round() as i64;
    let s = &f.brain.piano[k];
    if n < s.next || (n - s.next) % 2 != 0 {
        return;
    }
    if due(f, k) {
        // a special that is due goes first, but it does not hold the tune up for long
        let since = *f.brain.piano[k].hopes.get_or_insert(n);
        if n < since + HOPES {
            return;
        }
    }
    f.brain.piano[k].hopes = None;
    if snatched(f, k) {
        return;
    }
    tune::start(f, k, n);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    if f.brain.piano[k].zero.is_none() {
        // before the first beat: to its row
        let to = spot(f, k, 3.2);
        go(f, k, to, TRAVEL, dt);
        return;
    }
    f.balls[k].resting = true;
    f.balls[k].guard = f.brain.piano[k].guard;
    // how much of a knock reaches it
    let was = f.brain.piano[k].boost;
    let part = if holds(f, k) || f.brain.piano[k].job.is_some() {
        BOLTED
    } else {
        POISE
    };
    let b = &mut f.balls[k].boost;
    if *b > was + 0.05 {
        *b = was.max(*b * part);
    }
    f.brain.piano[k].boost = *b;
    if !over(f) {
        flown(f, k);
        sticks::step(f, k, dt);
        job::step(f, k, dt);
        right::step(f, k, dt);
        tune::step(f, k, dt);
        lid::step(f, k);
        if idle(f, k) && !hindered(f, k) {
            f.brain.piano[k].does = Does::Walks;
            f.brain.piano[k].up = 0.0;
            roam(f, k, dt);
        }
    }
    if over(f) {
        f.balls[k].air = false;
        sticks::step(f, k, dt);
        // (nobody stays in the air)
        if !special(f, k) {
            let up = &mut f.brain.piano[k].up;
            *up = (*up - 6.0 * dt).max(0.0);
        }
    }
    hammer::step(f, k, dt);
    if f.brain.piano[k].foe_is != Is::Free {
        f.brain.piano[k].foe_turn += dt / f.rules.beat * 4.0;
    }
    pose(f, k);
}

/// Tells the picture how it stands, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.piano[k].t_pose {
        return;
    }
    let own = f.brain.piano[k].job.is_some() || f.brain.piano[k].sticks.is_some();
    let bound = if snatched(f, k) || f.balls[k].carried && !own {
        2
    } else {
        i64::from(stunned(f, k))
    };
    let s = &mut f.brain.piano[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    s.shown = s.up.max(s.shown - 0.8);
    let data = vec![
        iv(s.does as i64),
        fv(s.shown),
        fv(s.foe_up),
        fv(s.foe_turn),
        iv(s.foe_is as i64),
        fv(s.big),
        iv(bound),
        fv(s.on),
    ];
    f.ev("pn_pose", k as i64, data);
}
