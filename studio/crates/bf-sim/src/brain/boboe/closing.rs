//! BASS OBOE's standard attack, CLOSING TIME: the instrument comes apart into the two hands of a clock, hinged at its
//! ball, the long body (the minute hand) and the silver crook (the hour hand). On four beats in a row they jump open
//! round the enemy (ten past ten), in to forty degrees (TICK), stay where the enemy's own bouncing has pushed them
//! (TOCK) and clap shut (DONG): the enemy is squeezed out sideways like a pip, along the ropes.
//!
//! **The hands are solid** ([`Closing::depth`]). They never sweep: they jump and stand. Between them the enemy
//! rattles: every touch throws it at the other hand so that it lands there on the grid (an 8th, then a 16th), and
//! ratchets the hand it touched a few degrees in. After [`TOUCHES`] touches, or if it would only buzz, it is pinned,
//! trembling, until the clap. The enemy goes on with its own attacks all the while.
//!
//! **The rest** between two loops gets shorter as the enemy gets older ([`Closing::rest`]): time goes faster as you
//! age. From sixty on every second clap catches the enemy's beard: out it flies, the beard goes taut, and it is
//! snatched back into the shut hands exactly a beat after the clap (BOINK).
//!
//! **Footwork**: between loops it takes one quick step on each beat, to the side of the enemy that faces the middle
//! of the ring, and is dead still in between. A hard knock on it breaks the loop: the clock springs back (KCOT).
//!
//! A bearing is an angle on the screen's floor: 0 to the right, more of it turning toward the camera. Every number
//! was tuned on a model of its own first (nine kinds of enemy), then here.
//!
//! Events (all of fighter `k`):
//! - `bo_open` (noon's bearing, the minute hand's side of it 1 or -1, 1 if the hands come out of the ball or 0 if they
//!   part from the last clap, the enemy's age): ten past ten;
//! - `bo_hand` (which: 0 minute, 1 hour; the bearing it leaves, the bearing it reaches (unwound: it turns the way the
//!   numbers go), seconds, why ([`Why`])): every move of a hand; one of 0 seconds is where a ball has pushed it;
//! - `bo_tick` (1 TICK or 2 TOCK, the hand that goes to the enemy, noon);
//! - `bo_touch` (the hand, which touch of the loop, where x, y, the speed it leaves with): a touch that counts;
//! - `bo_pin` (the enemy's x, y): held between the hands until the clap;
//! - `bo_turn` (noon): the enemy got out of the hands, and they go round after it;
//! - `bo_shut` (1 clean or 0 on nothing, noon, the enemy's x, y, its way x, y, touches, 1 if its beard is caught);
//! - `bo_taut` (the enemy's x, y, seconds until it is snatched back, the caught beard's x, y);
//! - `bo_boink` (the enemy's x, y, its way x, y);
//! - `bo_kcot` (the fighter's x, y, the knock's boost): a hard knock broke the loop;
//! - `bo_fold` (0 the hands go home for a rest, 1 a special takes the instrument, seconds, noon).
//!
//! Hits: `closing` (a touch), `clap`, `boink`.

use bf_core::dmath;
use std::f64::consts::PI;

use super::{X, age, carry, driven, fv, hindered, iv, release, seize, special, steady, walk};
use crate::brain::clamp;
use crate::fight::{Fight, radius, rewinding};
use crate::geom::{self, V2};

const DEG: f64 = PI / 180.0;
/// The hands from the ball's middle: the minute hand's and the hour hand's length and half thickness.
pub const LEN: [f64; 2] = [3.2, 2.3];
pub const HALF: [f64; 2] = [0.13, 0.24];
/// Each hand's angle from noon as they open and at the TICK, how much a touch ratchets it, and the least it goes to.
const OPEN: f64 = 55.0 * DEG;
const TICK: f64 = 40.0 * DEG;
const RATCHET: f64 = 3.0 * DEG;
const LEAST: f64 = 28.0 * DEG;
/// Seconds of a jump, a ratchet, the clap, and the hour hand's whirl the long way round the dial after a clean one.
const JUMP: f64 = 0.08;
const NOTCH: f64 = 0.04;
const CLAP: f64 = 0.07;
const WHIRL: f64 = 0.26;
/// The enemy's distance it opens at, and how far past the hour hand's tip the clap still takes it.
const NEAR: f64 = 1.0;
const FAR: f64 = 2.9;
const REACH: f64 = 0.45;
/// The rattle: the slowest and the fastest, how much of the way is aimed at the other hand, the room left between
/// the two hands, the least seconds between two touches of a hand that count, how many count.
const V_MIN: f64 = 2.0;
const V_MAX: f64 = 7.5;
const AIM: f64 = 0.65;
const PLAY: f64 = 0.17;
const GAP: f64 = 0.09;
const TOUCHES: i64 = 6;
/// The speed a hand at rest sends a ball off with, outside the rattle.
const V_WALL: f64 = 4.0;
/// The squeeze: its speed, the ways it may go (off noon, on the hour hand's side), the free way it looks for, and how
/// far the fighter steps back if there is none.
const V_PIP: f64 = 8.5;
const PIP: [f64; 2] = [50.0, 140.0];
const PIP_WAY: f64 = 2.0;
const PIP_BACK: f64 = 1.0;
/// The footwork: the knock's boost up to which it may still open while it slides, where it stands (from the enemy,
/// toward the ring's middle), the longest step, the shortest worth taking; how near it leans in between the hands'
/// jumps, and by how much at most.
const SKID: f64 = 1.2;
const STAND: f64 = 1.75;
const STEP: f64 = 1.5;
const STILL: f64 = 0.15;
/// No two steps and no two claps are quite alike, or every seed of a pairing would end the same way: how far beside its
/// place it may stop, the least share of a step it takes, the slant from noon it likes to throw an enemy at, how much
/// slower or faster it throws, and how often it takes two beats' breath before the clock opens again.
const SWAY: f64 = 0.45;
const SHORT: f64 = 0.8;
const SLANT: [f64; 2] = [55.0, 125.0];
const FLING: [f64; 2] = [0.82, 1.08];
const BREATH: f64 = 0.3;
/// How far noon may be off the enemy as the clock opens.
const SLIP: f64 = 14.0 * DEG;
const LEAN: f64 = 2.1;
const LEAN_STEP: f64 = 0.6;
/// The knock's boost on the fighter that breaks a loop, the beats until one can be broken again, the beats the hands
/// stand open after it at most. All other knocks hardly move the fighter while the hands are out: the clock is bolted
/// to the canvas, up to this boost.
const BREAK: f64 = 1.8;
const TORN: f64 = 16.0;
const LIMP: f64 = 1.5;
const BOLTED: f64 = 0.35;
/// How far it steps out of a rolling drum's lane, and how many seconds before the drum starts.
const LANE: f64 = 1.35;
const LANE_LEAD: f64 = 0.12;
/// The beard: the enemy's age from which the clap catches it, how much of it is free, how far off noon's own way the
/// enemy must fly for that (a cosine), the spring of it, the least hang, the snatch back's seconds, and the speed the
/// enemy is thrown off with.
const BEARD_AGE: f64 = 60.0;
const BEARD_FREE: f64 = 1.25;
const BEARD_WAY: f64 = -0.6;
const SPRING: f64 = 11.0;
const HANG: f64 = 0.06;
const SNATCH: f64 = 0.14;
const V_BOINK: f64 = 7.0;
/// Damage before the fighter's own scale, in points of 100.
const DMG_TOUCH: f64 = 2.7 * super::TUNE;
const DMG_CLAP: f64 = 29.0 * super::TUNE;
const DMG_BOINK: f64 = 15.0 * super::TUNE;

