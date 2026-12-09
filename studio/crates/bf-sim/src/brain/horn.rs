//! FRENCH HORN's rework try-outs: the workbench behind its rework page. A HORN in a form past its merged one, in a
//! fight whose `lab` rule names codes, fights with the ideas those codes stand for. Nothing here is the HORN's
//! form 2 yet: the picks are built from this once they are made, and the rest goes.
//!
//! Every main attack here is new (the echo call is off while one is on):
//! - `CA1` the hunt: hounds leap from the bell, course after the enemy and pounce.
//! - `CA2` bell to the wall: its bell points backward, so it banks every shot off the rope behind it.
//! - `CA3` the hand in the bell: the copper hand boxes, jab, jab, hook.
//! - `CA4` uncoiled: its tubing lashes across an arc, and the far end is where it hurts.
//! - `CA5` the off-stage horn: a second horn stands on the floor and a line of sound strikes between the two.
//!
//! `CS1` to `CS3` are its footwork, `CB1` to `CB3` add-ons, `CT`, `CR` and `CF` its three special moves.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_HOUND: f64 = 4.9;
const DMG_BANK: f64 = 5.3;
const DMG_BANK_WALL: f64 = 1.2;
const DMG_JAB: f64 = 2.1;
const DMG_HOOK: f64 = 5.2;
const DMG_LASH: f64 = 2.4;
const DMG_TIP: f64 = 5.4;
const DMG_WIRE: f64 = 9.5;
const DMG_CRACK: f64 = 2.5;
const DMG_CHORD: f64 = 4.5;
const DMG_DART: f64 = 2.0;
const DMG_MUTE: f64 = 9.5;
const DMG_PLUG: f64 = 1.2;
const DMG_RIP: [f64; 2] = [6.5, 5.0];
const DMG_WALL: f64 = 7.0;
const DMG_PIN: f64 = 5.0;
const DMG_SECTION: f64 = 6.0;
const DMG_CROSS: f64 = 9.0;
const DMG_VALVE: f64 = 3.5;
const DMG_OUT: f64 = 5.0;

/// The hounds: how fast they run (times the shared speed), how sharply they turn, how far they pounce.
const HOUND_PACE: f64 = 1.45;
const HOUND_TURN: f64 = 200.0;
const POUNCE: f64 = 1.9;
/// A banked shot's speed.
const SHOT: f64 = 10.0;
/// The glove's reach, from the Horn's centre.
const JAB_REACH: f64 = 2.0;
const HOOK_REACH: f64 = 2.9;
/// The lash: its length, where its tip begins, half its arc.
const LASH_R: f64 = 3.0;
const TIP_IN: f64 = 1.9;
const LASH_HALF: f64 = 0.96;
const LASH_T: f64 = 0.18;
/// The water: a puddle's radius.
const PUDDLE_R: f64 = 0.85;
/// The wall of sound: how fast it crosses, half its door.
const WALL_SPEED: f64 = 3.4;
const DOOR_HALF: f64 = 0.8;

/// A hound out of the bell.
#[derive(Clone, Copy, Debug)]
struct Hound {
    id: i64,
    p: V2,
    th: f64,
    /// 0 it runs, 1 it crouches, 2 it pounces, 3 it gathers itself.
    state: u8,
    t_state: f64,
    t_die: f64,
    from: V2,
    hit: bool,
    t_ev: f64,
}

/// A banked shot being aimed: the rope it goes to and where it comes back to.
#[derive(Clone, Copy, Debug)]
struct Aim {
    id: i64,
    t_lock: f64,
    t_go: f64,
    wall: V2,
    to: V2,
    locked: bool,
}

/// Something the Horn has shot: a banked note, a stopped note sent back, the mute.
#[derive(Clone, Copy, Debug)]
struct Shot {
    id: i64,
    p: V2,
    u: V2,
    speed: f64,
    dmg: f64,
    grow: f64,
    rad: f64,
    knock: f64,
    walls: i64,
    max_walls: i64,
    /// It only hits once it has met this many ropes.
    live_after: i64,
    /// Where it turns to at its first rope (a banked shot's second leg).
    next_u: Option<V2>,
    kind: &'static str,
}

/// A punch wound up.
#[derive(Clone, Copy, Debug)]
struct Punch {
    hook: bool,
    t_lock: f64,
    t_hit: f64,
    aim: f64,
    locked: bool,
}

/// The lash wound up, then on its way across.
#[derive(Clone, Copy, Debug)]
struct Lash {
    t_lock: f64,
    t_go: f64,
    aim: f64,
    dirn: f64,
    locked: bool,
    going: bool,
    prev: f64,
    hit: i64,
}

/// A straight shot of a special move being aimed (the mute, the plug).
#[derive(Clone, Copy, Debug)]
struct Wind {
    t_lock: f64,
    t_go: f64,
    aim: f64,
    locked: bool,
}

/// The Horn's own dash through the enemy.
#[derive(Clone, Copy, Debug)]
struct Dash {
    n: usize,
    t_lock: f64,
    t_go: f64,
    from: V2,
    to: V2,
    locked: bool,
    t_end: f64,
    hit: bool,
}

/// The wall of sound.
#[derive(Clone, Copy, Debug)]
struct Wall {
    /// 0 it crosses along x, 1 along y; `sign` its way.
    axis: usize,
    sign: f64,
    door: f64,
    t_go: f64,
    ahead: bool,
    done: bool,
}

/// One blast of the section across the ring.
#[derive(Clone, Copy, Debug)]
struct Blast {
    i: i64,
    /// 0 it runs along y (from the top or bottom rope), 1 along x.
    axis: usize,
    wall: i64,
    coord: f64,
    half: f64,
    dmg: f64,
    t_tell: f64,
    t_lock: f64,
    t_hit: f64,
    /// 0 waiting, 1 shown, 2 locked.
    state: u8,
}

/// The ride through the tubing.
#[derive(Clone, Copy, Debug)]
struct Tube {
    t_go: f64,
    caught: bool,
    t_in: f64,
    th0: f64,
    valves: i64,
}

/// What the try-outs remember for one fighter.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    ev_i: usize,
    kb: i64,
    t_kb: f64,
    next_id: i64,
    /// Main attacks thrown.
    n_att: i64,
    hounds: Vec<Hound>,
    aims: Vec<Aim>,
    shots: Vec<Shot>,
    punch: Option<Punch>,
    combo: i64,
    lash: Option<Lash>,
    lash_dir: f64,
    /// The off-stage horn: where it stands, its hop (from, to, start, end), the line's next strike.
    plant: Option<V2>,
    hop: Option<(V2, V2, f64, f64)>,
    wire: Option<f64>,
    /// The water: puddles (number, where, from when, until when).
    puddles: Vec<(i64, V2, f64, f64)>,
    crack_ready: f64,
    /// The chord: voices sounding, when the last joined, when the full chord lands.
    chord: i64,
    t_chord: f64,
    chord_due: Option<f64>,
    /// The stopped horn: until when, when the last note went back.
    stop_until: f64,
    t_dart: f64,
    mute: Option<Wind>,
    plug_aim: Option<Wind>,
    /// The plug on the enemy: until when, its next squeeze.
    plug: Option<(f64, f64)>,
    rip_until: f64,
    dash: Option<Dash>,
    wall: Option<Wall>,
    /// The flick done right: ropes the flung enemy has met, until when they count.
    pin: (i64, f64),
    /// No second rope counts before this (a corner is two ropes at once).
    t_pin: f64,
    section: Vec<Blast>,
    tube: Option<Tube>,
}

