//! SMASH HIT, the ACOUSTIC's standard attack from its second form on: the next guitar comes down over the enemy, who wears it.
//!
//! Beats, from the one the guitar comes out on: 1 its shadow lies on the floor, 2 the spot is announced (the enemy may
//! step out of it: the shadow follows only as far as its leash), 2.75 it locks, 3 SMASH, on a bar's first or third
//! beat. From the SMASH ([`Worn`]): 0.5 something falls out, 2 and 2.5 he strums it, 3 he goes for the neck, 3.5 he
//! slings it round, 4.25 he lets go, 5 the ropes. A guitar he wants to look at first ($9,000, MUSEUM) takes two
//! beats longer to go up.

use bf_core::dmath::{self, PI, TAU};

use super::super::Want;
use super::super::blocks::{self, View};
use super::super::tells::{self, Shape};
use super::{
    ang, bv, carry_me, daze, dirv, due, foe_lost, free, fv, go, inside, iv, lerp, lim_of, on_beat, release, seized,
    set_down, slam, smooth, special, strike, sway, take, to_rope, too_long_held,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The guitars, by their price tags.
pub const TWENTY: i64 = 0;
pub const NINETY_NINE: i64 = 1;
pub const GOLD: i64 = 2;
pub const NOT_MINE: i64 = 3;
pub const MUSEUM: i64 = 4;
pub const TOY: i64 = 5;
/// In which order they come out, and in which once every one has been out.
const FIRST: [i64; 6] = [TWENTY, NINETY_NINE, GOLD, NOT_MINE, MUSEUM, TOY];
const AGAIN: [i64; 4] = [NINETY_NINE, NOT_MINE, MUSEUM, GOLD];

/// What falls out of them.
pub const NOTHING: i64 = -1;
pub const BUNNY: i64 = 0;
pub const KEYS: i64 = 1;
pub const SOCK: i64 = 2;
pub const GNOME: i64 = 3;
pub const TOASTER: i64 = 4;
pub const SANDWICH: i64 = 5;
pub const GLASSES: i64 = 6;
pub const PLANT: i64 = 7;

/// Beats before the SMASH: the shadow, the spot is announced, it locks.
pub const SHADOW: f64 = 2.0;
pub const ANNOUNCE: f64 = 1.0;
pub const LOCK: f64 = 0.25;
/// From the guitar coming out to the SMASH, and for one he looks at first.
pub const UP: f64 = 3.0;
pub const UP_LONG: f64 = 5.0;
/// Beats from a miss to the next swing.
const RETRY: f64 = 2.0;
/// Beats from the SMASH.
pub const DROP: f64 = 0.5;
pub const STRUMS: [f64; 2] = [2.0, 2.5];
/// The enemy begins to tell him while it wears the guitar: he strums earlier. With his pick he strums four times.
pub const STRUMS_TOLD: [f64; 2] = [1.0, 1.5];
pub const STRUMS_FOUND: [f64; 4] = [1.0, 1.5, 2.0, 2.5];
pub const SAY: f64 = 2.0;
pub const GRAB: f64 = 3.0;
pub const SLING: f64 = 3.5;
pub const LET_GO: f64 = 4.25;
pub const SLAM: f64 = 5.0;
/// A toy on the head ends it earlier.
const TOY_REST: f64 = 3.0;

/// How near the shadow's middle the enemy's must be.
const HIT_R: f64 = 0.85;
/// How far the shadow follows from where it was announced, how fast, and how far the blow is off at most.
const LEASH: f64 = 1.0;
const LEASH_AGAIN: f64 = 1.6;
const FOLLOW: f64 = 7.0;
const OFF: f64 = 0.5;
/// Further than this from the spot he throws the guitar.
const LOB: f64 = 2.9;
/// Where he stands for the blow, from the spot; where he holds the neck, from the enemy.
pub const STAND: f64 = 2.0;
/// The least circle he slings on (they must not touch).
const TIGHT: f64 = 1.3;
/// How fast the neck comes round behind the enemy that wears it (radians a second).
const TRAIL: f64 = 4.2;

const DMG_SMASH: f64 = 5.0;
const DMG_STRUM: f64 = 1.0;
const DMG_STRUM_FOUND: f64 = 0.8;
const DMG_SLING: f64 = 2.5;
const DMG_SHAKEN: f64 = 1.0;
const DMG_TOY: f64 = 0.3;
const DMG_SOCK: f64 = 0.1;

/// A guitar on its way up and down.
#[derive(Clone, Copy, Debug)]
struct Swing {
    t_hit: f64,
    /// The middle of its shadow, and where it was announced.
    spot: V2,
    said: Option<V2>,
    lob: bool,
    /// Locked: where he leaps from and where he stands.
    leap: Option<(V2, V2)>,
}

/// A guitar the enemy wears.
#[derive(Clone, Copy, Debug)]
struct Worn {
    t: f64,
    neck: f64,
    strums: usize,
    dropped: bool,
    /// The enemy points at the pick in this one; it has.
    tells: bool,
    told: bool,
    /// He goes for its neck, from there.
    from: Option<V2>,
}

/// Round he goes.
#[derive(Clone, Copy, Debug)]
struct Sling {
    t: f64,
    from: V2,
    mid: V2,
    a0: f64,
    a1: f64,
    r0: f64,
    r1: f64,
    /// Let go there, along `u`, to the ropes at `to`.
    u: V2,
    to: V2,
}

#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    Swing(Swing),
    Worn(Worn),
    Sling(Sling),
    /// The enemy flies: until when, from where, to where, along what.
    Fly {
        t0: f64,
        t1: f64,
        from: V2,
        to: V2,
        u: V2,
    },
}

