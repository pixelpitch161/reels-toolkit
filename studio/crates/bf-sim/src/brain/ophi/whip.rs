//! WHIPLASH, its standard attack: a bar of four beats. Its ball slides to the enemy's flank; on the first beat it
//! **rattles**, a quarter of a beat later the aim locks ([`LOCK`]: whoever moves then gets away), on the second the head
//! shoots out and bites, on the third a hump that ran up its body cracks the enemy like the end of a whip, off sideways
//! into the ropes. How far away the enemy is when the aim locks decides how it ends:
//!
//! - **far**: the crack. In a corner, or with no room on either side, back over its own head;
//! - **close** ([`CLOSE`]): the neck goes once round it and rips off: the enemy leaves as a spinning top ([`Top`]);
//! - **missed**: the head flies on into the ropes, and they fire it back at the enemy from behind;
//! - too far: the jaws snap at the air.
//!
//! From [`super::GROWN`] keys on it can crack twice, at most every second bar: into the near rope still in its jaws, then
//! off to the other side. The next bar starts a beat in, without a slide.
//!
//! Events: `op_bar` (the bar's first beat; beats into it that it sets out; from x, y; to x, y; the side it means to throw
//! to, 1 the enemy's left or -1 its right as the snake sees it; what is special about it ([`quirk`]); the rope it means to
//! hit x, y), `op_lock` (when it bites, aim x, y, the ending), `op_bite` (x, y, 1 if it hit, the ending, keys, when it
//! cracks), `op_crack` (x, y, way x, y, when the ropes slam it (0: they do not), how (0 the whip, 1 over its own head, 2
//! the top, 3 and 4 the double's), keys after), `op_spin` (which rope, x, y), `op_miss` (where the head ends up x, y, 1 if
//! that is in the ropes, when it comes back), `op_back` (x, y, 1 if it hit). Hits: `bite`, `crack`, `rip`, `spin`,
//! `double`, `back`, and the ropes' own `rope_slam`.

use bf_core::dmath::PI;

use super::{
    EDGE, GROWN, U, ang, astray, between, boost_for, bv, dirv, dist, flop, footed, free, fv, gain, gone, hit, inside,
    iv, loose, mine, now, on, put_down, reach, smooth, take, throw, to_rope, turned,
};
use crate::brain::{tells, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of a bar: the ball has slid, the aim locks, the bite, the crack; the head is back out of the ropes; the end;
/// and the last beat it can still set out on.
const SLID: f64 = 1.0;
const LOCK: f64 = 1.25;
const BITES: f64 = 2.0;
const CRACKS: f64 = 3.0;
const BACK: f64 = 3.5;
const ENDS: f64 = 4.0;
pub(super) const LATE: f64 = 0.9;
/// From where it means to strike: this far from the enemy, one of so many places round it, no further to slide.
const FLANK: f64 = 2.5;
const PLACES: usize = 16;
const SLIDE: f64 = 2.1;
/// It slides no faster than this (units a second), if something has pushed it off its way.
const FASTEST: f64 = 14.0;
/// Closer than this when the aim locks (between a ball of the usual size and its own), the neck goes round it; further
/// away than this on the bite, it has slipped out.
const CLOSE: f64 = 1.8;
const SLIPS: f64 = 2.6;
/// How far the jaws still snap beyond their reach, and how far they fly on when they miss; how far off their line they
/// catch, and how far past the aim.
const STRETCH: f64 = 0.6;
const FLIES_ON: f64 = 2.5;
const TOUCH: f64 = 0.8;
/// It opens its jaws wider after every miss in a row, so many times.
const WIDER: f64 = 0.2;
const WIDEST: i64 = 3;
const PAST: f64 = 0.4;
/// The aim is where the enemy is; faster than this (units a second) it is led by this much of its way.
const FAST: f64 = 4.0;
const LED: f64 = 0.35;
/// The circle a dodger steps out of.
const TOLD: f64 = 0.35;
/// The angle of a throw off the line from ball to enemy, and the way to the ropes it wants.
const ASIDE: f64 = PI / 3.0;
const ROOM: (f64, f64) = (1.0, 5.6);
/// How near the ropes the enemy must be on one side for the double.
const NEAR: f64 = 2.2;
/// How near its own ball a throw over its head passes.
const PASS: f64 = 1.25;
/// Damage, of 100 HP.
const DMG_BITE: f64 = 2.2;
const DMG_CRACK: f64 = 3.4;
const DMG_RIP: f64 = 2.0;
const DMG_SPIN: f64 = 0.8;
const DMG_BUMP: f64 = 1.0;
const DMG_SLAMMED: f64 = 2.0;
const DMG_FLUNG: f64 = 3.0;
const DMG_BACK: f64 = 1.5;
/// So much on its ball while it has the enemy in its jaws (hit points) shakes that loose, up to this beat.
const SHAKEN: f64 = 6.0;
const SHAKES: f64 = 2.75;
/// How its ball is thrown back: by a crack, by one that did not move the enemy, by a rip.
const RECOIL: f64 = 0.6;
const JOLT: f64 = 1.5;
const DART: f64 = 1.5;
/// How much more a hit on it counts while its head dangles after two misses.
const DANGLES: f64 = 1.5;
/// The top: units a second, how fast its way bends (radians a second), how wild it leaves a rope, for how many beats, and
/// how many ropes hurt it.
const TOP: f64 = 4.5;
const BENDS: f64 = PI / 3.0;
const SKEW: f64 = 0.35;
const SPINS: f64 = 2.0;
const ROPES: i64 = 3;

/// How a strike ends, decided when its aim locks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    Far = 0,
    Close = 1,
    /// Too far: thin air.
    Short = 2,
}