impl Lab {
    /// A special move has the Horn itself: it stands and does not attack.
    fn busy(&self) -> bool {
        self.mute.is_some() || self.plug_aim.is_some() || self.dash.is_some() || self.tube.is_some()
    }

    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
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

/// Whether the try-out `code` is switched on in this fight.
pub fn has(f: &Fight, code: &str) -> bool {
    f.rules.lab.iter().any(|c| c == code)
}

/// Whether fighter `k` is a HORN fighting with its try-outs.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == "HORN"
}

/// Which new main attack it fights with, 1 to 5 (0: today's echo call).
fn main_attack(f: &Fight) -> i64 {
    (1..=5).find(|i| has(f, &format!("CA{i}"))).unwrap_or(0)
}

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Where the enemy will be `secs` from now, as the rework aims.
fn ahead(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    in_ring(f, geom::add(f.balls[o].p, lead(f, from, o, secs)), f.rules.r)
}

/// The banked shot from `me` that comes back to `to`: the point on the rope it goes to. It takes the rope behind
/// the Horn (away from the enemy) with the shortest way round.
fn bank(f: &Fight, me: V2, to: V2) -> V2 {
    let a = f.rules.a - 0.1;
    let mut best: Option<(f64, V2)> = None;
    for (axis, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
        let w = side * a;
        let mut mirror = to;
        mirror[axis] = 2.0 * w - to[axis];
        let d = geom::sub(mirror, me);
        if d[axis].abs() < 1e-6 {
            continue;
        }
        let s = (w - me[axis]) / d[axis];
        if !(0.0..=1.0).contains(&s) {
            continue;
        }
        let at = geom::add(me, geom::scale(d, s));
        if at[1 - axis].abs() > a {
            continue;
        }
        let behind = geom::dot(geom::sub(at, me), geom::sub(to, me)) < 0.0;
        let score = geom::norm(d) + if behind { 0.0 } else { 100.0 };
        if best.is_none_or(|b| score < b.0) {
            best = Some((score, at));
        }
    }
    best.map_or([me[0], a], |b| b.1)
}

/// A main attack was thrown: the water key empties itself after every fourth.
fn thrown(f: &mut Fight, k: usize, lab: &mut Lab) {
    lab.n_att += 1;
    if !has(f, "CB1") || lab.n_att % 4 != 0 {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let fly = 0.9 * beat;
    let at = ahead(f, k, me, fly);
    if lab.puddles.len() >= 2 {
        let gone = lab.puddles.remove(0).0;
        f.ev("fx_puddle_gone", k as i64, vec![iv(gone)]);
    }
    let id = lab.id();
    lab.puddles.push((id, at, t + fly, t + fly + 6.0 * beat));
    f.ev(
        "puddle",
        k as i64,
        vec![
            iv(id),
            fv(me[0]),
            fv(me[1]),
            fv(at[0]),
            fv(at[1]),
            fv(PUDDLE_R),
            fv(fly),
            fv(6.0 * beat),
        ],
    );
}

fn shoot(f: &mut Fight, k: usize, s: Shot, code: i64) {
    f.ev(
        "shot",
        k as i64,
        vec![
            iv(s.id),
            fv(s.p[0]),
            fv(s.p[1]),
            fv(s.u[0]),
            fv(s.u[1]),
            fv(s.speed),
            iv(code),
        ],
    );
}

/// The main attacks of a HORN with try-outs, on its sixteenth `k16`. `false`: today's echo call goes ahead.
pub fn tick(f: &mut Fight, k: usize, k16: i64) -> bool {
    if !on(f, k) {
        return false;
    }
    if super::horn2::which(f) > 0 {
        super::horn3::tick(f, k, k16);
        return super::horn2::tick(f, k, k16);
    }
    let main = main_attack(f);
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let mut lab = std::mem::take(&mut f.brain.horn[k]);
    let on_beat = k16 % 4 == 0;
    if on_beat {
        lab.kb = k16.div_euclid(4);
        lab.t_kb = t;
    }
    let kb = lab.kb;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let dist = geom::norm(geom::sub(foe, me));
    let free = !lab.busy();
    // the rip done right: everything comes twice as often
    let fast = t < lab.rip_until;
    match main {
        // ---- the hunt: a hound from the bell on every bar, two at most
        1 if on_beat
            && kb % (if fast { 2 } else { 4 }) == 0
            && free
            && lab.hounds.len() < (if fast { 3 } else { 2 }) =>
        {
            let u = unit(geom::sub(foe, me));
            let id = lab.id();
            let p = geom::add(me, geom::scale(u, 0.75));
            lab.hounds.push(Hound {
                id,
                p,
                th: ang(u),
                state: 0,
                t_state: t,
                t_die: t + 7.0 * beat,
                from: p,
                hit: false,
                t_ev: t,
            });
            f.ev("hound", k as i64, vec![iv(id), fv(p[0]), fv(p[1]), fv(ang(u))]);
            thrown(f, k, &mut lab);
        }
        // ---- bell to the wall: a banked shot every two beats
        2 if on_beat && (fast || kb % 2 == 0) && free && lab.aims.len() < (if fast { 2 } else { 1 }) => {
            let id = lab.id();
            lab.aims.push(Aim {
                id,
                t_lock: t + 0.7 * beat,
                t_go: t + beat,
                wall: me,
                to: foe,
                locked: false,
            });
            f.ev("fx_bank_aim", k as i64, vec![iv(id), fv(beat)]);
        }
        // ---- the hand in the bell: jab, jab, hook
        3 if free && lab.punch.is_none() => {
            if dist > 4.2 {
                lab.combo = 0;
            }
            let q = if fast { 0.5 } else { 1.0 };
            if lab.combo >= 2 && (on_beat || (fast && k16 % 2 == 0)) && dist < HOOK_REACH + 0.9 {
                lab.combo = 0;
                lab.punch = Some(Punch {
                    hook: true,
                    t_lock: t + 0.7 * q * beat,
                    t_hit: t + q * beat,
                    aim: ang(geom::sub(foe, me)),
                    locked: false,
                });
                f.ev("fx_punch_wind", k as i64, vec![iv(1), fv(q * beat)]);
                let u = unit(geom::sub(foe, me));
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u,
                        len: HOOK_REACH + 0.3,
                        half: 0.5,
                    },
                    t + q * beat,
                );
            } else if lab.combo < 2 && (fast || k16.rem_euclid(4) == 2) && dist < JAB_REACH + 0.5 {
                lab.combo += 1;
                lab.punch = Some(Punch {
                    hook: false,
                    t_lock: t + 0.38 * q * beat,
                    t_hit: t + 0.5 * q * beat,
                    aim: ang(geom::sub(foe, me)),
                    locked: false,
                });
                f.ev("fx_punch_wind", k as i64, vec![iv(0), fv(0.5 * q * beat)]);
            }
        }
        // ---- uncoiled: the lash every two beats, one way and then the other
        4 if on_beat && (fast || kb % 2 == 0) && free && lab.lash.is_none() && dist < LASH_R + 0.9 => {
            let q = if fast { 0.5 } else { 1.0 };
            lab.lash_dir = if lab.lash_dir > 0.0 { -1.0 } else { 1.0 };
            lab.lash = Some(Lash {
                t_lock: t + 0.7 * q * beat,
                t_go: t + q * beat,
                aim: ang(geom::sub(foe, me)),
                dirn: lab.lash_dir,
                locked: false,
                going: false,
                prev: 0.0,
                hit: 0,
            });
            f.ev("fx_lash_wind", k as i64, vec![fv(q * beat), fv(lab.lash_dir)]);
            let u = unit(geom::sub(foe, me));
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0: me,
                    u,
                    len: LASH_R,
                    half: 1.0,
                },
                t + q * beat + LASH_T,
            );
        }
        // ---- the off-stage horn: it hops to the enemy's far side, then the line strikes twice
        5 if free => {
            if lab.plant.is_none() {
                let at = in_ring(f, geom::add(me, geom::scale(unit(geom::sub(foe, me)), 2.2)), 0.5);
                lab.plant = Some(at);
                f.ev(
                    "fx_plant",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(at[0]), fv(at[1]), fv(0.6 * beat)],
                );
                lab.hop = Some((me, at, t, t + 0.6 * beat));
            }
            let ph = kb.rem_euclid(4);
            if on_beat && ph == 0 && lab.hop.is_none() {
                let from = lab.plant.unwrap_or(me);
                let fut = ahead(f, k, me, 0.8 * beat);
                let to = in_ring(f, geom::add(fut, geom::scale(unit(geom::sub(fut, me)), 1.7)), 0.5);
                lab.hop = Some((from, to, t, t + 0.8 * beat));
                f.ev(
                    "fx_plant",
                    k as i64,
                    vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(0.8 * beat)],
                );
            }
            let due = if fast {
                k16 % 2 == 0 && (1..=3).contains(&ph)
            } else {
                k16.rem_euclid(4) == 2 && (ph == 1 || ph == 2)
            };
            if due && lab.wire.is_none() && lab.hop.is_none() {
                lab.wire = Some(t + 0.5 * beat);
                f.ev("fx_wire_warn", k as i64, vec![fv(0.5 * beat)]);
                if let Some(pl) = lab.plant {
                    let d = geom::sub(pl, me);
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: me,
                            u: unit(d),
                            len: geom::norm(d),
                            half: 0.6,
                        },
                        t + 0.5 * beat,
                    );
                }
            }
        }
        _ => {}
    }
    f.brain.horn[k] = lab;
    main > 0
}