/// What he remembers of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Smash {
    mode: Mode,
    /// Guitars taken so far, smashes that hit, the one in his hands, misses running with it.
    n: i64,
    hits: i64,
    tag: i64,
    misses: i64,
    /// When he may take the next one, and since when a special has kept him from it.
    t_free: f64,
    waits: Option<f64>,
    /// He has seen himself in the gold; the enemy has begun to tell him.
    mirror: bool,
    told: bool,
    /// The rope the last one flew into.
    rope: Option<usize>,
    neck: f64,
}

impl Smash {
    pub(super) fn idle(&self) -> bool {
        matches!(self.mode, Mode::Stroll)
    }

    pub(super) fn code(&self) -> i64 {
        match &self.mode {
            Mode::Stroll => 0,
            Mode::Swing(_) => 1,
            Mode::Worn(w) => {
                if w.from.is_some() {
                    3
                } else {
                    2
                }
            }
            Mode::Sling(_) => 4,
            Mode::Fly { .. } => 5,
        }
    }

    /// Where the raised guitar's shadow is.
    pub(super) fn spot(&self) -> V2 {
        match &self.mode {
            Mode::Swing(s) => s.spot,
            _ => [0.0, 0.0],
        }
    }

    /// Which way the neck of the guitar the enemy wears points, from the enemy.
    pub(super) fn neck(&self) -> f64 {
        self.neck
    }

    /// Whether nothing of the kind that needs his head still is going on.
    pub(super) fn can_lose_pick(&self) -> bool {
        match &self.mode {
            Mode::Stroll => true,
            Mode::Swing(s) => s.leap.is_none(),
            Mode::Worn(w) => w.from.is_none() && !w.tells,
            _ => false,
        }
    }

    /// The neck over the floor, from where it leaves the body to its head, while the enemy at `foe` wears the guitar.
    pub(super) fn neck_line(&self, foe: V2) -> Option<(V2, V2)> {
        let Mode::Worn(w) = &self.mode else { return None };
        let d = dirv(w.neck);
        (self.tag != TOY).then(|| (geom::add(foe, geom::scale(d, 1.5)), geom::add(foe, geom::scale(d, 3.0))))
    }

