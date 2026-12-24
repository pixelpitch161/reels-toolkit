//! BASS CLARINET's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-bass-clarinet-rework-design.md`):
//! **THE PRIMA BALLERINA**. The most famous moment a bass clarinet has is its answer to the celesta in a ballet, and in its
//! first form it already whirled round on its floor peg. So it dances: a ball in a tutu on one leg, the peg the tip of its
//! shoe. A BASS CLARINET fights this way in a rework fight whose `forms` gives it form 2; form 1 (ENDPIN ANCHOR, SLAP TONGUE,
//! MULTIPHONICS and LIGHTS OUT) and every fight without `rework` keep what they had. A form is frozen once it is merged.
//!
//! **ON POINTE**, the standard attack, counts to its hit, on beat 1 or 3 of a bar. Two beats before it the peg goes in, after
//! a hop ([`Mode::Plie`]). A beat before it the enemy's distance chooses the figure ([`Figure`]): the fouetté whips its free
//! leg round once to four times ([`Mode::Whirl`]), the grand jeté leaps ([`Mode::Leap`]), and the polite bow boots whoever is
//! close with the leg that goes up behind it ([`Mode::Bow`]). Then **the answer comes back** ([`Mode::Hold`]): the leg stays
//! out, the enemy bounces off the ropes the way a mirror would send it and runs face first into the sole. A figure that finds
//! nobody ends dizzy, in a slow slip or in the split ([`Mode::Dizzy`], [`Mode::Slip`], [`Mode::Split`]).
//!
//! Its tutu grows a layer with every hit that throws the enemy (four at most, [`State::layers`]) and loses one to a hard hit
//! on it; in the plié that flips the tutu over its head and it has to start again.
//!
//! Its level 2 special is CATCH ME ([`catch`]), its level 3 TOUGH NUT ([`nut`]), its low TIMBER ([`timber`]). They go one at a
//! time and never into an attack. Whoever it carries is put where it belongs after every step of the engine ([`hold`]).
//!
//! Events: `bc_pose` (60 a second), `bc_tok`, `bc_figure`, `bc_early`, `bc_frill`, `bc_hit`, `bc_rope`, `bc_tock`, `bc_down`,
//! `bc_miss`, `bc_fall`, `bc_layer`, `bc_wound`, `bc_off`, and the specials' `bcc_*`, `bcn_*`, `bct_*`; the design's table says
//! what each carries. Hits: `toe`, `twirl`, `frill`, `bcrope`, `tock`, `leap`, `bow`, `pratfall`, `sink`, `splat`, `bouquet`,
//! `bonk`, `skid`, `teeth`, `crack`, `spat`, `ribbon`, `thwack`, `bauble`, `timber`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod catch;
pub mod nut;
#[cfg(test)]
mod tests;
pub mod timber;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "BASS CLARINET";
pub const FORM: i64 = 2;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times.
pub(crate) const TUNE: f64 = 1.75;
pub(crate) const FRAIL: f64 = 1.7;
/// How good a night it has: one roll for the whole fight, on what it deals and on what it takes. Its many hits average
/// out, so without it nearly every fight of a pair would end the same way.
const NIGHT: (f64, f64) = (0.2, 0.15);
/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_TOE: f64 = 4.5;
const DMG_LEAP: f64 = 5.0;
const DMG_BOW: f64 = 4.5;
const DMG_TWIRL: f64 = 1.2;
const DMG_FRILL: f64 = 0.8;
const DMG_ROPE: f64 = 2.0;
const DMG_TOCK: [f64; 3] = [1.8, 1.2, 0.8];
const DMG_FALL: f64 = 6.0;
/// How much harder or softer a hit can come out.
const SWAY: f64 = 0.35;

/// Beats from the peg going in to the hit, in a whole plié and in a short one, and the beats before the hit at which the
/// figure is chosen at the latest.
const COUNT: f64 = 2.0;
const SHORT: f64 = 1.0;
const CHOICE: f64 = 1.0;
/// How many beats a whirl of one, two, three and four turns takes; the leap's flight to the hit, and on to the floor; how
/// long the bow takes.
const WHIRLS: [f64; 4] = [0.75, 1.0, 1.25, 1.5];
const FLIGHT: f64 = 1.0;
const LANDS: f64 = 0.4;
const BOWS: f64 = 0.8;
/// How far from the enemy it likes to hit from (middle to middle): the whirl, the leap at its hit, the bow.
const REACH: [f64; 3] = [2.2, 2.15, 1.9];
/// The nearest and the furthest a leg still finds its enemy, and how far off its line a leap may be.
const BAND: (f64, f64) = (1.0, 2.7);
const WIDE: f64 = 0.85;
/// Where it wants to put its peg for each figure (middle to middle).
const STAND: [f64; 3] = [2.2, 3.9, 1.5];
/// Under the first distance the bow, over the second the leap, whatever it wanted (the whirl makes room for itself); and the
/// furthest a leap goes.
const NEAR: f64 = 0.9;
const FAR: f64 = 3.35;
const LEAP: f64 = 3.0;
/// How far it can hop on to its peg, how fast it drifts after its enemy while it whirls, and how fast while it bows.
const HOP: f64 = 3.0;
const DRIFT: f64 = 4.2;
/// The most layers of its tutu; the count of layers from which the rim shoves; how far it shoves.
pub const LAYERS: i64 = 4;
const FRILLS: i64 = 3;
const RIM: f64 = 1.5;
/// The knock it cannot hop out of.
const REELS: f64 = 1.5;
/// A hit on it that winds it up, and one that tears a layer off; attacks between two tutus over its head.
const NUDGE: f64 = 0.35;
const JOLT: f64 = 3.0;
const HOODS: i64 = 3;
/// How far the enemy is from the middle of the ball when it is on the sole (its own radius is the rest).
const SOLE: f64 = 0.6;
/// How fast the enemy flies off the shoe at most and at least, and how much slower it comes back.
const FLY: (f64, f64) = (2.6, 13.0);
const BACK: f64 = 0.72;
/// The least time it is on its way to the ropes (seconds), and how far away the shoe is when the knee is bent.
const DENT: f64 = 0.07;
const BENT: f64 = 1.65;
/// How long it sticks to the sole (seconds).
const STICKS: f64 = 0.08;
/// Beats it is dizzy, slips and sits in the split.
const DIZZY: f64 = 2.0;
const SLIP: f64 = 2.5;
const SPLIT: f64 = 1.75;
/// The share of a knock it takes with its peg in the floor.
const PEGGED: f64 = 0.4;
/// Attacks between two of its earned specials.
const BETWEEN: i64 = 2;
/// An enemy that was let go catches up with a move of its own no faster than this, for so long.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
const DAZE: f64 = 0.05;

/// Its three figures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Figure {
    #[default]
    Whirl = 0,
    Leap = 1,
    Bow = 2,
}

/// One flight of the enemy: off the sole to the ropes, and back to the sole.
#[derive(Clone, Copy, Debug)]
struct Flight {
    t0: f64,
    from: V2,
    /// When it is at the ropes, where, and at which.
    t1: f64,
    rope: V2,
    wall: i64,
    /// When it is back, where, and which way the leg points then.
    t2: f64,
    to: V2,
    th: f64,
    bounced: bool,
}

/// What it is doing.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    /// It walks to its next place on the tips of its toes.
    #[default]
    Tiptoe,
    /// The peg is in, the knees bend. `hop`: from where to where it flies on to its peg, before `t0`.
    Plie {
        t0: f64,
        hit: f64,
        want: Figure,
        turns: usize,
        wound: bool,
        /// Until when the tutu is over its head.
        hood: Option<f64>,
        late: bool,
        hop: Option<(V2, V2)>,
    },
    /// The free leg goes round. `from`: which way it pointed at `t0`.
    Whirl {
        t0: f64,
        hit: f64,
        turns: usize,
        sense: f64,
        from: f64,
        passed: usize,
        frilled: bool,
    },
    Leap {
        t0: f64,
        hit: f64,
        from: V2,
        to: V2,
    },
    Bow {
        t0: f64,
        hit: f64,
    },
    /// The leg stays out. `land`: the end of a leap, from where, to where, until when.
    Hold {
        figure: Figure,
        t0: f64,
        until: f64,
        left: i64,
        done: i64,
        flight: Option<Flight>,
        land: Option<(V2, V2, f64)>,
        dizzy: bool,
    },
    Dizzy {
        t0: f64,
        spin: f64,
        fell: bool,
    },
    Slip {
        t0: f64,
    },
    Split {
        t0: f64,
        from: V2,
        to: V2,
    },
}

