//! FLUTE's rework, the try-outs: every idea of the Flute's page as it would fight in the app, each behind its pick
//! code in the pair rule `lab` (`lab = ["FA1", "FS2"]`). They are read only by a FLUTE in a form past its starter
//! (`forms = [2, 1]`), so no fight made so far changes. This file is a workbench: once the picks are made, the
//! picked ideas are built properly as the Flute's second form and the rest goes.
//!
//! - **Style** (footwork, [`want`]): `FS1` the nest, `FS2` the lure, `FS3` the trapper.
//! - **The cobras** (pick one): `FA1` the strike done right, `FA2` venom, `FA3` spitting cobras, `FA4` one great
//!   serpent.
//! - **Add-ons**: `FB1` thrown baskets, `FB2` the coil, `FB3` the bodyguard.
//! - **FLUTTER TONGUE** (in place of the speed-up): `FT1` blowpipe, `FT2` the hatch, `FT3` four corners.
//! - **SNAKE DANCE**: `FD1` the dance done right, `FD2` charmed, `FD3` conga line.
//! - **PICCOLO**: `FP1` the shriek, `FP2` king cobra, `FP3` the needle.
//!
//! The cobras stay the striker's own ([`striker::Basket`]): they are dropped, drawn and recorded as today's are.
//! What is new goes out as `fx_*` events and a few named ones that the Flute's sound plays.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};
use crate::kinds::striker::{Basket, Strike};
use crate::roster::{AbilityCfg, AbilityKind};

/// Seconds a try-out's lunge takes to be fully out.
const LUNGE: f64 = 0.11;
/// The baskets a try-out keeps on the floor.
const MAX_BASKETS: usize = 3;
/// How far the strike done right reaches, from the cobra to the enemy's centre.
const REACH: f64 = 2.6;

/// A cobra reared up before it strikes.
#[derive(Clone, Copy, Debug)]
struct Rear {
    id: i64,
    t_lock: f64,
    t_go: f64,
    aim: f64,
    len: f64,
    reach: f64,
    dmg: f64,
    knock: f64,
    head: f64,
    locked: bool,
    kind: &'static str,
    /// Beats it rests after the strike.
    rest: f64,
}

/// A lunge on its way out: the bite is tested at `t_hit`.
#[derive(Clone, Copy, Debug)]
struct Bite {
    id: i64,
    t_hit: f64,
    aim: f64,
    len: f64,
    dmg: f64,
    knock: f64,
    head: f64,
    kind: &'static str,
    rest: f64,
}

/// Something small in flight: a glob of venom or a dart.
#[derive(Clone, Copy, Debug)]
struct Glob {
    id: i64,
    p: V2,
    u: V2,
    speed: f64,
    dmg: f64,
    rad: f64,
    knock: f64,
    kind: &'static str,
}

/// The Flute's own quick move from one spot to another.
#[derive(Clone, Copy, Debug)]
struct Hop {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    /// It sets a basket down where it lands (four corners).
    drop: bool,
    /// It is the needle: it stings what it passes through, once.
    sting: bool,
    stung: bool,
}

/// What the try-outs remember for one fighter.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    /// The first event not yet read.
    ev_i: usize,
    /// The beat it is on, and when that beat fell.
    kb: i64,
    t_kb: f64,
    /// When each cobra may rear again.
    ready: Vec<(i64, f64)>,
    rears: Vec<Rear>,
    bites: Vec<Bite>,
    /// Baskets in the air: where they land, and when.
    toss: Vec<(V2, f64)>,
    /// Venom: the doses in the enemy, when the last bite landed, when it next burns.
    doses: i64,
    t_dose: f64,
    t_burn: f64,
    globs: Vec<Glob>,
    next_glob: i64,
    /// Spits wound up: the cobra, and when it lets go.
    spits: Vec<(i64, f64)>,
    /// The coil and the bodyguard: when each is ready again; the bodyguard's strike on its way.
    hold_ready: f64,
    guard_ready: f64,
    guard: Option<f64>,
    /// The blowpipe: when the darts start, when they end, where it points, how many are out.
    pipe: Option<(f64, f64, f64, i64)>,
    /// The hatchlings: where, alive, and until when they chase.
    brood: Vec<(V2, bool)>,
    brood_t: (f64, f64),
    /// Four corners: when it began, the corners set, their baskets, whether they have struck.
    corners: Option<(f64, i64, Vec<i64>, bool)>,
    /// The dance done right: when it began, the turn of the ring, whether the cobras have reared.
    dance: Option<(f64, f64, bool)>,
    /// Cobras held away from their baskets: the cobra and where.
    away: Vec<(i64, V2)>,
    /// Charmed: when it began, until when, and where the enemy is walked.
    charm: Option<(f64, f64, V2)>,
    /// The conga line: until when, and where the Flute has been.
    conga: f64,
    trail: Vec<V2>,
    /// The king cobra: its basket, until when, its next rear.
    king: Option<(i64, f64, f64)>,
    /// The needle: dashes left, the next tell, the dash wound up; where the dash goes once it has locked.
    needle: Option<(i64, f64, Option<f64>)>,
    needle_to: Option<V2>,
    hop: Option<Hop>,
    /// The serpent rests until then.
    serpent_rest: f64,
    /// The picture has been told which looks this fight shows.
    look_sent: bool,
}

impl Lab {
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