    /// After a special: his attack may go on.
    pub(super) fn rest(&mut self, t: f64) {
        self.t_free = t;
        self.waits = None;
    }
}

/// The guitar that is the `n`th to come out (from 0).
fn guitar(n: i64) -> i64 {
    let n = n as usize;
    if n < FIRST.len() {
        FIRST[n]
    } else {
        AGAIN[(n - FIRST.len()) % AGAIN.len()]
    }
}

/// What falls out of the `n`th (from 0).
fn inside_of(n: i64) -> i64 {
    match n {
        0 => BUNNY,
        1 => KEYS,
        3 => SOCK,
        4 => GNOME,
        6 => TOASTER,
        7 => SANDWICH,
        8 => PLANT,
        9 => GLASSES,
        _ => {
            if n < 6 {
                NOTHING
            } else {
                [BUNNY, TOASTER, SANDWICH, PLANT, GLASSES][(n % 5) as usize]
            }
        }
    }
}

/// Whatever he was at is off: he holds nobody and nothing.
pub(super) fn call_off(f: &mut Fight, k: usize) {
    let mode = std::mem::take(&mut f.brain.acoustic[k].smash.mode);
    let p = f.balls[1 - k].p;
    match mode {
        Mode::Stroll => return,
        Mode::Swing(_) => {
            f.ev("ag_off", k as i64, vec![fv(p[0]), fv(p[1]), iv(0)]);
            // (the same guitar comes out again)
            f.brain.acoustic[k].smash.n -= 1;
        }
        Mode::Worn(_) | Mode::Sling(_) | Mode::Fly { .. } => {
            f.ev("ag_off", k as i64, vec![fv(p[0]), fv(p[1]), iv(1)]);
        }
    }
    let way = geom::sub(p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    let t = f.t;
    f.brain.acoustic[k].smash.t_free = t + f.rules.beat;
}

/// Where the enemy will be `secs` from now.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    inside(
        geom::add(f.balls[o].p, super::super::lead(f, f.balls[k].p, o, secs)),
        lim_of(f, o),
    )
}

/// The next guitar, on every second beat, so that the SMASH is on the bar's first or third.
fn begin(f: &mut Fight, k: usize) {
    let Some(kb) = on_beat(f) else { return };
    let (t, beat) = (f.t, f.rules.beat);
    let s = f.brain.acoustic[k].smash;
    if kb.rem_euclid(2) != 1 || !s.idle() || t + 1e-6 < s.t_free || special(f, k) || stuck(f, k) || f.balls[k].carried {
        return;
    }
    if due(f, k) {
        // a special that waits for its moment does not hold him up for long
        let since = *f.brain.acoustic[k].smash.waits.get_or_insert(t);
        if t - since < 3.5 * beat {
            return;
        }
    }
    let found = f.brain.acoustic[k].found;
    let sm = &mut f.brain.acoustic[k].smash;
    sm.waits = None;
    let n = sm.n;
    let tag = guitar(n);
    // the first look at the gold and at the museum's takes its time (nobody looks for anything once it is found)
    let long = !found && (n == 2 || n == 4);
    sm.n += 1;
    sm.tag = tag;
    sm.misses = 0;
    if long && tag == GOLD {
        sm.mirror = true;
    }
    let t_hit = t + if long { UP_LONG } else { UP } * beat;
    f.ev(
        "ag_guitar",
        k as i64,
        vec![iv(n), iv(tag), fv(t_hit), bv(long), bv(n < FIRST.len() as i64), iv(0)],
    );
    raise(f, k, t_hit);
}

/// A guitar goes up, to come down at `t_hit`.
fn raise(f: &mut Fight, k: usize, t_hit: f64) {
    let spot = f.balls[1 - k].p;
    f.brain.acoustic[k].smash.mode = Mode::Swing(Swing {
        t_hit,
        spot,
        said: None,
        lob: false,
        leap: None,
    });
}

