//! TENOR SAX's second form, its rework of Dec 23, 2026 (`docs/studio/2026-12-23-tenor-sax-rework-design.md`): THE GOOSE.
//! The horn that honks takes things off the screen and hits you with them. A TENOR SAX fights this way in a rework
//! fight whose `forms` gives it form 2; form 1 (its starter) and every fight without `rework` keep the crowd that
//! throws tomatoes, and the roster's abilities. A form is frozen once it is merged: a later rework of the Tenor is a
//! form 3 beside this file.
//!
//! Its standard attack is **FINDERS KEEPERS**. What it loses shows over its ball as a number, as every loss does; when
//! that number is done it falls to the floor and lies there as a solid thing ([`Lying`]). The goose picks it up on a
//! beat ([`Act::Reach`]), stares at its enemy, runs, and whips it round into them ([`Act::Wind`]): it costs EXACTLY what
//! it says ([`exact`]). Every third thing it takes is a letter of the enemy's NAME ([`names`]), pulled out of their ball
//! like chewing gum ([`Act::Bite`]); with nothing on the floor and no letter due it pulls a number out of them the same way.
//! Its first weapon is the F of FIGHT!.
//!
//! The three specials have their own modules: MY KIDS! ([`kids`], level 2, form 1's WALK THE BAR), DO NOT FEED
//! ([`bread`], level 3, form 1's SUBTONE) and MINE NOW ([`mine`], below a quarter of its health, form 1's STAGE DIVE), after
//! which it keeps half of the enemy's health bar and hits with that to the end of the fight. The roster keeps form 1's names,
//! and `bf_core::roster::shown_move` shows these from form 2 on.
//!
//! Its events all start with `tn_`; the design's table says what each carries. Hits: `whack`, `pop`, `ram`, `peck`,
//! `crumb`, `bar`, `snap`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::sarrus::{ang, between, dirv, fling, free, inside, keep, pluck, room, smooth, stopped};
use super::{Want, clamp, perp, tells, unit};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bread;
pub mod kids;
pub mod mine;
pub mod names;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "TENOR SAX";
pub const FORM: i64 = 2;

/// Every hit of its own but the numbers it gives back is this times the design's, and every hit on it counts
/// [`FRAIL`] times (the balance).
pub(crate) const TUNE: f64 = 1.05;
const FRAIL: f64 = 1.55;

/// A point of health is shown as ten.
const SHOWN: f64 = 10.0;

/// Damage, of 100 HP: a letter that comes out, a blow with a letter, a blow with the half bar.
const DMG_POP: f64 = 3.3 * TUNE;
const DMG_LETTER: f64 = 5.5 * TUNE;
const DMG_HALF: f64 = 4.0 * TUNE;

/// Its losses add up while they come this close together, for this long at most (the picture's own numbers do:
/// `bf_picture::bold::hits`); one this much bigger than usual stands alone.
const RUN_GAP: f64 = 0.4;
const RUN_MAX: f64 = 1.5;
const ALONE: f64 = 3.0;
/// The least number that falls, the most one thing says, how many may lie about, for how many beats, how long the fall
/// takes (seconds), how far off it lands.
const LEAST: i64 = 3;
const MOST: i64 = 90;
const LITTER: usize = 2;
const LIE: f64 = 12.0;
const FALL: f64 = 0.36;
const FAR: [f64; 2] = [1.2, 1.8];

/// How far its beak reaches for a thing on the floor, and for the enemy's rim (centre to centre).
const PICK: f64 = 1.55;
const NIP: f64 = 2.15;
/// Beats of the stare; the least from a pick to its blow.
const STARE: f64 = 1.0;
/// The most beats it chases with a thing before it throws it, and before it gives a letter up.
const CHASE: i64 = 3;
/// How far a blow reaches, centre to centre: a thing in its beak, a heavy one swung round, the half bar.
const REACH: f64 = 2.55;
const REACH_SPIN: f64 = 2.75;
pub(super) const REACH_BAR: f64 = 3.25;
/// Beats a blow is wound up: a slap, a spin, a throw, a hiccup, the bar.
const WIND: [f64; 5] = [0.55, 1.05, 0.5, 0.55, 0.5];
/// From this number on a thing is too heavy to slap with. Below the other one it is so little that the goose takes the next
/// number too, if one lies this near, and hits with what the two make together.
const HEAVY: i64 = 60;
const LIGHT: i64 = 30;
const NEXT: f64 = 2.6;
/// How much a hit of its own (not a number, which costs what it says) may be under or over its usual strength.
const DICE: f64 = 0.5;
/// How fast a thrown thing flies (units a second), and how far.
const THROW: f64 = 9.0;
const THROWN: f64 = 6.0;
/// Its paces, as multiples of the shared speed: to a thing on the floor, at the enemy, into the blow.
const SCUTTLE: f64 = 1.6;
const RUN: f64 = 1.95;
const LUNGE: f64 = 1.35;
/// Beats between two blows with the half bar.
const BAR_EVERY: i64 = 2;
/// A knock that leaves it this boost can make it drop what it carries, at most this often (beats); whatever else it does
/// it goes on with while it slides.
pub(super) const THROWN_OFF: f64 = 0.95;
/// The boost above which no special of its begins.
const UNSTEADY: f64 = 0.55;
const DROP_EVERY: f64 = 12.0;
/// How long something may hold it before it gives up what it was at (beats): it goes on staring in their arms.
const PATIENCE: f64 = 1.5;
/// How often it goes for the same number before it lets that one crumble.
const TRIES: u8 = 3;
/// Beats between two specials.
const APART: f64 = 3.0;
/// The looks at YOU: at most so many a fight, so many beats apart.
const LOOKS: usize = 3;
const LOOK_EVERY: f64 = 16.0;