/// How far a bar has come.
#[derive(Clone, Copy, Debug)]
enum Phase {
    /// The strike is still to come.
    Comes,
    /// Its teeth are in the enemy, which was there; for a double, the near rope it goes to, and the way on from there.
    Bites { at: V2, double: Option<(V2, V2)> },
    /// The double's first half is done: the enemy hangs in the near ropes; the way to the other side.
    Hangs { at: V2, on: V2 },
    /// The head is in the ropes, there, and has turned round to here.
    Missed { at: V2, aim: Option<V2> },
    /// It has done what it does; the head dangles (after it missed twice).
    Rests { dangles: bool },
}

/// A bar of it.
#[derive(Clone, Debug)]
pub struct Whip {
    /// The first beat of its bar; where in it it set out.
    pub(super) t0: f64,
    x0: f64,
    from: V2,
    to: V2,
    /// How much of the slide it has done.
    slid: f64,
    side: f64,
    /// Whether the bar before it was a double.
    second: bool,
    aim: Option<(V2, Ending)>,
    phase: Phase,
    /// What its ball has lost since the bite.
    hurt: f64,
}

impl Whip {
    /// Whether its head is home, or on its way home: before the aim locks, and after the crack.
    pub(super) fn rests(&self) -> bool {
        self.aim.is_none() || matches!(self.phase, Phase::Rests { .. })
    }

    /// Its ball is somewhere else now: it goes on from there.
    pub(super) fn moved(&mut self, to: V2) {
        (self.from, self.to) = (to, to);
    }

    /// How much more a hit on it counts on beat `x` of the bar.
    pub(super) fn guard(&self, x: f64) -> f64 {
        match self.phase {
            Phase::Rests { dangles: true } if x < ENDS => DANGLES,
            _ => 1.0,
        }
    }
}

/// The enemy leaves spinning like a top: which way it goes, how that bends, until when; the ropes it has met, and whether
/// it has met the snake's own ball.
#[derive(Clone, Copy, Debug)]
pub struct Top {
    u: V2,
    bend: f64,
    t1: f64,
    ropes: i64,
    bumped: bool,
}

/// Its step: a bar under way, or the next one's start.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut w) = f.brain.ophi[k].whip.take() else {
        begin(f, k, dt);
        return;
    };
    let x = (f.t - w.t0) / f.rules.beat + 1e-9;
    slide(f, k, &mut w, x);
    if w.aim.is_none() && x >= LOCK {
        lock(f, k, &mut w);
    }
    match w.phase {
        Phase::Comes if x >= BITES => strike(f, k, &mut w),
        Phase::Bites { at, double } => hold(f, k, &mut w, x, at, double),
        Phase::Hangs { at, on } => hang(f, k, &mut w, x, at, on),
        Phase::Missed { at, aim } => back(f, k, &mut w, x, at, aim),
        _ => {}
    }
    if f.winner.is_some() || x < ENDS {
        f.brain.ophi[k].whip = Some(w);
    }
}