/// The place for the blow: at a neck's length from the spot, as near to where he is as the ropes allow.
fn stand(spot: V2, me: V2, lim: f64) -> V2 {
    let to = geom::sub(me, spot);
    let a0 = if geom::norm(to) > 0.05 {
        ang(to)
    } else {
        ang(geom::scale(spot, -1.0))
    };
    for i in 0..=9 {
        for side in [1.0, -1.0] {
            let p = geom::add(spot, geom::scale(dirv(a0 + side * f64::from(i) * PI / 9.0), STAND));
            if p[0].abs() <= lim && p[1].abs() <= lim {
                return p;
            }
        }
    }
    inside(me, lim)
}

fn swing(f: &mut Fight, k: usize, mut s: Swing) {
    let (t, beat) = (f.t, f.rules.beat);
    let left = (s.t_hit - t) / beat;
    if s.leap.is_none() && left < ANNOUNCE && (stuck(f, k) || !open(f, k)) {
        // something has hold of him, or of the enemy: the guitar stays up, and comes down on another strong beat
        s.t_hit += RETRY * beat;
        s.said = None;
        f.brain.tells.retain(|tell| tell.who != k);
        f.ev("ag_wait", k as i64, vec![fv(s.t_hit)]);
        f.brain.acoustic[k].smash.mode = Mode::Swing(s);
        return;
    }
    // (whoever has stepped out of it twice does not a third time)
    let misses = f.brain.acoustic[k].smash.misses;
    let sure = misses >= 2;
    let (leash, follow) = match misses {
        0 => (LEASH, FOLLOW),
        1 => (LEASH_AGAIN, 1.5 * FOLLOW),
        _ => (f64::INFINITY, 4.0 * FOLLOW),
    };
    if left > ANNOUNCE + 1e-9 {
        // it only looks where it will come down
        let to = geom::sub(f.balls[1 - k].p, s.spot);
        let step = 9.0 * f.rules.dt;
        let d = geom::norm(to);
        s.spot = if d > step {
            geom::add(s.spot, geom::scale(to, step / d))
        } else {
            f.balls[1 - k].p
        };
        f.brain.acoustic[k].smash.mode = Mode::Swing(s);
        return;
    }
    if s.said.is_none() {
        s.spot = ahead(f, k, left.max(0.0) * beat);
        s.said = Some(s.spot);
        s.lob = geom::norm(geom::sub(s.spot, f.balls[k].p)) > LOB;
        tells::publish(f, k, Shape::Circle { c: s.spot, r: HIT_R }, s.t_hit);
        f.ev(
            "ag_spot",
            k as i64,
            vec![fv(s.spot[0]), fv(s.spot[1]), fv(s.t_hit), bv(s.lob)],
        );
    }
    let said = s.said.unwrap_or(s.spot);
    if left > LOCK + 1e-9 {
        // on its leash
        let want = ahead(f, k, left * beat);
        let gap = geom::sub(want, said);
        let d = geom::norm(gap);
        let want = if d > leash {
            geom::add(said, geom::scale(gap, leash / d))
        } else {
            want
        };
        let to = geom::sub(want, s.spot);
        let (d, step) = (geom::norm(to), follow * f.rules.dt);
        s.spot = if d > step {
            geom::add(s.spot, geom::scale(to, step / d))
        } else {
            want
        };
    } else if s.leap.is_none() {
        if !sure {
            let (a, r) = (f.rng.uniform(0.0, TAU), f.rng.uniform(0.0, OFF));
            s.spot = geom::add(s.spot, geom::scale(dirv(a), r));
        }
        s.spot = inside(s.spot, lim_of(f, 1 - k));
        let me = f.balls[k].p;
        s.lob |= geom::norm(geom::sub(s.spot, me)) > LOB + 0.5;
        let post = if s.lob || seized(f, k) {
            me
        } else {
            stand(s.spot, me, lim_of(f, k))
        };
        s.leap = Some((me, post));
        f.ev(
            "ag_lock",
            k as i64,
            vec![
                fv(me[0]),
                fv(me[1]),
                fv(post[0]),
                fv(post[1]),
                fv(s.spot[0]),
                fv(s.spot[1]),
                fv(s.t_hit),
                bv(s.lob),
            ],
        );
    }
    for tell in &mut f.brain.tells {
        if tell.who == k && (tell.t_hit - s.t_hit).abs() < 1e-9 {
            tell.shape = Shape::Circle { c: s.spot, r: HIT_R };
        }
    }
    if sure && s.leap.is_some() {
        let to = geom::sub(ahead(f, k, left.max(0.0) * beat), s.spot);
        let (d, step) = (geom::norm(to), follow * f.rules.dt);
        s.spot = if d > step {
            geom::add(s.spot, geom::scale(to, step / d))
        } else {
            geom::add(s.spot, to)
        };
    }
    if let Some((from, post)) = s.leap
        && !seized(f, k)
    {
        // from here on nothing stops it
        let u = 1.0 - left / LOCK;
        let far = geom::norm(geom::sub(post, from));
        let z = (0.25 + 0.3 * far).min(0.9) * dmath::sin(PI * u.clamp(0.0, 1.0));
        carry_me(f, k, lerp(from, post, smooth(u)), z);
    }
    f.brain.acoustic[k].smash.mode = Mode::Swing(s);
    // (a CLARINET is elsewhere on every beat: it gets the guitar as it gets ready to jump)
    let early = if crate::kinds::jump::is(f, 1 - k) {
        1.5 * f.rules.dt
    } else {
        1e-9
    };
    if t + early >= s.t_hit {
        land(f, k, &s);
    }
}