/// What the enemy does, as far as it is the Bass Clarinet's work: the numbers of `bc_pose`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Foe {
    #[default]
    Own = 0,
    Flies = 1,
    Back = 2,
    Tock = 3,
    /// Arms out to catch it.
    Ready = 4,
    /// It holds the Bass Clarinet up.
    Holds = 5,
    Flat = 6,
    /// The Bass Clarinet holds it up.
    Lifted = 7,
    Dropped = 8,
    /// On its way into the jaw, or in it.
    Jaw = 9,
    /// Up out of the picture.
    Up = 10,
    Ribbon = 11,
    Trunk = 12,
    Under = 13,
}

/// Its specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Catch,
    Nut,
    Timber,
}

/// Whoever it carries: where, and whether its weapon sleeps.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a BASS CLARINET in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat, and the last beat it has looked at.
    zero: Option<f64>,
    kb: i64,
    mode: Mode,
    /// Attacks begun, and hits that threw the enemy.
    tries: i64,
    hits: i64,
    /// Layers of its tutu.
    pub layers: i64,
    /// The bar of its tune the next attack plays: a miss plays it again.
    tune: i64,
    /// What it wants to dance next, the figure before, and which of the three it has shown.
    next: Figure,
    last: Option<Figure>,
    shown: [bool; 3],
    /// Whether it has been dizzy once, the sense of its last whirl, and the attack from which its tutu may flip again.
    dizzied: bool,
    sense: f64,
    hood_from: i64,
    /// When it hit last.
    t_hit: f64,
    /// The earliest time it begins again, whether it could not on the last strong beat, and beats it has waited for a special.
    t_free: f64,
    late: bool,
    waited: i64,
    spot: Option<V2>,
    t_spot: f64,
    mood: f64,
    /// Its roll for the whole fight ([`NIGHT`]).
    night: f64,
    /// What it carries: the enemy, itself; where the enemy it let go was, until when that matters.
    foe: Option<Pin>,
    me: Option<Pin>,
    leash: Option<(V2, f64)>,
    /// For the picture: which way the free leg points (never wrapped), how far it is out, how far off its sole is, how far
    /// its axis leans and which way.
    th: f64,
    out: f64,
    sole: f64,
    lean: f64,
    lean_way: f64,
    figure: Figure,
    foe_does: Foe,
    foe_z: f64,
    me_z: f64,
    /// How many of the fight's events it has read, and where the enemy was a step ago.
    seen: usize,
    foe_was: V2,
    /// Attacks a next earned special waits for, the last of the two, how often each has come, and the one under way.
    owed: i64,
    earned: Option<Special>,
    catches: i64,
    nuts: i64,
    catch: Option<catch::Catch>,
    nut: Option<nut::Nut>,
    timber: Option<timber::Timber>,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the picture, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn bv(x: bool) -> Value {
    Value::Int(i64::from(x))
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast at first, slow at the end.
fn ease_out(u: f64) -> f64 {
    let v = 1.0 - clamp(u, 0.0, 1.0);
    1.0 - v * v
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dist(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How much a kick along `u` is hidden in the picture: straight up or down it the leg cannot be read (0 across it, 1 along
/// the view).
fn blind(u: V2) -> f64 {
    let across = geom::dot(u, U2).abs();
    clamp((0.5 - across) / 0.5, 0.0, 1.0)
}

/// How much of an enemy at `foe` it would cover from `me`: its ball and its tutu stand high over its foot, so they are in front
/// of whoever is further up the picture (0 not at all, 1 all of it).
fn covers(me: V2, foe: V2) -> f64 {
    let off = geom::sub(me, foe);
    let (across, near) = (geom::dot(off, U2).abs(), geom::dot(off, D2));
    clamp((1.9 - across) / 1.2, 0.0, 1.0) * clamp((near - 0.3) / 0.9, 0.0, 1.0)
}

/// Whether fighter `k` is a BASS CLARINET in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether something has hold of fighter `o` that nothing may take it from.
fn gripped(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held || b.grabbed || b.pinned || gone(f, o) || b.strut.is_some()
}

/// Whether nothing can hit fighter `o` where it is.
fn gone(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    rewinding(f, o) || b.shadow > 0.0 || b.smashed > 0.0 || b.swan.is_some() || b.dive.is_some()
}

/// Whether its own weapon moves fighter `o`'s feet.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of by BASS CLARINET `k`.
fn free(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    !gripped(f, o) && (!f.balls[o].carried || f.brain.bclar[k].foe.is_some())
}

/// Whether a kick does not throw fighter `o`: a drum that rolls, or one in the middle of a move of its own
/// that takes its body along.
fn heavy_feet(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.rolling || moving(f, o)
}

/// Whether fighter `o` is in the middle of a move of its own that takes its body along.
fn moving(f: &Fight, o: usize) -> bool {
    super::glockenspiel::moving(f, o) || super::drumkit::special(f, o) || super::cbclar::special(f, o)
}

/// Whether something has hold of the Bass Clarinet `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.bclar[k].me.is_none())
}

/// Whether enemy `o` is already reaching for it: a breath being drawn, a rush, a hold.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Enemy `o` lets go of whatever its arms hold, or reach for.
fn hands_off(f: &mut Fight, o: usize) {
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "pointe");
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it meanwhile, its weapon moves its feet,
/// and sleeps with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let loose = footloose(f, 1 - k);
    let b = &mut f.balls[1 - k];
    let was = f.brain.bclar[k].foe;
    let whole = was.is_some_and(|q| q.whole || dist(b.p, q.p) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.bclar[k].foe = Some(Pin { p, whole });
}

/// Takes the enemy and puts its weapon to sleep too.
fn take_whole(f: &mut Fight, k: usize, p: V2) {
    let b = &mut f.balls[1 - k];
    b.carried = true;
    b.p = p;
    f.brain.bclar[k].foe = Some(Pin { p, whole: true });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.bclar[k];
    s.foe_z = 0.0;
    s.foe_does = Foe::Own;
    if s.foe.take().is_none() {
        return;
    }
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the Bass Clarinet itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    let p = inside(p, f.rules.a - radius(f, k));
    f.brain.bclar[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// Moves it toward `to`, no faster than `pace` (ring units a second).
fn glide(f: &mut Fight, k: usize, to: V2, pace: f64) {
    let me = f.balls[k].p;
    let gap = geom::sub(to, me);
    let d = geom::norm(gap);
    let step = (pace * f.rules.dt).min(d);
    let p = if d > 1e-9 {
        geom::add(me, geom::scale(gap, step / d))
    } else {
        me
    };
    carry_me(f, k, p);
}

/// It is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.bclar[k];
    s.me_z = 0.0;
    if s.me.take().is_none() {
        return;
    }
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(to), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever a BASS CLARINET carries is where it carries it, inside the ropes as they are now.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.bclar[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.bclar[k].foe.is_none() && !gripped(f, 1 - k);
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.bclar[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.bclar[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let lim = f.rules.a - radius(f, b);
            let ball = &mut f.balls[b];
            if !own && dist(ball.p, pin.p) > 1e-6 {
                pin.whole = true;
            }
            pin.p = inside(pin.p, lim);
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if pin.whole && !own {
                ball.stun = ball.stun.max(DAZE);
            }
            let s = &mut f.brain.bclar[k];
            if own {
                s.me = Some(pin);
            } else {
                s.foe = Some(pin);
            }
        }
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.bclar[k].ready {
        return;
    }
    let seen = f.events.len();
    let (t, me, foe) = (f.t, f.balls[k].p, f.balls[1 - k].p);
    let mood = f.rng.uniform(-1.0, 1.0);
    let sense = if f.rng.uniform(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
    let night = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.bclar[k];
    s.ready = true;
    s.mood = mood;
    s.night = night;
    s.sense = sense;
    s.seen = seen;
    s.kb = -1;
    s.layers = 1;
    s.sole = REACH[0] - SOLE;
    s.th = angle(geom::sub(foe, me));
    s.t_hit = t;
    s.foe_was = foe;
}

/// The fighter's beat: the bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.bclar[k].zero.get_or_insert(zero);
}

/// The time of beat `kb` of the fight.
fn time_of(f: &Fight, k: usize, kb: i64) -> f64 {
    f.brain.bclar[k].zero.unwrap_or(0.0) + kb as f64 * f.rules.beat
}

/// The beat that is half a beat away, when the fight has just come to that half.
fn next_beat(f: &mut Fight, k: usize) -> Option<i64> {
    let zero = f.brain.bclar[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat + 0.5 + 1e-6).floor() as i64;
    let s = &mut f.brain.bclar[k];
    let new = kb > s.kb;
    s.kb = s.kb.max(kb);
    new.then_some(kb)
}

/// How hard a hit comes out: its own dice, or every fight of a pair ends much alike.
fn sway(f: &mut Fight, by: f64) -> f64 {
    1.0 + f.rng.uniform(-by, by)
}

/// A blow of its own at `p`: the engine's knock and rope slam for a heavy hit are not wanted, the move throws the enemy
/// itself. `spare`: it cannot take the last of the enemy's health (the joke is finished first).
fn blow(f: &mut Fight, k: usize, dmg: f64, how: &str, p: V2, spare: bool) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * TUNE * (1.0 + NIGHT.0 * f.brain.bclar[k].night);
    if spare {
        let b = &f.balls[o];
        let scale =
            f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
        if scale > 1e-9 {
            dmg = dmg.min((b.hp - 0.4) / scale);
        }
        if dmg <= 0.0 {
            return true;
        }
    }
    let (v, boost) = (f.balls[o].v, f.balls[o].boost);
    let landed = f.damage(k, o, dmg, how, p, 0);
    let t = f.t;
    let pace = &mut f.brain.pacing;
    pace.slam_armed[o] = false;
    pace.t_slam[o] = t;
    pace.t_flown[o] = t;
    f.balls[o].v = v;
    f.balls[o].boost = boost;
    landed
}

/// The biggest single hit it took since it last looked, in the same points as the numbers above.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.bclar[k].seen.min(f.events.len());
    let most = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    f.brain.bclar[k].seen = f.events.len();
    let frail = FRAIL * (1.0 - NIGHT.1 * f.brain.bclar[k].night);
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * frail;
    if scale > 1e-9 { most / scale } else { most }
}

/// The share of a knock fighter `k` takes: less with its peg in the floor.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && !matches!(f.brain.bclar[k].mode, Mode::Tiptoe | Mode::Dizzy { .. }) {
        PEGGED
    } else {
        1.0
    }
}

/// Whether one of its specials is under way.
pub fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.bclar[k];
    s.catch.is_some() || s.nut.is_some() || s.timber.is_some()
}

/// Whether it walks: no attack and no special under way.
fn idle(f: &Fight, k: usize) -> bool {
    matches!(f.brain.bclar[k].mode, Mode::Tiptoe) && !busy(f, k)
}

/// Whether BASS CLARINET `k` has its enemy in hand: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (f.brain.bclar[k].foe.is_some() || busy(f, k))
}