/// Where the clock is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    /// Folded: the instrument is in the ball, the fighter takes its steps.
    #[default]
    Walk,
    /// Ten past ten.
    Open,
    /// The two middle beats.
    Tick,
    /// Clapped shut, until the next beat.
    Shut,
    /// Knocked back.
    Kcot,
}

/// Why a hand moves (in `bo_hand`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It opens.
    Open = 0,
    /// It ticks.
    Tick = 1,
    /// A touch ratchets it.
    Notch = 2,
    /// It goes round after an enemy that got out.
    Turn = 3,
    /// It claps shut.
    Clap = 4,
    /// The hour hand whirls home the long way round.
    Whirl = 5,
    /// It is knocked back.
    Kcot = 6,
    /// A ball pushes it.
    Push = 7,
}

/// One hand: its angle from noon on its own side (0 to a whole turn), and the jump it is in.
#[derive(Clone, Copy, Debug, Default)]
struct Hand {
    at: f64,
    from: f64,
    to: f64,
    t0: f64,
    /// Seconds of the jump, 0 when it stands.
    secs: f64,
    whirl: bool,
    /// How fast it turns now, in the ring's sense.
    spin: f64,
    /// When a touch of it last counted.
    t_touch: f64,
    /// Whether a ball has pushed it since the last event, and when that was told.
    pushed: bool,
    t_told: f64,
}

/// The rattle: the enemy flies straight at `v` until it touches a hand or `until`.
#[derive(Clone, Copy, Debug)]
struct Rattle {
    v: V2,
    until: f64,
}

/// The caught beard.
#[derive(Clone, Copy, Debug)]
struct Catch {
    /// Where it is caught, and how far the enemy's middle may go from there.
    at: V2,
    free: f64,
    /// When the enemy must hit the hands again.
    t_hit: f64,
    /// The enemy's flight out.
    v: V2,
    /// Once it is taut: where the enemy hangs and when it is snatched back.
    hang: Option<(V2, f64)>,
}

/// What the clock remembers.
#[derive(Clone, Debug, Default)]
pub struct Closing {
    phase: Phase,
    /// Noon's bearing in the ring's axes, and which side of it the minute hand is on.
    noon: f64,
    side: f64,
    hands: [Hand; 2],
    /// The beat it opened on and when, the first beat it may open again, the claps so far.
    kb: i64,
    t_open: f64,
    rest: i64,
    claps: i64,
    /// Touches of this loop that counted, and when the last did.
    touches: i64,
    t_touch: f64,
    /// The way of the last touch and the times it turned back on itself.
    way: V2,
    turns: [f64; 5],
    /// Whether it has gone round after the enemy on foot in this loop; whether the enemy got out in a jump; whether it
    /// was just put between the hands.
    turned: bool,
    lost: bool,
    boxed: bool,
    foe: V2,
    /// What holds the enemy: the rattle, the pin, or its beard.
    rattle: Option<Rattle>,
    pin: Option<V2>,
    catch: Option<Catch>,
    /// Whether the last clap caught a beard: the next one lets it be.
    spared: bool,
    /// When a knock last broke a loop.
    t_torn: f64,
    /// When it clapped shut, whether that was clean, whether the hands have met since.
    t_shut: f64,
    clean: bool,
    met: bool,
    /// The drum's lane it has already stepped out of (when that roll starts).
    lane: f64,
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

/// An angle in the ring's axes as a bearing on the screen's floor (they are an eighth of a turn apart).
fn bearing(a: f64) -> f64 {
    a - ang(X)
}

/// `a` within 0 to a whole turn.
fn turn(a: f64) -> f64 {
    a.rem_euclid(2.0 * PI)
}

fn smooth(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

/// Whether fighter `o` is a drum rolling along its lane.
fn rolls(f: &Fight, o: usize) -> bool {
    f.roll_charge.rl[o].as_ref().is_some_and(|rl| f.t >= rl.t0)
}

/// Where fighter `o` stands by the next beat: where it is, or at the end of the lane it rolls along. None if it rolls
/// for longer.
fn stands(f: &Fight, o: usize) -> Option<V2> {
    match &f.roll_charge.rl[o] {
        Some(rl) if f.t >= rl.t0 => (rl.t1 <= f.t + f.rules.beat).then_some(rl.p1),
        _ => Some(f.balls[o].p),
    }
}

/// Whether nothing can reach fighter `o` now: in the air, sunk away, in pieces, rewinding.
fn away(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    let flat = crate::brain::accordion::squeezes(f, o);
    flat || b.air || b.swan.is_some() || b.dive.is_some() || b.smashed > 0.0 || b.shadow > 0.0 || rewinding(f, o)
}

/// How far `p` can go along the unit vector `u` until its middle is `lim` from the ring's.
fn room(p: V2, u: V2, lim: f64) -> f64 {
    let ax = |i: usize| {
        if u[i] > 1e-9 {
            (lim - p[i]) / u[i]
        } else if u[i] < -1e-9 {
            (-lim - p[i]) / u[i]
        } else {
            f64::INFINITY
        }
    };
    ax(0).min(ax(1))
}

fn boxed_in(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Whether the hands are between two loops: folded, or clapped shut on this very beat. A special starts only then.
pub fn between(f: &Fight, k: usize) -> bool {
    f.brain.boboe[k].closing.phase == Phase::Walk || clapped(f, k)
}

/// Whether the hands clapped shut on the enemy on this very beat: a special that starts now takes it as it flies off.
pub fn clapped(f: &Fight, k: usize) -> bool {
    let c = &f.brain.boboe[k].closing;
    c.clean && f.t - c.t_shut < 1e-6
}

/// The clock's beat (never during a special).
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    let mut c = std::mem::take(&mut f.brain.boboe[k].closing);
    c.beat(f, k, kb);
    f.brain.boboe[k].closing = c;
}

/// The clock's step (also during a special, when it only folds its hands).
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if special(f, k) {
        give_way(f, k);
        return;
    }
    let mut c = std::mem::take(&mut f.brain.boboe[k].closing);
    c.step(f, k, dt);
    f.brain.boboe[k].closing = c;
}

/// A special takes the instrument: the hands let go of the enemy and are the special's from now on.
pub fn give_way(f: &mut Fight, k: usize) {
    let mut c = std::mem::take(&mut f.brain.boboe[k].closing);
    if c.phase != Phase::Walk {
        c.let_go(f, k);
        c.fold(f, k, 1);
    }
    f.brain.boboe[k].closing = c;
}

impl Closing {
    /// Which side of noon hand `h` is on.
    fn side(&self, h: usize) -> f64 {
        if h == 0 { self.side } else { -self.side }
    }

