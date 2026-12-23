//! LEFTY LOOSEY, the plumber's standard attack: a job is a phrase of the tune. Its jaws rattle open (beat 0), CLANK shut on
//! the enemy (1), CREAK (2), CREAK (3), all gleams (3½), POP (4). The enemy is the nut: it stays where it is, turns, and
//! comes up on a thread, and the plumber walks the handle round it.
//!
//! What goes wrong is drawn from a deck ([`Card`]): the first job is straight, then the deck is shuffled by the fight's own
//! dice, and no failure comes back before the deck is empty. PLUG IT needs a leak in line
//! behind the enemy. When the enemy cannot be held (it is in the air, on feet of its own that nothing plucks, in
//! somebody's grip) the job is the floor under where it is heading. When the jaws miss, they bite the floor and the
//! plumber rides its own jet, and jumps off it at the enemy.
//!
//! Events (all of fighter `k`): `cf_job` (which [`Card`], when the jaws shut); `cf_clank` (1 on the enemy, 0 on the
//! floor; where x, y; the card); `cf_creak` (which, 1 out or -1 in, x, y); `cf_done` (x, y): it is
//! proud of that; `cf_oops` (x, y): it sees what it has done; `cf_pop` (the leak, x, y, how high, the card, 1 if the enemy is on it); `cf_none` (x, y): nothing happens;
//! `cf_tap` (the leak): it shuts the tap; `cf_splat` (x, y); `cf_line` (the leak, when the blow falls): PLUG IT;
//! `cf_clang` (1 on its way to the leak, 0 not; x, y; the way x, y); `cf_cork` (the leak, x, y); `cf_ride` (x, y, until
//! when); `cf_leap` (from x, y, to x, y, when it lands); `cf_stomp` (x, y, 1 if it hit); `cf_poke` (0 jab or 1 yank,
//! when, x, y); `cf_drop` (x, y): the jaws let go.
//!
//! Hits: `clank`, `pop`, `clang`, `floor`, `jab`, `yank`, `splat`, `stomp`; on itself `own_jet`.

use super::{
    Does, FAR, HOLD, HURRY, Is, NEAR, STROLL, aloft, ang, between, carry, dirv, dist, drop_foe, fv, go, guess,
    hindered, inside, iv, jaws, leaks, now, phrase, point, rolled, seize, smooth, takeable, throw, when, width,
};
use crate::brain::{clamp, tells, unit};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};

/// What a job turns out to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Card {
    #[default]
    Straight = 0,
    /// Nothing on 4; the stub shoots the enemy in the back on 6.
    Late = 1,
    /// Down into the floor first; POP on 6, twice as high.
    OtherWay = 2,
    /// The tap is shut on 5: the enemy hangs in the air, and falls.
    TapShut = 3,
    /// The water comes up under the plumber.
    WrongHole = 4,
    /// The enemy is putted into a leak.
    Plug = 5,
    /// The floor under where the enemy is heading.
    Floor = 6,
    /// The jaws missed: it rides its own jet.
    Ride = 7,
}

/// The creaks of a job: on which beat, out (1) or in (-1).
const OUT: [(f64, f64); 2] = [(2.0, 1.0), (3.0, 1.0)];
const AROUND: [(f64, f64); 6] = [(2.0, -1.0), (3.0, -1.0), (4.0, 1.0), (4.5, 1.0), (5.0, 1.0), (5.5, 1.0)];
/// How far one creak turns the wrench (radians) and lifts the enemy, and how long it takes (beats).
const TURN: f64 = 0.54;
pub const LIFT: f64 = 0.3;
const JERK: f64 = 0.26;
/// The jaws take the enemy if it is within this of the way they point (radians) and this much further out than they reach.
const WIDE: f64 = 0.55;
const SLACK: f64 = 0.3;
/// This near, it need not point at the enemy: it swings round.
const CLOSE: f64 = 1.9;
/// The beat of the job on which it stops leading the enemy, and how fast it still bends after it (a share a second).
const LOCK: f64 = 0.55;
const CHASE: f64 = 5.0;
/// The most it runs to a job (units a second).
const RUN: f64 = 6.0;
/// The columns: how high a plain one is, how much each leak adds, the highest.
const HIGH: f64 = 2.7;
const MORE: f64 = 0.35;
const TOP: f64 = 5.2;
/// Beats the enemy goes up on it before it is thrown, the speed it is thrown at, and how different two throws are.
const RISE: f64 = 0.34;
const FLING: f64 = 8.2;
const POWER: [f64; 2] = [0.82, 1.2];
const WILD: f64 = 0.35;
/// PLUG IT: how old a leak must be (beats), how near and how far from the enemy, how far off the line it may be.
const OLD: f64 = 3.0;
const PUTT: [f64; 2] = [0.9, 3.6];
const OFF: f64 = 0.9;
const SUNK: f64 = 0.36;
/// The poke: how near for the handle, how far for the jaws, how far into a corner; how far it pulls.
const JAB: f64 = 2.0;
const HOOK: f64 = 3.0;
const CORNER: f64 = 1.55;
/// How far beside the enemy the floor may burst and still throw it.
const UNDER: f64 = 0.75;
const PULL: f64 = 2.3;

const DMG_CLANK: f64 = 1.5 * super::TUNE;
const DMG_POP: f64 = 5.4 * super::TUNE;
const DMG_OTHER: f64 = 7.4 * super::TUNE;
const DMG_CLANG: f64 = 2.0 * super::TUNE;
const DMG_PLUG: f64 = 4.8 * super::TUNE;
const DMG_LEAK: f64 = 0.8 * super::TUNE;
const DMG_FLOOR: f64 = 3.0 * super::TUNE;
const DMG_SPLAT: f64 = 3.4 * super::TUNE;
const DMG_STOMP: f64 = 2.8 * super::TUNE;
const DMG_JAB: f64 = 1.6 * super::TUNE;
/// What its own water does to it.
const DMG_OWN: f64 = 0.9;