/// Which special an ability is, for this form.
fn special_of(kind: &AbilityKind) -> Option<Special> {
    match kind {
        AbilityKind::Snip => Some(Special::Catch),
        AbilityKind::Twin => Some(Special::Nut),
        AbilityKind::LightsOut => Some(Special::Timber),
        _ => None,
    }
}

/// The beat of its bar at the fight's time, when it is on one.
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.bclar[k].zero?;
    Some((((f.t - zero) / f.rules.beat).round() as i64).rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid.
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.bclar[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether special `sp` cannot go now, whatever the beat: it is not free, the enemy cannot be taken hold of, or the ring is
/// too small (SOPRILLO SAX's SMALL WORLD).
fn cannot(f: &Fight, k: usize, sp: Special) -> bool {
    let s = &f.brain.bclar[k];
    lost(f, k)
        || f.balls[k].carried
        || stunned(f, k)
        || f.rules.a < 2.9
        || !free(f, k)
        || reaching(f, 1 - k)
        || moving(f, 1 - k)
        || (sp != Special::Timber && s.tries < s.owed)
}

/// The beats of the bar on which special `sp` starts: so that its big blow falls on the bar's first or third beat.
fn starts(f: &Fight, k: usize, sp: Special) -> &'static [i64] {
    match sp {
        Special::Catch if f.brain.bclar[k].catches % 2 == 0 => &catch::LEAPS,
        Special::Catch => &catch::LIFTS,
        Special::Nut => &nut::STARTS,
        Special::Timber => &timber::STARTS,
    }
}

/// Whether its special `ab` cannot start now ([`crate::abilities::in_the_way`]).
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    !idle(f, k)
        || cannot(f, k, sp)
        || beat_of_bar(f, k).is_none_or(|b| !starts(f, k, sp).contains(&b))
        || (sp != Special::Timber && next_of_two(f, k).is_some_and(|n| n != sp))
}

/// When both earned specials wait they take turns: which one is next.
fn next_of_two(f: &Fight, k: usize) -> Option<Special> {
    let both = f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-6 >= r));
    both.then(|| {
        if f.brain.bclar[k].earned == Some(Special::Catch) {
            Special::Nut
        } else {
            Special::Catch
        }
    })
}

/// The special that waits for its moment, if one does.
fn due(f: &Fight, k: usize) -> Option<Special> {
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp {
        return Some(Special::Timber);
    }
    if f.brain.bclar[k].tries < f.brain.bclar[k].owed {
        return None;
    }
    next_of_two(f, k).or_else(|| {
        let at = |i: usize| b.ready[i].is_some_and(|r| f.t + 1e-6 >= r);
        if at(0) {
            Some(Special::Catch)
        } else if at(1) {
            Some(Special::Nut)
        } else {
            None
        }
    })
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(kind: &AbilityKind) -> bool {
    special_of(kind).is_some()
}

/// `fire`'s branch for this form: starts the special, and says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    ready(f, k);
    let zero = (f.t / f.rules.beat).round() * f.rules.beat;
    f.brain.bclar[k].zero.get_or_insert(zero);
    if !idle(f, k) || lost(f, k) {
        return true;
    }
    let s = &mut f.brain.bclar[k];
    s.owed = s.tries + BETWEEN;
    s.waited = 0;
    if sp != Special::Timber {
        s.earned = Some(sp);
    }
    match sp {
        Special::Catch => catch::start(f, k),
        Special::Nut => nut::start(f, k),
        Special::Timber => timber::start(f, k),
    }
    true
}

// ------------------------------------------------------------------ the standard attack

/// What it will want to dance next: the figures not yet seen first, then by dice, the leap and the bow never twice running.
fn rolls(f: &mut Fight, k: usize) -> Figure {
    let dice = f.rng.uniform(0.0, 1.0);
    let s = &f.brain.bclar[k];
    if !s.shown[0] {
        return Figure::Whirl;
    }
    let first = if dice < 0.5 { Figure::Leap } else { Figure::Bow };
    let other = if dice < 0.5 { Figure::Bow } else { Figure::Leap };
    for g in [first, other] {
        if !s.shown[g as usize] {
            return g;
        }
    }
    let g = if dice < 0.3 {
        Figure::Leap
    } else if dice < 0.52 {
        Figure::Bow
    } else {
        Figure::Whirl
    };
    if g != Figure::Whirl && s.last == Some(g) {
        Figure::Whirl
    } else {
        g
    }
}