/// Whether a strike is on its way: once its aim has locked, a daze no longer stops the head.
pub(super) fn strikes(f: &Fight, k: usize) -> bool {
    f.brain.ophi[k].whip.as_ref().is_some_and(|w| w.aim.is_some())
}

/// It is in somebody else's hands, or dazed: its bar breaks off. If the strike was still to come it sets out again on a
/// later beat of the same bar.
pub(super) fn broken(f: &mut Fight, k: usize) {
    let comes = |w: &Whip| matches!(w.phase, Phase::Comes);
    let early = f.brain.ophi[k].whip.as_ref().is_some_and(comes);
    super::stop(f, k);
    let Some(x) = now(f, k) else {
        return;
    };
    let bar = (x / 4.0).floor() as i64;
    let s = &mut f.brain.ophi[k];
    if early {
        s.bar = s.bar.min(bar - 1);
    }
    if early || x.rem_euclid(4.0) < LATE {
        s.missed = Some(bar);
    }
}

/// The next bar's start: a step after its first beat, so that a special that is due on it goes first, or up to [`LATE`]
/// beats late if something kept it; if it kept it for longer, on the beat after that. After a double, a beat in. The bar
/// after the blow it plays dead for is that joke's.
fn begin(f: &mut Fight, k: usize, dt: f64) {
    let beat = f.rules.beat;
    let st = &f.brain.ophi[k];
    let (Some(x), Some(zero)) = (now(f, k), st.zero) else {
        return;
    };
    let bar = (x / 4.0).floor() as i64;
    if !mine(f, k, bar) || st.bar >= bar {
        return;
    }
    let first = 4 * bar;
    let mut n = first + i64::from(st.doubled);
    if st.missed == Some(bar) && x > n as f64 + LATE {
        n = x.floor() as i64;
    }
    let into = x - n as f64;
    if into * beat < 0.5 * dt || into > LATE {
        return;
    }
    let dead = st.dead == super::Dead::Due;
    let s = &mut f.brain.ophi[k];
    s.bar = bar;
    let second = std::mem::take(&mut s.doubled);
    // (on time is on the beat, not the step after it)
    let late = if into * beat < 2.5 * dt { 0.0 } else { into };
    let t = zero + n as f64 * beat;
    if dead {
        flop(f, k, t);
        return;
    }
    let (t0, x0) = if second && n == first + 1 {
        (t - beat, 1.0 + late)
    } else {
        (t, late)
    };
    let w = set_out(f, k, t0, x0, second);
    f.brain.ophi[k].whip = Some(w);
}

/// Sets out, `x0` beats into the bar whose first beat is `t0`; after a double it strikes from where it is (`stays`).
fn set_out(f: &mut Fight, k: usize, t0: f64, x0: f64, stays: bool) -> Whip {
    let from = f.balls[k].p;
    let to = if stays { from } else { flank(f, k, from) };
    let foe = f.balls[1 - k].p;
    let line = ahead(from, to, foe);
    let last = f.brain.ophi[k].side;
    // it throws to the side with room for it, by the dice if both have
    let (left, right) = (fits(f, k, foe, line, 1.0), fits(f, k, foe, line, -1.0));
    let side = match (left, right) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ if f.rng.random() < 0.7 => -last,
        _ => last,
    };
    let way = aside(line, side);
    let rope = geom::add(foe, geom::scale(way, to_rope(f, foe, way, radius(f, 1 - k))));
    let what = quirk(f, k);
    let s = &mut f.brain.ophi[k];
    s.side = side;
    s.bars += 1;
    let data = vec![
        fv(t0),
        fv(x0),
        fv(from[0]),
        fv(from[1]),
        fv(to[0]),
        fv(to[1]),
        iv(side as i64),
        iv(what),
        fv(rope[0]),
        fv(rope[1]),
    ];
    f.ev("op_bar", k as i64, data);
    Whip {
        t0,
        x0,
        from,
        to,
        slid: 0.0,
        side,
        second: stays,
        aim: None,
        phase: Phase::Comes,
        hurt: 0.0,
    }
}