    /// Hand `h`'s angle in the ring's axes, unwound.
    fn angle(&self, h: usize, at: f64) -> f64 {
        self.noon + self.side(h) * at
    }

    /// The enemy's angle from noon, on the minute hand's side.
    fn off(&self, f: &Fight, k: usize) -> f64 {
        geom::wrap(ang(geom::sub(f.balls[1 - k].p, f.balls[k].p)) - self.noon) * self.side
    }

    /// Whether the enemy is between the hands.
    fn inside(&self, f: &Fight, k: usize) -> bool {
        let w = self.off(f, k);
        let [m, h] = self.hands;
        self.boxed || (m.at < PI && h.at < PI && w < m.at && w > -h.at)
    }

    /// Hand `h` jumps to `to` from noon in `secs`.
    fn jump(&mut self, f: &mut Fight, k: usize, h: usize, to: f64, secs: f64, why: Why) {
        let t = f.t;
        let g = &mut self.hands[h];
        (g.from, g.to, g.t0, g.secs) = (g.at, to, t, secs);
        g.whirl = why == Why::Whirl;
        g.pushed = false;
        let from = self.hands[h].at;
        self.tell(f, k, h, from, to, secs, why);
    }

    #[allow(clippy::too_many_arguments)]
    fn tell(&mut self, f: &mut Fight, k: usize, h: usize, from: f64, to: f64, secs: f64, why: Why) {
        self.hands[h].t_told = f.t;
        let data = vec![
            iv(h as i64),
            fv(bearing(self.angle(h, from))),
            fv(bearing(self.angle(h, to))),
            fv(secs),
            iv(why as i64),
        ];
        f.ev("bo_hand", k as i64, data);
    }

    /// Hand `h`'s angle once the jump it is in is over.
    fn aim(&self, h: usize) -> f64 {
        let g = &self.hands[h];
        if g.secs > 0.0 { g.to } else { g.at }
    }

    /// The angle from noon at which hand `h` just touches an enemy `w` round from noon on its side and `d` away.
    fn contact(f: &Fight, o: usize, h: usize, w: f64, d: f64) -> f64 {
        w + dmath::asin(((radius(f, o) + HALF[h]) / d.max(1e-6)).min(1.0))
    }

    /// How deep the enemy is in hand `h`, the way out of it, and how far along the hand.
    fn depth(&self, f: &Fight, k: usize, h: usize) -> Option<(f64, V2, f64)> {
        let o = 1 - k;
        let u = dirv(self.angle(h, self.hands[h].at));
        let q = geom::sub(f.balls[o].p, f.balls[k].p);
        let along = clamp(geom::dot(q, u), 0.0, LEN[h]);
        let off = geom::sub(q, geom::scale(u, along));
        let m = geom::norm(off);
        let deep = radius(f, o) + HALF[h] - m;
        let n = if m > 1e-9 {
            geom::scale(off, 1.0 / m)
        } else {
            [-u[1], u[0]]
        };
        (deep > 0.0).then_some((deep, n, along))
    }

    /// Hand `h` gives way to a ball that is `deep` in it.
    fn yields(&mut self, h: usize, (deep, n, along): (f64, V2, f64)) {
        let a = self.angle(h, self.hands[h].at);
        let s = if geom::dot([-dmath::sin(a), dmath::cos(a)], n) > 0.0 {
            -1.0
        } else {
            1.0
        };
        let side = self.side(h);
        let g = &mut self.hands[h];
        g.at = turn(g.at + s * side * deep / along.max(0.5));
        g.secs = 0.0;
        g.pushed = true;
    }