/// It is over: it walks on, and begins again `rest` beats from now at the earliest.
fn over(f: &mut Fight, k: usize, rest: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let mood = f.rng.uniform(-1.0, 1.0);
    let next = rolls(f, k);
    let s = &mut f.brain.bclar[k];
    s.mode = Mode::Tiptoe;
    s.next = next;
    s.mood = mood;
    s.spot = None;
    s.t_spot = 0.0;
    s.t_free = t + rest * beat;
}

/// Something broke the attack off: whoever it held is free.
fn broken(f: &mut Fight, k: usize, why: i64) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    over(f, k, 0.5);
    f.ev("bc_off", k as i64, vec![iv(why)]);
}

/// Half a beat before a beat, while it walks: the hop on to its peg. On beats 1 and 3 of a bar the plié is a whole one; on 2
/// and 4 it is a short one, for a ballerina that could not begin on the beat before because somebody had hold of it.
fn gate(f: &mut Fight, k: usize, kb: i64) {
    let t0 = time_of(f, k, kb);
    let strong = kb.rem_euclid(2) == 0;
    let s = &f.brain.bclar[k];
    if kb < 1 || !idle(f, k) {
        return;
    }
    let ready = t0 + 1e-6 >= s.t_free && !lost(f, k) && !stunned(f, k) && f.balls[k].boost < REELS;
    if strong {
        f.brain.bclar[k].late = !ready;
    }
    let s = &f.brain.bclar[k];
    if !ready || (!strong && !s.late) {
        return;
    }
    if let Some(sp) = due(f, k)
        && !cannot(f, k, sp)
        && s.waited < 2
    {
        // it starts on this beat, or on one of the next
        f.brain.bclar[k].waited += 1;
        return;
    }
    plant(f, k, t0, if strong { COUNT } else { SHORT });
}

/// Where it puts its peg for `figure`: at that figure's distance from where the enemy will be, off the ropes, so that the
/// leg goes across the picture and not into it and it does not stand in front of the enemy, and no further than it can hop.
fn place(f: &Fight, k: usize, figure: Figure) -> V2 {
    let beat = f.rules.beat;
    let (me, foe) = (f.balls[k].p, ahead(f, k, 1.2 * beat));
    let lim = f.rules.a - radius(f, k);
    let stand = STAND[figure as usize];
    let away = geom::sub(me, foe);
    let a0 = if geom::norm(away) > 0.2 {
        angle(away)
    } else {
        f.brain.bclar[k].th + PI
    };
    let mut best: Option<(f64, V2)> = None;
    for i in -15..=15_i32 {
        let u = dirv(a0 + geom::radians(12.0) * f64::from(i));
        let p = geom::add(foe, geom::scale(u, stand));
        let way = geom::sub(p, me);
        let n = geom::norm(way);
        let p = if n > HOP {
            geom::add(me, geom::scale(way, HOP / n))
        } else {
            p
        };
        let q = inside(p, lim);
        let gap = geom::sub(foe, q);
        let edge = (q[0].abs().max(q[1].abs()) - (lim - 0.5)).max(0.0);
        let cost = 1.6 * (geom::norm(gap) - stand).abs()
            + 0.8 * blind(unit(gap))
            + 1.1 * covers(q, foe)
            + 0.7 * edge
            + 0.14 * dist(q, me);
        if best.is_none_or(|(b, _)| cost < b - 1e-12) {
            best = Some((cost, q));
        }
    }
    best.map_or(me, |(_, p)| p)
}

/// It hops and lands on its peg on the beat `t0`: TOK.
fn plant(f: &mut Fight, k: usize, t0: f64, count: f64) {
    let beat = f.rules.beat;
    let from = f.balls[k].p;
    let s = &f.brain.bclar[k];
    // it has not hit anybody for two bars: the leap finds whoever it is
    let want = if s.shown[0] && t0 - s.t_hit > 9.0 * beat {
        Figure::Leap
    } else {
        s.next
    };
    let most = s.layers.clamp(1, 3);
    let dizzied = s.dizzied;
    let dice = f.rng.uniform(0.0, 1.0);
    let mut turns = 1 + (dice * most as f64).floor() as usize;
    if f.brain.bclar[k].hits >= 2 && !dizzied {
        turns = turns.max(2);
    }
    let to = place(f, k, want);
    if count < COUNT {
        turns = turns.min(2);
    }
    let hit = t0 + count * beat;
    let s = &mut f.brain.bclar[k];
    s.tries += 1;
    s.waited = 0;
    s.figure = want;
    s.mode = Mode::Plie {
        t0,
        hit,
        want,
        turns,
        wound: false,
        hood: None,
        late: false,
        hop: Some((from, to)),
    };
    let (n, bar) = (s.tries, s.tune);
    f.balls[k].boost = 0.0;
    f.ev(
        "bc_tok",
        k as i64,
        vec![fv(t0), fv(to[0]), fv(to[1]), iv(n), iv(want as i64), fv(hit), iv(bar)],
    );
}

/// Where the enemy will be `secs` from now: inside the ropes.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    if let Some(h) = f.tiptoe.hop[o]
        && f.balls[o].air
    {
        return inside(h.p1, lim);
    }
    let me = f.balls[k].p;
    inside(geom::add(f.balls[o].p, super::lead(f, me, o, secs)), lim)
}

/// Turns the free leg toward the angle `to` the short way, no faster than `rate` (radians a second).
fn swing(f: &mut Fight, k: usize, to: f64, rate: f64) {
    let most = rate * f.rules.dt;
    let s = &mut f.brain.bclar[k];
    s.th += clamp(geom::wrap(to - s.th), -most, most);
}