/// What it has in its beak.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loot {
    /// A number, as shown.
    Number(i64),
    Letter(char),
    /// The inner half of the enemy's health bar.
    Half,
}

impl Loot {
    fn what(self) -> i64 {
        match self {
            Loot::Number(_) => 0,
            Loot::Letter(_) => 1,
            Loot::Half => 2,
        }
    }

    fn value(self) -> i64 {
        match self {
            Loot::Number(v) => v,
            _ => 0,
        }
    }

    fn text(self) -> String {
        match self {
            Loot::Number(v) => format!("-{v}"),
            Loot::Letter(c) => c.to_string(),
            Loot::Half => String::new(),
        }
    }
}

/// How a blow is struck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum How {
    Slap,
    Spin,
    Throw,
    Bar,
    /// The number it swallowed comes out again.
    Hiccup,
}

impl How {
    fn code(self) -> i64 {
        match self {
            How::Slap => 0,
            How::Spin => 1,
            How::Throw => 2,
            How::Bar => 3,
            How::Hiccup => 4,
        }
    }
}

/// What it is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Act {
    /// Looking for the next thing.
    #[default]
    Free,
    /// Its beak goes for the thing `id`, and shuts at `t1`.
    Reach { id: i64, t1: f64, tries: u8 },
    /// After the enemy's rim, for something to pull out of them, since beat `n0`.
    Stalk { n0: i64, what: Loot },
    /// Its beak on the enemy's rim, pulling, until the pop at `t1`.
    Bite { t0: f64, t1: f64, what: Loot, at: V2 },
    /// On its behind until `t1`.
    Down { t1: f64 },
    /// Dead still, looking at them.
    Stare { t1: f64 },
    /// At them with what it has, since beat `n0`.
    Run { n0: i64 },
    /// The blow lands at `t1`.
    Wind { how: How, t0: f64, t1: f64, side: f64 },
    /// What it threw is on its way.
    Fly {
        what: Loot,
        from: V2,
        to: V2,
        t0: f64,
        t1: f64,
    },
    /// What it swung is stuck in the floor.
    Stuck { t1: f64 },
    /// The blow carries it round.
    After { t1: f64 },
}

/// A number on the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lying {
    id: i64,
    value: i64,
    at: V2,
    lands: f64,
    until: f64,
}

/// What it lost in one go: the first and the last hit, and how much.
#[derive(Clone, Copy, Debug)]
struct Loss {
    t0: f64,
    t1: f64,
    hp: f64,
}

/// What a TENOR SAX in its second form remembers, per fighter, with its specials.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    pub(super) act: Act,
    /// What it has in its beak.
    pub loot: Option<Loot>,
    /// A number it has swallowed and not hiccuped out yet.
    gulped: bool,
    misses: u8,
    lying: Vec<Lying>,
    ids: i64,
    loss: Option<Loss>,
    /// Its health a step ago; how many losses so far and how big together.
    hp: f64,
    losses: (f64, f64),
    boost: f64,
    /// Since when something has held it.
    stopped: Option<f64>,
    /// Things taken so far (every third is a letter), and which of three it is.
    turn: i64,
    first: i64,
    /// The enemy's name after each theft still to come, the name now, letters on its heap.
    left: Vec<String>,
    name: String,
    heap: i64,
    side: f64,
    t_drop: f64,
    t_look: f64,
    looks: usize,
    /// The beat its last blow landed on.
    n_blow: i64,
    /// Half of the enemy's health bar is its for good.
    pub half: bool,
    pub(super) kids: Option<kids::Kids>,
    /// How many times MY KIDS! has been played, and how many goslings stay with the enemy.
    pub(super) broods: i64,
    pub(super) strays: i64,
    pub(super) bread: Option<bread::Bread>,
    pub(super) loaves: i64,
    pub(super) mine: Option<mine::Mine>,
    /// When its last special ended.
    pub(super) t_done: f64,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn sv(x: &str) -> Value {
    Value::Str(x.to_string())
}

/// Whether fighter `k` is a TENOR SAX in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// The time in beats since the fight began.
pub(super) fn now(f: &Fight) -> f64 {
    (f.t + 1e-9 - f.rules.t_fight) / f.rules.beat
}

/// When beat `n` of the fight is.
pub(super) fn when(f: &Fight, n: f64) -> f64 {
    f.rules.t_fight + n * f.rules.beat
}

/// The first whole beat at least `beats` from now.
pub(super) fn next(f: &Fight, beats: f64) -> i64 {
    (now(f) + beats - 1e-6).ceil() as i64
}

/// Whether an ability of this kind is one of its three specials.
pub fn takes(kind: &AbilityKind) -> bool {
    matches!(
        kind,
        AbilityKind::Runway | AbilityKind::Subtone | AbilityKind::Stagedive
    )
}

/// Whether this step is the one nearest to a beat.
pub(super) fn on_beat(f: &Fight) -> bool {
    let x = now(f);
    (x - x.round()).abs() * f.rules.beat <= 0.5 * f.rules.dt
}

/// `fire`'s branch for this form; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    match ab.kind {
        AbilityKind::Runway => kids::start(f, k),
        AbilityKind::Subtone => bread::start(f, k),
        AbilityKind::Stagedive => mine::start(f, k),
        _ => return false,
    }
    true
}

/// Whether its special `ab` must wait (announced only when it starts): one at a time, [`APART`] beats apart, never while
/// it pulls at the enemy, has something in the air, or is held itself. MINE NOW does not wait for the gap.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let s = &f.brain.tenor[k];
    let low = match ab.kind {
        AbilityKind::Stagedive => true,
        AbilityKind::Runway | AbilityKind::Subtone => false,
        _ => return false,
    };
    if !low && f.t < s.t_done + APART * f.rules.beat {
        return true;
    }
    let busy = s.kids.is_some() || s.bread.is_some() || s.mine.is_some();
    let acting = matches!(
        s.act,
        Act::Bite { .. } | Act::Fly { .. } | Act::Wind { .. } | Act::Down { .. }
    );
    busy || acting || now(f) < 4.0 || stopped(f, k) || stunned(f, k) || f.balls[k].boost > UNSTEADY
}