    /// Lets the enemy go on as it flies.
    fn let_go(&mut self, f: &mut Fight, k: usize) {
        let o = 1 - k;
        if let Some(r) = self.rattle.take()
            && f.balls[o].held
        {
            release(f, o, r.v, geom::norm(r.v));
        }
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        if (self.pin.take().is_some() | self.catch.take().is_some()) && f.balls[o].held {
            release(f, o, way, f.rules.v);
        }
    }

    /// The hands go away: home into the ball, or into a special's keeping.
    fn fold(&mut self, f: &mut Fight, k: usize, why: i64) {
        self.phase = Phase::Walk;
        self.hands = [Hand {
            at: 0.94 * PI,
            t_touch: f64::NEG_INFINITY,
            ..Hand::default()
        }; 2];
        f.ev("bo_fold", k as i64, vec![iv(why), fv(JUMP), fv(bearing(self.noon))]);
    }

    /// Beats without a new loop after a clap: it gets shorter as the enemy, fighter `o`, gets older.
    fn rest(&self, f: &Fight, o: usize) -> i64 {
        match age(f, o) {
            a if a < 30.0 => 3,
            a if a < BEARD_AGE && self.claps % 2 == 0 => 3,
            _ => 1,
        }
    }

    fn beat(&mut self, f: &mut Fight, k: usize, kb: i64) {
        let o = 1 - k;
        let me = f.balls[k].p;
        if self.phase == Phase::Kcot && steady(f, k) {
            self.fold(f, k, 0);
        }
        if matches!(self.phase, Phase::Walk | Phase::Shut) {
            let ready = kb >= self.rest && kb.rem_euclid(2) == 1 && self.catch.is_none() && !super::due(f, k);
            let there = stands(f, o);
            let foe = there.unwrap_or(f.balls[o].p);
            let way = geom::sub(foe, me);
            let near = there.is_some() && (NEAR..=FAR).contains(&geom::norm(way));
            if ready && near && !hindered(f, k) && f.balls[k].boost < SKID && !away(f, o) && !f.balls[o].held {
                self.open(f, k, kb, foe);
                return;
            }
            if self.phase == Phase::Shut && self.catch.is_none() {
                self.fold(f, k, 0);
            }
            if self.phase == Phase::Walk && steady(f, k) {
                let out = if geom::norm(foe) > 0.35 { foe } else { way };
                let n = geom::norm(out).max(1e-9);
                let to = geom::sub(foe, geom::scale(out, STAND / n));
                let (off, turn) = (f.rng.uniform(0.0, SWAY), f.rng.uniform(0.0, 2.0 * PI));
                let most = STEP * f.rng.uniform(SHORT, 1.0);
                step_to(f, k, geom::add(to, geom::scale(dirv(turn), off)), most);
            }
            return;
        }
        if !matches!(self.phase, Phase::Open | Phase::Tick) {
            return;
        }
        let d = geom::norm(geom::sub(f.balls[o].p, me));
        let m = kb - self.kb;
        let rolling = rolls(f, o);
        let gone = !self.inside(f, k) && !rolling && !away(f, o) && d <= FAR + LEAN_STEP;
        if gone && (self.lost || (!self.turned && m < 3)) {
            self.turned |= !self.lost;
            self.round(f, k, d);
            self.boxed = m >= 3;
        }
        self.lost = false;
        if m >= 3 {
            self.shut(f, k, kb, d);
            self.boxed = false;
        } else {
            self.tick(f, k, m, d);
        }
    }

    /// Ten past ten: noon is on the enemy at `foe`, the hour hand on the side with the longer free way along the ropes.
    fn open(&mut self, f: &mut Fight, k: usize, kb: i64, foe: V2) {
        let o = 1 - k;
        let me = f.balls[k].p;
        let noon = ang(geom::sub(foe, me)) + f.rng.uniform(-SLIP, SLIP);
        let lim = f.rules.a - radius(f, o);
        let from = boxed_in(geom::add(me, geom::scale(dirv(noon), 1.8)), lim);
        let longest = |s: f64| {
            let ways = (0..7).map(|i| PIP[0] + 15.0 * f64::from(i));
            ways.map(|a| room(from, dirv(noon + s * a * DEG), lim))
                .fold(0.0, f64::max)
        };
        let (left, right) = (longest(1.0), longest(-1.0));
        let was = [0, 1].map(|h| self.angle(h, self.hands[h].at));
        let out = self.phase == Phase::Walk;
        self.noon = noon;
        self.side = if right > left { 1.0 } else { -1.0 };
        for (h, was) in was.into_iter().enumerate() {
            // out of the ball they come round from behind; from the last clap each goes round its own side
            let at = if out {
                0.94 * PI
            } else {
                turn(self.side(h) * (was - noon))
            };
            self.hands[h] = Hand {
                at,
                t_touch: f64::NEG_INFINITY,
                ..Hand::default()
            };
        }
        self.phase = Phase::Open;
        self.kb = kb;
        self.t_open = f.t;
        self.touches = 0;
        self.t_touch = f64::NEG_INFINITY;
        self.turns = [f64::NEG_INFINITY; 5];
        self.way = [0.0; 2];
        (self.turned, self.lost, self.boxed) = (false, false, false);
        self.foe = f.balls[o].p;
        let data = vec![
            fv(bearing(noon)),
            iv(self.side as i64),
            iv(i64::from(out)),
            fv(age(f, o)),
        ];
        f.ev("bo_open", k as i64, data);
        for h in 0..2 {
            self.jump(f, k, h, OPEN, JUMP, Why::Open);
        }
    }

    /// The hands go round after the enemy, each on its own side and never across it, until the nearer one touches it.
    fn round(&mut self, f: &mut Fight, k: usize, d: f64) {
        let o = 1 - k;
        let was = [0, 1].map(|h| self.angle(h, self.hands[h].at));
        self.noon = ang(geom::sub(f.balls[o].p, f.balls[k].p));
        f.ev("bo_turn", k as i64, vec![fv(bearing(self.noon))]);
        let near = usize::from(d <= LEN[1] + radius(f, o) - 0.1);
        for (h, was) in was.into_iter().enumerate() {
            self.hands[h].at = turn(self.side(h) * (was - self.noon));
            let past = if h == near { -2.0 } else { 10.0 } * DEG;
            let to = clamp(Self::contact(f, o, h, 0.0, d) + past, 12.0 * DEG, TICK);
            self.jump(f, k, h, to, JUMP, Why::Turn);
        }
    }