/// The plié: it lands on its peg, bends its knees, and at the end of it chooses its figure.
fn plie(f: &mut Fight, k: usize, jolt: f64) {
    let Mode::Plie {
        t0,
        mut hit,
        want,
        mut turns,
        mut wound,
        mut hood,
        mut late,
        hop,
    } = f.brain.bclar[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if let Some((from, to)) = hop {
        let q = clamp(1.0 - (t0 - t) / (0.5 * beat), 0.0, 1.0);
        let far = dist(to, from);
        f.brain.bclar[k].me_z = (0.2 + 0.2 * far) * dmath::sin(PI * q);
        f.brain.bclar[k].out = 0.0;
        carry_me(f, k, lerp(from, to, smooth(q)));
        if q < 1.0 {
            return;
        }
        set_down(f, k);
        if let Mode::Plie { hop, .. } = &mut f.brain.bclar[k].mode {
            *hop = None;
        }
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if hood.is_some_and(|h| t + 1e-9 >= h) {
        hood = None;
    }
    if hood.is_none() && jolt >= JOLT && f.brain.bclar[k].tries >= f.brain.bclar[k].hood_from {
        // the tutu flips over its head: it stands there blind, and starts again
        hood = Some(t + 1.5 * beat);
        hit += 2.0 * beat;
        wound = false;
        f.brain.bclar[k].hood_from = f.brain.bclar[k].tries + HOODS;
        tears(f, k, true);
    } else if !wound && hood.is_none() && jolt >= NUDGE {
        wound = true;
        turns = (turns + 1).min(WHIRLS.len());
        f.ev("bc_wound", k as i64, vec![iv(turns as i64)]);
    }
    let start = CHOICE.max(WHIRLS[turns - 1]);
    let jumped = dist(foe, f.brain.bclar[k].foe_was) > 1.2;
    if !late && t > hit - (start + 0.1) * beat && (jumped || gone(f, o) || stunned(f, k)) {
        // nobody there to dance for: it waits, once
        late = true;
        hit += 2.0 * beat;
    }
    // the free leg winds up, a little against the way it will go
    let sense = -f.brain.bclar[k].sense;
    let to = angle(geom::sub(foe, me)) - 0.7 * sense;
    swing(f, k, to, 6.0);
    let s = &mut f.brain.bclar[k];
    s.out = (s.out - 6.0 * f.rules.dt).max(0.0);
    s.mode = Mode::Plie {
        t0,
        hit,
        want,
        turns,
        wound,
        hood,
        late,
        hop: None,
    };
    if hood.is_none() && t + 1e-9 >= hit - start * beat {
        choose(f, k, hit, want, turns);
    }
}

/// The figure is chosen by where the enemy will be when it hits.
fn choose(f: &mut Fight, k: usize, hit: f64, want: Figure, turns: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let at = ahead(f, k, hit - t);
    let d = dist(at, me);
    let bowed = f.brain.bclar[k].last == Some(Figure::Bow);
    let figure = match want {
        Figure::Bow if d < 2.3 && !bowed => Figure::Bow,
        Figure::Leap if d > 1.8 => Figure::Leap,
        _ if d < NEAR && !bowed => Figure::Bow,
        _ if d > FAR => Figure::Leap,
        _ => Figure::Whirl,
    };
    let s = &mut f.brain.bclar[k];
    s.figure = figure;
    s.last = Some(figure);
    s.shown[figure as usize] = true;
    s.sense = -s.sense;
    let sense = s.sense;
    let t0 = match figure {
        Figure::Whirl => hit - WHIRLS[turns - 1] * beat,
        Figure::Leap => hit - FLIGHT * beat,
        Figure::Bow => hit - BOWS * beat,
    };
    s.mode = match figure {
        Figure::Whirl => Mode::Whirl {
            t0,
            hit,
            turns,
            sense,
            from: s.th,
            passed: 0,
            frilled: false,
        },
        Figure::Leap => Mode::Leap {
            t0,
            hit,
            from: me,
            to: me,
        },
        Figure::Bow => Mode::Bow { t0, hit },
    };
    super::accordion::unfold(f, 1 - k);
    f.ev(
        "bc_figure",
        k as i64,
        vec![
            iv(figure as i64),
            iv(if figure == Figure::Whirl { turns as i64 } else { 0 }),
            iv(sense as i64),
            fv(t0),
            fv(hit),
            fv(me[0]),
            fv(me[1]),
            fv(at[0]),
            fv(at[1]),
        ],
    );
}

/// It tells the enemy, half a beat before the hit, where the leg will be.
fn warns(f: &mut Fight, k: usize, hit: f64, c: V2) {
    let (t, dt, beat) = (f.t, f.rules.dt, f.rules.beat);
    let at = hit - 0.45 * beat;
    if t + 1e-9 >= at && t - dt + 1e-9 < at {
        tells::publish(f, k, Shape::Circle { c, r: 0.7 }, hit);
    }
}

/// The fouetté: the leg goes round and meets the enemy on the beat; it drifts after it on its peg.
fn whirl(f: &mut Fight, k: usize) {
    let Mode::Whirl {
        t0,
        hit,
        turns,
        sense,
        from,
        mut passed,
        mut frilled,
    } = f.brain.bclar[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    if t < t0 {
        return;
    }
    let at = ahead(f, k, hit - t);
    warns(f, k, hit, at);
    // it keeps its leg's length off the enemy, on the side it is on
    let gap = geom::sub(at, f.balls[k].p);
    let d = geom::norm(gap);
    if d > 1e-6 && !stunned(f, k) {
        let to = geom::sub(at, geom::scale(gap, REACH[0] / d));
        glide(f, k, to, DRIFT);
    }
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let q = clamp((t - t0) / (hit - t0), 0.0, 1.0);
    // all of its turns, and the last bit to where the enemy will be
    let aim = angle(geom::sub(at, me));
    let first = sense * geom::wrap(aim - from);
    let first = if first < 0.0 { first + TAU } else { first };
    let first = if turns == 1 && first < 0.8 * PI {
        first + TAU
    } else {
        first
    };
    let all = first + TAU * (turns as f64 - 1.0);
    // it whips: each turn is slow at its start and fast into the enemy
    let laps = q * turns as f64;
    let lap = laps.floor().min(turns as f64 - 1.0);
    let part = laps - lap;
    let whip = part * part * (0.55 + 0.45 * part);
    let u = (lap + whip) / turns as f64;
    let far = dist(foe, me);
    let s = &mut f.brain.bclar[k];
    s.th = from + sense * all * u;
    s.out = if part < 0.45 {
        // the foot goes to the knee
        if lap > 0.0 { (1.0 - part / 0.18).max(0.0) } else { 0.0 }
    } else {
        ease_out((part - 0.45) / 0.35)
    };
    s.sole = clamp(far - SOLE, 0.9, REACH[0] - SOLE + 0.2);
    // every lap before the last kicks whoever is within the leg's reach
    if lap as usize > passed {
        passed = lap as usize;
        let way = unit(geom::sub(foe, me));
        if (BAND.0..BAND.1).contains(&far) && !gone(f, o) {
            let dmg = DMG_TWIRL * sway(f, 0.25);
            if blow(f, k, dmg, "twirl", foe, true) {
                f.knock(o, way, 0.35);
                f.ev(
                    "bc_early",
                    k as i64,
                    vec![iv(passed as i64 - 1), fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1])],
                );
            }
        }
    }
    if !frilled && far < RIM && f.brain.bclar[k].layers >= FRILLS && !gone(f, o) {
        frilled = true;
        let way = unit(geom::sub(foe, me));
        if blow(f, k, DMG_FRILL, "frill", foe, true) {
            f.knock(o, way, 0.5);
            f.ev(
                "bc_frill",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1])],
            );
        }
    }
    f.brain.bclar[k].mode = Mode::Whirl {
        t0,
        hit,
        turns,
        sense,
        from,
        passed,
        frilled,
    };
    if t + 1e-9 >= hit {
        let d = dist(foe, me);
        if (BAND.0..BAND.1).contains(&d) && !gone(f, o) {
            strike(f, k, Figure::Whirl, turns);
        } else {
            misses(f, k, Figure::Whirl, turns);
        }
    }
}

/// The grand jeté: up, both legs out, and the front shoe into the enemy on the beat.
fn leap(f: &mut Fight, k: usize) {
    let Mode::Leap { t0, hit, from, mut to } = f.brain.bclar[k].mode else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    let at = ahead(f, k, hit - t);
    warns(f, k, hit, at);
    let u = clamp((t - t0) / (hit - t0), 0.0, 1.0);
    if u < 0.75 {
        // it still finds its way in the air
        let gap = geom::sub(at, from);
        let d = geom::norm(gap);
        let far = (d - REACH[1]).clamp(-0.6, LEAP);
        to = if d > 1e-6 {
            geom::add(from, geom::scale(gap, far / d))
        } else {
            from
        };
    }
    let lim = f.rules.a - radius(f, k);
    let to = inside(to, lim);
    let me = lerp(from, to, u * (0.6 + 0.4 * u));
    carry_me(f, k, me);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let s = &mut f.brain.bclar[k];
    s.me_z = arch(u);
    s.out = smooth((u - 0.2) / 0.5);
    s.sole = clamp(dist(foe, me) - SOLE, 1.2, REACH[1] - SOLE + 0.2);
    let look = angle(geom::sub(at, me));
    let rate = 14.0;
    swing(f, k, look, rate);
    f.brain.bclar[k].mode = Mode::Leap { t0, hit, from, to };
    if t + 1e-9 >= hit {
        let toe = geom::add(me, geom::scale(dirv(f.brain.bclar[k].th), REACH[1]));
        if dist(toe, foe) < WIDE + 0.25 && (0.7..2.85).contains(&dist(foe, me)) && !gone(f, o) {
            strike(f, k, Figure::Leap, 0);
        } else {
            misses(f, k, Figure::Leap, 0);
        }
    }
}

/// How high the leap is at the part `u` of its way to the hit: up fast, and a flat top.
fn arch(u: f64) -> f64 {
    1.9 * ease_out(u / 0.55) - 0.7 * smooth((u - 0.6) / 0.4)
}