/// What is special about the bar it sets out on now: 0 nothing, 1 it seems to yawn (its third), 2 it bites without looking
/// (the sixth), 3 it licks the glass first (the tenth), 4 it sulks (after a miss), 5 it bows (after three hits in a row),
/// 6 the rattle stops dead (one bar in four).
fn quirk(f: &mut Fight, k: usize) -> i64 {
    let stops = f.rng.random() < 0.25;
    let s = &mut f.brain.ophi[k];
    let sulks = std::mem::take(&mut s.sulks);
    match s.bars + 1 {
        _ if sulks => 4,
        _ if s.streak >= 3 => {
            s.streak = 0;
            5
        }
        3 => 1,
        6 => 2,
        10 => 3,
        _ => 6 * i64::from(stops),
    }
}

/// The line from `ball` to `foe` (from `from`, where the two are in the same place).
fn ahead(from: V2, ball: V2, foe: V2) -> V2 {
    let line = geom::sub(foe, ball);
    let line = if geom::norm(line) > 0.05 {
        line
    } else {
        geom::sub(foe, from)
    };
    if geom::norm(line) > 0.05 { unit(line) } else { U }
}

/// The way of a throw to that side: the enemy's left as the snake sees it (1), or its right (-1).
fn aside(line: V2, side: f64) -> V2 {
    // (the ring is seen from above with its second axis pointing down: left is a turn the other way)
    turned(line, -side * ASIDE)
}

/// Whether there is room for a throw to that side.
fn fits(f: &Fight, k: usize, foe: V2, line: V2, side: f64) -> bool {
    let room = to_rope(f, foe, aside(line, side), radius(f, 1 - k));
    room >= ROOM.0 && room <= ROOM.1
}

/// Where it strikes from: of the places round where the enemy will be, one it can slide to in a beat and from which there
/// is room to throw, rather not to the side it threw to last.
fn flank(f: &mut Fight, k: usize, me: V2) -> V2 {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, k) - EDGE;
    let step = geom::scale(f.brain.ophi[k].foe_v, 0.5 * LOCK * f.rules.beat);
    let foe = inside(f, geom::add(f.balls[o].p, step), radius(f, o));
    let last = f.brain.ophi[k].side;
    let first = f.rng.uniform(0.0, 2.0 * PI);
    let mut spots: Vec<(f64, V2)> = Vec::with_capacity(PLACES);
    for i in 0..PLACES {
        let q = geom::add(
            foe,
            geom::scale(dirv(first + 2.0 * PI * i as f64 / PLACES as f64), FLANK),
        );
        if q[0].abs() > lim || q[1].abs() > lim {
            continue;
        }
        let line = ahead(me, q, foe);
        let sides = [1.0, -1.0].map(|side| fits(f, k, foe, line, side));
        let mut worth = 0.15 + sides.iter().filter(|&&s| s).count() as f64;
        if dist(me, q) > SLIDE {
            worth *= 0.15;
        }
        if sides[0] != sides[1] && sides[usize::from(last < 0.0)] {
            worth *= 0.5;
        }
        spots.push((worth, q));
    }
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    spots.truncate(5);
    let mut dice = f.rng.random() * spots.iter().map(|s| s.0).sum::<f64>();
    let to = spots.iter().find(|s| {
        dice -= s.0;
        dice <= 0.0
    });
    let to = to.map_or(me, |s| s.1);
    // no further than it can slide
    let way = geom::sub(to, me);
    let far = geom::norm(way);
    if far > SLIDE + 0.3 {
        geom::add(me, geom::scale(way, (SLIDE + 0.3) / far))
    } else {
        to
    }
}

/// Its ball slides to its place, there on the first beat: what is left of the way, whatever has pushed it meanwhile.
fn slide(f: &mut Fight, k: usize, w: &mut Whip, x: f64) {
    if w.from == w.to || w.slid >= 1.0 {
        return;
    }
    let there = SLID.max(w.x0 + 0.5);
    let u = smooth((x - w.x0) / (there - w.x0));
    let part = if u >= 1.0 { 1.0 } else { (u - w.slid) / (1.0 - w.slid) };
    w.slid = u;
    let me = f.balls[k].p;
    let step = geom::scale(geom::sub(w.to, me), part);
    let most = FASTEST * f.rules.dt;
    let step = if geom::norm(step) > most {
        geom::scale(unit(step), most)
    } else {
        step
    };
    f.balls[k].p = inside(f, geom::add(me, step), radius(f, k));
}