/// Whether something other than a grapple has hold of him. (Out of an arm's length he still gets the guitar down on the one who
/// grapples him.)
fn stuck(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    seized(f, k) && (!b.grabbed || b.held || b.pinned || b.smashed > 0.0 || b.carried)
}

/// Whether the enemy can be hit and wear a guitar.
fn open(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    let mine = f.balls[k].grabbed && f.grapple.gr[o].is_some();
    free(f, o) || (mine && f.balls[o].pinned && !f.balls[o].held && !f.balls[o].carried)
}

/// SMASH, or BOING.
fn land(f: &mut Fight, k: usize, s: &Swing) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[o].p;
    let tag = f.brain.acoustic[k].smash.tag;
    let reach = HIT_R + (radius(f, o) - f.rules.r).max(0.0);
    let there = geom::norm(geom::sub(foe, s.spot)) <= reach && open(f, k);
    let (dmg, kind) = if tag == TOY {
        (DMG_TOY, "toy")
    } else {
        (DMG_SMASH * sway(f), "smash")
    };
    let hit = there && strike(f, k, dmg, kind, foe, 0);
    let to = geom::sub(f.balls[k].p, if hit { foe } else { s.spot });
    let neck = if geom::norm(to) > 0.05 { ang(to) } else { 0.0 };
    set_down(f, k);
    let at = if hit { foe } else { s.spot };
    let n = f.brain.acoustic[k].smash.n - 1;
    f.ev(
        "ag_smash",
        k as i64,
        vec![iv(tag), fv(at[0]), fv(at[1]), bv(hit), bv(s.lob), fv(neck), iv(n)],
    );
    if !hit {
        let sm = &mut f.brain.acoustic[k].smash;
        sm.misses += 1;
        let misses = sm.misses;
        if tag == TOY || due(f, k) {
            // (a toy is not worth a second try, and a special that waits goes first)
            let sm = &mut f.brain.acoustic[k].smash;
            sm.mode = Mode::Stroll;
            sm.t_free = t + 0.5 * beat;
            return;
        }
        let t_hit = s.t_hit + RETRY * beat;
        f.ev(
            "ag_guitar",
            k as i64,
            vec![iv(n), iv(tag), fv(t_hit), iv(0), iv(0), iv(misses)],
        );
        raise(f, k, t_hit);
        return;
    }
    let found = f.brain.acoustic[k].found;
    let sm = &mut f.brain.acoustic[k].smash;
    sm.hits += 1;
    sm.neck = neck;
    let tells = tag != TOY && sm.mirror && !sm.told && !found;
    sm.mode = Mode::Worn(Worn {
        t: s.t_hit,
        neck,
        strums: 0,
        dropped: false,
        tells,
        told: false,
        from: None,
    });
    daze(f, k, if tag == TOY { 0.25 } else { 0.5 });
}