/// A job under way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Job {
    card: Card,
    /// The beat it started on, and how far it has got.
    x0: f64,
    stage: i64,
    /// What it works on; where that was when it was taken.
    at: V2,
    from: V2,
    /// Which way round it turns; where it stands round it at the CLANK, and how far off.
    dir: f64,
    phi: f64,
    off: f64,
    /// The leak: PLUG IT's, or the one it made.
    leak: i64,
    /// Whether the enemy is in its hands.
    caught: bool,
    creaks: usize,
    /// Off a jet: how high it is, where it jumps to.
    high: f64,
    to: V2,
}

/// A poke between two jobs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Poke {
    yank: bool,
    x: f64,
    hit: bool,
    from: V2,
    to: V2,
}

/// The standard attack's part of the fighter's memory.
#[derive(Clone, Debug, Default)]
pub(super) struct Jobs {
    job: Option<Job>,
    /// How many so far; since the last PLUG IT; whether OTHER WAY has been, and whether the last job hurt it.
    done: i64,
    since: i64,
    other: bool,
    hurt: bool,
    deck: Vec<Card>,
    poke: Option<Poke>,
    /// It could not start on its beat, and starts as soon as it can.
    owed: bool,
    /// The last phrase it was asked for a job in.
    phrase: i64,
    /// How many of each, for the tests.
    pub(super) dealt: [i64; 8],
}

impl Jobs {
    /// Whether one is under way.
    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Whether it has something in its jaws, or sits on its jet.
    pub(super) fn grips(&self) -> bool {
        self.job.is_some_and(|j| j.stage > 0)
    }
}

/// Fighter `k`'s job as it is now.
fn job(f: &Fight, k: usize) -> Option<Job> {
    f.brain.cfagott[k].jobs.job
}

fn put(f: &mut Fight, k: usize, j: Job) {
    f.brain.cfagott[k].jobs.job = Some(j);
}

fn over(f: &mut Fight, k: usize) {
    let s = &mut f.brain.cfagott[k];
    s.jobs.job = None;
    s.does = Does::Walks;
    s.up = 0.0;
    f.balls[k].air = false;
}

/// The job is done, it thinks, and shows it. It never says a word (Aedan: no fighter "speaks" during its moves).
fn proud(f: &mut Fight, k: usize, at: V2) {
    f.ev("cf_done", k as i64, vec![fv(at[0]), fv(at[1])]);
}

/// It sees what it has done.
fn oops(f: &mut Fight, k: usize, at: V2) {
    f.ev("cf_oops", k as i64, vec![fv(at[0]), fv(at[1])]);
}

/// The next card: the first job is straight, so that everybody has seen how it goes, then the deck. A card that does not
/// fit now stays in the deck, and the one under it comes.
fn deal(f: &mut Fight, k: usize) -> Card {
    if f.brain.cfagott[k].jobs.done == 0 {
        return Card::Straight;
    }
    if f.brain.cfagott[k].jobs.deck.is_empty() {
        let cards = [
            Card::Straight,
            Card::Late,
            Card::OtherWay,
            Card::TapShut,
            Card::WrongHole,
        ];
        let order = f.rng.permutation(cards.len());
        f.brain.cfagott[k].jobs.deck = order.into_iter().map(|i| cards[i]).collect();
    }
    let leaks = f.brain.cfagott[k].leaks.count();
    let j = &mut f.brain.cfagott[k].jobs;
    let fits = |c: &Card| match c {
        Card::OtherWay => !j.other,
        Card::WrongHole => !j.hurt && leaks >= 2,
        _ => true,
    };
    match j.deck.iter().rposition(fits) {
        Some(i) => j.deck.remove(i),
        None => {
            j.deck.clear();
            Card::Straight
        }
    }
}