/// Whether fighter `k` has the other one in its beak (their specials wait).
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (matches!(f.brain.tenor[k].act, Act::Bite { .. }) || mine::grips(&f.brain.tenor[k]))
}

/// A hit of exactly `points` HP, whatever the scales, the handicaps, a guard or a detune would make of it: what a thing
/// says is what it costs. Says whether it landed.
pub(super) fn exact(f: &mut Fight, k: usize, points: f64, kind: &str, at: V2, sub: i64) -> bool {
    let o = 1 - k;
    let mut x = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]);
    if f.balls[o].resting {
        x *= f.balls[o].guard;
    }
    let me = &f.balls[k];
    if me.detune_t > 0.0 {
        x *= 1.0 - me.detune_w * me.detune_d;
    }
    let dmg = if x > 1e-6 { points / x } else { 0.0 };
    f.damage(k, o, dmg, kind, at, sub)
}

/// `v` upside down, if that is a number and says more.
fn flipped(v: i64) -> Option<i64> {
    let turn = |d: i64| match d {
        0 | 1 | 8 => Some(d),
        6 => Some(9),
        9 => Some(6),
        _ => None,
    };
    let (a, b) = (turn(v / 10)?, turn(v % 10)?);
    let w = b * 10 + a;
    ((10..100).contains(&v) && w > v).then_some(w)
}

/// The first step of a fight: it has taken the F of FIGHT!.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.tenor[k].ready {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    f.balls[k].th = ang(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let foe = f.balls[1 - k].name;
    let first = if f.rng.random() < 0.5 { 1 } else { 2 };
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let s = &mut f.brain.tenor[k];
    s.ready = true;
    s.hp = f.balls[k].hp;
    s.loot = Some(Loot::Letter('F'));
    s.name = names::board(foe).to_string();
    s.left = names::left(foe);
    s.first = first;
    s.side = side;
    s.act = Act::Stare { t1: t + 2.0 * beat };
    s.t_drop = f64::NEG_INFINITY;
    s.t_look = f64::NEG_INFINITY;
    s.t_done = f64::NEG_INFINITY;
    let (t1, t2) = (t + 0.35_f64.min(0.8 * beat), t + 0.85);
    f.ev("tn_f", k as i64, vec![fv(t1), fv(t2)]);
}

/// A number falls to the floor, a piece of a bigger one if `piece` says so (1 or 2). `t0` is when its first hit landed.
fn fall(f: &mut Fight, k: usize, value: i64, piece: i64, t0: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    if f.brain.tenor[k].lying.len() >= LITTER {
        // the least of them makes room for a bigger one
        let least = f.brain.tenor[k].lying.iter().min_by_key(|l| l.value).copied();
        match least {
            Some(l) if l.value < value => gone(f, k, l.id),
            _ => return,
        }
    }
    // on the side away from the enemy, where there is room
    let away = ang(geom::sub(me, f.balls[1 - k].p));
    let (turn, far) = (f.rng.uniform(-1.1, 1.1), f.rng.uniform(FAR[0], FAR[1]));
    let mut best = (f64::MIN, me);
    for i in 0..8 {
        let a = away + turn + f64::from(i) * dmath::TAU / 8.0;
        let q = geom::add(me, geom::scale(dirv(a), far));
        let near = f.brain.tenor[k]
            .lying
            .iter()
            .map(|l| geom::norm(geom::sub(l.at, q)))
            .fold(2.0_f64, f64::min);
        let score = room(f, q).min(0.7) * 3.0 + near.min(1.2) - 0.12 * f64::from(i.min(8 - i));
        if score > best.0 {
            best = (score, q);
        }
    }
    let at = inside(f, best.1, 0.55);
    let s = &mut f.brain.tenor[k];
    let id = s.ids;
    s.ids += 1;
    let (lands, until) = (t + FALL, t + LIE * beat);
    s.lying.push(Lying {
        id,
        value,
        at,
        lands,
        until,
    });
    f.ev(
        "tn_drop",
        k as i64,
        vec![
            iv(id),
            iv(value),
            fv(me[0]),
            fv(me[1]),
            fv(at[0]),
            fv(at[1]),
            fv(lands),
            iv(piece),
            fv(until),
            fv(t0),
        ],
    );
}

/// The thing `id` on the floor crumbles.
fn gone(f: &mut Fight, k: usize, id: i64) {
    f.brain.tenor[k].lying.retain(|l| l.id != id);
    f.ev("tn_gone", k as i64, vec![iv(id)]);
}