    /// TICK and TOCK: the hand nearer the enemy goes on until it touches it, so that every beat is heard.
    fn tick(&mut self, f: &mut Fight, k: usize, m: i64, d: f64) {
        let o = 1 - k;
        let mut d = d;
        if d > LEAN && steady(f, k) && !rolls(f, o) {
            let way = geom::sub(f.balls[o].p, f.balls[k].p);
            let go = (d - LEAN + 0.1).min(LEAN_STEP);
            step_to(f, k, geom::add(f.balls[k].p, geom::scale(way, go / d)), LEAN_STEP);
            d = (d - go).max(1.3);
        }
        let w = self.off(f, k);
        let reach = LEN[1] + radius(f, o) - 0.1;
        let near = usize::from(d <= reach && self.hands[0].at - w >= self.hands[1].at + w);
        let inside = self.inside(f, k) && d > 1.0;
        f.ev(
            "bo_tick",
            k as i64,
            vec![iv(m), iv(near as i64), fv(bearing(self.noon))],
        );
        for h in 0..2 {
            let mut to = self.aim(h);
            if m < 2 {
                to = to.min(TICK);
            }
            if h == near && inside {
                let w = if h == 0 { w } else { -w };
                to = to.min(Self::contact(f, o, h, w, d) - 2.0 * DEG).max(12.0 * DEG);
            }
            if (to - self.hands[h].at).abs() > 1e-4 {
                self.jump(f, k, h, to, JUMP, Why::Tick);
            }
        }
        self.phase = Phase::Tick;
    }

    /// DONG.
    fn shut(&mut self, f: &mut Fight, k: usize, kb: i64, d: f64) {
        let o = 1 - k;
        let ours = self.rattle.is_some() || self.pin.is_some();
        self.rattle = None;
        self.pin = None;
        if ours {
            f.balls[o].held = false;
        }
        let takes = !away(f, o) && !rolls(f, o) && !f.balls[o].held;
        // one that walks or is held fast by something else is hurt where it stands
        let flies = !driven(f, o);
        self.clean = self.inside(f, k) && takes && d < LEN[1] + radius(f, o) + REACH;
        self.phase = Phase::Shut;
        self.t_shut = f.t;
        self.met = false;
        self.rest = kb + 1;
        let foe = f.balls[o].p;
        let mut way = [0.0; 2];
        let mut caught = false;
        let fast = V_PIP * f.rng.uniform(FLING[0], FLING[1]);
        if self.clean {
            self.claps += 1;
            let breath = if f.rng.uniform(0.0, 1.0) < BREATH { 2 } else { 0 };
            self.rest = kb + self.rest(f, o) + breath;
            if flies {
                // it catches the beard of an old one, but not when a special is due on this beat: that takes the
                // enemy itself; nor one that would not fly well clear of the hands
                let b = &f.balls[k];
                let due = b.ready.iter().any(|r| r.is_some_and(|r| f.t >= r - 1e-6))
                    || (!b.low_done && b.hp < f.rules.low_hp);
                let old = age(f, o) >= BEARD_AGE && !due && !self.spared;
                way = self.squeeze(f, k, old);
                caught = old && geom::dot(way, dirv(self.noon)) > BEARD_WAY;
                self.spared = caught;
            }
        }
        // told before it hurts, so that a clap that ends the fight is seen too
        let data = vec![
            iv(i64::from(self.clean)),
            fv(bearing(self.noon)),
            fv(foe[0]),
            fv(foe[1]),
            fv(way[0]),
            fv(way[1]),
            iv(self.touches),
            iv(i64::from(caught)),
        ];
        f.ev("bo_shut", k as i64, data);
        self.jump(f, k, 0, 0.0, CLAP, Why::Clap);
        if self.clean {
            self.jump(f, k, 1, 2.0 * PI, WHIRL, Why::Whirl);
            let dmg = super::rolled(f, DMG_CLAP);
            f.damage(k, o, dmg, "clap", foe, 0);
            if flies {
                release(f, o, way, fast);
            }
        } else {
            self.jump(f, k, 1, 0.0, CLAP, Why::Clap);
        }
        if caught {
            self.rest = kb + 2;
            let at = geom::add(f.balls[k].p, geom::scale(dirv(self.noon), clamp(d, 1.2, LEN[0] - 0.3)));
            self.catch = Some(Catch {
                at,
                free: radius(f, o) + BEARD_FREE,
                t_hit: f.t + f.rules.beat,
                v: geom::scale(way, V_PIP),
                hang: None,
            });
            seize(f, o);
        }
    }

    /// The way the enemy is squeezed out: on the hour hand's side of noon, as far as it can fly; the fighter steps
    /// back if there is no room at all.
    fn squeeze(&self, f: &mut Fight, k: usize, caught: bool) -> V2 {
        let o = 1 - k;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let lim = f.rules.a - radius(f, o);
        let clear = radius(f, o) + radius(f, k) + 0.1;
        let likes = f.rng.uniform(SLANT[0], SLANT[1]);
        let mut best = (-1.0, self.noon, me);
        for back in 0..3 {
            let back = 0.5 * f64::from(back);
            if best.0 >= PIP_WAY - 0.2 || back > PIP_BACK {
                break;
            }
            let stand = boxed_in(geom::sub(me, geom::scale(dirv(self.noon), back)), lim);
            let mut a = PIP[0];
            while a <= PIP[1] {
                let to = self.noon - self.side * a * DEG;
                let u = dirv(to);
                let mut free = room(foe, u, lim).min(PIP_WAY);
                // its own ball in the way
                let q = geom::sub(stand, foe);
                let (along, off) = (geom::dot(q, u), geom::dot(q, [-u[1], u[0]]));
                if along > 0.0 && off.abs() < clear {
                    free = free.min((along - (clear * clear - off * off).sqrt()).max(0.0));
                }
                // on its beard it flies straight off the hands, so that it comes straight back
                let score = free
                    - if caught {
                        0.015 * (a - 95.0).abs()
                    } else {
                        0.006 * (a - likes).abs()
                    };
                if score > best.0 + 0.05 {
                    best = (score, to, stand);
                }
                a += 5.0;
            }
        }
        if steady(f, k) {
            step_to(f, k, best.2, PIP_BACK);
        }
        dirv(best.1)
    }