/// The leak PLUG IT can putt the enemy into, if one lies right: old enough, neither too near nor too far, and there is
/// room for the plumber behind the enemy.
fn lined_up(f: &Fight, k: usize) -> Option<i64> {
    let o = 1 - k;
    let x = now(f, k);
    let foe = guess(f, o, f.rules.beat);
    let me = f.balls[k].p;
    f.brain.cfagott[k]
        .leaks
        .all
        .iter()
        .filter(|l| x - l.born >= OLD)
        .filter_map(|l| {
            let d = dist(l.at, foe);
            if !(PUTT[0]..=PUTT[1]).contains(&d) {
                return None;
            }
            let spot = behind(f, foe, l.at);
            let wants = geom::add(foe, geom::scale(unit(geom::sub(foe, l.at)), HOLD - 0.35));
            let short = dist(spot, wants);
            let way = dist(spot, me);
            // it must get round there in one beat
            (short < 0.7 && way < RUN * f.rules.beat).then_some((l.id, way + 2.0 * short))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Where it stands to putt an enemy at `foe` toward `leak`.
fn behind(f: &Fight, foe: V2, leak: V2) -> V2 {
    let u = unit(geom::sub(foe, leak));
    inside(f, geom::add(foe, geom::scale(u, HOLD - 0.35)), 0.65)
}

/// Where it stands for a job on `at`: as near to where it is as there is room.
fn stand(f: &Fight, k: usize, at: V2, off: f64) -> V2 {
    let me = f.balls[k].p;
    let a = ang(geom::sub(me, at));
    let mut best = (f64::MAX, me);
    for i in -6..=6 {
        let q = geom::add(at, geom::scale(dirv(a + 0.4 * f64::from(i)), off));
        let p = inside(f, q, radius(f, k) + 0.03);
        let score = dist(p, me) + 3.0 * dist(p, q) + 0.05 * f64::from(i).abs();
        if score < best.0 {
            best = (score, p);
        }
    }
    best.1
}

/// The fighter's beat: a job starts on the phrase's first beat, a poke comes on its sixth.
pub(super) fn beat(f: &mut Fight, k: usize, kb: i64) {
    let at = kb - f.brain.cfagott[k].from;
    let (phrase, n) = (at.div_euclid(super::PHRASE), at.rem_euclid(super::PHRASE));
    // (nobody is asked on a beat it is knocked about on: a BARITONE HORN's crashes fall on the first one every time)
    let fresh = f.brain.cfagott[k].jobs.phrase != phrase + 1;
    f.brain.cfagott[k].jobs.phrase = phrase + 1;
    if at < 0 || f.winner.is_some() || job(f, k).is_some() {
        return;
    }
    let able = !hindered(f, k) && !stunned(f, k) && f.balls[k].boost <= super::KNOCKED;
    if n == 0 || fresh {
        f.brain.cfagott[k].jobs.owed = n > 0 || !able;
    }
    let owed = f.brain.cfagott[k].jobs.owed && n <= 3;
    if (n == 0 || owed) && able {
        if (n == 0 || n == 2 && f.brain.cfagott[k].missed) && super::due(f, k) {
            // a special starts on this very beat instead; if it is kept from it after all, the job comes a beat later
            f.brain.cfagott[k].missed = true;
            f.brain.cfagott[k].jobs.owed = true;
            return;
        }
        f.brain.cfagott[k].jobs.owed = false;
        start(f, k, kb);
        return;
    }
    if n == 5 && able {
        plan_poke(f, k, kb);
    }
}

/// Beat `kb` goes by while a special of its own runs: that phrase's job is not owed.
pub(super) fn sit_out(f: &mut Fight, k: usize, kb: i64) {
    f.brain.cfagott[k].jobs.phrase = (kb - f.brain.cfagott[k].from).div_euclid(super::PHRASE) + 1;
}

/// A job begins on beat `kb`.
fn start(f: &mut Fight, k: usize, kb: i64) {
    let o = 1 - k;
    let free = takeable(f, o) && !aloft(f, k);
    let ripe = {
        let j = &f.brain.cfagott[k].jobs;
        j.done >= 2 && j.since >= 2
    };
    let leak = if free && ripe { lined_up(f, k) } else { None };
    let card = if !free {
        Card::Floor
    } else if leak.is_some() {
        Card::Plug
    } else {
        deal(f, k)
    };
    let dir = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let at = f.balls[o].p;
    let jobs = &mut f.brain.cfagott[k].jobs;
    jobs.done += 1;
    jobs.since = if card == Card::Plug { 0 } else { jobs.since + 1 };
    jobs.dealt[card as usize] += 1;
    jobs.poke = None;
    put(
        f,
        k,
        Job {
            card,
            x0: kb as f64,
            at,
            dir,
            leak: leak.unwrap_or(-1),
            ..Job::default()
        },
    );
    let t1 = when(f, k, kb as f64 + 1.0);
    f.ev("cf_job", k as i64, vec![iv(card as i64), fv(t1)]);
    if let Some(id) = leak {
        f.ev("cf_line", k as i64, vec![iv(id), fv(t1)]);
    }
}

/// A special takes over: whatever it was doing stops.
pub(super) fn give_way(f: &mut Fight, k: usize) {
    drop(f, k);
    f.brain.cfagott[k].jobs.poke = None;
}

/// Its job breaks off: the jaws let go, and there is a leak all the same.
pub(super) fn drop(f: &mut Fight, k: usize) {
    f.brain.cfagott[k].jobs.poke = None;
    let Some(j) = job(f, k) else {
        return;
    };
    if j.stage > 0 {
        let at = if j.caught { j.at } else { f.balls[k].p };
        f.ev("cf_drop", k as i64, vec![fv(at[0]), fv(at[1])]);
        if j.caught {
            drop_foe(f, k);
            if j.card != Card::Plug && j.leak < 0 {
                leaks::open(f, k, j.at);
            }
        }
    }
    over(f, k);
}

/// The fighter's step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(j) = job(f, k) else {
        if f.brain.cfagott[k].jobs.poke.is_some() {
            poke(f, k, dt);
        } else {
            loiter(f, k, dt);
        }
        return;
    };
    let s = now(f, k) - j.x0;
    match j.card {
        Card::Plug => plug(f, k, j, s, dt),
        Card::Floor => floor(f, k, j, s, dt),
        Card::Ride => ride(f, k, j, s, dt),
        _ if j.stage == 0 => aim(f, k, j, s, dt),
        _ => turn(f, k, j, s, dt),
    }
}

/// Beat 0 to 1: the jaws rattle open and look for the enemy.
fn aim(f: &mut Fight, k: usize, mut j: Job, s: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let left = (1.0 - s) * beat;
    let was = s - dt / beat;
    if s > 1.12 {
        // something had hold of it when the jaws should have shut: the job waits for the next beat
        j.x0 += (s - 0.2).ceil();
        put(f, k, j);
        return;
    }
    if left > 1e-6 {
        let to = guess(f, o, left);
        j.at = if s < LOCK {
            to
        } else {
            between(j.at, to, (CHASE * dt).min(1.0))
        };
        if was < 0.4 && s >= 0.4 {
            let t1 = when(f, k, j.x0 + 1.0);
            tells::publish(f, k, tells::Shape::Circle { c: j.at, r: 0.5 }, t1);
        }
        put(f, k, j);
        let spot = stand(f, k, j.at, HOLD);
        let speed = clamp(1.25 * dist(spot, f.balls[k].p) / left.max(0.05), HURRY, RUN);
        go(f, k, spot, speed, dt);
        reach(f, k, j.at, 0.3, dt);
        f.brain.cfagott[k].does = Does::Opens;
        return;
    }
    bite(f, k, j);
}

/// Holds the jaws `more` wider than the enemy out to `at`.
fn reach(f: &mut Fight, k: usize, at: V2, more: f64, dt: f64) {
    let q = geom::sub(at, f.balls[k].p);
    point(f, k, ang(q), 13.0, dt);
    let (w, d) = (width(f, k), clamp(geom::norm(q), NEAR, FAR));
    jaws(f, k, w + more, d, dt);
}

/// CLANK.
fn bite(f: &mut Fight, k: usize, mut j: Job) {
    let o = 1 - k;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let q = geom::sub(foe, me);
    let d = geom::norm(q);
    let off = geom::wrap(ang(q) - f.brain.cfagott[k].th);
    // (one that has run past it at the last moment gets the wrench swung round after it)
    let there = d < FAR + SLACK && (off.abs() < WIDE || d < CLOSE) && !aloft(f, k);
    let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
    let free = takeable(f, o);
    let hit = there && f.damage(k, o, DMG_CLANK, "clank", edge, 0);
    if hit {
        // it braces itself: what knocked it before no longer moves it
        f.balls[k].boost = 0.0;
        f.brain.cfagott[k].boost = 0.0;
        f.brain.cfagott[k].th = ang(q);
    }
    if hit && !free {
        // this one sits tight (it is anchored, or on something that rolls): then it is the floor under it
        j.card = Card::Floor;
        j.stage = 1;
        j.at = inside(f, foe, 0.5);
        j.phi = ang(geom::scale(q, -1.0));
        j.off = d;
        put(f, k, j);
        f.ev(
            "cf_clank",
            k as i64,
            vec![iv(1), fv(foe[0]), fv(foe[1]), iv(Card::Floor as i64)],
        );
        return;
    }
    if hit {
        j.stage = 1;
        j.caught = true;
        j.at = inside(f, foe, radius(f, o) + 0.02);
        j.from = foe;
        j.phi = ang(geom::scale(q, -1.0));
        j.off = d;
        // round the side on which there is room
        let room = |dir: f64| {
            let p = geom::add(j.at, geom::scale(dirv(j.phi + 2.0 * TURN * dir), HOLD));
            dist(p, inside(f, p, radius(f, k)))
        };
        if room(j.dir) > room(-j.dir) + 0.1 {
            j.dir = -j.dir;
        }
        seize(f, o);
        let s = &mut f.brain.cfagott[k];
        s.foe_is = Is::Held;
        s.foe_turn = 0.0;
        s.flight = None;
        s.does = Does::Holds;
        s.jaw = 2.0 * f.balls[o].rad.unwrap_or(f.rules.r);
        put(f, k, j);
        f.ev(
            "cf_clank",
            k as i64,
            vec![iv(1), fv(foe[0]), fv(foe[1]), iv(j.card as i64)],
        );
        return;
    }
    // the floor it is, and then its own jet
    let th = f.brain.cfagott[k].th;
    let out = f.brain.cfagott[k].out;
    j.at = inside(f, geom::add(me, geom::scale(dirv(th), out)), 0.4);
    j.stage = 1;
    let jobs = &mut f.brain.cfagott[k].jobs;
    // (the card goes back to the deck)
    if j.card != Card::Straight {
        jobs.deck.push(j.card);
    }
    jobs.dealt[Card::Ride as usize] += 1;
    f.ev(
        "cf_clank",
        k as i64,
        vec![iv(0), fv(j.at[0]), fv(j.at[1]), iv(Card::Ride as i64)],
    );
    j.card = Card::Ride;
    put(f, k, j);
}

/// How far the creaks have turned it by beat `s` (in creaks, out is plus), and how far it has come up.
fn wound(list: &[(f64, f64)], s: f64) -> (f64, f64) {
    list.iter().fold((0.0, 0.0), |(turn, up), &(at, way)| {
        let u = smooth((s - at) / JERK);
        (turn + way * u, up + way * LIFT * u)
    })
}

/// The plumber's place round what it holds, `turns` creaks on; it points the wrench there.
fn walk_round(f: &mut Fight, k: usize, j: &Job, turns: f64, s: f64) {
    let off = j.off + (HOLD - j.off) * smooth((s - 1.0) / 0.4);
    let p = geom::add(j.at, geom::scale(dirv(j.phi + j.dir * TURN * turns), off));
    let p = inside(f, p, radius(f, k) + 0.01);
    // (it leans into it, it does not jump)
    let me = f.balls[k].p;
    let step = geom::sub(p, me);
    let far = geom::norm(step);
    let most = 14.0 * f.rules.dt;
    f.balls[k].p = if far > most {
        geom::add(me, geom::scale(step, most / far))
    } else {
        p
    };
    let q = geom::sub(j.at, f.balls[k].p);
    let st = &mut f.brain.cfagott[k];
    st.th = ang(q);
    st.out = geom::norm(q);
}

/// How high a column is now.
fn column(f: &Fight, k: usize, twice: bool) -> f64 {
    let n = f.brain.cfagott[k].leaks.count() as f64;
    let h = HIGH + MORE * n;
    (if twice { 1.7 * h } else { h }).min(TOP)
}

/// The way to throw the enemy from `at`: where there is room, over the leaks if it can be, never into the plumber, and
/// never twice the same.
fn way_out(f: &mut Fight, k: usize, at: V2) -> V2 {
    let a0 = f.rng.uniform(0.0, std::f64::consts::TAU);
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, 1 - k);
    let mut best = (f64::MIN, dirv(a0));
    for i in 0..16 {
        let a = a0 + f64::from(i) * std::f64::consts::TAU / 16.0;
        let u = dirv(a);
        // how far the rope is that way
        let far = (0..2)
            .map(|c| {
                if u[c].abs() < 1e-6 {
                    f64::MAX
                } else {
                    (lim * u[c].signum() - at[c]) / u[c]
                }
            })
            .fold(f64::MAX, f64::min);
        let end = geom::add(at, geom::scale(u, far.min(3.6)));
        let over = f.brain.cfagott[k]
            .leaks
            .all
            .iter()
            .filter(|l| {
                let p = geom::seg_pt(l.at, at, end);
                dist(p, l.at) < 0.45 && dist(l.at, at) > 0.8
            })
            .count();
        let hits_me = dist(geom::seg_pt(me, at, end), me) < 1.2;
        let score = clamp(far, 0.0, 2.6) + 0.9 * (over.min(2) as f64) - if hits_me { 3.0 } else { 0.0 }
            + f.rng.uniform(0.0, 1.4);
        if score > best.0 {
            best = (score, u);
        }
    }
    dirv(ang(best.1) + f.rng.uniform(-WILD, WILD))
}