/// What it lost adds up; a number that is done falls off it.
fn losses(f: &mut Fight, k: usize) {
    let t = f.t;
    let hp = f.balls[k].hp;
    let s = &mut f.brain.tenor[k];
    let took = s.hp - hp;
    s.hp = hp;
    let mut done = None;
    if took > 1e-9 {
        let usual = if s.losses.0 > 0.0 {
            s.losses.1 / s.losses.0
        } else {
            f64::INFINITY
        };
        s.losses = (s.losses.0 + 1.0, s.losses.1 + took);
        let alone = took >= 4.0 && took >= ALONE * usual;
        match &mut s.loss {
            Some(l) if !alone && t - l.t1 < RUN_GAP && t - l.t0 < RUN_MAX => {
                l.t1 = t;
                l.hp += took;
            }
            l => {
                done = l.take();
                *l = Some(Loss { t0: t, t1: t, hp: took });
            }
        }
    } else if s.loss.is_some_and(|l| t - l.t1 >= RUN_GAP) {
        done = s.loss.take();
    }
    if s.half || s.mine.is_some() || f.winner.is_some() {
        return;
    }
    if let Some(l) = done {
        let v = (l.hp * SHOWN).round() as i64;
        if v > MOST {
            fall(f, k, MOST, 1, l.t0);
            fall(f, k, (v - MOST).clamp(LEAST, MOST), 2, l.t0);
        } else if v >= LEAST {
            fall(f, k, v, 0, l.t0);
        }
    }
    let old: Vec<i64> = f.brain.tenor[k]
        .lying
        .iter()
        .filter(|l| l.until <= t && !matches!(f.brain.tenor[k].act, Act::Reach { id, .. } if id == l.id))
        .map(|l| l.id)
        .collect();
    for id in old {
        gone(f, k, id);
    }
}

/// A strength of its own hits, never twice the same.
pub(super) fn dice(f: &mut Fight, dmg: f64) -> f64 {
    dmg * f.rng.uniform(1.0 - DICE, 1.0 + DICE)
}

/// Whatever it was doing stops. What it carries stays in its beak.
pub(super) fn halt(f: &mut Fight, k: usize) {
    let s = &mut f.brain.tenor[k];
    if matches!(s.act, Act::Bite { .. }) {
        f.ev("tn_let", k as i64, Vec::<Value>::new());
        f.brain.tenor[k].turn += 1;
    } else if matches!(
        s.act,
        Act::Reach { .. } | Act::Wind { .. } | Act::Stare { .. } | Act::Stuck { .. }
    ) {
        f.ev("tn_break", k as i64, Vec::<Value>::new());
    }
    f.brain.tenor[k].act = Act::Free;
}

/// From here on a special moves the goose (`on`), or it goes on its own feet again. While it is moved nothing knocks it and
/// no arms get round it, as with every fighter whose weapon walks it.
pub(super) fn moved(f: &mut Fight, k: usize, on: bool) {
    let b = &mut f.balls[k];
    b.carried = on;
    b.walking = on;
}

/// It puts away what it carries, before a special that needs its beak: a number is let fall, a letter goes to its heap.
pub(super) fn stow(f: &mut Fight, k: usize) {
    let had = f.brain.tenor[k].loot;
    match had {
        Some(Loot::Number(v)) => {
            f.brain.tenor[k].loot = None;
            lose_at(f, k, v);
        }
        Some(Loot::Letter(c)) => {
            f.brain.tenor[k].loot = None;
            to_heap(f, k, c);
        }
        Some(Loot::Half) | None => {}
    }
    f.brain.tenor[k].gulped = false;
}

/// The number it carried falls to the floor.
fn lose_at(f: &mut Fight, k: usize, v: i64) {
    let me = f.balls[k].p;
    f.ev("tn_lose", k as i64, vec![iv(0), fv(me[0]), fv(me[1])]);
    let t = f.t;
    fall(f, k, v, 0, t);
}

/// A letter it has used goes over its shoulder onto the heap in its corner.
fn to_heap(f: &mut Fight, k: usize, c: char) {
    let t1 = f.t + 1.2 * f.rules.beat;
    let s = &mut f.brain.tenor[k];
    s.heap += 1;
    let n = s.heap;
    f.ev("tn_heap", k as i64, vec![sv(&c.to_string()), iv(n), fv(t1)]);
}

/// Every letter still to go falls off the name at once.
pub(super) fn strip(f: &mut Fight, k: usize) {
    let s = &mut f.brain.tenor[k];
    let Some(last) = s.left.last().cloned() else { return };
    s.left.clear();
    s.name.clone_from(&last);
    f.ev("tn_name", k as i64, vec![sv(&last)]);
}

/// The next thing it goes for.
fn choose(f: &mut Fight, k: usize) {
    let (t, x) = (f.t, now(f));
    let s = &f.brain.tenor[k];
    if s.half {
        f.brain.tenor[k].loot = Some(Loot::Half);
        f.brain.tenor[k].act = Act::Run { n0: x.floor() as i64 };
        return;
    }
    if s.loot.is_some() {
        f.brain.tenor[k].act = Act::Run { n0: x.floor() as i64 };
        return;
    }
    let letter = s.left.first().map(|to| Loot::Letter(names::taken(&s.name, to)));
    let due = s.turn.rem_euclid(3) == s.first;
    if let Some(l) = letter.filter(|_| due) {
        f.brain.tenor[k].act = Act::Stalk {
            n0: x.floor() as i64,
            what: l,
        };
        return;
    }
    // the biggest number, but not at the other end of the ring for a small one
    let me = f.balls[k].p;
    let best = s
        .lying
        .iter()
        .filter(|l| l.lands <= t + f.rules.beat)
        .map(|l| (l.value as f64 - 9.0 * geom::norm(geom::sub(l.at, me)), l))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|b| *b.1);
    if let Some(l) = best {
        reach(f, k, l, 0);
    } else {
        f.brain.tenor[k].act = Act::Stalk {
            n0: x.floor() as i64,
            what: Loot::Number(0),
        };
    }
}

/// Its neck goes for `l`: the beak shuts on the first beat it can be there.
fn reach(f: &mut Fight, k: usize, l: Lying, tries: u8) {
    let d = geom::norm(geom::sub(l.at, f.balls[k].p));
    let run = (d - 0.85 * PICK).max(0.0) / (0.8 * SCUTTLE * f.rules.v);
    let wait = (run.max(l.lands - f.t) / f.rules.beat).max(0.3);
    let t1 = when(f, next(f, wait) as f64);
    f.brain.tenor[k].act = Act::Reach { id: l.id, t1, tries };
    f.ev("tn_reach", k as i64, vec![iv(l.id), fv(l.at[0]), fv(l.at[1]), fv(t1)]);
}