    fn step(&mut self, f: &mut Fight, k: usize, dt: f64) {
        let o = 1 - k;
        if matches!(self.phase, Phase::Open | Phase::Tick) {
            let torn = f.balls[k].boost >= BREAK && f.t - self.t_torn >= TORN * f.rules.beat;
            if hindered(f, k) || torn {
                self.kcot(f, k);
            }
        }
        if matches!(self.phase, Phase::Open | Phase::Tick | Phase::Shut) {
            let b = &mut f.balls[k];
            b.boost = b.boost.min(BOLTED);
        }
        if self.phase == Phase::Kcot && f.t > self.t_torn + LIMP * f.rules.beat {
            // whatever holds it takes its time
            self.fold(f, k, 0);
        }
        self.dodge_drum(f, k);
        self.fly(f, k, dt);
        // an enemy that hopped or was carried off
        let foe = f.balls[o].p;
        self.lost |= driven(f, o) || geom::norm(geom::sub(foe, self.foe)) > 0.4;
        self.foe = foe;
        if self.phase == Phase::Walk {
            return;
        }
        self.swing(f, dt);
        if self.phase == Phase::Shut && !self.met {
            self.press(f, k);
        } else {
            for _ in 0..3 {
                for h in 0..2 {
                    if !self.hands[h].whirl {
                        self.touch(f, k, h);
                    }
                }
            }
        }
        for h in 0..2 {
            let g = &self.hands[h];
            if g.pushed && f.t - g.t_told > 1.0 / 60.0 {
                let at = self.hands[h].at;
                self.hands[h].pushed = false;
                self.tell(f, k, h, at, at, 0.0, Why::Push);
            }
        }
    }

    /// A hard knock on the fighter: the clock springs back to ten past ten, and this clap is lost.
    fn kcot(&mut self, f: &mut Fight, k: usize) {
        self.let_go(f, k);
        self.phase = Phase::Kcot;
        self.t_torn = f.t;
        let me = f.balls[k].p;
        f.ev("bo_kcot", k as i64, vec![fv(me[0]), fv(me[1]), fv(f.balls[k].boost)]);
        for h in 0..2 {
            self.jump(f, k, h, OPEN, 0.1, Why::Kcot);
        }
    }

    /// Steps out of the lane of a drum that is about to roll.
    fn dodge_drum(&mut self, f: &mut Fight, k: usize) {
        let Some(rl) = &f.roll_charge.rl[1 - k] else {
            return;
        };
        let (t0, u, p0) = (rl.t0, rl.u, rl.p0);
        if t0 == self.lane || f.t < t0 - LANE_LEAD || !steady(f, k) || self.phase == Phase::Shut {
            return;
        }
        self.lane = t0;
        let me = f.balls[k].p;
        let side = [-u[1], u[0]];
        let c = geom::dot(geom::sub(me, p0), side);
        if c.abs() >= LANE || geom::dot(geom::sub(me, p0), u) < 0.0 {
            return;
        }
        let lim = f.rules.a - radius(f, k);
        let s = if c >= 0.0 { 1.0 } else { -1.0 };
        let near = geom::add(me, geom::scale(side, s * LANE - c));
        let there = if near[0].abs() > lim || near[1].abs() > lim {
            geom::add(me, geom::scale(side, -s * LANE - c))
        } else {
            near
        };
        step_to(f, k, there, 1.4);
        self.lost = true;
    }

    /// Carries the enemy that is between the hands or on its beard.
    fn fly(&mut self, f: &mut Fight, k: usize, dt: f64) {
        let o = 1 - k;
        let t = f.t;
        let lim = f.rules.a - radius(f, o);
        // something else has taken it: it is not ours any more
        if (self.rattle.is_some() || self.pin.is_some() || self.catch.is_some()) && driven(f, o) {
            f.balls[o].held = false;
            (self.rattle, self.pin, self.catch) = (None, None, None);
        }
        if let Some(mut r) = self.rattle {
            let mut p = geom::add(f.balls[o].p, geom::scale(r.v, dt));
            for (q, v) in p.iter_mut().zip(r.v.iter_mut()) {
                if q.abs() > lim {
                    *q = lim.copysign(*q);
                    *v = -*v;
                }
            }
            // the fighter's own ball between the hands is as solid as they are
            let me = f.balls[k].p;
            let q = geom::sub(p, me);
            let (d, both) = (geom::norm(q), radius(f, k) + radius(f, o));
            if d < both && d > 1e-9 {
                let u = geom::scale(q, 1.0 / d);
                p = boxed_in(geom::add(me, geom::scale(u, both)), lim);
                let into = geom::dot(r.v, u);
                if into < 0.0 {
                    r.v = geom::sub(r.v, geom::scale(u, 2.0 * into));
                }
            }
            carry(f, o, p, false);
            self.rattle = Some(r);
            if t >= r.until {
                self.rattle = None;
                release(f, o, r.v, geom::norm(r.v));
            }
        } else if let Some(p) = self.pin {
            carry(f, o, p, false);
        } else if self.catch.is_some() {
            self.snatch(f, k, dt, lim);
        }
    }