/// The bow: it turns its back and bows, and the leg goes up behind it.
fn bows(f: &mut Fight, k: usize) {
    let Mode::Bow { t0, hit } = f.brain.bclar[k].mode else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    if t < t0 {
        return;
    }
    let at = ahead(f, k, hit - t);
    warns(f, k, hit, at);
    let gap = geom::sub(at, f.balls[k].p);
    let d = geom::norm(gap);
    if d > 1e-6 && !stunned(f, k) {
        let to = geom::sub(at, geom::scale(gap, REACH[2] / d));
        glide(f, k, to, DRIFT);
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let u = clamp((t - t0) / (hit - t0), 0.0, 1.0);
    swing(f, k, angle(geom::sub(at, me)), 16.0);
    let s = &mut f.brain.bclar[k];
    s.out = smooth((u - 0.35) / 0.65);
    s.sole = clamp(dist(foe, me) - SOLE, 0.8, REACH[2] - SOLE + 0.3);
    if t + 1e-9 >= hit {
        if (0.6..BAND.1).contains(&dist(foe, me)) && !gone(f, o) {
            strike(f, k, Figure::Bow, 0);
        } else {
            misses(f, k, Figure::Bow, 0);
        }
    }
}

/// The way the enemy flies off the shoe at `foe`, back off one of the four ropes as off a mirror, and to a place where the
/// held leg can be by then: the best of them.
fn returns(f: &Fight, k: usize, foe: V2, sense: f64, t0: f64) -> Option<Flight> {
    let (me, th) = (f.balls[k].p, f.brain.bclar[k].th);
    let beat = f.rules.beat;
    let lim = f.rules.a - radius(f, 1 - k);
    let out = unit(geom::sub(foe, me));
    // the leg throws it outward and along its own swing
    let throw = unit(geom::add(geom::scale(out, 0.8), geom::scale(perp(out), 0.6 * sense)));
    let reach = clamp(dist(foe, me), 1.75, REACH[0]);
    let mut best: Option<(f64, Flight)> = None;
    // nine ways the leg can point, with the knee as straight as it was, and then with the knee bent
    for n in 0..18_i32 {
        let (i, bent) = (n % 9 - 4, n >= 9);
        let a = th + geom::radians(30.0) * f64::from(i);
        let side = dirv(a);
        let to = geom::add(me, geom::scale(side, if bent { BENT } else { reach }));
        if to[0].abs().max(to[1].abs()) > lim - 0.05 {
            continue;
        }
        for wall in 0..4_usize {
            let (ax, face) = (wall % 2, if wall < 2 { lim } else { -lim });
            let mut image = to;
            image[ax] = 2.0 * face - to[ax];
            let line = geom::sub(image, foe);
            if line[ax].abs() < 1e-6 {
                continue;
            }
            let u = (face - foe[ax]) / line[ax];
            let rope = geom::add(foe, geom::scale(line, u));
            if !(-1e-6..=1.0).contains(&u) || rope[1 - ax].abs() > lim {
                continue;
            }
            let (go, back) = (dist(rope, foe), dist(to, rope));
            if back < 0.5 || go + back < 0.6 {
                continue;
            }
            let way = if go > 0.05 { unit(geom::sub(rope, foe)) } else { out };
            let home = unit(geom::sub(to, rope));
            // it leaves the shoe outward, and comes in face first
            let (off, onto) = (geom::dot(way, throw), -geom::dot(home, side));
            if geom::dot(way, out) < 0.1 || onto < 0.3 || nearest(me, rope, to) < 1.25 {
                continue;
            }
            let long = go + back;
            let beats = if long < 1.8 {
                0.5
            } else if long < 5.2 {
                1.0
            } else {
                1.5
            };
            let speed = (go + back / BACK) / (beats * beat);
            if !(FLY.0..FLY.1).contains(&speed) {
                continue;
            }
            let cost = 1.2 * (1.0 - off)
                + 0.7 * (1.0 - onto)
                + 0.18 * f64::from(i.abs())
                + 0.2 * (long - 4.6).abs()
                + 0.5 * blind(side)
                + if bent { 0.3 } else { 0.0 };
            if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                let flight = Flight {
                    t0,
                    from: foe,
                    t1: t0 + (go / speed).max(DENT),
                    rope,
                    wall: wall as i64,
                    t2: t0 + beats * beat,
                    to,
                    th: a,
                    bounced: false,
                };
                best = Some((cost, flight));
            }
        }
    }
    best.map(|(_, flight)| flight)
}

/// How near the way from `a` to `b` comes to `p`.
fn nearest(p: V2, a: V2, b: V2) -> f64 {
    let line = geom::sub(b, a);
    let n = geom::dot(line, line);
    let u = if n > 1e-12 {
        clamp(geom::dot(geom::sub(p, a), line) / n, 0.0, 1.0)
    } else {
        0.0
    };
    dist(p, geom::add(a, geom::scale(line, u)))
}

/// The shoe is in the enemy.
fn strike(f: &mut Fight, k: usize, figure: Figure, turns: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let shield = f.balls[o].shield > 0.0;
    let (dmg, how) = match figure {
        Figure::Whirl => (DMG_TOE, "toe"),
        Figure::Leap => (DMG_LEAP, "leap"),
        Figure::Bow => (DMG_BOW, "bow"),
    };
    let dmg = dmg * sway(f, SWAY);
    let aim = angle(geom::sub(foe, me));
    let s = &mut f.brain.bclar[k];
    s.th += geom::wrap(aim - s.th);
    s.out = 1.0;
    s.sole = (dist(foe, me) - SOLE).max(0.7);
    if !blow(f, k, dmg, how, foe, false) {
        misses(f, k, figure, if shield { usize::MAX } else { turns });
        return;
    }
    let light = free(f, k) && !heavy_feet(f, o);
    let dice = [
        f.rng.uniform(0.0, 1.0),
        f.rng.uniform(0.0, 1.0),
        f.rng.uniform(0.0, 1.0),
    ];
    let s = &mut f.brain.bclar[k];
    s.hits += 1;
    s.t_hit = t;
    s.layers = (s.layers + 1).min(LAYERS);
    let (hits, layers, tries, bar, sense) = (s.hits, s.layers, s.tries, s.tune, s.sense);
    s.tune = (s.tune + 1) % 4;
    let tocks = match dice[0] {
        _ if hits <= 2 => 1,
        x if x < 0.12 => 0,
        x if x < 0.55 => 1,
        x if x < 0.85 => 2,
        _ => 3,
    };
    let flight = (light && tocks > 0 && f.winner.is_none())
        .then(|| returns(f, k, foe, sense, t))
        .flatten();
    let out = unit(geom::sub(foe, me));
    let way = flight.map_or(
        unit(geom::add(geom::scale(out, 0.8), geom::scale(perp(out), 0.5 * sense))),
        |g| unit(geom::sub(g.rope, foe)),
    );
    let (rope, back) = flight.map_or(((-1.0, foe), (-1.0, foe)), |g| ((g.t1, g.rope), (g.t2, g.to)));
    f.ev(
        "bc_hit",
        k as i64,
        vec![
            iv(figure as i64),
            fv(foe[0]),
            fv(foe[1]),
            fv(way[0]),
            fv(way[1]),
            fv(me[0]),
            fv(me[1]),
            iv(layers),
            iv(tries),
            iv(if flight.is_some() { tocks } else { 0 }),
            fv(rope.0),
            fv(rope.1[0]),
            fv(rope.1[1]),
            fv(back.0),
            fv(back.1[0]),
            fv(back.1[1]),
            iv(bar),
        ],
    );
    if f.winner.is_some() {
        return;
    }
    // it is dizzy once for certain, after its first whirl of two turns, and now and then after many
    let first = turns >= 2 && !f.brain.bclar[k].dizzied;
    let dizzy = figure == Figure::Whirl && (first || (turns >= 3 && dice[1] < 0.3));
    let land = (figure == Figure::Leap).then(|| {
        let on = geom::add(me, geom::scale(out, 0.35));
        (me, on, t + LANDS * beat)
    });
    if flight.is_some() {
        hands_off(f, o);
        f.balls[o].boost = 0.0;
        take(f, k, foe);
        f.brain.bclar[k].foe_does = Foe::Flies;
    } else {
        f.knock(o, way, if light { 0.95 } else { 0.4 });
    }
    f.brain.bclar[k].mode = Mode::Hold {
        figure,
        t0: t,
        until: t + beat,
        left: if flight.is_some() { tocks } else { 0 },
        done: 0,
        flight,
        land,
        dizzy,
    };
}