/// The aim locks: how this strike will end is decided, and a dodger is told.
fn lock(f: &mut Fight, k: usize, w: &mut Whip) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let (me, foe, v) = (f.balls[k].p, f.balls[o].p, f.brain.ophi[k].foe_v);
    let far = dist(me, foe);
    let ending = if far < CLOSE.max(1.2 + radius(f, o)) {
        Ending::Close
    } else if far <= reach(f, k) + STRETCH {
        Ending::Far
    } else {
        Ending::Short
    };
    let secs = (BITES - LOCK) * beat;
    let lead = if geom::norm(v) > FAST {
        geom::scale(v, LED * secs)
    } else {
        [0.0; 2]
    };
    let mut aim = inside(f, geom::add(foe, lead), radius(f, o));
    if ending == Ending::Short {
        aim = geom::add(me, geom::scale(ahead(me, me, aim), reach(f, k)));
    }
    let t_bite = w.t0 + BITES * beat;
    tells::publish(f, k, tells::Shape::Circle { c: aim, r: TOLD }, t_bite);
    f.ev(
        "op_lock",
        k as i64,
        vec![fv(t_bite), fv(aim[0]), fv(aim[1]), iv(ending as i64)],
    );
    w.aim = Some((aim, ending));
}

/// Whether the head, on its way from `me` to `aim`, catches the enemy.
fn catches(f: &Fight, k: usize, me: V2, aim: V2) -> bool {
    let o = 1 - k;
    let past = geom::add(aim, geom::scale(ahead(me, me, aim), PAST));
    let near = geom::seg_pt(f.balls[o].p, me, past);
    let wider = WIDER * f.brain.ophi[k].misses.min(WIDEST) as f64;
    dist(near, f.balls[o].p) <= TOUCH + wider + (radius(f, o) - f.rules.r).max(0.0)
}

/// Tells of a bite.
fn told(f: &mut Fight, k: usize, at: V2, landed: bool, ending: Ending, t_crack: f64) {
    let keys = f.brain.ophi[k].keys;
    let data = vec![
        fv(at[0]),
        fv(at[1]),
        bv(landed),
        iv(ending as i64),
        iv(keys),
        fv(t_crack),
    ];
    f.ev("op_bite", k as i64, data);
}

/// The head shoots out.
fn strike(f: &mut Fight, k: usize, w: &mut Whip) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let (aim, ending) = w.aim.unwrap_or((foe, Ending::Short));
    let t_crack = w.t0 + CRACKS * beat;
    let caught = match ending {
        Ending::Far => catches(f, k, me, aim),
        Ending::Close => dist(me, foe) <= SLIPS,
        Ending::Short => false,
    };
    if !caught || gone(f, o) {
        told(f, k, aim, false, ending, 0.0);
        missed(f, k, w, me, aim, ending);
        return;
    }
    // a shield is hard on the teeth, and nothing more comes of it
    let shielded = f.balls[o].shield > 0.0;
    if !shielded && free(f, o) {
        take(f, k, foe);
    }
    let taken = f.brain.ophi[k].hand.is_some();
    let landed = hit(f, k, DMG_BITE, "bite", foe, !taken);
    told(f, k, foe, landed, ending, if landed { t_crack } else { 0.0 });
    if landed {
        f.brain.ophi[k].misses = 0;
        let double = if taken { double(f, k, w, me, foe) } else { None };
        w.phase = Phase::Bites { at: foe, double };
        f.brain.ophi[k].foe = i64::from(taken);
        return;
    }
    let way = geom::sub(foe, me);
    put_down(f, k, way);
    f.brain.ophi[k].streak = 0;
    w.phase = Phase::Rests { dangles: false };
    f.ev(
        "op_miss",
        k as i64,
        vec![fv(foe[0]), fv(foe[1]), iv(0), fv(w.t0 + ENDS * beat)],
    );
}