/// A straight strike from `from` along `aim`, `reach` long with a head of `head`: whether it lands, and how far out
/// it got.
#[allow(clippy::too_many_arguments)]
fn strike(
    f: &mut Fight,
    k: usize,
    from: V2,
    aim: f64,
    reach: f64,
    head: f64,
    dmg: f64,
    knock: f64,
    kind: &str,
) -> (bool, f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let u = dirv(aim);
    let along = clamp(geom::dot(geom::sub(foe, from), u), 0.0, reach);
    let c = geom::add(from, geom::scale(u, along));
    let dd = geom::norm(geom::sub(foe, c));
    let ro = radius(f, o);
    if dd < ro + head && !f.balls[o].held {
        let h = geom::add(foe, geom::scale(geom::sub(c, foe), ro / dd.max(1e-6)));
        let landed = f.damage(k, o, dmg, kind, h, 0);
        if landed {
            f.knock(o, u, knock);
        }
        return (landed, (along - ro).max(0.3));
    }
    (false, reach)
}

/// Everything in flight and under way for a HORN with try-outs, every step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if !on(f, k) {
        return;
    }
    super::horn3::step(f, k, dt);
    super::horn2::step(f, k, dt);
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let v_shared = f.rules.v;
    let mut lab = std::mem::take(&mut f.brain.horn[k]);
    // ---- what has happened since the last step
    while lab.ev_i < f.events.len() {
        let e = f.events[lab.ev_i].clone();
        lab.ev_i += 1;
        match e.kind.as_str() {
            "hit" if e.fields.len() >= 6 => {
                let (att, vic, d) = (int(&e.fields[0]), int(&e.fields[1]), num(&e.fields[2]));
                let kind = match &e.fields[5] {
                    Value::Str(s) => s.as_str(),
                    _ => "",
                };
                if att == k as i64 {
                    let main = matches!(kind, "hound" | "bank" | "jab" | "hook" | "lash" | "lash_tip" | "wire");
                    if main && has(f, "CB3") && lab.chord_due.is_none() {
                        // the chord: every hit of the main attack adds a voice, the fourth brings the section in
                        if t - lab.t_chord > 6.0 * beat {
                            lab.chord = 0;
                        }
                        lab.chord += 1;
                        lab.t_chord = t;
                        f.ev("fx_chord", k as i64, vec![iv(lab.chord)]);
                        if lab.chord >= 4 {
                            lab.chord_due = Some(t + 0.75 * beat);
                        }
                    }
                    if kind == "flick" && has(f, "CF1") {
                        lab.pin = (0, t + 2.6);
                    }
                }
                if vic == k as i64 && att == o as i64 && has(f, "CB2") {
                    // the cracked note: a real hit on the Horn makes it crack a note in the attacker's face
                    let raw = d / f.rules.dmg_scale.max(1e-6);
                    let foe = f.balls[o].p;
                    let me = f.balls[k].p;
                    if raw >= 1.5 && t >= lab.crack_ready && geom::norm(geom::sub(foe, me)) < 2.7 {
                        lab.crack_ready = t + 4.0 * beat;
                        let landed = f.damage(k, o, DMG_CRACK, "crack", foe, 0);
                        if landed {
                            f.knock(o, geom::sub(foe, me), 1.9);
                        }
                        f.ev("crack", k as i64, vec![fv(me[0]), fv(me[1]), iv(i64::from(landed))]);
                    }
                }
            }
            "block" if int(&e.fields[0]) == k as i64 && t < lab.stop_until && t >= lab.t_dart => {
                // the stopped horn sends every blocked hit back as a stopped note
                lab.t_dart = t + 0.12;
                let me = f.balls[k].p;
                let to = ahead(f, k, me, 0.25);
                let id = lab.id();
                let s = Shot {
                    id,
                    p: me,
                    u: unit(geom::sub(to, me)),
                    speed: 9.0,
                    dmg: DMG_DART,
                    grow: 0.0,
                    rad: 0.22,
                    knock: 0.5,
                    walls: 0,
                    max_walls: 0,
                    live_after: 0,
                    next_u: None,
                    kind: "stopped",
                };
                shoot(f, k, s, 1);
                lab.shots.push(s);
            }
            "rope" if int(&e.fields[0]) == o as i64 && t < lab.pin.1 && t >= lab.t_pin && e.fields.len() >= 5 => {
                lab.t_pin = t + 0.18;
                // the flick done right: the flung enemy pays at every rope it meets after the first, three at most
                lab.pin.0 += 1;
                let at = [num(&e.fields[3]), num(&e.fields[4])];
                if (2..=4).contains(&lab.pin.0) {
                    f.damage(k, o, DMG_PIN, "pinball", at, lab.pin.0);
                    f.ev("fx_pin", k as i64, vec![iv(lab.pin.0), fv(at[0]), fv(at[1])]);
                }
                if lab.pin.0 < 4 {
                    // off every rope it goes back across the ring, a little to one side, as fast as it came
                    let back = unit([-at[0], -at[1]]);
                    let side = if lab.pin.0 % 2 == 0 { 0.62 } else { -0.62 };
                    let dir = [back[0] - side * back[1], back[1] + side * back[0]];
                    f.knock(o, dir, 3.0);
                }
            }
            _ => {}
        }
    }
    if t < lab.pin.1 && (1..4).contains(&lab.pin.0) {
        // the pinball: between the ropes the flung enemy keeps flying (a ball this fast cannot steer)
        let ball = &mut f.balls[o];
        ball.stun = 0.0;
        ball.boost = ball.boost.max(2.3);
    }
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;

    // ---- the hounds
    let mut hounds = std::mem::take(&mut lab.hounds);
    for h in &mut hounds {
        match h.state {
            0 => {
                let to = geom::add(foe, lead(f, h.p, o, 0.22));
                let want = ang(geom::sub(to, h.p));
                let dth = geom::wrap(want - h.th);
                let lim = geom::radians(HOUND_TURN) * dt;
                h.th += clamp(dth, -lim, lim);
                h.p = in_ring(
                    f,
                    geom::add(h.p, geom::scale(dirv(h.th), HOUND_PACE * v_shared * dt)),
                    0.25,
                );
                if geom::norm(geom::sub(foe, h.p)) < 1.55 && dth.abs() < 0.6 && t < h.t_die && !held {
                    h.state = 1;
                    h.t_state = t + 0.5 * beat;
                    h.th = ang(geom::sub(ahead(f, k, h.p, 0.5 * beat), h.p));
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: h.p,
                            u: dirv(h.th),
                            len: POUNCE + 0.3,
                            half: 0.32,
                        },
                        h.t_state + 0.16,
                    );
                    f.ev(
                        "fx_hound_tell",
                        k as i64,
                        vec![iv(h.id), fv(h.p[0]), fv(h.p[1]), fv(h.th), fv(0.5 * beat)],
                    );
                }
            }
            1 if t >= h.t_state => {
                h.state = 2;
                h.t_state = t + 0.16;
                h.from = h.p;
                h.hit = false;
                f.ev(
                    "hound_pounce",
                    k as i64,
                    vec![iv(h.id), fv(h.p[0]), fv(h.p[1]), fv(h.th)],
                );
            }
            2 => {
                let s = clamp(1.0 - (h.t_state - t) / 0.16, 0.0, 1.0);
                h.p = in_ring(f, geom::add(h.from, geom::scale(dirv(h.th), POUNCE * s)), 0.25);
                if !h.hit && geom::norm(geom::sub(foe, h.p)) < ro + 0.27 && !held {
                    h.hit = true;
                    if f.damage(k, o, DMG_HOUND, "hound", h.p, h.id) {
                        f.knock(o, dirv(h.th), 0.9);
                    }
                }
                if t >= h.t_state {
                    h.state = 3;
                    h.t_state = t + beat;
                }
            }
            3 if t >= h.t_state => h.state = 0,
            _ => {}
        }
        if t >= h.t_ev {
            h.t_ev = t + 0.05;
            f.ev(
                "fx_hound",
                k as i64,
                vec![iv(h.id), fv(h.p[0]), fv(h.p[1]), fv(h.th), iv(i64::from(h.state))],
            );
        }
    }
    hounds.retain(|h| {
        let gone = t >= h.t_die && (h.state == 0 || h.state == 3);
        if gone {
            f.ev("fx_hound_gone", k as i64, vec![iv(h.id), fv(h.p[0]), fv(h.p[1])]);
        }
        !gone
    });
    lab.hounds = hounds;

    // ---- banked shots being aimed
    let mut aims = std::mem::take(&mut lab.aims);
    for am in &mut aims {
        if !am.locked {
            let mut to = foe;
            for _ in 0..2 {
                let w = bank(f, me, to);
                let fly = (geom::norm(geom::sub(w, me)) + geom::norm(geom::sub(to, w))) / SHOT;
                to = ahead(f, k, me, (am.t_go - t).max(0.0) + fly);
            }
            am.to = to;
            am.wall = bank(f, me, to);
            if t >= am.t_lock {
                am.locked = true;
                let d = geom::sub(am.to, am.wall);
                let fly = (geom::norm(geom::sub(am.wall, me)) + geom::norm(d)) / SHOT;
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: am.wall,
                        u: unit(d),
                        len: geom::norm(d) + 1.2,
                        half: 0.34,
                    },
                    am.t_go + fly,
                );
                f.ev(
                    "fx_bank_lock",
                    k as i64,
                    vec![iv(am.id), fv(am.wall[0]), fv(am.wall[1]), fv(am.to[0]), fv(am.to[1])],
                );
            }
        }
        if t >= am.t_go {
            let s = Shot {
                id: am.id,
                p: me,
                u: unit(geom::sub(am.wall, me)),
                speed: SHOT,
                dmg: DMG_BANK,
                grow: DMG_BANK_WALL,
                rad: 0.3,
                knock: 1.6,
                walls: 0,
                max_walls: 3,
                live_after: 1,
                next_u: Some(unit(geom::sub(am.to, am.wall))),
                kind: "bank",
            };
            shoot(f, k, s, 0);
            lab.shots.push(s);
            thrown(f, k, &mut lab);
        }
    }
    aims.retain(|am| t < am.t_go);
    lab.aims = aims;

    // ---- everything shot
    let lim = a - 0.1;
    let mut shots = std::mem::take(&mut lab.shots);
    shots.retain_mut(|s| {
        s.p = geom::add(s.p, geom::scale(s.u, s.speed * dt));
        let mut met = false;
        for ax in 0..2 {
            if s.p[ax].abs() > lim {
                s.p[ax] = lim * s.p[ax].signum();
                s.u[ax] = -s.u[ax];
                met = true;
            }
        }
        if met {
            s.walls += 1;
            if let Some(nu) = s.next_u.take() {
                s.u = nu;
            }
            if s.walls > s.max_walls {
                f.ev("fx_shot_gone", k as i64, vec![iv(s.id), fv(s.p[0]), fv(s.p[1]), iv(0)]);
                return false;
            }
            f.ev(
                "fx_shot_bounce",
                k as i64,
                vec![iv(s.id), fv(s.p[0]), fv(s.p[1]), fv(s.u[0]), fv(s.u[1]), iv(s.walls)],
            );
        }
        let foe = f.balls[o].p;
        if s.walls >= s.live_after && geom::norm(geom::sub(foe, s.p)) < ro + s.rad && !f.balls[o].held {
            let dmg = s.dmg + s.grow * (s.walls - s.live_after) as f64;
            let landed = f.damage(k, o, dmg, s.kind, s.p, s.walls);
            if landed {
                f.knock(o, s.u, s.knock);
            }
            f.ev(
                "fx_shot_gone",
                k as i64,
                vec![iv(s.id), fv(s.p[0]), fv(s.p[1]), iv(1 + i64::from(landed))],
            );
            return false;
        }
        true
    });
    lab.shots = shots;

    // ---- the hand in the bell
    if let Some(mut pn) = lab.punch {
        if !pn.locked {
            let secs = (pn.t_hit - t).max(0.0);
            pn.aim = ang(geom::sub(ahead(f, k, me, secs), me));
            if t >= pn.t_lock {
                pn.locked = true;
                f.ev("fx_punch_lock", k as i64, vec![iv(i64::from(pn.hook)), fv(pn.aim)]);
            }
        }
        lab.punch = Some(pn);
        if t >= pn.t_hit {
            let (reach, head, dmg, knock, kind) = if pn.hook {
                (HOOK_REACH, 0.42, DMG_HOOK, 2.2, "hook")
            } else {
                (JAB_REACH, 0.3, DMG_JAB, 0.5, "jab")
            };
            let (landed, ext) = strike(f, k, me, pn.aim, reach, head, dmg, knock, kind);
            f.ev(
                "punch",
                k as i64,
                vec![iv(i64::from(pn.hook)), fv(pn.aim), fv(ext), iv(i64::from(landed))],
            );
            lab.punch = None;
            thrown(f, k, &mut lab);
        }
    }

    // ---- the lash
    if let Some(mut l) = lab.lash {
        if !l.locked {
            l.aim = ang(geom::sub(ahead(f, k, me, (l.t_go - t).max(0.0)), me));
            if t >= l.t_lock {
                l.locked = true;
                f.ev("fx_lash_lock", k as i64, vec![fv(l.aim)]);
            }
        }
        if !l.going && t >= l.t_go {
            l.going = true;
            l.prev = l.aim - l.dirn * LASH_HALF;
            f.ev(
                "lash",
                k as i64,
                vec![fv(l.prev), fv(l.aim + l.dirn * LASH_HALF), fv(LASH_T), fv(l.dirn)],
            );
        }
        let mut over = false;
        if l.going {
            let s = clamp((t - l.t_go) / LASH_T, 0.0, 1.0);
            let cur = l.aim - l.dirn * LASH_HALF + l.dirn * 2.0 * LASH_HALF * s;
            let rel = geom::sub(foe, me);
            let d = geom::norm(rel);
            if l.hit == 0 && !held && d - ro < LASH_R && d > 0.2 {
                let half = clamp(ro / d, 0.05, 0.7);
                if geom::swept(l.prev, cur - l.prev, ang(rel), half) {
                    let tip = d >= TIP_IN;
                    let (dmg, knock, kind) = if tip {
                        (DMG_TIP, 1.9, "lash_tip")
                    } else {
                        (DMG_LASH, 0.7, "lash")
                    };
                    let at = geom::add(foe, geom::scale(unit(rel), -ro));
                    if f.damage(k, o, dmg, kind, at, 0) {
                        f.knock(o, geom::scale(perp(unit(rel)), l.dirn), knock);
                    }
                    l.hit = if tip { 2 } else { 1 };
                    f.ev("fx_lash_hit", k as i64, vec![iv(l.hit), fv(at[0]), fv(at[1])]);
                }
            }
            l.prev = cur;
            over = s >= 1.0;
        }
        lab.lash = Some(l);
        if over {
            lab.lash = None;
            thrown(f, k, &mut lab);
        }
    }

    // ---- the off-stage horn
    if let Some((_, to, _, t1)) = lab.hop
        && t >= t1
    {
        lab.plant = Some(to);
        lab.hop = None;
        f.ev("fx_plant_land", k as i64, vec![fv(to[0]), fv(to[1])]);
    }
    if let Some(t_hit) = lab.wire
        && t >= t_hit
    {
        lab.wire = None;
        let mut landed = false;
        if let (Some(pl), None) = (lab.plant, lab.hop) {
            let c = geom::seg_pt(foe, me, pl);
            let off = geom::sub(foe, c);
            let dd = geom::norm(off);
            if dd < ro + 0.5 && !held {
                let h = geom::add(foe, geom::scale(off, -ro / dd.max(1e-6)));
                landed = f.damage(k, o, DMG_WIRE, "wire", h, 0);
                if landed {
                    let side = if dd > 1e-3 {
                        unit(off)
                    } else {
                        perp(unit(geom::sub(pl, me)))
                    };
                    f.knock(o, side, 1.5);
                }
            }
            f.ev(
                "wire",
                k as i64,
                vec![iv(i64::from(landed)), fv(me[0]), fv(me[1]), fv(pl[0]), fv(pl[1])],
            );
            thrown(f, k, &mut lab);
        }
    }

    // ---- the water on the floor
    lab.puddles.retain(|pd| {
        if t >= pd.3 {
            f.ev("fx_puddle_gone", k as i64, vec![iv(pd.0)]);
        }
        t < pd.3
    });
    if lab
        .puddles
        .iter()
        .any(|pd| t >= pd.2 && geom::norm(geom::sub(foe, pd.1)) < PUDDLE_R + 0.15)
    {
        f.balls[o].slow = f.balls[o].slow.max(0.1);
        f.balls[o].slow_mult = 0.5;
    }

    // ---- the chord lands
    if let Some(due) = lab.chord_due
        && t >= due
    {
        lab.chord_due = None;
        lab.chord = 0;
        let landed = !held && f.damage(k, o, DMG_CHORD, "chord", foe, 0);
        if landed {
            f.balls[o].stun = f.balls[o].stun.max(0.5 * beat);
        }
        f.ev("chord", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(i64::from(landed))]);
    }

    // ---- the stopped horn opens again
    if lab.stop_until > 0.0 && t >= lab.stop_until {
        lab.stop_until = 0.0;
        let d = geom::sub(foe, me);
        let near = geom::norm(d) < 2.0;
        if near && !held {
            f.knock(o, d, 1.6);
        }
        f.ev("fx_stop_end", k as i64, vec![iv(i64::from(near))]);
    }

    // ---- the mute
    if let Some(mut w) = lab.mute {
        if !w.locked {
            w.aim = ang(geom::sub(ahead(f, k, me, (w.t_go - t).max(0.0) + 0.15), me));
            if t >= w.t_lock {
                w.locked = true;
                f.ev("fx_mute_lock", k as i64, vec![fv(w.aim)]);
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: dirv(w.aim),
                        len: 8.0,
                        half: 0.45,
                    },
                    w.t_go + 0.3,
                );
            }
        }
        lab.mute = Some(w);
        if t >= w.t_go {
            lab.mute = None;
            let id = lab.id();
            let s = Shot {
                id,
                p: geom::add(me, geom::scale(dirv(w.aim), 0.5)),
                u: dirv(w.aim),
                speed: 13.0,
                dmg: DMG_MUTE,
                grow: 0.0,
                rad: 0.4,
                knock: 2.6,
                walls: 0,
                max_walls: 1,
                live_after: 0,
                next_u: None,
                kind: "mute",
            };
            shoot(f, k, s, 2);
            lab.shots.push(s);
            // the kick sends the Horn back
            f.knock(k, geom::scale(dirv(w.aim), -1.0), 0.9);
        }
    }

    // ---- the plug
    if let Some(mut w) = lab.plug_aim {
        if !w.locked {
            w.aim = ang(geom::sub(ahead(f, k, me, (w.t_go - t).max(0.0)), me));
            if t >= w.t_lock {
                w.locked = true;
                f.ev("fx_plug_lock", k as i64, vec![fv(w.aim)]);
            }
        }
        lab.plug_aim = Some(w);
        if t >= w.t_go {
            lab.plug_aim = None;
            let (landed, ext) = strike(f, k, me, w.aim, 4.6, 0.45, DMG_PLUG, 0.2, "plug");
            if landed {
                lab.plug = Some((t + 5.0 * beat, t + beat));
            }
            f.ev(
                "plug_out",
                k as i64,
                vec![fv(w.aim), fv(ext), iv(i64::from(landed)), fv(5.0 * beat)],
            );
        }
    }
    if let Some((until, next)) = lab.plug {
        f.balls[o].slow = f.balls[o].slow.max(0.1);
        f.balls[o].slow_mult = 0.5;
        if t >= next && t < until + 1e-6 {
            f.damage(k, o, DMG_PLUG, "plug", foe, 1);
            f.ev("fx_squeeze", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            lab.plug = Some((until, next + beat));
        }
        if t >= until {
            lab.plug = None;
            f.ev("fx_plug_off", k as i64, vec![]);
        }
    }

    // ---- the rip through
    if let Some(mut d) = lab.dash {
        if !d.locked {
            let to = ahead(f, k, me, (d.t_go - t).max(0.0) + 0.1);
            let u = unit(geom::sub(to, me));
            // on through the enemy to the rope beyond
            let lim = a - r - 0.02;
            let mut far = f64::MAX;
            for ax in 0..2 {
                if u[ax].abs() > 1e-6 {
                    let w = lim * u[ax].signum();
                    far = far.min((w - me[ax]) / u[ax]);
                }
            }
            d.from = me;
            d.to = geom::add(me, geom::scale(u, far.max(0.5)));
            if t >= d.t_lock {
                d.locked = true;
                let way = geom::sub(d.to, d.from);
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: d.from,
                        u: unit(way),
                        len: geom::norm(way),
                        half: 0.62,
                    },
                    d.t_go + 0.3,
                );
                f.ev(
                    "fx_rip_lock",
                    k as i64,
                    vec![iv(d.n as i64), fv(d.from[0]), fv(d.from[1]), fv(d.to[0]), fv(d.to[1])],
                );
            }
        }
        if t >= d.t_go {
            let way = geom::sub(d.to, d.from);
            let len = geom::norm(way).max(1e-6);
            if d.t_end == 0.0 {
                d.t_end = d.t_go + len / 15.0;
                f.ev(
                    "rip_go",
                    k as i64,
                    vec![
                        iv(d.n as i64),
                        fv(d.from[0]),
                        fv(d.from[1]),
                        fv(d.to[0]),
                        fv(d.to[1]),
                        fv(len / 15.0),
                    ],
                );
            }
            let s = clamp((t - d.t_go) / (d.t_end - d.t_go).max(1e-6), 0.0, 1.0);
            let p = geom::add(d.from, geom::scale(way, s));
            f.balls[k].p = p;
            f.balls[k].v = geom::scale(unit(way), v_shared);
            f.balls[k].boost = 0.0;
            if !d.hit && geom::norm(geom::sub(foe, p)) < r + ro && !held {
                d.hit = true;
                if f.damage(k, o, DMG_RIP[d.n], "rip", foe, d.n as i64) {
                    let side = geom::dot(geom::sub(foe, p), perp(unit(way)));
                    f.knock(
                        o,
                        geom::scale(perp(unit(way)), if side < 0.0 { -1.0 } else { 1.0 }),
                        2.0,
                    );
                }
            }
        }
        lab.dash = Some(d);
        if d.t_end > 0.0 && t >= d.t_end {
            lab.dash = None;
            if d.n == 0 {
                // and back down again
                lab.dash = Some(Dash {
                    n: 1,
                    t_lock: t + 0.7 * beat,
                    t_go: t + beat,
                    from: f.balls[k].p,
                    to: f.balls[k].p,
                    locked: false,
                    t_end: 0.0,
                    hit: false,
                });
                f.ev("fx_rip_turn", k as i64, vec![fv(beat)]);
            } else {
                f.ev("fx_rip_end", k as i64, vec![]);
            }
        }
    }

    // ---- the wall of sound
    if let Some(mut w) = lab.wall {
        if t >= w.t_go {
            let pos = -a + WALL_SPEED * (t - w.t_go);
            let along = foe[w.axis] * w.sign;
            let lat = foe[1 - w.axis];
            let ahead_now = along > pos;
            if w.ahead && !ahead_now && !w.done {
                w.done = true;
                let through = (lat - w.door).abs() < DOOR_HALF - 0.12;
                let mut landed = false;
                if !through && !held {
                    let mut dir = [0.0, 0.0];
                    dir[w.axis] = w.sign;
                    landed = f.damage(k, o, DMG_WALL, "wall", foe, 0);
                    if landed {
                        f.knock(o, dir, 2.4);
                    }
                }
                f.ev(
                    "fx_wall_pass",
                    k as i64,
                    vec![iv(i64::from(through)), iv(i64::from(landed)), fv(foe[0]), fv(foe[1])],
                );
            }
            w.ahead = ahead_now;
            lab.wall = if pos > a + 0.4 { None } else { Some(w) };
            if lab.wall.is_none() {
                f.ev("fx_wall_end", k as i64, vec![]);
            }
        } else {
            lab.wall = Some(w);
        }
    }

    // ---- the section
    let mut section = std::mem::take(&mut lab.section);
    for b in &mut section {
        if b.state == 0 && t >= b.t_tell {
            b.state = 1;
            f.ev(
                "fx_sec_tell",
                k as i64,
                vec![iv(b.i), iv(b.wall), fv(b.t_hit - t), fv(b.half)],
            );
        }
        if b.state == 1 {
            // the lane runs along `axis`, so it is placed across it
            b.coord = clamp(foe[1 - b.axis], -a + b.half, a - b.half);
            if t >= b.t_lock {
                b.state = 2;
                let mut p0 = [0.0, 0.0];
                let mut u = [0.0, 0.0];
                p0[1 - b.axis] = b.coord;
                p0[b.axis] = -a;
                u[b.axis] = 1.0;
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0,
                        u,
                        len: 2.0 * a,
                        half: b.half,
                    },
                    b.t_hit,
                );
                f.ev("fx_sec_lock", k as i64, vec![iv(b.i), fv(b.coord)]);
            }
        }
        if b.state == 2 && t >= b.t_hit {
            b.state = 3;
            let off = (foe[1 - b.axis] - b.coord).abs();
            let mut landed = false;
            if off < b.half + ro * 0.3 && !held {
                landed = f.damage(k, o, b.dmg, "section", foe, b.i);
                if landed {
                    let mut dir = [0.0, 0.0];
                    dir[b.axis] = if b.wall < 2 { -1.0 } else { 1.0 };
                    f.knock(o, dir, 1.4);
                }
            }
            f.ev(
                "sec_blast",
                k as i64,
                vec![iv(b.i), iv(b.wall), fv(b.coord), fv(b.half), iv(i64::from(landed))],
            );
        }
    }
    section.retain(|b| b.state < 3);
    if section.is_empty() && !lab.section.is_empty() {
        f.ev("fx_sec_end", k as i64, vec![]);
    }
    lab.section = section;

    // ---- through the tubing
    if let Some(mut tb) = lab.tube {
        let ride = 3.0 * beat;
        if !tb.caught && t < tb.t_go && !held {
            // it breathes in: the enemy is drawn toward the bell
            let d = geom::sub(me, foe);
            let far = geom::norm(d);
            if far < 4.8 && far > 2.0 * r + 0.1 {
                f.balls[o].p = geom::add(foe, geom::scale(unit(d), 3.0 * dt));
            }
        }
        if !tb.caught && t >= tb.t_go {
            let d = geom::norm(geom::sub(foe, me));
            if tb.t_in == 0.0 && d < 2.4 && !held && f.damage(k, o, 2.0, "tube_in", foe, 0) {
                tb.caught = true;
                tb.t_in = t;
                tb.th0 = ang(geom::sub(foe, me));
                f.balls[o].held = true;
                f.balls[o].rad = Some(r * 0.62);
                f.balls[o].stun = f.balls[o].stun.max(ride);
                f.balls[o].boost = 0.0;
                f.ev("tube_in", k as i64, vec![fv(ride), fv(tb.th0)]);
            } else {
                f.ev("fx_tube_miss", k as i64, vec![]);
                lab.tube = None;
            }
        }
        if tb.caught {
            let u = clamp((t - tb.t_in) / ride, 0.0, 1.0);
            let th = tb.th0 + dmath::TAU * 2.0 * u;
            let rr = 1.0 - 0.25 * dmath::sin(dmath::PI * u);
            f.balls[o].p = in_ring(f, geom::add(me, geom::scale(dirv(th), rr)), r * 0.62);
            f.balls[o].v = geom::scale(perp(dirv(th)), v_shared);
            let due = (u * 5.0) as i64;
            if due > tb.valves && tb.valves < 4 {
                tb.valves += 1;
                let at = f.balls[o].p;
                f.damage(k, o, DMG_VALVE, "valve", at, tb.valves);
                f.ev("fx_valve", k as i64, vec![iv(tb.valves), fv(at[0]), fv(at[1])]);
            }
            if u >= 1.0 {
                // out of the bell at the far rope
                let dir = if geom::norm(me) > 0.5 {
                    unit(geom::scale(me, -1.0))
                } else {
                    dirv(th)
                };
                let ball = &mut f.balls[o];
                ball.held = false;
                ball.rad = None;
                ball.stun = 0.0;
                ball.p = geom::add(me, geom::scale(dir, 2.0 * r + 0.05));
                ball.v = geom::scale(dir, v_shared);
                ball.boost = 3.0;
                let at = ball.p;
                f.damage(k, o, DMG_OUT, "spit_out", at, 0);
                f.flick.rope[k] = Some(flick::Rope {
                    t_end: t + 1.3,
                    ev_i: f.events.len(),
                    dmg: 6.0,
                });
                f.ev("tube_out", k as i64, vec![fv(dir[0]), fv(dir[1])]);
                lab.tube = None;
            } else {
                lab.tube = Some(tb);
            }
        } else if lab.tube.is_some() {
            lab.tube = Some(tb);
        }
    }
    f.brain.horn[k] = lab;
}