/// It has something new in its beak: what it does with it first, and the stare. `rest` is how many beats it is busy
/// before that.
fn admire(f: &mut Fight, k: usize, rest: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let mut wait = rest;
    if let Some(Loot::Number(v)) = f.brain.tenor[k].loot {
        if let Some(w) = flipped(v) {
            // a 66 is a 99 if you turn it over
            f.brain.tenor[k].loot = Some(Loot::Number(w));
            let t1 = t + 0.75 * beat;
            f.ev("tn_flip", k as i64, vec![iv(v), iv(w), fv(t1)]);
            wait = wait.max(0.75);
        } else if v < 10 && f.rng.random() < 0.6 {
            f.brain.tenor[k].gulped = true;
        }
    }
    let n = next(f, wait + 0.9 * STARE);
    let t1 = when(f, n as f64);
    if f.brain.tenor[k].gulped {
        let v = f.brain.tenor[k].loot.map_or(0, Loot::value);
        f.ev("tn_gulp", k as i64, vec![iv(v), fv(t1)]);
    }
    let s = &mut f.brain.tenor[k];
    s.act = Act::Stare { t1 };
    let you = s.looks < LOOKS && t - s.t_look > LOOK_EVERY * beat && s.turn > 1 && !s.gulped;
    let you = you && f.rng.random() < 0.35;
    if you {
        let s = &mut f.brain.tenor[k];
        s.looks += 1;
        s.t_look = t;
    }
    f.ev("tn_stare", k as i64, vec![fv(t1), iv(i64::from(you))]);
}

/// Where the enemy will be `secs` from now, as well as it can tell.
fn guess(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let me = f.balls[k].p;
    if f.balls[o].stun > 0.0 || f.balls[o].held || f.balls[o].hopper {
        return f.balls[o].p;
    }
    inside(
        f,
        geom::add(f.balls[o].p, geom::scale(super::lead(f, me, o, secs), 0.8)),
        radius(f, o),
    )
}

/// Whether nothing can touch fighter `o` just now.
fn gone_from(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held || b.shadow > 0.0 || b.smashed > 0.0 || b.swan.is_some() || b.dive.is_some() || crate::fight::rewinding(f, o)
}

/// The blow it can wind up for now, and the beat it lands on.
fn strike(f: &mut Fight, k: usize, n0: i64) {
    let Some(loot) = f.brain.tenor[k].loot else {
        f.brain.tenor[k].act = Act::Free;
        return;
    };
    let (t, beat, x) = (f.t, f.rules.beat, now(f));
    let gulped = f.brain.tenor[k].gulped;
    let mut how = match loot {
        Loot::Half => How::Bar,
        _ if gulped => How::Hiccup,
        Loot::Number(v) if v >= HEAVY => How::Spin,
        _ => How::Slap,
    };
    let least = if how == How::Bar {
        f.brain.tenor[k].n_blow + BAR_EVERY
    } else {
        n0 + 1
    };
    let n = (x + WIND[how.code() as usize]).floor() as i64;
    let left = n as f64 - x;
    if n < least || left < 0.4 || left > WIND[how.code() as usize] {
        return;
    }
    let t1 = when(f, n as f64);
    let me = f.balls[k].p;
    let aim = guess(f, k, t1 - t);
    let d = geom::norm(geom::sub(aim, me));
    let far = match how {
        How::Bar => REACH_BAR,
        How::Spin => REACH_SPIN,
        How::Hiccup => 4.0,
        _ => REACH,
    };
    // what it runs in the meantime
    let gain = LUNGE * f.rules.v * (t1 - t) * 0.7;
    if gone_from(f, 1 - k) {
        return;
    }
    if d - gain.min((d - 1.5).max(0.0)) > far - 0.15 {
        if how == How::Bar || n < n0 + CHASE || d > THROWN {
            return;
        }
        how = How::Throw;
    }
    // it sends them to the nearer rope, now and then to the other side
    let u = unit(geom::sub(aim, me));
    let w = perp(u);
    let gap = |s: f64| {
        room(
            f,
            geom::add(aim, geom::add(geom::scale(w, 1.2 * s), geom::scale(u, 0.6))),
        )
    };
    let near = if gap(1.0) < gap(-1.0) { 1.0 } else { -1.0 };
    let same = f.brain.tenor[k].side;
    let side = if f.rng.random() < 0.3 { -same } else { near };
    let s = &mut f.brain.tenor[k];
    s.side = side;
    s.act = Act::Wind { how, t0: t, t1, side };
    f.ev(
        "tn_wind",
        k as i64,
        vec![iv(how.code()), fv(t1), fv(side), fv(aim[0]), fv(aim[1])],
    );
    let shape = match how {
        How::Throw | How::Hiccup => tells::Shape::Line {
            p0: me,
            u,
            len: THROWN,
            half: 0.4,
        },
        How::Spin => tells::Shape::Circle { c: me, r: far },
        _ => tells::Shape::Line {
            p0: me,
            u,
            len: far,
            half: 0.9,
        },
    };
    // (it has been staring at them for a beat: what they had to see they have seen)
    if t1 - t > 0.45 * beat {
        tells::publish(f, k, shape, t1);
    }
}