    /// The caught beard: out, taut, back into the shut hands.
    fn snatch(&mut self, f: &mut Fight, k: usize, dt: f64, lim: f64) {
        let o = 1 - k;
        let Some(mut c) = self.catch else {
            return;
        };
        let t = f.t;
        let p = f.balls[o].p;
        match c.hang {
            None => {
                let mut s = geom::norm(c.v) * dmath::exp(-dt / f.rules.knock_t);
                let long = geom::norm(geom::sub(p, c.at));
                s -= SPRING * SPRING * (long - c.free).max(0.0) * dt;
                let u = geom::scale(c.v, 1.0 / geom::norm(c.v).max(1e-9));
                let to = geom::add(p, geom::scale(u, s.max(0.0) * dt));
                let rope = to[0].abs() > lim || to[1].abs() > lim;
                if s < 0.8 || t > c.t_hit - SNATCH - 0.5 * HANG || rope {
                    let t_back = (c.t_hit - SNATCH * self.meets(f, k, p, c.at)).max(t + HANG);
                    c.hang = Some((p, t_back));
                    let data = vec![fv(p[0]), fv(p[1]), fv(t_back - t), fv(c.at[0]), fv(c.at[1])];
                    f.ev("bo_taut", k as i64, data);
                } else {
                    c.v = geom::scale(u, s);
                    carry(f, o, to, true);
                }
                self.catch = Some(c);
            }
            Some((from, t_back)) if t >= t_back => {
                let x = (t - t_back) / SNATCH;
                carry(f, o, geom::add(from, geom::scale(geom::sub(c.at, from), x * x)), true);
                if self.depth(f, k, 0).is_some() || x >= 1.2 {
                    self.catch = None;
                    let at = f.balls[o].p;
                    let out = geom::sub(from, c.at);
                    let way = geom::scale(out, 1.0 / geom::norm(out).max(1e-9));
                    let data = vec![fv(at[0]), fv(at[1]), fv(way[0]), fv(way[1])];
                    f.ev("bo_boink", k as i64, data);
                    let dmg = super::rolled(f, DMG_BOINK);
                    f.damage(k, o, dmg, "boink", at, 0);
                    release(f, o, way, V_BOINK);
                }
            }
            Some((from, _)) => carry(f, o, from, true),
        }
    }

    /// How much of the snatch from `from` to `at` has passed (0 to 1, in time) when the enemy meets the shut hands.
    fn meets(&self, f: &Fight, k: usize, from: V2, at: V2) -> f64 {
        let u = dirv(self.noon);
        let me = f.balls[k].p;
        for i in 0..200 {
            let x = f64::from(i) / 200.0;
            let p = geom::add(from, geom::scale(geom::sub(at, from), x * x));
            let q = geom::sub(p, me);
            let along = clamp(geom::dot(q, u), 0.0, LEN[0]);
            if geom::norm(geom::sub(q, geom::scale(u, along))) < radius(f, 1 - k) + HALF[0] {
                return x;
            }
        }
        1.0
    }

    /// Turns the hands along their jumps.
    fn swing(&mut self, f: &Fight, dt: f64) {
        for h in 0..2 {
            let side = self.side(h);
            let g = &mut self.hands[h];
            let was = g.at;
            if g.secs > 0.0 {
                let x = clamp((f.t - g.t0) / g.secs, 0.0, 1.0);
                let e = if g.whirl {
                    1.0 - (1.0 - x) * (1.0 - x)
                } else {
                    smooth(x)
                };
                g.at = g.from + (g.to - g.from) * e;
                if x >= 1.0 {
                    g.secs = 0.0;
                    if g.whirl {
                        g.at = 0.0;
                        g.whirl = false;
                    }
                }
            }
            g.spin = side * (g.at - was) / dt;
        }
    }

    /// The clap: a hand waits on the enemy that is still in its way and follows it out, until the two have met.
    fn press(&mut self, f: &mut Fight, k: usize) {
        for _ in 0..3 {
            for h in 0..2 {
                if self.hands[h].whirl {
                    continue;
                }
                if let Some(d) = self.depth(f, k, h)
                    && !driven(f, 1 - k)
                {
                    self.yields(h, d);
                    let g = &mut self.hands[h];
                    (g.from, g.to, g.t0) = (g.at, if g.at > PI { 2.0 * PI } else { 0.0 }, f.t);
                    g.secs = 0.05;
                }
            }
        }
        let home = |g: &Hand| !g.whirl && g.at.min(2.0 * PI - g.at) < 2.0 * DEG;
        if self.hands.iter().all(home) || f.t - self.t_shut > 0.4 {
            self.met = true;
            for h in 0..2 {
                if home(&self.hands[h]) {
                    self.hands[h].at = 0.0;
                    self.hands[h].secs = 0.0;
                    self.hands[h].pushed = true;
                }
            }
        }
    }

    /// The enemy against hand `h`.
    fn touch(&mut self, f: &mut Fight, k: usize, h: usize) {
        let o = 1 - k;
        let Some((deep, n, along)) = self.depth(f, k, h) else {
            return;
        };
        let live = matches!(self.phase, Phase::Open | Phase::Tick);
        if rolls(f, o) || self.catch.is_some() || (live && self.pin.is_some()) {
            self.yields(h, (deep, n, along));
            return;
        }
        let ours = self.rattle.is_some();
        if away(f, o) {
            return;
        }
        if driven(f, o) || (f.balls[o].held && !ours) || crate::brain::piano::special(f, o) {
            // it walks, or something else holds it fast (or a PIANO is in the middle of a big piece): the hand hurts it and
            // gives way
            self.yields(h, (deep, n, along));
            if live {
                let at = geom::sub(f.balls[o].p, geom::scale(n, radius(f, o)));
                self.hurt(f, k, h, at, 0.0);
            }
            return;
        }
        let lim = f.rules.a - radius(f, o);
        let v = self.rattle.map_or(f.balls[o].v, |r| r.v);
        let to = geom::add(f.balls[o].p, geom::scale(n, deep));
        let p = boxed_in(to, lim);
        f.balls[o].p = p;
        let roped = p != to;
        let vn = geom::dot(v, n);
        let u = dirv(self.angle(h, self.hands[h].at));
        // how fast the hand itself comes at it there
        let spin = self.hands[h].spin;
        let surface = if geom::dot([-u[1], u[0]], n) * spin > 0.0 {
            spin.abs() * along
        } else {
            0.0
        };
        if vn < surface.max(0.5) {
            let slide = geom::sub(v, geom::scale(n, vn));
            let off = geom::add(geom::scale(slide, 0.7), geom::scale(n, (-vn).max(3.0)));
            let away = geom::scale(off, 1.0 / geom::norm(off).max(1e-9));
            let speed = V_WALL.max((0.6 * surface + 2.0).min(V_MAX));
            if live {
                let inside = self.inside(f, k);
                let (way, speed, secs) = if inside {
                    self.aimed(f, k, h, n, away)
                } else {
                    (away, speed, 0.1)
                };
                self.rattle = Some(Rattle {
                    v: geom::scale(way, speed),
                    until: f.t + secs,
                });
                seize(f, o);
                self.count(f, k, h, geom::sub(p, geom::scale(n, radius(f, o))), way, speed);
            } else {
                let v0 = f.rules.v;
                let b = &mut f.balls[o];
                b.v = geom::scale(away, speed);
                b.boost = (speed / v0 - 1.0).max(0.0);
            }
        }
        // against the ropes the hand waits: nothing goes through it
        if roped && let Some(d) = self.depth(f, k, h) {
            self.yields(h, d);
        }
    }