/// Something falls out of the guitar.
fn drop_out(f: &mut Fight, k: usize) {
    let sm = f.brain.acoustic[k].smash;
    let what = inside_of(sm.n - 1);
    let (foe, me) = (f.balls[1 - k].p, f.balls[k].p);
    // it lands between the two, a little to one side, in the ring
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let turn = side * f.rng.uniform(0.5, 1.1);
    let d = f.rng.uniform(1.25, 1.6);
    let to = inside(
        geom::add(foe, geom::scale(dirv(ang(geom::sub(me, foe)) + turn), d)),
        f.rules.a - 0.45,
    );
    // the fourth time the enemy has learned the game, and shakes its head itself
    let who = i64::from(sm.hits == 4 && what != NOTHING);
    f.ev(
        "ag_drop",
        k as i64,
        vec![iv(what), fv(foe[0]), fv(foe[1]), fv(to[0]), fv(to[1]), iv(who)],
    );
    if what == SOCK {
        strike(f, k, DMG_SOCK, "sock", foe, 0);
    }
}

fn worn(f: &mut Fight, k: usize, mut w: Worn) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - w.t) / beat;
    let (toy, found) = (f.brain.acoustic[k].smash.tag == TOY, f.brain.acoustic[k].found);
    if !open(f, k) {
        // something of its own takes the enemy along: the guitar falls off in two
        call_off(f, k);
        return;
    }
    // the neck trails behind
    let v = f.balls[o].v;
    if w.from.is_none() && b > 0.5 && geom::norm(v) > 0.4 && f.balls[o].stun <= 0.0 {
        let d = geom::wrap(ang(geom::scale(v, -1.0)) - w.neck);
        let step = TRAIL * f.rules.dt;
        w.neck += d.clamp(-step, step);
    }
    f.brain.acoustic[k].smash.neck = w.neck;
    if !w.dropped && b + 1e-9 >= DROP {
        w.dropped = true;
        if !found && !toy {
            drop_out(f, k);
        }
    }
    let beats: &[f64] = if toy {
        &[]
    } else if found {
        &STRUMS_FOUND
    } else if w.tells {
        &STRUMS_TOLD
    } else {
        &STRUMS
    };
    if let Some(&at) = beats.get(w.strums)
        && b + 1e-9 >= at
    {
        let foe = f.balls[o].p;
        f.ev(
            "ag_strum",
            k as i64,
            vec![
                iv(w.strums as i64),
                iv(beats.len() as i64),
                fv(foe[0]),
                fv(foe[1]),
                bv(found),
            ],
        );
        w.strums += 1;
        strike(f, k, if found { DMG_STRUM_FOUND } else { DMG_STRUM }, "strum", foe, 0);
    }
    if w.tells && !w.told && b + 1e-9 >= SAY {
        w.told = true;
        f.brain.acoustic[k].smash.told = true;
        f.ev("ag_say", k as i64, vec![iv(0)]);
    }
    if toy {
        f.brain.acoustic[k].smash.mode = Mode::Worn(w);
        if b + 1e-9 >= TOY_REST {
            let sm = &mut f.brain.acoustic[k].smash;
            sm.mode = Mode::Stroll;
            sm.t_free = t;
        }
        return;
    }
    if b + 1e-9 >= GRAB && w.from.is_none() {
        if seized(f, k) {
            call_off(f, k);
            return;
        }
        if too_long_held(f, k) && !w.tells {
            let foe = f.balls[o].p;
            strike(f, k, DMG_SHAKEN, "sling", foe, 0);
            f.ev("ag_off", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(2)]);
            let sm = &mut f.brain.acoustic[k].smash;
            sm.mode = Mode::Stroll;
            sm.t_free = t + beat;
            return;
        }
        let me = f.balls[k].p;
        w.from = Some(me);
        f.ev("ag_grab", k as i64, vec![fv(me[0]), fv(me[1])]);
    }
    if let Some(from) = w.from {
        if seized(f, k) {
            call_off(f, k);
            return;
        }
        let u = (b - GRAB) / (SLING - GRAB);
        let foe = f.balls[o].p;
        let end = inside(geom::add(foe, geom::scale(dirv(w.neck), STAND)), lim_of(f, k));
        let far = geom::norm(geom::sub(end, from));
        let z = if far > 0.4 {
            (0.2 * far).min(0.8) * dmath::sin(PI * u.clamp(0.0, 1.0))
        } else {
            0.0
        };
        carry_me(f, k, lerp(from, end, smooth(u)), z);
        if u + 1e-9 >= 1.0 {
            start_sling(f, k, &w);
            return;
        }
    }
    f.brain.acoustic[k].smash.mode = Mode::Worn(w);
}