/// Nothing was there: the head flies on, into the ropes if they are near enough, or is home again on the next bar.
fn missed(f: &mut Fight, k: usize, w: &mut Whip, me: V2, aim: V2, ending: Ending) {
    let beat = f.rules.beat;
    let s = &mut f.brain.ophi[k];
    s.streak = 0;
    w.phase = Phase::Rests { dangles: false };
    if ending == Ending::Short {
        return;
    }
    s.sulks = true;
    s.misses += 1;
    let line = ahead(me, me, aim);
    let (room, far) = (to_rope(f, me, line, 0.2), reach(f, k) + FLIES_ON);
    let ropes = ending == Ending::Far && room <= far;
    let at = geom::add(me, geom::scale(line, room.min(far)));
    let t_back = w.t0 + if ropes { BACK } else { ENDS } * beat;
    if ropes {
        w.phase = Phase::Missed { at, aim: None };
    }
    f.ev("op_miss", k as i64, vec![fv(at[0]), fv(at[1]), bv(ropes), fv(t_back)]);
}

/// The ropes fire the head back: it has turned round while it was in them, and bites from behind.
fn back(f: &mut Fight, k: usize, w: &mut Whip, x: f64, at: V2, aim: Option<V2>) {
    let foe = f.balls[1 - k].p;
    if aim.is_none() && x >= CRACKS {
        w.phase = Phase::Missed { at, aim: Some(foe) };
    }
    let Some(aim) = aim else {
        return;
    };
    if x < BACK {
        return;
    }
    let landed = !gone(f, 1 - k) && dist(aim, foe) <= TOUCH && hit(f, k, DMG_BACK, "back", foe, true);
    f.ev("op_back", k as i64, vec![fv(aim[0]), fv(aim[1]), bv(landed)]);
    if landed && loose(f, 1 - k) {
        let way = unit(geom::sub(aim, at));
        f.knock(1 - k, way, 0.6);
    }
    w.phase = Phase::Rests { dangles: !landed };
}

/// Whether this bite becomes a double: the rope it goes to first, and the way on from there. From [`GROWN`] keys on, at
/// most every second bar, never when BAD HAIR DAY is due (another special waits a bar for it), and only with ropes near
/// enough on one side.
fn double(f: &Fight, k: usize, w: &Whip, me: V2, foe: V2) -> Option<(V2, V2)> {
    let s = &f.brain.ophi[k];
    // (not when it has held the enemy for long enough already)
    let long = s.held > 0.27 * (f.t - f.rules.t_fight).max(20.0);
    let far = matches!(w.aim, Some((_, Ending::Far)));
    if !far || w.second || s.keys < GROWN || long || on(f, 1 - k) {
        return None;
    }
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp || matches!(s.dead, super::Dead::Due) {
        return None;
    }
    let line = ahead(me, me, foe);
    let r = radius(f, 1 - k);
    let far = reach(f, k) + STRETCH;
    [1.0, -1.0].into_iter().find_map(|side| {
        // straight at the rope beside it
        let way = turned(line, -side * PI / 2.0);
        let room = to_rope(f, foe, way, r);
        let rope = geom::add(foe, geom::scale(way, room));
        let on = unit(geom::sub(foe, geom::add(rope, geom::scale(line, 0.6))));
        let across = to_rope(f, rope, on, r);
        (room <= NEAR && dist(me, rope) <= far && across >= 2.0).then_some((rope, on))
    })
}