/// The blow lands, or does not.
fn blow(f: &mut Fight, k: usize, how: How, side: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let q = geom::sub(foe, me);
    let (d, u) = (geom::norm(q), unit(q));
    f.brain.tenor[k].n_blow = now(f).round() as i64;
    let Some(loot) = f.brain.tenor[k].loot else {
        f.brain.tenor[k].act = Act::Free;
        return;
    };
    if matches!(how, How::Throw | How::Hiccup) {
        hurl(f, k, loot);
        return;
    }
    let far = match how {
        How::Bar => REACH_BAR,
        How::Spin => REACH_SPIN,
        _ => REACH,
    };
    if d > far && loot != Loot::Half && f.balls[k].boost > UNSTEADY {
        // knocked away in the middle of its swing: it lets fly from where it is
        hurl(f, k, loot);
        return;
    }
    let on = d <= far && !gone_from(f, o);
    let w = geom::scale(perp(u), side);
    let way = unit(geom::add(geom::scale(w, 0.75), geom::scale(u, 0.65)));
    if !on {
        let at = inside(f, geom::add(me, geom::scale(u, d.min(far))), 0.2);
        say_whack(f, k, how, 0, at, loot, side);
        miss(f, k, loot, at);
        return;
    }
    let at = geom::sub(foe, geom::scale(u, radius(f, o)));
    let hurt = pay(f, k, loot, at);
    say_whack(f, k, how, if hurt { 1 } else { 2 }, at, loot, side);
    if hurt {
        let kk = shove(f, loot, how);
        fling(f, o, way, kk);
    }
    let s = &mut f.brain.tenor[k];
    s.misses = 0;
    if loot != Loot::Half {
        s.loot = None;
    }
    s.act = Act::After { t1: t + 0.45 * beat };
    if let Loot::Letter(c) = loot {
        to_heap(f, k, c);
    }
}

/// It throws what it has at where they will be.
fn hurl(f: &mut Fight, k: usize, loot: Loot) {
    let (t, me) = (f.t, f.balls[k].p);
    let d = geom::norm(geom::sub(f.balls[1 - k].p, me));
    let to = guess(f, k, (d - 0.8).max(0.0) / THROW);
    let way = unit(geom::sub(to, me));
    let far = geom::norm(geom::sub(to, me)) + 1.2;
    let from = geom::add(me, geom::scale(way, 0.9));
    let to = inside(f, geom::add(me, geom::scale(way, far)), 0.2);
    let t1 = t + geom::norm(geom::sub(to, from)) / THROW;
    let s = &mut f.brain.tenor[k];
    s.loot = None;
    s.gulped = false;
    s.act = Act::Fly {
        what: loot,
        from,
        to,
        t0: t,
        t1,
    };
    f.ev(
        "tn_fly",
        k as i64,
        vec![
            iv(loot.what()),
            iv(loot.value()),
            fv(from[0]),
            fv(from[1]),
            fv(to[0]),
            fv(to[1]),
            fv(t1),
        ],
    );
}

fn say_whack(f: &mut Fight, k: usize, how: How, hit: i64, at: V2, loot: Loot, side: f64) {
    f.ev(
        "tn_whack",
        k as i64,
        vec![
            iv(how.code()),
            iv(hit),
            fv(at[0]),
            fv(at[1]),
            iv(loot.what()),
            iv(loot.value()),
            fv(side),
        ],
    );
}

/// The enemy pays for what hit them.
fn pay(f: &mut Fight, k: usize, loot: Loot, at: V2) -> bool {
    match loot {
        Loot::Number(v) => exact(f, k, v as f64 / SHOWN, "whack", at, v),
        Loot::Letter(_) => {
            let dmg = dice(f, DMG_LETTER);
            f.damage(k, 1 - k, dmg, "whack", at, 0)
        }
        Loot::Half => {
            let dmg = dice(f, DMG_HALF);
            f.damage(k, 1 - k, dmg, "bar", at, 0)
        }
    }
}

/// How hard a blow throws them.
fn shove(f: &mut Fight, loot: Loot, how: How) -> f64 {
    let k = match loot {
        Loot::Number(v) => 0.35 + 0.012 * v as f64,
        Loot::Letter(_) => 0.7,
        Loot::Half => 0.6,
    };
    (k * f.rng.uniform(0.85, 1.2)).min(1.25) + if how == How::Spin { 0.15 } else { 0.0 }
}

/// A blow that hit nobody: what it swung sticks in the floor, and the second time it breaks there.
fn miss(f: &mut Fight, k: usize, loot: Loot, at: V2) {
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.tenor[k];
    if loot == Loot::Half {
        s.act = Act::After { t1: t + 0.4 * beat };
        return;
    }
    s.misses += 1;
    if s.misses >= 2 {
        s.misses = 0;
        s.loot = None;
        s.act = Act::After { t1: t + 0.6 * beat };
        if let Loot::Letter(c) = loot {
            to_heap(f, k, c);
        }
        return;
    }
    let t1 = t + beat;
    s.act = Act::Stuck { t1 };
    f.ev("tn_stuck", k as i64, vec![fv(at[0]), fv(at[1]), fv(t1)]);
}