/// A HORN with try-outs fires `ab` its own way. `false`: today's move goes ahead.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let aim = ang(geom::sub(foe, me));
    let busy = f.brain.horn[k].busy();
    match ab.kind {
        AbilityKind::Shield => {
            if busy && ["CT2", "CT3"].iter().any(|c| has(f, c)) {
                return true;
            }
            if has(f, "CT1") {
                f.balls[k].shield = 4.0 * beat;
                f.brain.horn[k].stop_until = t + 4.0 * beat;
                f.ev("stopped", k as i64, vec![fv(4.0 * beat)]);
            } else if has(f, "CT2") {
                f.brain.horn[k].mute = Some(Wind {
                    t_lock: t + 1.6 * beat,
                    t_go: t + 2.0 * beat,
                    aim,
                    locked: false,
                });
                f.ev("mute", k as i64, vec![fv(2.0 * beat)]);
            } else if has(f, "CT3") {
                f.brain.horn[k].plug_aim = Some(Wind {
                    t_lock: t + 0.6 * beat,
                    t_go: t + beat,
                    aim,
                    locked: false,
                });
                f.ev("plug", k as i64, vec![fv(beat)]);
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: dirv(aim),
                        len: 4.6,
                        half: 0.45,
                    },
                    t + beat,
                );
            } else {
                return false;
            }
            true
        }
        AbilityKind::Haste => {
            if busy && ["CR2", "CR3"].iter().any(|c| has(f, c)) {
                return true;
            }
            if has(f, "CR1") {
                f.balls[k].haste = 6.0 * beat;
                f.balls[k].haste_mult = 2.0;
                f.brain.horn[k].rip_until = t + 6.0 * beat;
                f.ev("rip", k as i64, vec![fv(6.0 * beat)]);
            } else if has(f, "CR2") {
                f.brain.horn[k].dash = Some(Dash {
                    n: 0,
                    t_lock: t + 0.7 * beat,
                    t_go: t + beat,
                    from: me,
                    to: me,
                    locked: false,
                    t_end: 0.0,
                    hit: false,
                });
                f.ev("ripdash", k as i64, vec![fv(beat)]);
            } else if has(f, "CR3") {
                let d = geom::sub(foe, me);
                let axis = usize::from(d[0].abs() < d[1].abs());
                let sign = if d[axis] < 0.0 { -1.0 } else { 1.0 };
                let lat = foe[1 - axis];
                let door = clamp(if lat > 0.0 { lat - 1.9 } else { lat + 1.9 }, -a + 1.0, a - 1.0);
                f.brain.horn[k].wall = Some(Wall {
                    axis,
                    sign,
                    door,
                    t_go: t + beat,
                    ahead: true,
                    done: false,
                });
                f.ev(
                    "wall",
                    k as i64,
                    vec![
                        iv(axis as i64),
                        fv(sign),
                        fv(door),
                        fv(beat),
                        fv(WALL_SPEED),
                        fv(DOOR_HALF),
                    ],
                );
                // the two solid stretches, as lanes along its way: the way out is sideways, to the door
                for (lo, hi) in [(-a, door - DOOR_HALF), (door + DOOR_HALF, a)] {
                    if hi - lo < 0.2 {
                        continue;
                    }
                    let mut p0 = [0.0, 0.0];
                    let mut u = [0.0, 0.0];
                    p0[axis] = -a * sign;
                    p0[1 - axis] = 0.5 * (lo + hi);
                    u[axis] = sign;
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0,
                            u,
                            len: 2.0 * a,
                            half: 0.5 * (hi - lo),
                        },
                        t + beat + 2.0 * a / WALL_SPEED,
                    );
                }
            } else {
                return false;
            }
            true
        }
        AbilityKind::Flick => {
            if busy && has(f, "CF3") {
                return true;
            }
            if has(f, "CF1") {
                // today's glove, wound up longer, with more reach, and announced
                let t_hit = t + 1.25 * beat;
                f.flick.glove[k] = Some(flick::Glove {
                    state: flick::Phase::Wind,
                    t0: t,
                    t_hit,
                    aim,
                    ext: 0.0,
                    hit: 0,
                    t_out: 0.0,
                    reach: 3.3,
                    glove_r: ab.get("glove_r").unwrap_or(0.4),
                    dmg: ab.get("dmg").unwrap_or(14.0),
                    boost: 3.2,
                    rope_t: ab.get("rope_t").unwrap_or(0.9),
                    dmg_rope: ab.get("dmg_rope").unwrap_or(10.0),
                    show: ab.get("show").unwrap_or(0.6),
                });
                f.ev("flick_wind", k as i64, vec![fv(t_hit), fv(aim)]);
                f.ev("fx_flick_right", k as i64, vec![fv(1.25 * beat), fv(3.3)]);
            } else if has(f, "CF2") {
                let mut blasts = Vec::new();
                for i in 0..4_i64 {
                    let t_tell = t + i as f64 * beat;
                    blasts.push(Blast {
                        i,
                        axis: (i % 2) as usize ^ 1,
                        wall: i,
                        coord: 0.0,
                        half: 0.5,
                        dmg: DMG_SECTION,
                        t_tell,
                        t_lock: t_tell + 0.45 * beat,
                        t_hit: t_tell + 1.25 * beat,
                        state: 0,
                    });
                }
                for i in 4..6_i64 {
                    let t_tell = t + 5.0 * beat;
                    blasts.push(Blast {
                        i,
                        axis: (i % 2) as usize ^ 1,
                        wall: i,
                        coord: 0.0,
                        half: 0.75,
                        dmg: DMG_CROSS,
                        t_tell,
                        t_lock: t_tell + 0.7 * beat,
                        t_hit: t_tell + 1.5 * beat,
                        state: 0,
                    });
                }
                f.brain.horn[k].section = blasts;
                f.ev("section", k as i64, vec![fv(6.5 * beat)]);
            } else if has(f, "CF3") {
                f.brain.horn[k].tube = Some(Tube {
                    t_go: t + beat,
                    caught: false,
                    t_in: 0.0,
                    th0: 0.0,
                    valves: 0,
                });
                f.ev("tubing", k as i64, vec![fv(beat), fv(4.8)]);
            } else {
                return false;
            }
            true
        }
        _ => false,
    }
}