/// The enemy in its jaws, from the bite to the crack.
fn hold(f: &mut Fight, k: usize, w: &mut Whip, x: f64, at: V2, double: Option<(V2, V2)>) {
    let o = 1 - k;
    let me = f.balls[k].p;
    w.hurt += f.brain.ophi[k].lost;
    let taken = f.brain.ophi[k].hand.is_some();
    if taken {
        if gone(f, o) {
            // something has taken it out of its jaws
            f.brain.ophi[k].hand = None;
            f.balls[o].held = false;
            open(f, k, w);
            return;
        }
        if w.hurt >= SHAKEN && x < SHAKES {
            open(f, k, w);
            return;
        }
        let u = smooth((x - 2.4) / 0.6);
        take(f, k, double.map_or(at, |(rope, _)| between(at, rope, u)));
        f.brain.ophi[k].foe = 1;
    }
    if x < CRACKS {
        return;
    }
    let foe = f.balls[o].p;
    if !taken && (gone(f, o) || dist(me, foe) > reach(f, k) + 2.0) {
        open(f, k, w);
        return;
    }
    let t3 = w.t0 + CRACKS * f.rules.beat;
    if let Some((rope, on)) = double.filter(|_| taken) {
        hit(f, k, DMG_SLAMMED, "double", rope, false);
        gain(f, k, 1);
        let out = geom::sub(rope, at);
        // (where it already stood at the ropes, straight into them)
        let out = if geom::norm(out) > 0.05 {
            unit(out)
        } else {
            geom::scale(on, -1.0)
        };
        cracked(f, k, foe, out, t3, 3);
        w.phase = Phase::Hangs { at: rope, on };
        return;
    }
    if matches!(w.aim, Some((_, Ending::Close))) {
        rip(f, k, w, t3);
    } else {
        crack(f, k, w, t3, taken);
    }
    let s = &mut f.brain.ophi[k];
    s.streak += 1;
    w.phase = Phase::Rests { dangles: false };
    // its own ball is thrown back a little
    let foe = f.balls[o].p;
    let away = if dist(me, foe) > 0.05 {
        unit(geom::sub(me, foe))
    } else {
        U
    };
    let close = matches!(w.aim, Some((_, Ending::Close)));
    let far = if close {
        DART
    } else if taken {
        RECOIL
    } else {
        JOLT
    };
    recoil(f, k, away, far);
}

/// The jaws open before the crack.
fn open(f: &mut Fight, k: usize, w: &mut Whip) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    put_down(f, k, way);
    f.brain.ophi[k].streak = 0;
    w.phase = Phase::Rests { dangles: false };
    f.ev("op_stop", k as i64, vec![]);
}

/// Its ball slides `far` units along `way`.
fn recoil(f: &mut Fight, k: usize, way: V2, far: f64) {
    let v = f.rules.v;
    let boost = far / (v * f.rules.knock_t);
    let b = &mut f.balls[k];
    b.v = geom::scale(way, v);
    b.boost = b.boost.max(boost);
    f.brain.ophi[k].boost = f.balls[k].boost;
}

/// Tells of a crack.
fn cracked(f: &mut Fight, k: usize, at: V2, way: V2, t_slam: f64, how: i64) {
    let keys = f.brain.ophi[k].keys;
    let data = vec![
        fv(at[0]),
        fv(at[1]),
        fv(way[0]),
        fv(way[1]),
        fv(t_slam),
        iv(how),
        iv(keys),
    ];
    f.ev("op_crack", k as i64, data);
}

/// The whip cracks: the enemy is off sideways, to the side it meant if there is room, or back over the snake's head.
fn crack(f: &mut Fight, k: usize, w: &Whip, t3: f64, taken: bool) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let line = ahead(me, me, foe);
    let sides = [w.side, -w.side];
    let (way, how) = match sides.into_iter().find(|&side| fits(f, k, foe, line, side)) {
        Some(side) => (aside(line, side), 0),
        None => (over(f, k, me, foe, line), 1),
    };
    let way = astray(f, way, 0.08);
    let landed = hit(f, k, DMG_CRACK, "crack", foe, true);
    if landed {
        gain(f, k, 1);
    }
    let slam = if landed { throw(f, k, way, t3) } else { None };
    if !landed && taken {
        put_down(f, k, way);
    }
    cracked(f, k, foe, way, slam.unwrap_or(0.0), how);
}

/// The way back over its own head, past its own ball, the one with more room.
fn over(f: &Fight, k: usize, me: V2, foe: V2, line: V2) -> V2 {
    let far = dist(me, foe).max(PASS);
    let past = bf_core::dmath::asin((PASS / far).min(1.0)) + 0.05;
    let ways = [past, -past].map(|a| turned(line, PI + a));
    let room = ways.map(|w| to_rope(f, foe, w, radius(f, 1 - k)).min(ROOM.1));
    if room[0] >= room[1] { ways[0] } else { ways[1] }
}