/// What it does until its next beat.
fn act(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, x) = (f.t, now(f));
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let due = |t1: f64| t + 1e-9 >= t1;
    match f.brain.tenor[k].act {
        Act::Free => choose(f, k),
        Act::Reach { id, t1, tries } => {
            let Some(l) = f.brain.tenor[k].lying.iter().find(|l| l.id == id).copied() else {
                f.brain.tenor[k].act = Act::Free;
                return;
            };
            if !due(t1) {
                return;
            }
            let had = f.brain.tenor[k].loot.map_or(0, Loot::value);
            if geom::norm(geom::sub(l.at, me)) <= PICK {
                let sum = had + l.value;
                let s = &mut f.brain.tenor[k];
                s.lying.retain(|q| q.id != id);
                s.loot = Some(Loot::Number(sum));
                s.turn += i64::from(had == 0);
                f.ev("tn_snap", k as i64, vec![iv(id), iv(sum)]);
                // a little one: the next one goes on top of it
                let more = f.brain.tenor[k].lying.iter().copied().find(|q| {
                    had == 0
                        && sum < LIGHT
                        && sum + q.value <= MOST
                        && q.lands <= t
                        && geom::norm(geom::sub(q.at, me)) < NEXT
                });
                match more {
                    Some(q) => reach(f, k, q, 0),
                    None => admire(f, k, 0.0),
                }
            } else if had > 0 {
                admire(f, k, 0.0);
            } else if tries + 1 < TRIES {
                reach(f, k, l, tries + 1);
            } else {
                f.ev("tn_break", k as i64, Vec::<Value>::new());
                gone(f, k, id);
                f.brain.tenor[k].act = Act::Free;
            }
        }
        Act::Stalk { n0, what } => {
            // its beak shuts on a beat, on whoever is near enough then
            let n = x.round() as i64;
            if on_beat(f) && n > n0 && geom::norm(geom::sub(foe, me)) <= NIP && !gone_from(f, o) && !stopped(f, o) {
                bite(f, k, what);
            } else if x > (n0 + 2 * CHASE) as f64 {
                // they will not be caught: whatever lies about, then
                let s = &mut f.brain.tenor[k];
                s.turn += 1;
                s.act = Act::Free;
            } else if x > (n0 + 2) as f64
                && matches!(what, Loot::Number(_))
                && f.brain.tenor[k].lying.iter().any(|l| l.lands <= t)
            {
                f.brain.tenor[k].act = Act::Free;
            }
        }
        Act::Bite { t1, what, at, .. } => {
            if gone_from(f, o) || stopped(f, o) {
                halt(f, k);
                return;
            }
            if free(f, o) {
                keep(f, o, at);
            } else {
                // they do not stop for it (a rolling drum, a march): it hangs on and is dragged along
                let u = unit(geom::sub(foe, me));
                f.balls[k].p = inside(f, geom::sub(foe, geom::scale(u, NIP)), radius(f, k));
            }
            if due(t1) {
                pop(f, k, what);
            }
        }
        Act::Down { t1 } => {
            if due(t1) {
                admire(f, k, 0.0);
            }
        }
        Act::Stare { t1 } => {
            if due(t1) {
                f.brain.tenor[k].act = Act::Run { n0: x.round() as i64 };
            }
        }
        Act::Run { n0 } => {
            strike(f, k, n0);
            // nobody to hit for a long while: it looks round again (its loot stays)
            if x > (n0 + 12) as f64 {
                f.brain.tenor[k].act = Act::Free;
            }
        }
        Act::Wind { how, t1, side, .. } => {
            if due(t1) {
                blow(f, k, how, side);
            }
        }
        Act::Fly { what, from, to, t0, t1 } => {
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            let p = geom::add(from, geom::scale(geom::sub(to, from), u));
            let q = geom::sub(foe, p);
            let way = unit(geom::sub(to, from));
            if geom::norm(q) < radius(f, o) + 0.3 && !gone_from(f, o) {
                let at = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
                let hurt = pay(f, k, what, at);
                say_whack(f, k, How::Throw, if hurt { 1 } else { 2 }, at, what, 0.0);
                if hurt {
                    let kk = shove(f, what, How::Throw);
                    fling(f, o, way, kk);
                }
                spent(f, k, what);
            } else if due(t1) {
                say_whack(f, k, How::Throw, 0, to, what, 0.0);
                spent(f, k, what);
            }
        }
        Act::Stuck { t1 } => {
            if due(t1) {
                f.brain.tenor[k].act = Act::Run { n0: x.round() as i64 };
            }
        }
        Act::After { t1 } => {
            if due(t1) {
                f.brain.tenor[k].act = Act::Free;
            }
        }
    }
}

/// What it threw is used up.
fn spent(f: &mut Fight, k: usize, what: Loot) {
    f.brain.tenor[k].act = Act::After {
        t1: f.t + 0.3 * f.rules.beat,
    };
    if let Loot::Letter(c) = what {
        to_heap(f, k, c);
    }
}

/// Its beak shuts on the enemy's rim.
fn bite(f: &mut Fight, k: usize, what: Loot) {
    let o = 1 - k;
    let (t, at) = (f.t, f.balls[o].p);
    let t1 = when(f, next(f, 0.6) as f64);
    f.brain.tenor[k].act = Act::Bite { t0: t, t1, what, at };
    let text = match what {
        Loot::Letter(_) => what.text(),
        _ => String::new(),
    };
    f.ev("tn_bite", k as i64, vec![fv(t1), iv(what.what()), sv(&text)]);
}