/// What a HORN with try-outs wants for this step, when a try-out has a say (`None`: its starter's footwork).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if let Some(w) = super::horn3::want(f, k, v) {
        return Some(w);
    }
    if let Some(w) = super::horn2::want(f, k, v) {
        return Some(w);
    }
    let t = f.t;
    let main = main_attack(f);
    let lab = &f.brain.horn[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    if lab.busy() {
        return Some(stand);
    }
    if lab.punch.is_some_and(|p| p.hook) || lab.lash.is_some_and(|l| l.locked) {
        // it plants its feet for the big ones
        return Some(Want { pace: 0.12, ..stand });
    }
    // how far it likes to be with each attack
    let d = match main {
        1 => 2.7,
        2 => 2.8,
        3 => 1.5,
        4 => 2.45,
        5 => 2.4,
        _ => 1.5,
    };
    let quick = if t < lab.rip_until { 1.3 } else { 1.0 };
    let mut w = if has(f, "CS1") {
        // the huntsman: it goes where the enemy is going and stands in its way
        blocks::cut_off(v, d, 1.3)
    } else if has(f, "CS2") {
        // back to the wall: it keeps a rope right behind it and slides along it
        let lim = v.lim - 0.12;
        let ax = usize::from(v.me[0].abs() < v.me[1].abs());
        let side = if v.me[ax] < 0.0 { -1.0 } else { 1.0 };
        let gap = lim - v.me[ax].abs();
        let mut out = [0.0, 0.0];
        out[ax] = side;
        let mut along = [0.0, 0.0];
        along[1 - ax] = 1.0;
        // along the rope: away when the enemy is close, toward its side when it is far
        let rel = v.foe[1 - ax] - v.me[1 - ax];
        let slide = if v.dist < d - 0.4 {
            -rel.signum()
        } else if v.dist > d + 0.7 {
            rel.signum()
        } else {
            0.0
        };
        let dir = geom::add(geom::scale(out, clamp(gap / 0.4, 0.0, 1.0)), geom::scale(along, slide));
        if geom::norm(dir) < 0.05 {
            Want { pace: 0.08, ..stand }
        } else {
            Want {
                dir: unit(dir),
                pace: if gap > 0.3 { 1.2 } else { 0.95 },
                turn: 620.0,
                accel: 14.0,
                ropes: true,
            }
        }
    } else if has(f, "CS3") {
        // in time: it plays for two beats where it stands, then moves for two
        let ph = (lab.kb.rem_euclid(4)) as f64 + (t - lab.t_kb) / v.beat;
        if ph < 2.0 {
            Want { pace: 0.1, ..stand }
        } else {
            blocks::circle(v, d, 1.6)
        }
    } else {
        match main {
            1 | 2 => blocks::circle(v, d, 1.0),
            3 => blocks::approach(v, d, 1.25),
            4 => blocks::keep(v, d, 1.0),
            5 => {
                // it walks so that the line to its second horn runs through the enemy
                match lab.plant {
                    Some(pl) if geom::norm(geom::sub(v.foe, pl)) > 0.3 => {
                        let goal = geom::add(v.foe, geom::scale(unit(geom::sub(v.foe, pl)), d * 0.7));
                        let to = geom::sub(goal, v.me);
                        let far = geom::norm(to);
                        Want {
                            dir: if far > 0.1 { unit(to) } else { v.tg },
                            pace: clamp(far / 0.4, 0.2, 1.35),
                            turn: 620.0,
                            accel: 14.0,
                            ropes: true,
                        }
                    }
                    _ => blocks::circle(v, d, 1.0),
                }
            }
            _ => return None,
        }
    };
    w.pace *= quick;
    Some(w)
}