    /// A special move has the cobras or the Flute: no baskets are dropped and no cobra rears by itself.
    fn busy(&self, t: f64) -> bool {
        self.corners.is_some() || self.dance.is_some() || self.king.is_some() || self.needle.is_some() || t < self.conga
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether the try-out `code` is switched on in this fight.
pub fn has(f: &Fight, code: &str) -> bool {
    f.rules.lab.iter().any(|c| c == code)
}

/// Whether fighter `k` is a FLUTE fighting with its try-outs.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == "FLUTE" && f.striker[k].is_some()
}

/// Whether its cobras strike the try-outs' way: today's nips are off.
pub fn own_bites(f: &Fight, k: usize) -> bool {
    on(f, k) && (has(f, "FA1") || has(f, "FA4"))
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
#[allow(clippy::too_many_arguments)]
fn rear(
    f: &mut Fight,
    k: usize,
    lab: &mut Lab,
    id: i64,
    secs: f64,
    lock: f64,
    hit: [f64; 4],
    kind: &'static str,
    rest: f64,
) {
    let [reach, dmg, knock, head] = hit;
    lab.rears.push(Rear {
        id,
        t_lock: f.t + secs - lock,
        t_go: f.t + secs,
        aim: 0.0,
        len: reach,
        reach,
        dmg,
        knock,
        head,
        locked: false,
        kind,
        rest,
    });
    f.ev("fx_rear", k as i64, vec![iv(id), fv(secs), fv(reach)]);
}

/// The basket drops of a FLUTE with try-outs, on beat `kb`. `false`: today's drop goes ahead.
pub fn beat(f: &mut Fight, k: usize, kb: i64) -> bool {
    if !on(f, k) {
        return false;
    }
    f.brain.flute[k].kb = kb;
    f.brain.flute[k].t_kb = f.t;
    if !["FA1", "FA2", "FA3", "FA4", "FB1"].iter().any(|c| has(f, c)) {
        return false;
    }
    let (t, beat) = (f.t, f.rules.beat);
    if f.brain.flute[k].busy(t) {
        return true;
    }
    let me = f.balls[k].p;
    if has(f, "FA4") {
        // one basket, set down once: the serpent lives in it
        if baskets(f, k).is_empty() {
            let id = drop_basket(f, k, me, 1);
            f.ev("fx_size", k as i64, vec![iv(id), fv(1.55)]);
            f.ev("serpent", k as i64, vec![iv(id)]);
        }
        return true;
    }
    if kb % 4 != 0 {
        return true;
    }
    if has(f, "FB1") {
        // thrown to where the enemy is going, a beat in the air
        let mut to = in_ring(f, ahead(f, k, me, 1.5 * beat), 0.5);
        for b in baskets(f, k) {
            let d = geom::sub(to, b.home);
            if geom::norm(d) < 0.9 {
                to = in_ring(
                    f,
                    geom::add(
                        b.home,
                        geom::scale(unit(if geom::norm(d) > 1e-3 { d } else { [1.0, 0.0] }), 0.9),
                    ),
                    0.5,
                );
            }
        }
        f.brain.flute[k].toss.push((to, t + beat));
        f.ev(
            "fx_toss",
            k as i64,
            vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(beat)],
        );
    } else {
        // set down at its feet, a step clear of the last one
        let mut p = me;
        for b in baskets(f, k) {
            let d = geom::sub(p, b.home);
            if geom::norm(d) < 0.75 {
                p = in_ring(
                    f,
                    geom::add(
                        b.home,
                        geom::scale(unit(if geom::norm(d) > 1e-3 { d } else { [0.0, 1.0] }), 0.75),
                    ),
                    0.4,
                );
            }
        }
        drop_basket(f, k, p, MAX_BASKETS);
    }
    true
}

/// The 16th grid of a FLUTE with try-outs.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if !on(f, k) {
        return;
    }
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let o = 1 - k;
    let mut lab = std::mem::take(&mut f.brain.flute[k]);
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    let mine: Vec<Basket> = baskets(f, k).to_vec();
    let special: Vec<i64> = lab.corners.as_ref().map(|c| c.2.clone()).unwrap_or_default();
    // ---- the strike done right: on the beat, every cobra with the enemy in reach rears
    if has(f, "FA1") && k16 % 4 == 0 && !lab.busy(t) && !stunned(f, k) {
        for b in &mine {
            if risen(f, b)
                && b.strike.is_none()
                && !special.contains(&b.id)
                && !lab.rearing(b.id)
                && t >= lab.ready_at(b.id)
                && geom::norm(geom::sub(foe, b.cp)) <= REACH + 0.2
            {
                rear(
                    f,
                    k,
                    &mut lab,
                    b.id,
                    beat,
                    0.3 * beat,
                    [REACH, 7.0, 1.4, 0.2],
                    "fang",
                    2.0,
                );
            }
        }
    }
    // ---- spitting cobras: each winds up every two beats, in turn
    if has(f, "FA3") && !lab.busy(t) && !stunned(f, k) {
        for b in &mine {
            if (k16 + 3 * b.id).rem_euclid(8) == 0 && risen(f, b) && geom::norm(geom::sub(foe, b.cp)) > 1.3 {
                lab.spits.push((b.id, t + 0.5 * beat));
                f.ev("fx_spit_tell", k as i64, vec![iv(b.id), fv(0.5 * beat)]);
            }
        }
    }
    // ---- the bodyguard: whoever stands on the Flute is struck off it
    if has(f, "FB3")
        && lab.guard.is_none()
        && t >= lab.guard_ready
        && geom::norm(geom::sub(foe, me)) < 2.0 * r + 0.5
        && !f.balls[o].held
    {
        lab.guard = Some(t + 0.25 * beat);
        lab.guard_ready = t + 3.0 * beat;
        f.ev("fx_guard_tell", k as i64, vec![fv(0.25 * beat)]);
    }
    // ---- the blowpipe: a dart on every 16th
    if let Some((t0, t1, aim, n)) = lab.pipe
        && t >= t0 - 1e-9
        && t < t1
    {
        let a = aim + [-0.07, 0.05, -0.03, 0.07][(n % 4) as usize];
        let u = [dmath::cos(a), dmath::sin(a)];
        let p = geom::add(me, geom::scale(u, r + 0.1));
        let id = lab.next_glob;
        lab.next_glob += 1;
        lab.globs.push(Glob {
            id,
            p,
            u,
            speed: 10.0,
            dmg: 1.5,
            rad: 0.14,
            knock: 0.25,
            kind: "dart",
        });
        f.ev(
            "dart",
            k as i64,
            vec![iv(id), fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1]), fv(10.0), iv(n)],
        );
        lab.pipe = Some((t0, t1, aim, n + 1));
    }
    // ---- the hatchlings: where they are, for the picture
    if t < lab.brood_t.1 && !lab.brood.is_empty() {
        let mut data = Vec::with_capacity(lab.brood.len() * 2);
        for h in &lab.brood {
            let p = if h.1 { h.0 } else { [99.0, 99.0] };
            data.push(fv(p[0]));
            data.push(fv(p[1]));
        }
        f.ev("fx_brood", k as i64, data);
    }
    f.brain.flute[k] = lab;
}