/// Beat 1 on, with the enemy in the jaws.
#[allow(clippy::too_many_lines)]
fn turn(f: &mut Fight, k: usize, mut j: Job, s: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let list: &[(f64, f64)] = if j.card == Card::OtherWay { &AROUND } else { &OUT };
    let pop = if j.card == Card::OtherWay { 6.0 } else { 4.0 };
    if j.stage < 3 {
        if !f.balls[o].held || f.balls[o].grabbed || f.balls[o].smashed > 0.0 {
            // something else has taken it out of the jaws
            f.brain.cfagott[k].foe_is = Is::Free;
            f.brain.cfagott[k].flight = None;
            j.caught = false;
            put(f, k, j);
            drop(f, k);
            return;
        }
        while j.creaks < list.len() && s >= list[j.creaks].0 - 1e-6 {
            let way = list[j.creaks].1;
            f.ev(
                "cf_creak",
                k as i64,
                vec![iv(j.creaks as i64), iv(way as i64), fv(j.at[0]), fv(j.at[1])],
            );
            j.creaks += 1;
        }
        let (turns, up) = wound(list, s);
        walk_round(f, k, &j, turns, s);
        // a hair of trembling between two creaks
        let e = smooth((s - 1.0) / 0.25);
        carry(f, o, between(j.from, j.at, e), false);
        let st = &mut f.brain.cfagott[k];
        st.foe_up = up;
        st.foe_turn = j.dir * turns * std::f64::consts::FRAC_PI_2;
        st.does = Does::Holds;
        let w = width(f, k);
        let out = f.brain.cfagott[k].out;
        jaws(f, k, w, out, dt);
        if j.stage == 1 && s >= pop - 0.5 {
            j.stage = 2;
            proud(f, k, j.at);
        }
        if j.card == Card::OtherWay && j.leak == -1 && s >= 3.5 {
            // (once)
            j.leak = -2;
            oops(f, k, j.at);
        }
        put(f, k, j);
        if s >= pop - 1e-6 {
            burst(f, k, j, s);
        }
        return;
    }
    // it has burst
    f.brain.cfagott[k].does = Does::Shrugs;
    let (w, me) = (width(f, k), f.balls[k].p);
    jaws(f, k, w + 0.35, NEAR + 0.2, dt);
    match j.card {
        Card::TapShut => {
            let z0 = 2.0 * LIFT;
            if s < 5.5 {
                // up it goes, and there it stays
                let up = z0 + (j.high - z0) * smooth((s - pop) / RISE);
                let bob = 0.08 * bf_core::dmath::sin((s - pop) * 9.0) * f64::from(s < 5.0);
                carry(f, o, j.at, true);
                f.brain.cfagott[k].foe_up = up + bob;
                if s >= 4.72 {
                    // it reaches for the tap
                    let u = unit(geom::sub(me, j.at));
                    go(f, k, geom::add(j.at, geom::scale(u, HOLD)), HURRY, dt);
                    f.brain.cfagott[k].does = Does::Swings;
                }
                if j.stage == 3 && s >= 5.0 {
                    j.stage = 4;
                    put(f, k, j);
                    f.ev("cf_tap", k as i64, vec![iv(j.leak)]);
                }
                return;
            }
            let u = clamp((s - 5.5) / 0.32, 0.0, 1.0);
            carry(f, o, j.at, true);
            let st = &mut f.brain.cfagott[k];
            st.foe_up = j.high * (1.0 - u * u);
            st.foe_is = Is::Falls;
            if u >= 1.0 {
                let dmg = rolled(f, DMG_SPLAT);
                f.ev("cf_splat", k as i64, vec![fv(j.at[0]), fv(j.at[1])]);
                f.damage(k, o, dmg, "splat", j.at, 0);
                let way = way_out(f, k, j.at);
                f.brain.cfagott[k].foe_up = 0.0;
                throw(f, k, way, 4.6, 0.0, 0.5, 0.5, j.leak, false);
                over(f, k);
            }
        }
        Card::WrongHole => {
            // up on its own water, and off it
            let u = (s - pop) / 1.5;
            if u < 1.0 {
                f.balls[k].air = true;
                f.brain.cfagott[k].does = Does::Rides;
                f.brain.cfagott[k].up = if u < 0.72 {
                    j.high * smooth(u / 0.2)
                } else {
                    j.high * (1.0 - (u - 0.72) / 0.28).max(0.0)
                };
                let e = smooth((u - 0.72) / 0.28);
                f.balls[k].p = between(j.from, j.to, e);
                if j.stage == 3 && s >= pop + 0.75 {
                    j.stage = 4;
                    put(f, k, j);
                    oops(f, k, j.from);
                }
            } else {
                f.balls[k].p = j.to;
                over(f, k);
            }
        }
        Card::Late => {
            // it has done its work, and goes
            f.brain.cfagott[k].does = if s < 5.0 { Does::Shrugs } else { Does::Walks };
            if s >= 4.6 {
                let u = unit(geom::sub(me, j.at));
                go(f, k, geom::add(j.at, geom::scale(u, 3.0)), STROLL, dt);
            }
            if s >= 6.4 {
                over(f, k);
            }
        }
        _ => {
            let up = (s - pop) / RISE;
            if j.stage == 3 {
                if up < 1.0 {
                    carry(f, o, j.at, true);
                    let z0 = 2.0 * LIFT;
                    f.brain.cfagott[k].foe_up = z0 + (j.high - z0) * smooth(up);
                    return;
                }
                j.stage = 4;
                put(f, k, j);
                let way = way_out(f, k, j.at);
                let v = FLING * f.rng.uniform(POWER[0], POWER[1]);
                throw(f, k, way, v, j.high, 0.0, 0.85, j.leak, true);
                return;
            }
            if s >= pop + 0.9 || beat <= 0.0 {
                over(f, k);
            }
        }
    }
}