/// Round which way, how far, and into which rope.
fn start_sling(f: &mut Fight, k: usize, w: &Worn) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let (lim, lim_me) = (lim_of(f, o), lim_of(f, k));
    let gap = geom::sub(foe, me);
    let a0 = if geom::norm(gap) > 0.05 { ang(gap) } else { w.neck + PI };
    let r0 = geom::norm(gap);
    let last = f.brain.acoustic[k].smash.rope;
    let mut best: Option<(f64, usize, Sling)> = None;
    for side in [1.0, -1.0] {
        for deg in [40.0, 55.0, 70.0, 85.0, 100.0, 115.0] {
            let turn = side * geom::radians(deg);
            // he steps in from the ropes as far as the circle needs
            let mut mid = me;
            for i in 0..=6 {
                let d = dirv(a0 + turn * f64::from(i) / 6.0);
                for ax in 0..2 {
                    let over = mid[ax] + TIGHT * d[ax];
                    mid[ax] -= over - over.clamp(-lim, lim);
                }
            }
            let mid = inside(mid, lim_me);
            let a1 = a0 + turn;
            let d1 = dirv(a1);
            let r1 = STAND.min(to_rope(mid, d1, lim));
            let end = inside(geom::add(mid, geom::scale(d1, r1)), lim);
            let round = geom::scale([-d1[1], d1[0]], side);
            let u = super::unit(geom::add(geom::scale(round, 0.8), geom::scale(d1, 0.6)));
            let far = to_rope(end, u, lim);
            let to = geom::add(end, geom::scale(u, far));
            let ax = usize::from(to[0].abs() < to[1].abs());
            let rope = 2 * ax + usize::from(to[ax] < 0.0);
            let mut score = far.min(3.5) + f.rng.uniform(0.0, 0.8);
            if last != Some(rope) {
                score += 0.8;
            }
            if far < 1.5 {
                score -= 3.0;
            }
            if to[0].abs().min(to[1].abs()) > lim - 0.35 {
                score -= 0.5;
            }
            // across the picture rather than away from it
            score -= 0.4 * geom::dot(u, super::D2).min(0.0).abs();
            if best.as_ref().is_none_or(|b| score > b.0) {
                let s = Sling {
                    t: w.t + SLING * f.rules.beat,
                    from: me,
                    mid,
                    a0,
                    a1,
                    r0,
                    r1,
                    u,
                    to,
                };
                best = Some((score, rope, s));
            }
        }
    }
    let Some((_, rope, s)) = best else { return };
    let beat = f.rules.beat;
    f.brain.acoustic[k].smash.rope = Some(rope);
    f.ev(
        "ag_sling",
        k as i64,
        vec![
            fv(s.mid[0]),
            fv(s.mid[1]),
            fv(s.a0),
            fv(s.a1),
            fv(w.t + LET_GO * beat),
            fv(w.t + SLAM * beat),
            fv(s.to[0]),
            fv(s.to[1]),
        ],
    );
    f.brain.acoustic[k].smash.mode = Mode::Sling(s);
    sling(f, k, s);
}