/// Tests a lunge that is fully out, and whatever follows a landed bite.
fn bite(f: &mut Fight, k: usize, lab: &mut Lab, b: Bite) {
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
    if dd < ro + b.head && !f.balls[o].held {
        let h = geom::add(foe, geom::scale(geom::sub(c, foe), ro / dd.max(1e-6)));
        landed = f.damage(k, o, b.dmg, b.kind, h, b.id);
        if landed {
            f.knock(o, u, b.knock);
        }
    }
    f.ev(
        "fx_bite",
        k as i64,
        vec![iv(b.id), iv(i64::from(landed)), fv(c[0]), fv(c[1])],
    );
    lab.set_ready(b.id, t + b.rest * beat);
    if landed {
        coil(f, k, lab, b.id);
    }
}

/// The coil: a bite that lands holds on for a beat, once every four.
fn coil(f: &mut Fight, k: usize, lab: &mut Lab, id: i64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if !has(f, "FB2") || t < lab.hold_ready || f.balls[o].held {
        return;
    }
    lab.hold_ready = t + 4.0 * beat;
    f.balls[o].stun = f.balls[o].stun.max(beat);
    f.balls[o].boost = 0.0;
    let p = f.balls[o].p;
    f.ev("coil", k as i64, vec![iv(id), fv(beat), fv(p[0]), fv(p[1])]);
}

fn int(v: &Value) -> i64 {
    match v {
        Value::Int(i) => *i,
        _ => -1,
    }
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        _ => 0.0,
    }
}