/// POP, or whatever comes instead.
fn burst(f: &mut Fight, k: usize, mut j: Job, s: f64) {
    let o = 1 - k;
    let own = j.card == Card::WrongHole;
    f.brain.cfagott[k].jobs.hurt = own;
    j.stage = 3;
    if j.card == Card::Late {
        f.ev("cf_none", k as i64, vec![fv(j.at[0]), fv(j.at[1])]);
        drop_foe(f, k);
        j.caught = false;
        j.leak = leaks::open(f, k, j.at);
        leaks::late(f, k, j.leak, j.x0 + 6.0);
        put(f, k, j);
        return;
    }
    if own {
        let me = f.balls[k].p;
        drop_foe(f, k);
        j.caught = false;
        j.from = me;
        j.high = column(f, k, false);
        j.leak = leaks::open(f, k, me);
        // off it on the side away from the enemy, where there is room
        let to = geom::scale(unit(geom::sub(geom::scale(me, 0.4), j.at)), 1.3);
        j.to = inside(f, geom::add(me, to), radius(f, k) + 0.05);
        put(f, k, j);
        pop(f, k, j, me, false);
        f.damage(o, k, DMG_OWN, "own_jet", me, 0);
        return;
    }
    let twice = j.card == Card::OtherWay;
    if twice {
        f.brain.cfagott[k].jobs.other = true;
    }
    j.high = column(f, k, twice);
    j.leak = leaks::open(f, k, j.at);
    put(f, k, j);
    f.brain.cfagott[k].foe_is = Is::Up;
    pop(f, k, j, j.at, true);
    let dmg = rolled(f, if twice { DMG_OTHER } else { DMG_POP });
    f.damage(k, o, dmg, "pop", j.at, j.card as i64);
    // (the blow's own knock waits until it is up there)
    carry(f, o, j.at, true);
    f.balls[o].boost = 0.0;
    let _ = s;
}