fn sling(f: &mut Fight, k: usize, s: Sling) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let long = (LET_GO - SLING) * beat;
    if seized(f, k) || foe_lost(f, k) || (f.brain.acoustic[k].foe.is_none() && !free(f, o)) {
        call_off(f, k);
        return;
    }
    let u = ((t - s.t) / long).clamp(0.0, 1.0);
    let lim = lim_of(f, o);
    let a = s.a0 + (s.a1 - s.a0) * u * (0.35 + 0.65 * u);
    let mid = lerp(s.from, s.mid, smooth(1.6 * u));
    let d = dirv(a);
    let r = (s.r0 + (s.r1 - s.r0) * u).min(to_rope(mid, d, lim));
    let p = inside(geom::add(mid, geom::scale(d, r)), lim);
    f.brain.acoustic[k].smash.neck = a + PI;
    carry_me(f, k, mid, 0.0);
    take(f, k, p, 0.35 * smooth(2.0 * u));
    if t + 1e-9 < s.t + long {
        return;
    }
    let much = sway(f);
    strike(f, k, DMG_SLING * much, "sling", p, 0);
    set_down(f, k);
    f.brain.acoustic[k].smash.mode = Mode::Fly {
        t0: s.t + long,
        t1: s.t + (SLAM - SLING) * beat,
        from: p,
        to: inside(s.to, lim),
        u: s.u,
    };
}

/// The standard attack's step.
pub(super) fn step(f: &mut Fight, k: usize) {
    match f.brain.acoustic[k].smash.mode {
        Mode::Stroll => {}
        Mode::Swing(s) => swing(f, k, s),
        Mode::Worn(w) => worn(f, k, w),
        Mode::Sling(s) => sling(f, k, s),
        Mode::Fly { t0, t1, from, to, u } => {
            if foe_lost(f, k) {
                call_off(f, k);
                return;
            }
            let t = f.t;
            let q = ((t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
            let p = lerp(from, to, q * (1.25 - 0.25 * q));
            take(f, k, p, 0.35 * (1.0 - q) + 0.5 * dmath::sin(PI * q));
            if t + 1e-9 >= t1 {
                let tag = f.brain.acoustic[k].smash.tag;
                f.ev(
                    "ag_burst",
                    k as i64,
                    vec![fv(to[0]), fv(to[1]), fv(u[0]), fv(u[1]), iv(tag)],
                );
                slam(f, k, to, u, 1.0);
                let sm = &mut f.brain.acoustic[k].smash;
                sm.mode = Mode::Stroll;
                sm.t_free = t;
            }
        }
    }
    begin(f, k);
}

/// Where he walks for it.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    match f.brain.acoustic[k].smash.mode {
        Mode::Swing(s) => {
            let back = super::unit(geom::sub(v.me, v.foe));
            let mut w = go(v, geom::add(v.foe, geom::scale(back, STAND)), 2.0);
            // a little round the enemy, so that two of them do not stand like posts
            w.dir = super::unit(geom::add(w.dir, geom::scale(v.tg, 0.35)));
            w.pace = w.pace.max(0.7);
            Some(if s.said.is_none() { blocks::dodge(f, k, v, w) } else { w })
        }
        Mode::Worn(w) => {
            let at = geom::add(v.foe, geom::scale(dirv(w.neck), STAND + 0.3));
            Some(go(v, at, 1.5))
        }
        _ => None,
    }
}