/// Everything in flight and under way for a FLUTE with try-outs, every step (after the striker's own step).
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if !on(f, k) {
        return;
    }
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let mut lab = std::mem::take(&mut f.brain.flute[k]);
    if !lab.look_sent {
        // the picture's and the sound's switches: the looks picked for this fight ("WS1", "WA2", ...)
        lab.look_sent = true;
        let codes: Vec<String> = f.rules.lab.iter().filter(|c| c.starts_with('W')).cloned().collect();
        if !codes.is_empty() {
            f.ev("fx_look", k as i64, vec![Value::Str(codes.join(","))]);
        }
    }
    // ---- what has happened since the last step
    while lab.ev_i < f.events.len() {
        let e = f.events[lab.ev_i].clone();
        lab.ev_i += 1;
        if e.kind != "hit" || e.fields.len() < 6 {
            continue;
        }
        let (att, vic, d) = (int(&e.fields[0]), int(&e.fields[1]), num(&e.fields[2]));
        let kind = match &e.fields[5] {
            Value::Str(s) => s.as_str(),
            _ => "",
        };
        if att == k as i64 && kind == "fang" {
            if has(f, "FA2") {
                lab.doses = (lab.doses + 1).min(6);
                lab.t_dose = t;
                if lab.doses == 1 {
                    lab.t_burn = t + beat;
                }
                f.ev("fx_venom", k as i64, vec![iv(lab.doses)]);
            }
            if !own_bites(f, k) {
                coil(f, k, &mut lab, int(&e.fields[6]));
            }
        }
        if att == k as i64 && kind == "wave" && has(f, "FP1") {
            // the shriek leaves the enemy dazed: it stands, and every cobra that can reach it rears at once
            f.balls[o].stun = f.balls[o].stun.max(1.5 * beat);
            f.ev("daze", k as i64, vec![fv(1.5 * beat)]);
            if has(f, "FA1") {
                let foe = f.balls[o].p;
                for b in baskets(f, k).to_vec() {
                    if risen(f, &b) && !lab.rearing(b.id) && geom::norm(geom::sub(foe, b.cp)) <= REACH + 0.2 {
                        rear(
                            f,
                            k,
                            &mut lab,
                            b.id,
                            0.5 * beat,
                            0.2 * beat,
                            [REACH, 7.0, 1.4, 0.2],
                            "fang",
                            2.0,
                        );
                    }
                }
            }
        }
        if vic == k as i64 && d >= 1.0 && lab.charm.take().is_some() {
            f.ev("charm_off", k as i64, vec![]);
        }
    }
    // ---- thrown baskets land
    let (down, up): (Vec<_>, Vec<_>) = lab.toss.iter().partition(|b| t >= b.1);
    lab.toss = up;
    for (to, _) in down {
        drop_basket(f, k, to, MAX_BASKETS);
    }
    // ---- venom burns on the beat and wears off
    if lab.doses > 0 && t >= lab.t_burn {
        lab.t_burn += beat;
        let foe = f.balls[o].p;
        f.damage(k, o, 0.25 * lab.doses as f64, "venom", foe, lab.doses);
        if t - lab.t_dose > 2.0 * beat {
            lab.doses -= 1;
            lab.t_dose = t;
            f.ev("fx_venom", k as i64, vec![iv(lab.doses)]);
        }
    }
    if lab.doses >= 5 {
        f.balls[o].slow = f.balls[o].slow.max(0.1);
        f.balls[o].slow_mult = 0.6;
    }
    // ---- the Flute's own quick moves
    if let Some(mut h) = lab.hop {
        let s = clamp((t - h.t0) / (h.t1 - h.t0).max(1e-6), 0.0, 1.0);
        let p = geom::add(h.from, geom::scale(geom::sub(h.to, h.from), s));
        f.balls[k].p = p;
        let way = geom::sub(h.to, h.from);
        if geom::norm(way) > 1e-6 {
            f.balls[k].v = geom::scale(unit(way), f.rules.v);
        }
        f.balls[k].boost = 0.0;
        if h.sting && !h.stung && geom::norm(geom::sub(f.balls[o].p, p)) < radius(f, o) + 0.3 && !f.balls[o].held {
            h.stung = true;
            let foe = f.balls[o].p;
            if f.damage(k, o, 5.0, "needle", foe, 0) {
                f.knock(o, perp(unit(way)), 1.0);
            }
            f.ev("needle_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        lab.hop = Some(h);
        if s >= 1.0 {
            lab.hop = None;
            if h.drop {
                let id = drop_basket(f, k, h.to, 99);
                if let Some(c) = lab.corners.as_mut() {
                    c.2.push(id);
                }
            }
        }
    }
    // ---- four corners: a hop and a basket on each beat, then all four strike
    if let Some((t0, n, ids, struck)) = lab.corners.clone() {
        let foe = f.balls[o].p;
        if n < 4 && t >= t0 + n as f64 * beat {
            let ang = dmath::PI * (0.25 + 0.5 * n as f64);
            let to = in_ring(
                f,
                geom::add(foe, [1.6 * dmath::cos(ang), 1.6 * dmath::sin(ang)]),
                r + 0.05,
            );
            lab.hop = Some(Hop {
                from: f.balls[k].p,
                to,
                t0: t,
                t1: t + 0.16,
                drop: true,
                sting: false,
                stung: false,
            });
            f.ev("corner", k as i64, vec![iv(n), fv(to[0]), fv(to[1]), fv(0.16)]);
            lab.corners = Some((t0, n + 1, ids, struck));
        } else if !struck && t >= t0 + 4.0 * beat {
            for &id in &ids {
                rear(
                    f,
                    k,
                    &mut lab,
                    id,
                    0.5 * beat,
                    0.25 * beat,
                    [2.4, 4.5, 0.6, 0.2],
                    "corner_fang",
                    9.0,
                );
            }
            f.ev("corners_strike", k as i64, vec![fv(0.5 * beat)]);
            lab.corners = Some((t0, n, ids, true));
        } else if t >= t0 + 5.5 * beat {
            for &id in &ids {
                take_basket(f, k, id);
            }
            lab.corners = None;
        }
    }
    // ---- the needle: a line on the floor, then the dash
    if let Some((left, t_tell, go)) = lab.needle {
        if let Some(t_go) = go {
            let me = f.balls[k].p;
            if lab.needle_to.is_none() && t >= t_go - 0.6 * beat {
                // the line locks a quarter of a beat before the dash
                let to_foe = ahead(f, k, me, 0.6 * beat + 0.09);
                let u = unit(geom::sub(to_foe, me));
                let far = geom::norm(geom::sub(to_foe, me)) + 1.7;
                let to = in_ring(f, geom::add(me, geom::scale(u, far)), radius(f, k) + 0.05);
                lab.needle_to = Some(to);
                let lane = Shape::Line {
                    p0: me,
                    u,
                    len: far,
                    half: 0.3,
                };
                tells::publish(f, k, lane, t_go + 0.18);
                f.ev(
                    "needle_lock",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(t_go - t)],
                );
            }
            if t >= t_go {
                let to = lab.needle_to.take().unwrap_or(me);
                lab.hop = Some(Hop {
                    from: me,
                    to,
                    t0: t,
                    t1: t + 0.18,
                    drop: false,
                    sting: true,
                    stung: false,
                });
                f.ev(
                    "needle",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(0.18), iv(left)],
                );
                lab.needle = Some(if left > 1 {
                    (left - 1, t + 0.5 * beat, None)
                } else {
                    (0, t + 0.5 * beat, None)
                });
            }
        } else if t >= t_tell {
            if left == 0 {
                // back to its own size
                f.balls[k].rad = None;
                f.ev("fx_piccolo_end", k as i64, vec![]);
                lab.needle = None;
            } else {
                f.ev("needle_tell", k as i64, vec![fv(beat)]);
                lab.needle = Some((left, t_tell, Some(t + beat)));
            }
        }
    }
    // ---- the king cobra rears every two beats
    if let Some((id, until, next)) = lab.king {
        if t >= until {
            take_basket(f, k, id);
            f.ev("fx_king_end", k as i64, vec![iv(id)]);
            lab.king = None;
        } else if t >= next {
            if !lab.rearing(id) {
                rear(
                    f,
                    k,
                    &mut lab,
                    id,
                    beat,
                    0.3 * beat,
                    [3.7, 16.0, 2.6, 0.36],
                    "king",
                    0.0,
                );
            }
            lab.king = Some((id, until, next + 2.0 * beat));
        }
    }
    // ---- the dance done right: they ring the enemy, sway, and strike together
    if let Some((t0, turn, reared)) = lab.dance {
        let foe = f.balls[o].p;
        let mine: Vec<Basket> = baskets(f, k).to_vec();
        let n = mine.len().max(1) as f64;
        if t < t0 + 3.0 * beat {
            for (i, b) in mine.iter().enumerate() {
                let ang = turn + dmath::TAU * i as f64 / n;
                let slot = in_ring(f, geom::add(foe, [1.45 * dmath::cos(ang), 1.45 * dmath::sin(ang)]), 0.2);
                let at = lab.away.iter().find(|w| w.0 == b.id).map_or(b.cp, |w| w.1);
                let d = geom::sub(slot, at);
                let m = geom::norm(d);
                let p = if m > 1e-6 {
                    geom::add(at, geom::scale(d, (4.4 * dt).min(m) / m))
                } else {
                    at
                };
                lab.away.retain(|w| w.0 != b.id);
                lab.away.push((b.id, p));
            }
        } else if !reared {
            for b in &mine {
                rear(
                    f,
                    k,
                    &mut lab,
                    b.id,
                    0.5 * beat,
                    0.25 * beat,
                    [2.3, 5.0, 0.8, 0.2],
                    "dance_fang",
                    2.0,
                );
            }
            f.ev("dance_strike", k as i64, vec![fv(0.5 * beat)]);
            lab.dance = Some((t0, turn, true));
        } else if t >= t0 + 4.0 * beat {
            lab.dance = None;
            lab.away.clear();
            f.ev("fx_dance_end", k as i64, vec![]);
        }
    }
    // ---- the conga line: the cobras follow the Flute nose to tail and bite what they touch
    if lab.conga > 0.0 {
        let me = f.balls[k].p;
        if lab.trail.last().is_none_or(|q| geom::norm(geom::sub(*q, me)) > 0.05) {
            lab.trail.push(me);
        }
        let mine: Vec<Basket> = baskets(f, k).to_vec();
        if t < lab.conga {
            let foe = f.balls[o].p;
            for (i, b) in mine.iter().enumerate() {
                // its place: so far back along where the Flute has been
                let mut left = 0.85 * (i as f64 + 1.0);
                let mut slot = *lab.trail.first().unwrap_or(&me);
                for w in lab.trail.windows(2).rev() {
                    let seg = geom::norm(geom::sub(w[1], w[0]));
                    if seg >= left {
                        slot = geom::add(w[1], geom::scale(geom::sub(w[0], w[1]), left / seg.max(1e-6)));
                        left = -1.0;
                        break;
                    }
                    left -= seg;
                }
                if left > 0.0 && lab.trail.len() < 3 {
                    slot = b.cp;
                }
                let at = lab.away.iter().find(|w| w.0 == b.id).map_or(b.cp, |w| w.1);
                let d = geom::sub(slot, at);
                let m = geom::norm(d);
                let p = if m > 1e-6 {
                    geom::add(at, geom::scale(d, (6.5 * dt).min(m) / m))
                } else {
                    at
                };
                lab.away.retain(|w| w.0 != b.id);
                lab.away.push((b.id, p));
                if geom::norm(geom::sub(foe, p)) < radius(f, o) + 0.34 && t >= lab.ready_at(b.id) && !f.balls[o].held {
                    lab.set_ready(b.id, t + beat);
                    let away = geom::sub(foe, p);
                    if f.damage(k, o, 4.0, "conga", p, b.id) {
                        f.knock(o, if geom::norm(away) > 1e-3 { away } else { [0.0, 1.0] }, 1.2);
                    }
                    f.ev("conga_hit", k as i64, vec![iv(b.id), fv(p[0]), fv(p[1])]);
                }
            }
        } else {
            lab.conga = 0.0;
            lab.away.clear();
            lab.trail.clear();
            f.ev("fx_conga_end", k as i64, vec![]);
        }
    }
    // ---- the great serpent hunts
    if has(f, "FA4")
        && let Some(b) = baskets(f, k).first().cloned()
        && t >= b.t_drop + 2.0 * beat
        && lab.king.is_none()
    {
        let foe = f.balls[o].p;
        let at = lab.away.iter().find(|w| w.0 == b.id).map_or(b.cp, |w| w.1);
        let d = geom::sub(foe, at);
        let m = geom::norm(d);
        let mut p = at;
        let still = lab.rearing(b.id) || b.strike.is_some() || t < lab.serpent_rest;
        if !still && m > 1.25 {
            p = geom::add(at, geom::scale(d, (2.15 * dt).min(m - 1.25) / m));
        }
        lab.away.retain(|w| w.0 != b.id);
        lab.away.push((b.id, p));
        if !still && m <= 1.7 && t >= lab.ready_at(b.id) && !stunned(f, k) {
            rear(
                f,
                k,
                &mut lab,
                b.id,
                0.5 * beat,
                0.22 * beat,
                [2.0, 9.0, 1.6, 0.26],
                "fang",
                1.5,
            );
            lab.serpent_rest = t + 1.2 * beat;
        }
    }
    // ---- the cobras held away from their baskets stand where the try-outs put them
    for &(id, p) in &lab.away {
        if let Some(b) = basket_mut(f, k, id)
            && b.strike.is_none()
        {
            b.cp = p;
        }
    }
    // ---- rears: the aim follows, locks, and the cobra goes
    let mut go = Vec::new();
    let mut rears = std::mem::take(&mut lab.rears);
    rears.retain_mut(|q| {
        let Some(cp) = cobra_pos(f, k, q.id) else {
            return false;
        };
        if !q.locked {
            let to = ahead(f, k, cp, (q.t_go - t).max(0.0) + LUNGE);
            let d = geom::sub(to, cp);
            q.aim = dmath::atan2(d[1], d[0]);
            q.len = clamp(geom::norm(d) + 0.45, 0.8, q.reach);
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
                    fv(q.head),
                ];
                f.ev("fx_aim", k as i64, data);
                let lane = Shape::Line {
                    p0: cp,
                    u,
                    len: q.len,
                    half: q.head,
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
    lab.rears = rears;
    for q in go {
        if let Some(b) = basket_mut(f, k, q.id) {
            b.strike = Some(Strike {
                t0: t,
                t_hit: t + LUNGE,
                t_end: t + LUNGE * 2.6,
                aim: q.aim,
                len: q.len,
                // the try-outs test their own bites
                done: true,
            });
            f.ev("strike", k as i64, vec![iv(q.id), fv(q.aim), fv(q.len), fv(LUNGE)]);
            lab.bites.push(Bite {
                id: q.id,
                t_hit: t + LUNGE,
                aim: q.aim,
                len: q.len,
                dmg: q.dmg,
                knock: q.knock,
                head: q.head,
                kind: q.kind,
                rest: q.rest,
            });
        }
    }
    let (due, later): (Vec<_>, Vec<_>) = lab.bites.iter().partition(|b| t >= b.t_hit);
    lab.bites = later;
    for b in due {
        bite(f, k, &mut lab, b);
    }
    // ---- the bodyguard strikes
    if let Some(t_go) = lab.guard
        && t >= t_go
    {
        lab.guard = None;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let d = geom::sub(foe, me);
        let u = unit(d);
        let mut landed = false;
        if geom::norm(d) < 2.0 * r + 0.95 && !f.balls[o].held {
            landed = f.damage(k, o, 5.0, "guard", geom::add(me, geom::scale(u, r)), 0);
            if landed {
                f.knock(o, u, 2.4);
            }
        }
        f.ev(
            "guard",
            k as i64,
            vec![fv(dmath::atan2(u[1], u[0])), iv(i64::from(landed))],
        );
    }
    // ---- spits let go
    let (due, later): (Vec<_>, Vec<_>) = lab.spits.iter().partition(|s| t >= s.1);
    lab.spits = later;
    for (id, _) in due {
        let Some(cp) = cobra_pos(f, k, id) else {
            continue;
        };
        let speed = 7.0;
        let mut to = f.balls[o].p;
        for _ in 0..2 {
            to = ahead(f, k, cp, geom::norm(geom::sub(to, cp)) / speed);
        }
        let u = unit(geom::sub(to, cp));
        let gid = lab.next_glob;
        lab.next_glob += 1;
        lab.globs.push(Glob {
            id: gid,
            p: cp,
            u,
            speed,
            dmg: 2.2,
            rad: 0.22,
            knock: 0.5,
            kind: "spit",
        });
        f.ev(
            "spit",
            k as i64,
            vec![iv(gid), fv(cp[0]), fv(cp[1]), fv(u[0]), fv(u[1]), fv(speed), iv(id)],
        );
    }
    // ---- globs and darts fly
    let mut globs = std::mem::take(&mut lab.globs);
    globs.retain_mut(|g| {
        g.p = geom::add(g.p, geom::scale(g.u, g.speed * dt));
        let foe = f.balls[o].p;
        if geom::norm(geom::sub(foe, g.p)) < radius(f, o) + g.rad && !f.balls[o].held {
            let landed = f.damage(k, o, g.dmg, g.kind, g.p, 0);
            if landed {
                f.knock(o, g.u, g.knock);
            }
            f.ev(
                "glob_hit",
                k as i64,
                vec![iv(g.id), fv(g.p[0]), fv(g.p[1]), iv(i64::from(landed))],
            );
            return false;
        }
        if g.p[0].abs() > a || g.p[1].abs() > a {
            f.ev("glob_out", k as i64, vec![iv(g.id), fv(g.p[0]), fv(g.p[1])]);
            return false;
        }
        true
    });
    lab.globs = globs;
    // ---- the blowpipe swings after the enemy
    if let Some((t0, t1, aim, n)) = lab.pipe {
        if t >= t1 + 0.25 * beat {
            lab.pipe = None;
            f.ev("fx_pipe_end", k as i64, vec![]);
        } else {
            let d = geom::sub(f.balls[o].p, f.balls[k].p);
            let want = dmath::atan2(d[1], d[0]);
            let turn = geom::radians(if t < t0 { 720.0 } else { 80.0 }) * dt;
            lab.pipe = Some((t0, t1, aim + clamp(geom::wrap(want - aim), -turn, turn), n));
        }
    }
    // ---- the hatchlings chase
    if !lab.brood.is_empty() {
        let (t0, t1) = lab.brood_t;
        if t >= t1 {
            lab.brood.clear();
            f.ev("fx_brood_end", k as i64, vec![]);
        } else if t >= t0 {
            let foe = f.balls[o].p;
            let n = lab.brood.len();
            for i in 0..n {
                if !lab.brood[i].1 {
                    continue;
                }
                let ang = dmath::TAU * i as f64 / n as f64;
                let tgt = geom::add(foe, [0.3 * dmath::cos(ang), 0.3 * dmath::sin(ang)]);
                let d = geom::sub(tgt, lab.brood[i].0);
                let m = geom::norm(d);
                if m > 1e-6 {
                    lab.brood[i].0 = geom::add(lab.brood[i].0, geom::scale(d, (2.0 * dt).min(m) / m));
                }
                let p = lab.brood[i].0;
                if geom::norm(geom::sub(foe, p)) < radius(f, o) + 0.12 && !f.balls[o].held {
                    lab.brood[i].1 = false;
                    f.damage(k, o, 1.0, "hatchling", p, i as i64);
                    f.ev("brood_hit", k as i64, vec![iv(i as i64), fv(p[0]), fv(p[1])]);
                }
            }
        }
    }
    // ---- charmed: the enemy is walked to the nearest cobra, swaying
    if let Some((t0, t1, at)) = lab.charm {
        if t >= t1 || f.balls[o].held {
            lab.charm = None;
            f.ev("fx_charm_end", k as i64, vec![]);
        } else {
            let goal = baskets(f, k)
                .iter()
                .filter(|b| risen(f, b))
                .map(|b| b.home)
                .min_by(|p, q| geom::norm(geom::sub(*p, at)).total_cmp(&geom::norm(geom::sub(*q, at))))
                .unwrap_or(f.balls[k].p);
            let d = geom::sub(goal, at);
            let m = geom::norm(d);
            let mut p = at;
            if m > 1.0 {
                let u = geom::div(d, m);
                let sway = 0.9 * dmath::cos(dmath::TAU * (t - t0) / (2.0 * beat));
                p = geom::add(
                    at,
                    geom::scale(geom::add(geom::scale(u, 1.5), geom::scale(perp(u), sway)), dt),
                );
                p = in_ring(f, p, radius(f, o));
                let sp = geom::norm(f.balls[o].v).max(1e-6);
                f.balls[o].v = geom::scale(u, sp);
            }
            f.balls[o].p = p;
            f.balls[o].boost = 0.0;
            lab.charm = Some((t0, t1, p));
        }
    }
    f.brain.flute[k] = lab;
}

/// A special move of the Flute's that a try-out replaces; `false`: today's move goes ahead.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let busy = f.brain.flute[k].busy(t) || f.brain.flute[k].pipe.is_some() || f.brain.flute[k].charm.is_some();
    match ab.kind {
        AbilityKind::Haste => {
            if busy && ["FT1", "FT2", "FT3"].iter().any(|c| has(f, c)) {
                return true;
            }
            if has(f, "FT1") {
                let d = geom::sub(foe, me);
                f.brain.flute[k].pipe = Some((t + 0.5 * beat, t + 4.5 * beat, dmath::atan2(d[1], d[0]), 0));
                f.ev("blowpipe", k as i64, vec![fv(0.5 * beat), fv(4.0 * beat)]);
            } else if has(f, "FT2") {
                let mut homes: Vec<V2> = baskets(f, k).iter().map(|b| b.home).collect();
                if homes.is_empty() {
                    homes.push(me);
                }
                let mut brood = Vec::new();
                for (j, h) in homes.iter().enumerate() {
                    for i in 0..5 {
                        let ang = dmath::TAU * (f64::from(i) / 5.0) + j as f64;
                        brood.push((geom::add(*h, [0.3 * dmath::cos(ang), 0.3 * dmath::sin(ang)]), true));
                    }
                }
                let mut data = vec![iv(homes.len() as i64), fv(0.5 * beat), fv(5.0 * beat)];
                for h in &homes {
                    data.push(fv(h[0]));
                    data.push(fv(h[1]));
                }
                f.ev("hatch", k as i64, data);
                f.brain.flute[k].brood = brood;
                f.brain.flute[k].brood_t = (t + 0.5 * beat, t + 5.5 * beat);
            } else if has(f, "FT3") {
                f.brain.flute[k].corners = Some((t, 0, Vec::new(), false));
                f.ev("corners", k as i64, vec![fv(4.5 * beat)]);
            } else {
                return false;
            }
            true
        }
        AbilityKind::Dance => {
            if busy && ["FD1", "FD2", "FD3"].iter().any(|c| has(f, c)) {
                return true;
            }
            if has(f, "FD1") {
                let d = geom::sub(me, foe);
                f.brain.flute[k].dance = Some((t, dmath::atan2(d[1], d[0]) + 0.5, false));
                f.ev("dance", k as i64, vec![fv(3.0 * beat), fv(4.0 * beat)]);
            } else if has(f, "FD2") {
                f.brain.flute[k].charm = Some((t, t + 4.0 * beat, foe));
                f.ev("charm", k as i64, vec![fv(4.0 * beat)]);
            } else if has(f, "FD3") {
                f.brain.flute[k].conga = t + 6.0 * beat;
                f.brain.flute[k].trail.clear();
                f.ev("conga", k as i64, vec![fv(6.0 * beat)]);
            } else {
                return false;
            }
            true
        }
        AbilityKind::Wave => {
            if busy && ["FP2", "FP3"].iter().any(|c| has(f, c)) {
                return true;
            }
            if has(f, "FP2") {
                for b in baskets(f, k).to_vec() {
                    take_basket(f, k, b.id);
                }
                let lab = &mut f.brain.flute[k];
                lab.rears.clear();
                lab.bites.clear();
                lab.away.clear();
                lab.toss.clear();
                let at = in_ring(f, geom::add(me, geom::scale(unit(geom::sub(foe, me)), 2.0 * r)), 0.6);
                let id = drop_basket(f, k, at, 99);
                f.ev("fx_size", k as i64, vec![iv(id), fv(2.3)]);
                f.ev("king", k as i64, vec![iv(id), fv(8.5 * beat), fv(at[0]), fv(at[1])]);
                f.brain.flute[k].king = Some((id, t + 8.5 * beat, t + beat));
            } else if has(f, "FP3") {
                f.balls[k].rad = Some(r * 0.55);
                f.brain.flute[k].needle = Some((4, t + 0.5 * beat, None));
                f.ev("piccolo", k as i64, vec![fv(7.0 * beat)]);
            } else {
                // the shriek is today's ring: what it does to the enemy is in `step`
                return false;
            }
            true
        }
        _ => false,
    }
}

/// What a FLUTE with try-outs wants for this step, when a try-out has a say (`None`: its starter's footwork).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let lab = &f.brain.flute[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    if lab.pipe.is_some() || lab.charm.is_some() || lab.hop.is_some() || lab.needle.is_some() || lab.corners.is_some() {
        return Some(stand);
    }
    if t < lab.conga {
        // it runs at the enemy and round it, the line behind it
        let past = geom::add(v.foe, geom::scale(v.tg, 0.95));
        let beyond = geom::add(past, geom::scale(v.u, 0.9));
        return Some(Want {
            dir: unit(geom::sub(beyond, v.me)),
            pace: 1.35,
            turn: 520.0,
            accel: 30.0,
            ropes: true,
        });
    }
    let homes: Vec<(V2, bool)> = baskets(f, k).iter().map(|b| (b.home, risen(f, b))).collect();
    if has(f, "FS1") && !homes.is_empty() {
        // the nest: it keeps its baskets between itself and the enemy
        let n = homes.len() as f64;
        let c = geom::div(homes.iter().fold([0.0, 0.0], |s, h| geom::add(s, h.0)), n);
        let back = geom::sub(c, v.foe);
        let goal = geom::add(
            c,
            geom::scale(unit(if geom::norm(back) > 0.1 { back } else { v.tg }), 0.95),
        );
        let to = geom::sub(goal, v.me);
        let far = geom::norm(to);
        return Some(Want {
            dir: if far > 0.15 { unit(to) } else { v.tg },
            pace: clamp(far / 0.5, 0.25, 1.15),
            turn: 620.0,
            accel: 16.0,
            ropes: true,
        });
    }
    if has(f, "FS2") {
        // the lure: a risen cobra between it and the enemy, and the Flute just out of reach behind it
        let up: Vec<V2> = homes.iter().filter(|h| h.1).map(|h| h.0).collect();
        if let Some(bk) = up
            .iter()
            .min_by(|p, q| geom::norm(geom::sub(**p, v.me)).total_cmp(&geom::norm(geom::sub(**q, v.me))))
        {
            let back = geom::sub(*bk, v.foe);
            let goal = geom::add(
                *bk,
                geom::scale(unit(if geom::norm(back) > 0.1 { back } else { v.u }), 1.3),
            );
            let to = geom::sub(goal, v.me);
            let far = geom::norm(to);
            return Some(Want {
                dir: if far > 0.15 { unit(to) } else { v.tg },
                pace: clamp(far / 0.5, 0.3, 1.2),
                turn: 620.0,
                accel: 16.0,
                ropes: true,
            });
        }
        return Some(blocks::circle(v, 2.2, 0.95));
    }
    if has(f, "FS3") {
        // the trapper: before each basket it runs to where the enemy is going, then it slips away
        let ph = (lab.kb.rem_euclid(4)) as f64 + (t - lab.t_kb) / v.beat;
        if ph >= 2.3 {
            return Some(blocks::cut_off(v, 0.2, 1.35));
        }
        return Some(blocks::circle(v, 2.4, 1.0));
    }
    None
}