fn pop(f: &mut Fight, k: usize, j: Job, at: V2, rides: bool) {
    f.ev(
        "cf_pop",
        k as i64,
        vec![
            iv(j.leak),
            fv(at[0]),
            fv(at[1]),
            fv(j.high),
            iv(j.card as i64),
            iv(i64::from(rides)),
        ],
    );
}

/// The jaws have bitten the floor: a beat of nothing, the water comes up under it, and on beat 4 it jumps off at the enemy.
fn ride(f: &mut Fight, k: usize, mut j: Job, s: f64, dt: f64) {
    let o = 1 - k;
    let me = f.balls[k].p;
    if s < 2.0 {
        f.brain.cfagott[k].does = Does::Holds;
        jaws(f, k, 0.35, HOLD, dt);
        let to = geom::sub(j.at, me);
        point(f, k, ang(to), 8.0, dt);
        return;
    }
    if j.stage == 1 {
        j.stage = 2;
        j.high = 1.7;
        j.from = me;
        j.leak = leaks::open(f, k, me);
        f.brain.cfagott[k].jobs.hurt = true;
        put(f, k, j);
        pop(f, k, j, me, false);
        let t = when(f, k, j.x0 + 4.0);
        f.ev("cf_ride", k as i64, vec![fv(me[0]), fv(me[1]), fv(t)]);
        f.damage(o, k, DMG_OWN, "own_jet", me, 0);
        return;
    }
    f.balls[k].air = true;
    if s < 4.0 {
        let u = smooth((s - 2.0) / 0.3);
        f.balls[k].p = j.from;
        let st = &mut f.brain.cfagott[k];
        st.does = Does::Rides;
        st.up = j.high * u + 0.12 * bf_core::dmath::sin(s * 11.0) * u;
        let q = geom::sub(f.balls[o].p, me);
        point(f, k, ang(q), 6.0, dt);
        return;
    }
    let (from, to) = (4.0, 5.0);
    if j.stage == 2 {
        j.stage = 3;
        let foe = guess(f, o, (to - from) * f.rules.beat);
        // as far as it can jump
        let q = geom::sub(foe, me);
        let far = geom::norm(q).min(3.8);
        j.to = inside(f, geom::add(me, geom::scale(unit(q), far)), radius(f, k) + 0.03);
        put(f, k, j);
        let t1 = when(f, k, j.x0 + to);
        f.ev(
            "cf_leap",
            k as i64,
            vec![fv(me[0]), fv(me[1]), fv(j.to[0]), fv(j.to[1]), fv(t1)],
        );
        tells::publish(f, k, tells::Shape::Circle { c: j.to, r: 0.8 }, t1);
    }
    let u = clamp((s - from) / (to - from), 0.0, 1.0);
    f.balls[k].p = between(j.from, j.to, u);
    let st = &mut f.brain.cfagott[k];
    st.does = Does::Leaps;
    st.up = j.high * (1.0 - u * u) + 4.0 * 0.7 * u * (1.0 - u);
    if u < 1.0 {
        return;
    }
    f.balls[k].air = false;
    let q = geom::sub(f.balls[o].p, j.to);
    let near = geom::norm(q) < radius(f, k) + radius(f, o) + 0.35 && !f.balls[o].held && !aloft(f, k);
    let dmg = rolled(f, DMG_STOMP);
    let hit = near && f.damage(k, o, dmg, "stomp", j.to, 0);
    f.ev("cf_stomp", k as i64, vec![fv(j.to[0]), fv(j.to[1]), iv(i64::from(hit))]);
    if hit {
        f.knock(o, if geom::norm(q) > 0.05 { q } else { super::X }, 1.0);
    }
    over(f, k);
}