/// POP: it is out, and both fall back.
fn pop(f: &mut Fight, k: usize, what: Loot) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let u = unit(geom::sub(foe, me));
    let at = geom::sub(foe, geom::scale(u, radius(f, o)));
    let was = f.balls[o].hp;
    let dmg = dice(f, DMG_POP);
    let hurt = f.damage(k, o, dmg, "pop", at, 0);
    if !hurt {
        halt(f, k);
        return;
    }
    let cost = (((was - f.balls[o].hp) * SHOWN).round() as i64).max(1);
    let s = &mut f.brain.tenor[k];
    s.turn += 1;
    let got = match what {
        Loot::Letter(_) if !s.left.is_empty() => {
            s.name = s.left.remove(0);
            what
        }
        _ => Loot::Number(cost),
    };
    s.loot = Some(got);
    let name = s.name.clone();
    f.ev(
        "tn_pop",
        k as i64,
        vec![iv(got.what()), sv(&got.text()), sv(&name), fv(at[0]), fv(at[1])],
    );
    fling(f, o, u, 0.6);
    // and it falls back too
    f.balls[k].v = geom::scale(u, -f.rules.v);
    f.balls[k].boost = f.balls[k].boost.max(0.5);
    let s = &mut f.brain.tenor[k];
    s.boost = f.balls[k].boost;
    s.act = Act::Down { t1: t + 0.45 * beat };
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    ready(f, k);
    if !stopped(f, k) {
        // a rolling drum may press it against the ropes, not through them
        f.balls[k].p = inside(f, f.balls[k].p, radius(f, k));
    }
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * bread::guard(&f.brain.tenor[k]) * mine::guard(&f.brain.tenor[k]);
    losses(f, k);
    let boost = f.balls[k].boost;
    let rose = boost > f.brain.tenor[k].boost + 0.05;
    f.brain.tenor[k].boost = boost;
    if f.winner.is_some() {
        return;
    }
    kids::step(f, k);
    bread::step(f, k);
    mine::step(f, k);
    let s = &f.brain.tenor[k];
    if kids::charges(s) || s.bread.is_some() || s.mine.is_some() {
        return;
    }
    if matches!(f.brain.tenor[k].act, Act::Bite { .. }) && !stopped(f, k) {
        // its beak is shut on them: no knock takes it off
        f.balls[k].boost = 0.0;
    }
    // really thrown: now and then it drops the number it carries
    let boost = f.balls[k].boost;
    if rose && boost > THROWN_OFF && !matches!(f.brain.tenor[k].act, Act::Wind { .. } | Act::Fly { .. }) {
        let (t, last) = (f.t, f.brain.tenor[k].t_drop);
        if let Some(Loot::Number(v)) = f.brain.tenor[k].loot
            && !f.brain.tenor[k].gulped
            && t - last > DROP_EVERY * f.rules.beat
        {
            halt(f, k);
            f.brain.tenor[k].t_drop = t;
            f.brain.tenor[k].loot = None;
            lose_at(f, k, v);
        }
    }
    if stopped(f, k) {
        // a pull or a blow ends when something takes hold of it; for the rest it has a little patience
        let since = *f.brain.tenor[k].stopped.get_or_insert(f.t);
        let act = f.brain.tenor[k].act;
        if matches!(act, Act::Bite { .. } | Act::Wind { .. })
            || !matches!(act, Act::Fly { .. } | Act::Free) && f.t > since + PATIENCE * f.rules.beat
        {
            halt(f, k);
        }
        if !matches!(act, Act::Fly { .. }) {
            return;
        }
    } else {
        f.brain.tenor[k].stopped = None;
    }
    // what it has begun it goes on with, dazed or sliding: it even stares while it slides. It begins nothing dazed
    let begins = matches!(f.brain.tenor[k].act, Act::Free | Act::Run { .. } | Act::Stalk { .. });
    if begins && stunned(f, k) {
        return;
    }
    let a = ang(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    f.balls[k].th = a;
    act(f, k);
}

/// Goes to `to`, at `pace`, and stands there.
pub(super) fn go(v: &View, to: V2, pace: f64) -> Want {
    let gap = geom::sub([clamp(to[0], -v.lim, v.lim), clamp(to[1], -v.lim, v.lim)], v.me);
    let d = geom::norm(gap);
    Want {
        dir: if d > 0.04 { unit(gap) } else { v.u },
        pace: if d > 0.04 { pace.min(d / 0.10) } else { 0.0 },
        turn: 1440.0,
        accel: 40.0,
        ropes: true,
    }
}

/// What it wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.tenor[k];
    if let Some(w) = mine::want(s, v) {
        return Some(w);
    }
    if let Some(w) = bread::want(s, v) {
        return Some(w);
    }
    if kids::charges(s) {
        return Some(go(v, v.me, 0.0));
    }
    let to_foe = |near: f64, pace: f64| {
        let ahead = geom::add(v.foe, geom::scale(v.foe_v, 0.18));
        let to = geom::sub(ahead, geom::scale(v.u, near));
        if v.dist < near + 0.1 {
            // near enough: it keeps its eyes on them and gives a little ground
            go(v, geom::add(v.me, geom::scale(v.u, (v.dist - near).min(0.0))), 0.8)
        } else {
            go(v, to, pace)
        }
    };
    Some(match s.act {
        Act::Free | Act::After { .. } => {
            // round them, a little way off
            let rad = clamp((v.dist - 2.2) / 0.8, -1.0, 1.0);
            Want {
                dir: unit(geom::add(geom::scale(v.u, rad), geom::scale(v.tg, 0.7))),
                pace: 0.8,
                turn: 720.0,
                accel: 14.0,
                ropes: true,
            }
        }
        Act::Reach { id, .. } => match s.lying.iter().find(|l| l.id == id) {
            Some(l) => {
                let way = unit(geom::sub(v.me, l.at));
                let near = geom::norm(geom::sub(v.me, l.at)) < 0.8 * PICK;
                if near {
                    go(v, v.me, 0.0)
                } else {
                    go(v, geom::add(l.at, geom::scale(way, 0.75)), SCUTTLE)
                }
            }
            None => go(v, v.me, 0.0),
        },
        Act::Stalk { .. } => to_foe(1.45, RUN),
        Act::Bite { at, .. } => {
            // it leans back and pulls
            let back = geom::sub(at, geom::scale(v.u, NIP));
            go(v, back, 0.5)
        }
        Act::Run { .. } => to_foe(if s.half { 2.4 } else { 1.7 }, RUN),
        Act::Wind { how, .. } => match how {
            How::Throw | How::Hiccup => go(v, v.me, 0.0),
            How::Bar => to_foe(2.4, LUNGE),
            How::Spin => to_foe(1.7, 0.8 * LUNGE),
            How::Slap => to_foe(1.6, LUNGE),
        },
        Act::Down { .. } | Act::Stare { .. } | Act::Fly { .. } | Act::Stuck { .. } => go(v, v.me, 0.0),
    })
}