/// The leg stays out, and the enemy comes back to it.
fn held(f: &mut Fight, k: usize) {
    let Mode::Hold {
        figure,
        t0,
        mut until,
        mut left,
        mut done,
        mut flight,
        mut land,
        dizzy,
    } = f.brain.bclar[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if let Some((from, to, there)) = land {
        let q = clamp((t - t0) / (there - t0).max(1e-6), 0.0, 1.0);
        f.brain.bclar[k].me_z = arch(1.0) * (1.0 - q * q);
        carry_me(f, k, lerp(from, to, ease_out(q)));
        if q >= 1.0 {
            f.brain.bclar[k].me_z = 0.0;
            land = None;
        }
    } else {
        let me = f.balls[k].p;
        carry_me(f, k, me);
    }
    f.brain.bclar[k].out = 1.0;
    if let Some(mut g) = flight {
        let me = f.balls[k].p;
        // the leg goes to where it will come back
        let rate = (geom::wrap(g.th - f.brain.bclar[k].th).abs() / (g.t2 - 0.12 * beat - t).max(f.rules.dt)).min(14.0);
        swing(f, k, g.th, rate);
        if !g.bounced {
            let q = clamp((t - g.t0) / (g.t1 - g.t0).max(1e-6), 0.0, 1.0);
            f.brain.bclar[k].foe_z = 0.5 * dmath::sin(PI * q);
            f.brain.bclar[k].foe_does = if done > 0 && t < g.t0 { Foe::Tock } else { Foe::Flies };
            take(f, k, lerp(g.from, g.rope, q));
            if q >= 1.0 {
                g.bounced = true;
                let dmg = DMG_ROPE * sway(f, SWAY);
                blow(f, k, dmg, "bcrope", g.rope, false);
                f.ev(
                    "bc_rope",
                    k as i64,
                    vec![
                        fv(g.rope[0]),
                        fv(g.rope[1]),
                        iv(g.wall),
                        fv(g.t2),
                        fv(g.to[0]),
                        fv(g.to[1]),
                    ],
                );
            }
            flight = Some(g);
        } else {
            let q = clamp((t - g.t1) / (g.t2 - g.t1).max(1e-6), 0.0, 1.0);
            f.brain.bclar[k].foe_z = 0.35 * dmath::sin(PI * q);
            f.brain.bclar[k].foe_does = Foe::Back;
            take(f, k, lerp(g.rope, g.to, q));
            if q >= 1.0 {
                f.brain.bclar[k].sole = (dist(g.to, me) - SOLE).max(0.7);
                left -= 1;
                let dmg = DMG_TOCK[(done as usize).min(2)] * sway(f, SWAY);
                blow(f, k, dmg, "tock", g.to, false);
                let sense = if done % 2 == 0 { -1.0 } else { 1.0 };
                let again = (left > 0 && f.winner.is_none())
                    .then(|| returns(f, k, g.to, sense, t + STICKS))
                    .flatten();
                let away = again.map_or_else(
                    || {
                        let out = unit(geom::sub(g.to, me));
                        unit(geom::sub(geom::scale(out, 1.5), unit(geom::sub(g.to, g.rope))))
                    },
                    |n| unit(geom::sub(n.rope, g.to)),
                );
                let rope = again.map_or((-1.0, g.to), |n| (n.t1, n.rope));
                f.ev(
                    "bc_tock",
                    k as i64,
                    vec![
                        iv(done),
                        fv(g.to[0]),
                        fv(g.to[1]),
                        fv(away[0]),
                        fv(away[1]),
                        fv(rope.0),
                        fv(rope.1[0]),
                        fv(rope.1[1]),
                    ],
                );
                done += 1;
                f.brain.bclar[k].foe_z = 0.0;
                f.brain.bclar[k].foe_does = Foe::Tock;
                if f.winner.is_some() {
                    return;
                }
                flight = again;
                if again.is_none() {
                    left = 0;
                    release(f, k, away, 0.6);
                    let b = &mut f.balls[o];
                    b.stun = b.stun.max(0.35 * beat);
                    until = t + 0.6 * beat;
                }
            } else {
                flight = Some(g);
            }
        }
    }
    f.brain.bclar[k].mode = Mode::Hold {
        figure,
        t0,
        until,
        left,
        done,
        flight,
        land,
        dizzy,
    };
    if flight.is_none() && land.is_none() && t + 1e-9 >= until {
        f.ev("bc_down", k as i64, Vec::<Value>::new());
        f.brain.bclar[k].out = 0.0;
        if dizzy {
            giddy(f, k);
        } else {
            set_down(f, k);
            over(f, k, 0.0);
        }
    }
}

/// It has turned too often.
fn giddy(f: &mut Fight, k: usize) {
    let spin = if f.rng.uniform(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
    let t0 = f.t;
    let s = &mut f.brain.bclar[k];
    s.dizzied = true;
    s.mode = Mode::Dizzy { t0, spin, fell: false };
}

/// Its figure found nobody. `turns` is [`usize::MAX`] when it bounced off a shield.
fn misses(f: &mut Fight, k: usize, figure: Figure, turns: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[1 - k].p;
    let me = f.balls[k].p;
    let slips = f.rng.uniform(0.0, 1.0) < 0.35;
    let (what, long) = match figure {
        _ if turns == usize::MAX => (3, DIZZY),
        Figure::Leap => (2, SPLIT),
        Figure::Bow => (1, SLIP),
        Figure::Whirl if slips => (1, SLIP),
        Figure::Whirl => (0, DIZZY),
    };
    f.ev(
        "bc_miss",
        k as i64,
        vec![iv(figure as i64), iv(what), fv(t + long * beat), fv(foe[0]), fv(foe[1])],
    );
    match what {
        1 => f.brain.bclar[k].mode = Mode::Slip { t0: t },
        2 => {
            let on = geom::add(me, geom::scale(dirv(f.brain.bclar[k].th), 0.5));
            f.brain.bclar[k].mode = Mode::Split {
                t0: t,
                from: me,
                to: on,
            };
        }
        _ => giddy(f, k),
    }
}

/// Dizzy: it staggers after its enemy in a wobbling line, its axis leaning more and more, and falls: on the enemy, if that
/// is there.
fn staggers(f: &mut Fight, k: usize) {
    let Mode::Dizzy { t0, spin, fell } = f.brain.bclar[k].mode else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = (t - t0) / beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if fell {
        if s >= DIZZY + 0.75 {
            set_down(f, k);
            over(f, k, 0.0);
        }
        return;
    }
    let to = angle(geom::sub(foe, me));
    let sway_to = to + spin * 1.15 * dmath::sin(PI * s * 1.5);
    let pace = 2.2 + 1.6 * clamp(s / DIZZY, 0.0, 1.0);
    let step = geom::add(me, geom::scale(dirv(sway_to), pace * f.rules.dt));
    carry_me(f, k, step);
    let st = &mut f.brain.bclar[k];
    st.lean = 0.12 + 0.5 * smooth(s / DIZZY);
    st.lean_way = to + spin * TAU * s * 0.75;
    st.th += spin * 7.0 * f.rules.dt;
    st.out = 0.25;
    let near = s > 0.5 && dist(foe, me) < 1.35 && !gone(f, o);
    if near || s >= DIZZY {
        let hit = near && blow(f, k, DMG_FALL * (1.0 + 0.3 * spin * 0.5), "pratfall", foe, false);
        let at = if hit { foe } else { me };
        f.ev("bc_fall", k as i64, vec![iv(i64::from(!hit)), fv(at[0]), fv(at[1])]);
        if f.winner.is_some() {
            return;
        }
        if hit {
            let way = geom::sub(foe, me);
            f.knock(o, way, 0.7);
            let b = &mut f.balls[o];
            b.stun = b.stun.max(0.6 * beat);
            f.brain.bclar[k].t_hit = t;
        }
        // (the time of the fall counts as the end of the stagger)
        f.brain.bclar[k].mode = Mode::Dizzy {
            t0: t - DIZZY * beat,
            spin,
            fell: true,
        };
        f.brain.bclar[k].lean = 0.0;
        f.brain.bclar[k].out = 0.0;
    }
}

/// The peg slides away, slowly, until it sits.
fn slips(f: &mut Fight, k: usize) {
    let Mode::Slip { t0 } = f.brain.bclar[k].mode else {
        return;
    };
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let sat = t0 + 1.5 * beat;
    let me = f.balls[k].p;
    carry_me(f, k, me);
    f.brain.bclar[k].out = clamp((t - t0) / (1.5 * beat), 0.0, 1.0);
    if t + 1e-9 >= sat && t - dt + 1e-9 < sat {
        f.ev("bc_fall", k as i64, vec![iv(1), fv(me[0]), fv(me[1])]);
    }
    if t + 1e-9 >= t0 + SLIP * beat {
        f.brain.bclar[k].out = 0.0;
        set_down(f, k);
        over(f, k, 0.0);
    }
}

/// It lands from its leap in the split, and gets up with dignity.
fn split(f: &mut Fight, k: usize) {
    let Mode::Split { t0, from, to } = f.brain.bclar[k].mode else {
        return;
    };
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let down = t0 + LANDS * beat;
    let q = clamp((t - t0) / (LANDS * beat), 0.0, 1.0);
    f.brain.bclar[k].me_z = arch(1.0) * (1.0 - q * q);
    f.brain.bclar[k].out = 1.0;
    carry_me(f, k, lerp(from, to, q));
    if t + 1e-9 >= down && t - dt + 1e-9 < down {
        let me = f.balls[k].p;
        f.ev("bc_fall", k as i64, vec![iv(1), fv(me[0]), fv(me[1])]);
    }
    if t + 1e-9 >= t0 + SPLIT * beat {
        f.brain.bclar[k].out = 0.0;
        set_down(f, k);
        over(f, k, 0.0);
    }
}

/// A hard hit tears a layer off the tutu. `hood`: the rest of it flips over its head.
fn tears(f: &mut Fight, k: usize, hood: bool) {
    let me = f.balls[k].p;
    let way = unit(geom::sub(me, f.balls[1 - k].p));
    let s = &mut f.brain.bclar[k];
    if s.layers <= 1 && !hood {
        return;
    }
    s.layers = (s.layers - 1).max(1);
    let left = s.layers;
    f.ev(
        "bc_layer",
        k as i64,
        vec![iv(left), fv(me[0]), fv(me[1]), fv(way[0]), fv(way[1]), bv(hood)],
    );
}

/// What the standard attack does this step.
fn act(f: &mut Fight, k: usize, jolt: f64) {
    let o = 1 - k;
    let mode = f.brain.bclar[k].mode;
    if matches!(mode, Mode::Tiptoe) {
        let s = &mut f.brain.bclar[k];
        s.lean = 0.0;
        s.out = (s.out - 5.0 * f.rules.dt).max(0.0);
        if jolt >= JOLT && !busy(f, k) {
            tears(f, k, false);
        }
        return;
    }
    if lost(f, k) {
        broken(f, k, 0);
        return;
    }
    if f.brain.bclar[k].foe.is_some() && gripped(f, o) {
        // somebody else has it now
        release(f, k, [0.0, 0.0], 0.0);
        broken(f, k, 1);
        return;
    }
    if jolt >= JOLT && !matches!(mode, Mode::Plie { .. }) {
        tears(f, k, false);
    }
    match mode {
        Mode::Tiptoe => {}
        Mode::Plie { .. } => plie(f, k, jolt),
        Mode::Whirl { .. } => whirl(f, k),
        Mode::Leap { .. } => leap(f, k),
        Mode::Bow { .. } => bows(f, k),
        Mode::Hold { .. } => held(f, k),
        Mode::Dizzy { .. } => staggers(f, k),
        Mode::Slip { .. } => slips(f, k),
        Mode::Split { .. } => split(f, k),
    }
}

// ------------------------------------------------------------------ its step

/// The number of what it does in `bc_pose`.
fn code(f: &Fight, k: usize) -> i64 {
    let s = &f.brain.bclar[k];
    let t = f.t;
    if s.catch.is_some() {
        10
    } else if s.nut.is_some() {
        11
    } else if s.timber.is_some() {
        12
    } else {
        match s.mode {
            Mode::Tiptoe => 0,
            Mode::Plie { hood: Some(_), .. } => 9,
            Mode::Plie { hop: Some(_), .. } => 0,
            Mode::Whirl { t0, .. } if t >= t0 => 2,
            Mode::Leap { t0, .. } if t >= t0 => 3,
            Mode::Bow { t0, .. } if t >= t0 => 4,
            Mode::Plie { .. } | Mode::Whirl { .. } | Mode::Leap { .. } | Mode::Bow { .. } => 1,
            Mode::Hold { .. } => 5,
            Mode::Dizzy { fell: false, .. } => 6,
            Mode::Slip { t0 } if t < t0 + 1.5 * f.rules.beat => 8,
            Mode::Dizzy { .. } | Mode::Slip { .. } | Mode::Split { .. } => 7,
        }
    }
}

/// Tells the picture what it is doing, at every step.
fn pose(f: &mut Fight, k: usize) {
    let mode = code(f, k);
    let s = &f.brain.bclar[k];
    let data = vec![
        iv(mode),
        iv(s.figure as i64),
        fv(s.th),
        fv(s.out),
        fv(s.sole),
        fv(s.lean),
        fv(s.lean_way),
        iv(s.layers),
        iv(s.foe_does as i64),
        fv(s.foe_z),
        fv(s.me_z),
        iv(s.tries),
        iv(s.tune),
    ];
    f.ev("bc_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize) {
    ready(f, k);
    f.balls[k].resting = true;
    let frail = FRAIL * (1.0 - NIGHT.1 * f.brain.bclar[k].night);
    f.balls[k].guard = if f.brain.bclar[k].timber.is_some() {
        frail * timber::GUARD
    } else {
        frail
    };
    let jolt = hurt(f, k);
    if f.winner.is_none() {
        if let Some(kb) = next_beat(f, k) {
            gate(f, k, kb);
        }
        catch::step(f, k);
        nut::step(f, k);
        timber::step(f, k);
        act(f, k, jolt);
    }
    // its peg is in the floor: nothing pushes it about
    f.balls[k].walker = matches!(f.brain.bclar[k].mode, Mode::Plie { hop: None, .. });
    let foe = f.balls[1 - k].p;
    let to = geom::sub(foe, f.balls[k].p);
    f.brain.bclar[k].foe_was = foe;
    if idle(f, k) && geom::norm(to) > 0.2 {
        swing(f, k, angle(to), 7.0);
    }
    let th = f.brain.bclar[k].th;
    f.balls[k].th = th.rem_euclid(TAU);
    pose(f, k);
}

/// How it moves (`None`: the fighter is not one): tiny steps to where its next figure begins.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if !idle(f, k) {
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 720.0,
            accel: 40.0,
            ropes: true,
        });
    }
    if f.t + 1e-9 >= f.brain.bclar[k].t_spot || f.brain.bclar[k].spot.is_none() {
        let next = f.brain.bclar[k].next;
        let p = place(f, k, next);
        let s = &mut f.brain.bclar[k];
        s.spot = Some(p);
        s.t_spot = f.t + 0.25 * v.beat;
    }
    let s = &f.brain.bclar[k];
    let gap = geom::sub(s.spot.unwrap_or(v.me), v.me);
    let d = geom::norm(gap);
    Some(Want {
        dir: if d > 0.05 { unit(gap) } else { v.u },
        pace: (1.3 + 0.12 * s.mood) * clamp(d / 0.5, 0.0, 1.0),
        turn: 900.0,
        accel: 14.0,
        ropes: true,
    })
}