/// The enemy cannot be held: the floor in front of it is unscrewed instead.
fn floor(f: &mut Fight, k: usize, mut j: Job, s: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    if s < 1.0 {
        let to = guess(f, o, 1.2 * beat);
        j.at = inside(f, to, 0.9);
        put(f, k, j);
        let spot = stand(f, k, j.at, HOLD);
        go(f, k, spot, HURRY + 1.2, dt);
        reach(f, k, j.at, -0.5, dt);
        f.brain.cfagott[k].does = Does::Opens;
        return;
    }
    if j.stage == 0 {
        j.stage = 1;
        let me = f.balls[k].p;
        let q = geom::sub(j.at, me);
        j.at = inside(
            f,
            geom::add(me, geom::scale(unit(q), clamp(geom::norm(q), NEAR, FAR))),
            0.5,
        );
        let q = geom::sub(me, j.at);
        j.phi = ang(q);
        j.off = geom::norm(q);
        put(f, k, j);
        f.ev(
            "cf_clank",
            k as i64,
            vec![iv(0), fv(j.at[0]), fv(j.at[1]), iv(Card::Floor as i64)],
        );
    }
    if j.stage < 3 {
        while j.creaks < OUT.len() && s >= OUT[j.creaks].0 - 1e-6 {
            f.ev(
                "cf_creak",
                k as i64,
                vec![iv(j.creaks as i64), iv(1), fv(j.at[0]), fv(j.at[1])],
            );
            j.creaks += 1;
        }
        let (turns, _) = wound(&OUT, s);
        walk_round(f, k, &j, turns, s);
        let st = &mut f.brain.cfagott[k];
        st.does = Does::Holds;
        let out = st.out;
        jaws(f, k, 0.5, out, dt);
        if j.stage == 1 && s >= 3.5 {
            j.stage = 2;
            proud(f, k, j.at);
            let t1 = when(f, k, j.x0 + 4.0);
            tells::publish(f, k, tells::Shape::Circle { c: j.at, r: 0.9 }, t1);
        }
        put(f, k, j);
        if s < 4.0 - 1e-6 {
            return;
        }
        j.stage = 3;
        j.high = column(f, k, false);
        let foe = f.balls[o].p;
        let near = dist(foe, j.at) < radius(f, o) + UNDER && !f.balls[o].held;
        j.leak = leaks::open(f, k, j.at);
        put(f, k, j);
        pop(f, k, j, j.at, false);
        let dmg = rolled(f, DMG_FLOOR);
        if near && f.damage(k, o, dmg, "floor", foe, 0) {
            let way = way_out(f, k, foe);
            if takeable(f, o) {
                super::pluck(f, o);
                throw(f, k, way, 0.8 * FLING, 0.0, 1.6, 0.9, j.leak, true);
            } else {
                f.knock(o, way, 1.0);
            }
        }
        return;
    }
    f.brain.cfagott[k].does = Does::Shrugs;
    if s >= 5.0 {
        over(f, k);
    }
}

/// PLUG IT: the wrench putts the enemy into a leak.
fn plug(f: &mut Fight, k: usize, mut j: Job, s: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let leak = f.brain.cfagott[k].leaks.get(j.leak);
    if j.stage == 0 {
        let Some(l) = leak else {
            // the leak has gone: a plain job after all
            j.card = Card::Straight;
            put(f, k, j);
            return;
        };
        let left = (1.0 - s) * beat;
        let to = guess(f, o, left);
        j.at = to;
        if left > 1e-6 {
            put(f, k, j);
            let spot = behind(f, to, l.at);
            let speed = clamp(1.3 * dist(spot, f.balls[k].p) / left.max(0.05), HURRY, RUN);
            go(f, k, spot, speed, dt);
            reach(f, k, to, -0.7, dt);
            f.brain.cfagott[k].does = if s < 0.86 { Does::Winds } else { Does::Swings };
            return;
        }
        let me = f.balls[k].p;
        let foe = f.balls[o].p;
        let q = geom::sub(foe, me);
        let near = geom::norm(q) < FAR + SLACK && takeable(f, o) && !aloft(f, k);
        let line = geom::sub(l.at, foe);
        let off = geom::wrap(ang(line) - ang(q)).abs();
        let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
        let dmg = rolled(f, DMG_CLANG);
        let hit = near && f.damage(k, o, dmg, "clang", edge, 0);
        let good = hit && off < OFF;
        let way = unit(if good { line } else { q });
        f.ev(
            "cf_clang",
            k as i64,
            vec![
                iv(i64::from(hit) + i64::from(good)),
                fv(edge[0]),
                fv(edge[1]),
                fv(way[0]),
                fv(way[1]),
            ],
        );
        if !good {
            if hit {
                super::pluck(f, o);
                throw(f, k, way, FLING, 0.0, 0.4, 0.7, -1, true);
            }
            j.stage = 5;
            put(f, k, j);
            return;
        }
        j.stage = 1;
        j.caught = true;
        j.from = foe;
        j.at = l.at;
        seize(f, o);
        f.brain.cfagott[k].foe_is = Is::Held;
        f.brain.cfagott[k].foe_turn = 0.0;
        f.brain.cfagott[k].flight = None;
        put(f, k, j);
        return;
    }
    let st = &mut f.brain.cfagott[k];
    st.does = if s < 1.4 { Does::Swings } else { Does::Shrugs };
    if j.stage == 5 {
        if s >= 2.0 {
            over(f, k);
        }
        return;
    }
    if j.stage <= 3 && (!f.balls[o].held || f.balls[o].grabbed || f.balls[o].smashed > 0.0) {
        f.brain.cfagott[k].foe_is = Is::Free;
        j.caught = false;
        put(f, k, j);
        drop(f, k);
        return;
    }
    // it slides, fast and then slower, and in it goes
    let u = clamp((s - 1.0) / 0.75, 0.0, 1.0);
    let e = 1.0 - (1.0 - u) * (1.0 - u);
    match j.stage {
        1 => {
            carry(f, o, between(j.from, j.at, e), true);
            f.brain.cfagott[k].foe_turn += dt / beat * 7.0 * (1.0 - u);
            if u >= 1.0 {
                j.stage = 2;
                put(f, k, j);
                f.brain.cfagott[k].foe_is = Is::Corks;
                f.brain.cfagott[k].foe_turn = 0.0;
                f.ev("cf_cork", k as i64, vec![iv(j.leak), fv(j.at[0]), fv(j.at[1])]);
                leaks::hush(f, k, j.x0 + 4.0);
            }
        }
        2 | 3 => {
            // the enemy may go on hitting from down there
            carry(f, o, j.at, false);
            let tremble = 0.05 * smooth((s - 3.0) / 1.0) * bf_core::dmath::sin(s * 60.0);
            f.brain.cfagott[k].foe_up = -SUNK * smooth((s - 1.75) / 0.12) + tremble;
            if j.stage == 2 && s >= 2.6 {
                j.stage = 3;
                put(f, k, j);
                proud(f, k, j.at);
            }
            if s < 4.0 - 1e-6 {
                return;
            }
            j.stage = 4;
            let more = f.brain.cfagott[k].leaks.count().saturating_sub(1) as f64;
            j.high = (column(f, k, false) + 0.5).min(TOP);
            put(f, k, j);
            pop(f, k, j, j.at, true);
            f.brain.cfagott[k].foe_is = Is::Up;
            let dmg = rolled(f, DMG_PLUG + DMG_LEAK * more);
            f.damage(k, o, dmg, "pop", j.at, Card::Plug as i64);
            carry(f, o, j.at, true);
            f.balls[o].boost = 0.0;
        }
        4 => {
            let up = (s - 4.0) / RISE;
            if up < 1.0 {
                carry(f, o, j.at, true);
                f.brain.cfagott[k].foe_up = -SUNK + (j.high + SUNK) * smooth(up);
                return;
            }
            j.stage = 6;
            put(f, k, j);
            let way = way_out(f, k, j.at);
            let v = 1.1 * FLING * f.rng.uniform(POWER[0], POWER[1]);
            throw(f, k, way, v, j.high, 0.0, 0.9, j.leak, true);
        }
        _ => {
            if s >= 5.0 {
                over(f, k);
            }
        }
    }
}