    /// The rattle's next flight from hand `h`: toward where the enemy would touch the other hand, so fast that it is
    /// there on the grid. Its way, its speed, and the seconds until the enemy has its feet again if it misses.
    fn aimed(&self, f: &Fight, k: usize, h: usize, n: V2, away: V2) -> (V2, f64, f64) {
        let o = 1 - k;
        let i = 1 - h;
        let (me, p) = (f.balls[k].p, f.balls[o].p);
        let r = radius(f, o);
        let lim = f.rules.a - r;
        let there = self.hands[i].at.min(self.aim(i));
        let half = (0.5 * (self.hands[h].at + there)).max(12.0 * DEG);
        let wide = r + HALF[i];
        let from = clamp((r + 0.13 + PLAY) / dmath::sin(half), 1.35, LEN[1] + 0.35);
        let u = dirv(self.angle(i, there));
        // the other hand's inner face
        let s = -self.side(i);
        let face = [-u[1] * s, u[0] * s];
        let along = (from * from - wide * wide).max(0.2).sqrt();
        let spot = geom::add(me, geom::add(geom::scale(u, along), geom::scale(face, wide)));
        let spot = geom::sub(boxed_in(spot, lim), p);
        let to = geom::scale(spot, 1.0 / geom::norm(spot).max(1e-9));
        let mut way = geom::add(geom::scale(away, 1.0 - AIM), geom::scale(to, AIM));
        way = geom::scale(way, 1.0 / geom::norm(way).max(1e-9));
        if geom::dot(way, n) < 0.35 {
            way = geom::add(way, geom::scale(n, 0.5));
            way = geom::scale(way, 1.0 / geom::norm(way).max(1e-9));
        }
        let gap = geom::dot(geom::sub(p, me), face) - wide;
        let closing = -geom::dot(way, face);
        if closing <= 0.15 || gap <= 0.02 {
            let way = geom::add(n, dirv(self.noon));
            return (geom::scale(way, 1.0 / geom::norm(way).max(1e-9)), V_MIN + 1.0, 0.08);
        }
        let beat = f.rules.beat;
        let far = gap / closing;
        let sixteenth = 0.25 * beat;
        // on 8ths until the TOCK, then on 16ths
        let early = f.t < self.t_open + 2.0 * beat - 1e-6;
        let mut q = if early { 2.0 * sixteenth } else { sixteenth };
        let next = |q: f64| (((f.t + GAP) / q).ceil() * q - f.t).max(1e-3);
        let mut secs = next(q);
        if far / secs > V_MAX {
            secs += q;
        }
        if far / secs < V_MIN {
            q = sixteenth;
            secs = next(q);
        }
        let speed = clamp(far / secs, V_MIN, V_MAX);
        (way, speed, far / speed + 0.03)
    }

    /// A touch in the rattle: it hurts, and after enough of them, or when the enemy would only buzz, it is pinned.
    fn count(&mut self, f: &mut Fight, k: usize, h: usize, at: V2, way: V2, speed: f64) {
        let o = 1 - k;
        let t = f.t;
        if geom::dot(way, self.way) < 0.0 {
            self.turns.rotate_left(1);
            self.turns[4] = t;
        }
        self.way = way;
        let buzz = t - self.turns[0] < 0.25;
        self.hurt(f, k, h, at, speed);
        if self.touches >= TOUCHES || buzz {
            self.rattle = None;
            let p = f.balls[o].p;
            self.pin = Some(p);
            f.ev("bo_pin", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
    }

    /// A touch of hand `h` at `at` that counts if the last one is long enough ago: it hurts, and ratchets the hand in.
    fn hurt(&mut self, f: &mut Fight, k: usize, h: usize, at: V2, speed: f64) {
        let t = f.t;
        if self.touches < TOUCHES && t - self.hands[h].t_touch >= GAP && t - self.t_touch >= 0.6 * GAP {
            self.hands[h].t_touch = t;
            self.t_touch = t;
            self.touches += 1;
            let data = vec![iv(h as i64), iv(self.touches), fv(at[0]), fv(at[1]), fv(speed)];
            f.ev("bo_touch", k as i64, data);
            f.damage(k, 1 - k, DMG_TOUCH, "closing", at, 0);
            let to = self.aim(h);
            if self.phase == Phase::Tick && to > LEAST {
                self.jump(f, k, h, (to - RATCHET).max(LEAST), NOTCH, Why::Notch);
            }
        }
    }
}

/// One step of the footwork toward `to`, `most` long at most; none if it is as good as there.
fn step_to(f: &mut Fight, k: usize, to: V2, most: f64) {
    let me = f.balls[k].p;
    let way = geom::sub(to, me);
    let d = geom::norm(way);
    if d > STILL {
        walk(
            f,
            k,
            geom::add(me, geom::scale(way, (most / d).min(1.0))),
            super::STEP_SECS,
        );
    }
}

#[cfg(test)]
mod tests;