/// The neck comes off the enemy like a string off a top.
fn rip(f: &mut Fight, k: usize, w: &Whip, t3: f64) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let out = ahead(w.from, me, foe);
    let way = astray(f, out, 0.7);
    let landed = hit(f, k, DMG_RIP, "rip", foe, true);
    if landed {
        gain(f, k, 1);
    }
    put_down(f, k, way);
    let beat = f.rules.beat;
    if !landed || footed(f, o) || !loose(f, o) {
        let slam = if landed { throw(f, k, way, t3) } else { None };
        cracked(f, k, foe, way, slam.unwrap_or(0.0), 0);
        return;
    }
    let bend = if f.rng.random() < 0.5 { BENDS } else { -BENDS };
    f.brain.ophi[k].top = Some(Top {
        u: way,
        bend,
        t1: t3 + SPINS * beat,
        ropes: 0,
        bumped: false,
    });
    f.brain.ophi[k].fly = None;
    f.brain.pacing.slam_armed[o] = false;
    cracked(f, k, foe, way, 0.0, 2);
}

/// The double's second half: a beat in the near ropes, then off to the other side.
fn hang(f: &mut Fight, k: usize, w: &mut Whip, x: f64, at: V2, on: V2) {
    let o = 1 - k;
    if gone(f, o) || f.brain.ophi[k].hand.is_none() {
        f.brain.ophi[k].hand = None;
        f.balls[o].held = false;
        open(f, k, w);
        return;
    }
    take(f, k, at);
    f.brain.ophi[k].foe = 1;
    if x < ENDS {
        return;
    }
    let me = f.balls[k].p;
    let landed = hit(f, k, DMG_FLUNG, "double", at, true);
    let way = astray(f, on, 0.1);
    let t4 = w.t0 + ENDS * f.rules.beat;
    let slam = throw(f, k, way, t4);
    cracked(f, k, at, way, slam.unwrap_or(0.0), 4);
    let s = &mut f.brain.ophi[k];
    s.streak += i64::from(landed);
    s.doubled = true;
    w.phase = Phase::Rests { dangles: false };
    recoil(f, k, geom::scale(ahead(me, me, at), -1.0), RECOIL);
}

/// The spinning top's step, at the end of the fight's: it cannot steer, but it is on its own.
pub(super) fn spin(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(mut m) = f.brain.ophi[k].top else {
        return;
    };
    if f.t >= m.t1 || f.winner.is_some() || !loose(f, o) || f.balls[o].stun > 0.0 {
        f.brain.ophi[k].top = None;
        f.balls[o].boost = f.balls[o].boost.min(0.4);
        return;
    }
    let (p, v, lim) = (f.balls[o].p, f.balls[o].v, f.rules.a - radius(f, o));
    let met = (0..2).any(|ax| m.u[ax].abs() > 0.02 && v[ax] * m.u[ax] < 0.0 && lim - p[ax].abs() < 0.3);
    if met {
        m.u = off_the_ropes(f, p, unit(v), lim);
        m.ropes += 1;
        if m.ropes <= ROPES {
            f.ev("op_spin", k as i64, vec![iv(m.ropes), fv(p[0]), fv(p[1])]);
            hit(f, k, DMG_SPIN, "spin", p, true);
        }
    } else {
        m.u = turned(m.u, m.bend * dt);
    }
    let me = f.balls[k].p;
    let touch = radius(f, o) + radius(f, k) + 0.08;
    if !m.bumped && !super::stopped(f, k) && dist(me, p) < touch {
        // into its own ball: ten to each, and both are off
        m.bumped = true;
        let away = ahead(me, me, p);
        let mid = between(me, p, 0.5);
        m.u = away;
        hit(f, k, DMG_BUMP, "spin", mid, true);
        f.damage(o, k, DMG_BUMP, "spin", mid, 0);
        recoil(f, k, geom::scale(away, -1.0), RECOIL);
    }
    let (speed, v) = (boost_for(f, o, TOP), f.rules.v);
    f.balls[o].v = geom::scale(m.u, v);
    f.balls[o].boost = speed;
    f.brain.pacing.slam_armed[o] = false;
    f.brain.ophi[k].top = Some(m);
}

/// Off a rope a top goes the way a ball would, a little more or less, and never along it.
fn off_the_ropes(f: &mut Fight, p: V2, v: V2, lim: f64) -> V2 {
    let mut u = turned(v, f.rng.uniform(-SKEW, SKEW));
    for ax in 0..2 {
        if lim - p[ax].abs() < 0.3 && u[ax] * p[ax] > -0.2 * p[ax].abs() {
            u[ax] = -0.35_f64.copysign(p[ax]);
        }
    }
    dirv(ang(u))
}