/// Between two jobs: on beat 5 it decides whether to poke on beat 6.
fn plan_poke(f: &mut Fight, k: usize, kb: i64) {
    let o = 1 - k;
    if !takeable(f, o) || aloft(f, k) {
        return;
    }
    let (me, foe) = (f.balls[k].p, guess(f, o, f.rules.beat));
    let d = dist(me, foe);
    let cornered = foe[0].abs() > CORNER && foe[1].abs() > CORNER;
    let yank = cornered && d < HOOK;
    if !yank && d > JAB || cornered && !yank {
        return;
    }
    let x = kb as f64 + 1.0;
    f.brain.cfagott[k].jobs.poke = Some(Poke {
        yank,
        x,
        hit: false,
        from: foe,
        to: foe,
    });
}

/// The poke: the handle jabs, or the jaws hook the enemy out of its corner.
fn poke(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(mut p) = f.brain.cfagott[k].jobs.poke else {
        return;
    };
    let s = now(f, k) - p.x;
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    let q = geom::sub(foe, me);
    f.brain.cfagott[k].does = if p.yank { Does::Yanks } else { Does::Jabs };
    if s < 0.0 {
        point(f, k, ang(q), 12.0, dt);
        let w = if p.yank { width(f, k) + 0.3 } else { 0.4 };
        let out = if p.yank {
            clamp(geom::norm(q), NEAR, FAR)
        } else {
            NEAR - 0.35
        };
        jaws(f, k, w, out, dt);
        if p.yank && geom::norm(q) > HOLD {
            go(f, k, foe, STROLL, dt);
        }
        return;
    }
    if !p.hit {
        p.hit = true;
        let far = if p.yank { FAR + SLACK } else { JAB + 0.35 };
        let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
        let on = geom::norm(q) < far && takeable(f, o) && !aloft(f, k);
        let kind = if p.yank { "yank" } else { "jab" };
        let hit = on && f.damage(k, o, DMG_JAB, kind, edge, 0);
        f.ev(
            "cf_poke",
            k as i64,
            vec![iv(i64::from(p.yank)), iv(i64::from(hit)), fv(edge[0]), fv(edge[1])],
        );
        if hit && p.yank {
            seize(f, o);
            p.from = foe;
            let mid = unit(geom::scale(foe, -1.0));
            p.to = inside(f, geom::add(foe, geom::scale(mid, PULL)), radius(f, o));
            f.brain.cfagott[k].foe_is = Is::Held;
        } else if hit {
            f.knock(o, q, 0.75);
        }
        if !hit {
            p.yank = false;
        }
        f.brain.cfagott[k].jobs.poke = Some(p);
    }
    if p.yank {
        if !f.balls[o].held || f.balls[o].grabbed {
            f.brain.cfagott[k].foe_is = Is::Free;
            f.brain.cfagott[k].jobs.poke = None;
            return;
        }
        let u = clamp(s / 0.45, 0.0, 1.0);
        carry(f, o, between(p.from, p.to, smooth(u)), true);
        let q = geom::sub(f.balls[o].p, f.balls[k].p);
        point(f, k, ang(q), 20.0, dt);
        let w = width(f, k);
        jaws(f, k, w, clamp(geom::norm(q), NEAR, FAR), dt);
        if u < 1.0 {
            return;
        }
        let way = geom::sub(p.to, p.from);
        super::release(f, o, way, 1.3 * f.rules.v);
        f.brain.cfagott[k].foe_is = Is::Free;
    } else if s < 0.4 {
        // the handle is out, and comes back
        let out = NEAR + 0.9 * (1.0 - smooth(s / 0.4));
        f.brain.cfagott[k].out = out;
        return;
    }
    f.brain.cfagott[k].jobs.poke = None;
    f.brain.cfagott[k].does = Does::Walks;
}

/// Between two jobs it works its way round to where the next leak lies right behind the enemy, and taps the floor when
/// it is there.
fn loiter(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let n = phrase(f, k);
    let x = now(f, k);
    let from = f.brain.cfagott[k]
        .leaks
        .all
        .iter()
        .filter(|l| x - l.born > 1.0)
        .min_by(|a, b| dist(a.at, foe).total_cmp(&dist(b.at, foe)))
        .map(|l| l.at);
    let side = match from {
        Some(at) if dist(at, foe) > 0.3 => unit(geom::sub(foe, at)),
        _ => unit(geom::sub(me, foe)),
    };
    let far = if n > 6.5 { HOLD } else { 2.5 };
    let spot = inside(f, geom::add(foe, geom::scale(side, far)), 0.7);
    // (behind an enemy at the ropes there is no room: it stays on its own side)
    let spot = if dist(spot, foe) < 1.4 {
        stand(f, k, foe, far)
    } else {
        spot
    };
    let early = x < f.brain.cfagott[k].from as f64;
    let speed = if early { HURRY } else { STROLL };
    let left = go(f, k, spot, speed, dt);
    let st = &mut f.brain.cfagott[k];
    st.does = if left < 0.35 { Does::Taps } else { Does::Walks };
    let q = geom::sub(foe, f.balls[k].p);
    point(f, k, ang(q), 5.0, dt);
    jaws(f, k, 0.5, NEAR, dt);
}
