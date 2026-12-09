//! EUPHONIUM's rework, the try-outs: every idea of the Euphonium's page as it would fight in the app, each behind
//! its pick code in the pair rule `lab` (`lab = ["EA1", "ES2"]`). They are read only by a EUPHONIUM in a form past
//! its starter (`forms = [2, 1]`), so no fight made so far changes. This file is a workbench: once the picks are
//! made, the picked ideas are built properly as the Euphonium's second form and the rest goes.
//!
//! - **Style** (footwork, [`want`]): `ES1` gunner, `ES2` shoot and scoot, `ES3` parade march.
//! - **The shell** ([`tick`], pick one): `EA1` one big shell, `EA2` walking fire, `EA3` skipping shell, `EA4`
//!   cluster.
//! - **Add-ons to the mortar**: `EB1` point blank, `EB2` craters.
//! - **MARCHING ORDERS** (in place of the speed-up): `EM1` the band marches in, `EM2` fire at will, `EM3` orders
//!   for the enemy.
//! - **IDENTITY CRISIS** (in place of the copy): `EI1` switch, `EI2` mirror.
//! - **NOT A TUBA** (in place of the scattered barrage): `EN1` rolling barrage, `EN2` the big one, `EN3` closing
//!   ring.
//!
//! Every shell here is one of the mortar's own ([`mortar::Shell`]), so it flies, lands and is recorded as today's
//! do; an `fx_shell` event tells the picture how big each one is. The rest goes out as `fx_*` events and a few
//! named ones (`blast`, `band`, `order`, `switch`, `mirror`, `drill`, `big_one`) that the Euphonium's sound plays.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Fight;
use crate::geom::{self, V2};
use crate::kinds::mortar::{self, Shell, ShellKind};
use crate::roster::{AbilityCfg, AbilityKind};

/// What a shell of the try-outs does when it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    /// Nothing more.
    Plain,
    /// It skips on toward the enemy: hops left, and this landing's damage.
    Skip(u8, f64),
    /// It throws five bomblets out in a ring.
    Cluster,
    /// The big one: its own damage by distance.
    Giant,
    /// Called on its own feet: it hurts the Euphonium too when it still stands there.
    Own,
}

/// The band on the march: a rank across the ring.
#[derive(Clone, Debug)]
struct Band {
    /// The axis it marches along, and which way.
    axis: usize,
    way: f64,
    /// Where the rank is along that axis.
    pos: f64,
    /// Each marcher: where across the ring, and whether it has hit.
    men: Vec<(f64, bool)>,
}

/// The enemy under orders: marched from `from` to `to` between `t0` and `t1`.
#[derive(Clone, Copy, Debug)]
struct Order {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
}

/// What the try-outs remember for one fighter.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    /// Whether the looks picked for this fight were sent to the picture.
    look_sent: bool,
    /// The first event not yet read.
    ev_i: usize,
    /// What each flying shell does on landing, by salvo.
    tags: Vec<(i64, Tag)>,
    /// The shells whose landings are counted, by salvo.
    names: Vec<(i64, &'static str)>,
    /// The marks that chase the enemy: the salvo, until when, and how fast.
    chases: Vec<(i64, f64, f64)>,
    /// The dangers the enemy can read once a shell is coming down: the salvo, from when, the radius, the landing.
    warns: Vec<(i64, f64, f64, f64)>,
    /// The big shell has found the range: how much wider it lands.
    grow: f64,
    /// The craters: where, and until when.
    craters: Vec<(V2, f64)>,
    /// Where the enemy was a step ago (the craters slow it).
    foe_was: Option<V2>,
    band: Option<Band>,
    /// Fire at will: until when.
    drill: f64,
    order: Option<Order>,
    /// The switch: when the two change places, and the mark the enemy is put on.
    switch: Option<(f64, V2)>,
    /// The mirror: until when, and when it last answered.
    mirror: f64,
    t_answer: f64,
    /// Shoot and scoot: its strafing hand and until when it sprints. Parade: the corner it marches to.
    hand: f64,
    scoot: f64,
    corner: usize,
    /// Until when it stands to fire.
    planted: f64,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

/// Whether the try-out `code` is switched on in this fight.
pub fn has(f: &Fight, code: &str) -> bool {
    f.rules.lab.iter().any(|c| c == code)
}

/// Whether fighter `k` is a EUPHONIUM fighting with its try-outs.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == "EUPHONIUM"
}

/// Where the enemy will be `secs` from now, as the rework aims.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    geom::add(f.balls[o].p, lead(f, f.balls[k].p, o, secs))
}

/// One shell of the try-outs.
#[derive(Clone, Copy)]
struct Shot {
    /// Where it starts (`None`: the bell).
    from: Option<V2>,
    /// Where it lands, and how long it flies.
    land: V2,
    flight: f64,
    /// Its damage, its splash and its knock.
    hit: [f64; 3],
    /// Its size for the picture: 0 a shell, 1 a big one, 2 a bomblet, 3 the giant.
    style: i64,
    tag: Tag,
    /// How long before it lands the enemy can read where (its brain's warning; the mark is on the floor all along).
    warn: f64,
    /// Its mark chases the enemy at this speed until `lock` seconds before it lands (0: it does not).
    chase: f64,
    lock: f64,
    /// The event its landing is counted under (and `<name>_hit` when it hits); empty: none.
    name: &'static str,
}

impl Shot {
    fn new(land: V2, flight: f64, hit: [f64; 3]) -> Self {
        Self {
            from: None,
            land,
            flight,
            hit,
            style: 0,
            tag: Tag::Plain,
            warn: 0.36,
            chase: 0.0,
            lock: 0.0,
            name: "",
        }
    }
}

/// Fires one shell; returns its salvo number.
fn lob(f: &mut Fight, k: usize, s: Shot) -> i64 {
    let lim = f.rules.a - 0.2;
    let [dmg, splash, knock] = s.hit;
    let salvo = f.next_salvo;
    f.next_salvo += 1;
    let p1 = [clamp(s.land[0], -lim, lim), clamp(s.land[1], -lim, lim)];
    let (t0, t1) = (f.t, f.t + s.flight);
    f.shells.push(Shell {
        owner: k,
        p0: s.from.unwrap_or(f.balls[k].p),
        p1,
        t0,
        t1,
        salvo,
        j: 0,
        dmg,
        splash,
        knock,
        kind: ShellKind::Mortar,
        done: false,
        landed: 0,
        ts: None,
    });
    let shown = if s.tag == Tag::Giant { GIANT } else { splash };
    f.ev(
        "fx_shell",
        k as i64,
        vec![
            Value::Int(salvo),
            fv(shown),
            Value::Int(s.style),
            Value::Int(i64::from(s.from.is_none())),
        ],
    );
    let lab = &mut f.brain.euph[k];
    if s.chase > 0.0 {
        lab.chases.push((salvo, t1 - s.lock, s.chase));
    }
    lab.warns.push((salvo, t1 - s.warn.max(s.lock), shown + 0.3, t1));
    if s.tag != Tag::Plain {
        lab.tags.push((salvo, s.tag));
    }
    if !s.name.is_empty() {
        lab.names.push((salvo, s.name));
    }
    salvo
}

/// How wide the big one lands.
const GIANT: f64 = 2.0;

/// The mortar's turn for a EUPHONIUM with try-outs, on every 16th: the stage directions, fire at will, and the
/// salvo every two beats in the shape that was picked.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    let beat = f.rules.beat;
    let (t, r) = (f.t, f.rules.r);
    let o = 1 - k;
    if k16 % 4 == 0 {
        // stage directions for the page's clips: "@low:12" fires that special on beat 12 ("@1", "@2": the unlocks)
        for code in f.rules.lab.clone() {
            let Some((slot, at)) = code.strip_prefix('@').and_then(|c| c.split_once(':')) else {
                continue;
            };
            let slot = match slot {
                "1" => Slot::Unlock1,
                "2" => Slot::Unlock2,
                _ => Slot::Low,
            };
            if at.parse::<i64>().ok() == Some(k16 / 4) {
                abilities::trigger(f, k, slot);
            }
        }
    }
    if crate::fight::stunned(f, k) {
        return;
    }
    let me = f.balls[k].p;
    // ---- fire at will: a shell on every beat while it stands
    if t < f.brain.euph[k].drill {
        if k16 % 4 == 0 {
            let land = ahead(f, k, 1.5 * beat);
            let quick = Shot {
                chase: 2.4,
                lock: 0.5 * beat,
                name: "drill_shell",
                ..Shot::new(land, 1.5 * beat, [7.0, 0.8, 1.0])
            };
            lob(f, k, quick);
            f.ev(
                "mortar",
                k as i64,
                vec![Value::Int(1), Value::Int(f.next_salvo - 1), fv(land[0]), fv(land[1])],
            );
        }
        return;
    }
    let shell = ["EA1", "EA2", "EA3", "EA4"].iter().any(|c| has(f, c));
    if k16 % 8 != 0 || f.brain.euph[k].switch.is_some() {
        if !shell && f.brain.euph[k].switch.is_none() {
            // today's mortar, as it is (it fires on every beat under a speed-up)
            mortar::tick(f, k, k16);
        }
        return;
    }
    let foe = f.balls[o].p;
    let dist = geom::norm(geom::sub(foe, me));
    f.brain.euph[k].planted = t + 0.25 * beat;
    f.brain.euph[k].scoot = t + 0.75 * beat;
    f.brain.euph[k].hand = if f.brain.euph[k].hand > 0.0 { -1.0 } else { 1.0 };
    // ---- point blank: an enemy on top of it gets the bell in its face
    if has(f, "EB1") && dist < 2.0 * r + 0.55 && !f.balls[o].held {
        let u = unit(geom::sub(foe, me));
        let th = dmath::atan2(u[1], u[0]);
        let data = vec![
            fv(me[0]),
            fv(me[1]),
            fv(th),
            fv(0.75),
            fv(r),
            fv(r + 2.2),
            fv(0.3),
            Value::Int(0),
        ];
        f.ev("fx_arc", k as i64, data);
        f.ev("blast", k as i64, vec![fv(th)]);
        let mid = geom::add(me, geom::scale(u, dist * 0.5));
        if f.balls[o].shield <= 0.0 && f.damage(k, o, 6.0, "blast", mid, 0) {
            f.knock(o, u, 2.6);
        }
        // the recoil
        f.knock(k, geom::scale(u, -1.0), 0.9);
        return;
    }
    let fl = 2.0 * beat;
    let tgt = ahead(f, k, fl);
    let salvo0 = f.next_salvo;
    if has(f, "EA1") {
        // one big shell: its mark creeps after the enemy and locks half a beat before it lands
        let grow = f.brain.euph[k].grow;
        lob(
            f,
            k,
            Shot {
                style: 1,
                chase: 2.0,
                lock: 0.5 * beat,
                warn: 0.5 * beat,
                ..Shot::new(tgt, fl, [12.0, 0.85 + grow, 1.6])
            },
        );
    } else if has(f, "EA2") {
        // three marks walk out from its feet after the enemy; the shells come down on them half a beat apart
        for i in 1..=3 {
            let fl_i = (1.0 + 0.5 * f64::from(i)) * beat;
            let start = geom::add(me, geom::scale(unit(geom::sub(foe, me)), r + 0.2));
            let walk = Shot {
                chase: 3.0,
                lock: 0.4 * beat,
                ..Shot::new(start, fl_i, [7.0, 0.62, 1.1])
            };
            lob(f, k, walk);
        }
    } else if has(f, "EA3") {
        let first = Shot {
            tag: Tag::Skip(2, 6.0),
            chase: 1.6,
            lock: 0.5 * beat,
            ..Shot::new(tgt, fl, [8.0, 0.7, 1.2])
        };
        lob(f, k, first);
    } else if has(f, "EA4") {
        let first = Shot {
            tag: Tag::Cluster,
            chase: 2.0,
            lock: 0.5 * beat,
            ..Shot::new(tgt, fl, [6.0, 0.62, 1.0])
        };
        lob(f, k, first);
    } else {
        mortar::tick(f, k, k16);
        return;
    }
    f.ev(
        "mortar",
        k as i64,
        vec![
            Value::Int(f.next_salvo - salvo0),
            Value::Int(salvo0),
            fv(tgt[0]),
            fv(tgt[1]),
        ],
    );
}

/// Everything the try-outs do in a step: what the landed shells set off, the craters, the band, the orders, the
/// switch, the mirror and the big one's mark.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let mut lab = std::mem::take(&mut f.brain.euph[k]);
    if !lab.look_sent {
        // the picture's and the sound's switches: the looks picked for this fight ("LA2", "LN1", ...)
        lab.look_sent = true;
        let codes: Vec<String> = f.rules.lab.iter().filter(|c| c.starts_with('L')).cloned().collect();
        if !codes.is_empty() {
            f.ev("fx_look", k as i64, vec![Value::Str(codes.join(","))]);
        }
    }
    // ---- what happened since the last step
    let news: Vec<_> = f.events[lab.ev_i.min(f.events.len())..].to_vec();
    lab.ev_i = f.events.len();
    let int = |v: &Value| match v {
        Value::Int(n) => *n,
        Value::Float(x) => *x as i64,
        _ => 0,
    };
    let num = |v: &Value| match v {
        Value::Float(x) => *x,
        Value::Int(n) => *n as f64,
        _ => 0.0,
    };
    for e in &news {
        if e.kind == "shell" && int(&e.fields[0]) == k as i64 {
            let at = [num(&e.fields[1]), num(&e.fields[2])];
            let hit = int(&e.fields[3]) != 0;
            let salvo = int(&e.fields[4]);
            let tag = lab
                .tags
                .iter()
                .position(|(s, _)| *s == salvo)
                .map(|i| lab.tags.swap_remove(i).1);
            if let Some(i) = lab.names.iter().position(|(s, _)| *s == salvo) {
                let name = lab.names.swap_remove(i).1;
                f.ev(name, k as i64, vec![fv(at[0]), fv(at[1])]);
                if hit {
                    f.ev(&format!("{name}_hit"), k as i64, vec![]);
                }
            }
            if has(f, "EA1") && tag.is_none() {
                lab.grow = if hit {
                    (lab.grow + 0.1).min(0.4)
                } else {
                    (lab.grow - 0.05).max(0.0)
                };
            }
            if has(f, "EB2") && tag != Some(Tag::Giant) {
                lab.craters.push((at, t + 6.0 * beat));
                if lab.craters.len() > 7 {
                    lab.craters.remove(0);
                }
                f.ev(
                    "fx_crater",
                    k as i64,
                    vec![fv(at[0]), fv(at[1]), fv(0.7), fv(6.0 * beat)],
                );
            }
            f.brain.euph[k] = lab;
            match tag {
                Some(Tag::Skip(left, dmg)) => {
                    // on toward where the enemy will be a beat from now, at most 1.9 away
                    let to = geom::add(f.balls[o].p, geom::scale(f.balls[o].v, 0.6 * beat));
                    let d = geom::sub(to, at);
                    let n = geom::norm(d);
                    let land = geom::add(at, geom::scale(unit(d), n.min(2.2)));
                    let next = if left > 1 {
                        Tag::Skip(left - 1, dmg - 2.0)
                    } else {
                        Tag::Plain
                    };
                    let hop = Shot {
                        from: Some(at),
                        style: 2,
                        tag: next,
                        name: "skip",
                        warn: 0.25,
                        ..Shot::new(land, beat, [dmg, 0.6, 1.0])
                    };
                    lob(f, k, hop);
                }
                Some(Tag::Cluster) => {
                    let rot = f.rng.uniform(0.0, dmath::TAU);
                    for j in 0..6 {
                        let ang = rot + dmath::TAU * f64::from(j) / 6.0;
                        let land = geom::add(at, [1.2 * dmath::cos(ang), 1.2 * dmath::sin(ang)]);
                        let hit = [5.0, 0.5, 0.8];
                        let bit = Shot {
                            from: Some(at),
                            style: 2,
                            warn: 0.2,
                            name: "bomblet",
                            ..Shot::new(land, 0.75 * beat, hit)
                        };
                        lob(f, k, bit);
                    }
                }
                Some(Tag::Giant) => {
                    let rel = geom::sub(f.balls[o].p, at);
                    let d = geom::norm(rel);
                    f.ev("big_boom", k as i64, vec![fv(at[0]), fv(at[1]), fv(GIANT)]);
                    if d < GIANT + r * 0.6 {
                        let dmg = 40.0 * (1.0 - 0.6 * d / (GIANT + r * 0.6));
                        if f.damage(k, o, dmg, "big_one", f.balls[o].p, 0) {
                            let away = if d > 1e-3 { rel } else { f.balls[o].v };
                            f.knock(o, away, 2.6);
                        }
                    }
                }
                Some(Tag::Own) => {
                    let rel = geom::sub(f.balls[k].p, at);
                    if geom::norm(rel) < 0.9 + r * 0.6 && f.damage(o, k, 7.0, "own_shell", f.balls[k].p, 0) {
                        f.knock(k, if geom::norm(rel) > 1e-3 { rel } else { [0.0, 1.0] }, 1.4);
                    }
                }
                _ => {}
            }
            lab = std::mem::take(&mut f.brain.euph[k]);
        }
        // the mirror: whatever hits it is answered with a shell, at most one a half beat
        if e.kind == "hit" && t < lab.mirror && int(&e.fields[1]) == k as i64 && t >= lab.t_answer + 0.5 * beat {
            lab.t_answer = t;
            let dmg = clamp(num(&e.fields[2]) * 2.5, 4.0, 10.0);
            f.brain.euph[k] = lab;
            let land = ahead(f, k, beat);
            let back = Shot {
                chase: 2.2,
                lock: 0.4 * beat,
                name: "mirror_shell",
                ..Shot::new(land, beat, [dmg, 0.62, 1.2])
            };
            lob(f, k, back);
            f.ev("mirror_back", k as i64, vec![fv(land[0]), fv(land[1])]);
            lab = std::mem::take(&mut f.brain.euph[k]);
        }
        // a hit on it breaks the orders it gave, and the switch it called
        if e.kind == "hit" && int(&e.fields[1]) == k as i64 && num(&e.fields[2]) >= 1.0 {
            if lab.order.take().is_some() {
                f.ev("fx_order_end", k as i64, vec![]);
            }
            if lab.switch.take().is_some() {
                f.ev("switch_off", k as i64, vec![]);
            }
        }
    }
    // ---- the craters slow the enemy
    lab.craters.retain(|c| t < c.1);
    let foe = f.balls[o].p;
    if let Some(was) = lab.foe_was
        && !f.balls[o].held
        && lab.order.is_none()
        && lab.craters.iter().any(|c| geom::norm(geom::sub(foe, c.0)) < 0.7)
    {
        let moved = geom::sub(foe, was);
        if geom::norm(moved) < 0.3 {
            f.balls[o].p = geom::add(was, geom::scale(moved, 0.5));
        }
    }
    // ---- the band marches across
    if let Some(mut b) = lab.band.take() {
        b.pos += b.way * (2.0 * (a - 0.3) / (4.0 * beat)) * dt;
        let foe = f.balls[o].p;
        let mut push = [0.0, 0.0];
        push[b.axis] = b.way;
        for m in &mut b.men {
            let mut at = [0.0, 0.0];
            at[b.axis] = b.pos;
            at[1 - b.axis] = m.0;
            if !m.1 && geom::norm(geom::sub(foe, at)) < 0.38 + r && !f.balls[o].held {
                m.1 = true;
                if f.balls[o].shield <= 0.0 && f.damage(k, o, 7.0, "march", at, 0) {
                    f.knock(o, push, 1.8);
                }
                f.ev("band_hit", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
        if b.pos.abs() <= a - 0.3 {
            lab.band = Some(b);
        } else {
            f.ev("fx_band_end", k as i64, vec![]);
        }
    }
    // ---- the enemy under orders
    if let Some(q) = lab.order {
        if t >= q.t1 || f.balls[o].held {
            lab.order = None;
        } else {
            let s = (t - q.t0) / (q.t1 - q.t0);
            let way = geom::sub(q.to, q.from);
            f.balls[o].p = geom::add(q.from, geom::scale(way, s));
            let sp = geom::norm(f.balls[o].v).max(1e-6);
            f.balls[o].v = geom::scale(unit(way), sp);
            f.balls[o].boost = 0.0;
        }
    }
    // ---- the switch
    if let Some((at, mark)) = lab.switch
        && t >= at
    {
        lab.switch = None;
        if !f.balls[o].held {
            // the enemy stands on the mark now, whatever has shoved the Euphonium off it since
            let q = f.balls[o].p;
            f.balls[k].p = q;
            f.balls[o].p = mark;
            f.ev("switch", k as i64, vec![fv(mark[0]), fv(mark[1]), fv(q[0]), fv(q[1])]);
        }
    }
    // ---- the marks that chase the enemy, and the dangers it can read by now
    let (to, lim) = (f.balls[o].p, a - 0.2);
    lab.chases.retain(|c| t < c.1);
    for &(salvo, _, speed) in &lab.chases {
        if let Some(sh) = f.shells.iter_mut().find(|s| s.salvo == salvo) {
            let d = geom::sub(to, sh.p1);
            let n = geom::norm(d);
            if n > 1e-6 {
                let p = geom::add(sh.p1, geom::scale(d, (speed * dt).min(n) / n));
                sh.p1 = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
            }
        }
    }
    let (due, later): (Vec<_>, Vec<_>) = lab.warns.iter().partition(|w| t >= w.1);
    lab.warns = later;
    for (salvo, _, rad, t_hit) in due {
        if let Some(c) = f.shells.iter().find(|s| s.salvo == salvo).map(|s| s.p1) {
            tells::publish(f, k, Shape::Circle { c, r: rad }, t_hit);
        }
    }
    lab.foe_was = Some(f.balls[o].p);
    f.brain.euph[k] = lab;
}

/// The axis and the way a rank or a barrage rolls: from the Euphonium's side toward the enemy's.
fn roll_way(f: &Fight, k: usize) -> (usize, f64) {
    let d = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let axis = if d[0].abs() >= d[1].abs() { 0 } else { 1 };
    (axis, if d[axis] >= 0.0 { 1.0 } else { -1.0 })
}

/// A special move of the Euphonium's that a try-out replaces; `false`: today's move goes ahead.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    match ab.kind {
        AbilityKind::Haste => {
            if has(f, "EM1") {
                let (axis, way) = roll_way(f, k);
                // five across, and the one furthest from the enemy stays at home: that is the gap
                let across = foe[1 - axis];
                let mut slots: Vec<f64> = (0..5).map(|i| -2.4 + 1.2 * f64::from(i)).collect();
                let far = (0..5)
                    .max_by(|&i, &j| (slots[i] - across).abs().total_cmp(&(slots[j] - across).abs()))
                    .unwrap_or(0);
                let gap = slots.remove(far);
                let pos = -way * (a - 0.3);
                let mut data = vec![
                    Value::Int(axis as i64),
                    fv(way),
                    fv(pos),
                    fv(2.0 * (a - 0.3) / (4.0 * beat)),
                    fv(gap),
                ];
                data.extend(slots.iter().map(|&s| fv(s)));
                f.ev("band", k as i64, data);
                for &s in &slots {
                    let mut p0 = [0.0, 0.0];
                    p0[axis] = pos;
                    p0[1 - axis] = s;
                    let mut u = [0.0, 0.0];
                    u[axis] = way;
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0,
                            u,
                            len: 2.0 * a,
                            half: 0.45,
                        },
                        t + 4.0 * beat,
                    );
                }
                f.brain.euph[k].band = Some(Band {
                    axis,
                    way,
                    pos,
                    men: slots.into_iter().map(|s| (s, false)).collect(),
                });
            } else if has(f, "EM2") {
                f.brain.euph[k].drill = t + 8.0 * beat;
                f.ev("drill", k as i64, vec![fv(8.0 * beat)]);
            } else if has(f, "EM3") {
                if f.balls[o].held {
                    return true;
                }
                // marched two units straight away from the Euphonium, or toward the middle when a rope is in the way
                let lim = a - r - 0.1;
                let away = unit(geom::sub(foe, me));
                let mut to = geom::add(foe, geom::scale(away, 2.0));
                if to[0].abs() > lim || to[1].abs() > lim {
                    to = geom::add(foe, geom::scale(unit(geom::scale(foe, -1.0)), 2.0));
                }
                let t1 = t + 3.0 * beat;
                f.brain.euph[k].order = Some(Order {
                    from: foe,
                    to,
                    t0: t,
                    t1,
                });
                f.ev(
                    "order",
                    k as i64,
                    vec![fv(foe[0]), fv(foe[1]), fv(to[0]), fv(to[1]), fv(3.0 * beat)],
                );
                lob(
                    f,
                    k,
                    Shot {
                        style: 1,
                        warn: 0.0,
                        name: "order_shell",
                        ..Shot::new(to, 3.0 * beat, [14.0, 0.9, 1.8])
                    },
                );
                f.ev(
                    "mortar",
                    k as i64,
                    vec![Value::Int(1), Value::Int(f.next_salvo - 1), fv(to[0]), fv(to[1])],
                );
            } else {
                return false;
            }
            true
        }
        AbilityKind::Copy => {
            if has(f, "EI1") {
                if f.brain.euph[k].switch.is_some() {
                    return true;
                }
                // a big shell on its own feet, and the two change places just before it lands
                let own = Shot {
                    style: 1,
                    tag: Tag::Own,
                    warn: 0.5 * beat,
                    name: "switch_shell",
                    ..Shot::new(me, 3.0 * beat, [14.0, 0.9, 1.8])
                };
                lob(f, k, own);
                f.ev(
                    "mortar",
                    k as i64,
                    vec![Value::Int(1), Value::Int(f.next_salvo - 1), fv(me[0]), fv(me[1])],
                );
                f.brain.euph[k].switch = Some((t + 2.5 * beat, me));
                f.ev("switch_call", k as i64, vec![fv(2.5 * beat), fv(me[0]), fv(me[1])]);
            } else if has(f, "EI2") {
                f.brain.euph[k].mirror = t + 8.0 * beat;
                f.ev("mirror", k as i64, vec![fv(8.0 * beat)]);
            } else {
                return false;
            }
            true
        }
        AbilityKind::Barrage => {
            if has(f, "EN1") {
                let (axis, way) = roll_way(f, k);
                let mut n = 0;
                for row in 0..5 {
                    let gap = (f.rng.uniform(0.0, 5.0) as i64).clamp(0, 4);
                    for col in 0..5 {
                        if col == gap {
                            continue;
                        }
                        let mut land = [0.0, 0.0];
                        land[axis] = way * (-2.4 + 1.2 * f64::from(row));
                        land[1 - axis] = -2.4 + 1.2 * col as f64;
                        let fl = (2.0 + 0.5 * f64::from(row)) * beat;
                        lob(
                            f,
                            k,
                            Shot {
                                name: "roll_shell",
                                ..Shot::new(land, fl, [9.0, 0.6, 1.2])
                            },
                        );
                        n += 1;
                    }
                }
                f.ev("barrage", k as i64, vec![Value::Int(n), Value::Int(-1)]);
                f.ev("rolling", k as i64, vec![Value::Int(axis as i64), fv(way)]);
            } else if has(f, "EN2") {
                let lock = 1.25 * beat;
                let big = Shot {
                    style: 3,
                    tag: Tag::Giant,
                    chase: 30.0,
                    lock,
                    ..Shot::new(foe, 4.0 * beat, [0.0, -1.0, 0.0])
                };
                let salvo = lob(f, k, big);
                f.ev(
                    "big_one",
                    k as i64,
                    vec![Value::Int(salvo), fv(4.0 * beat), fv(4.0 * beat - lock)],
                );
                f.ev(
                    "mortar",
                    k as i64,
                    vec![Value::Int(1), Value::Int(salvo), fv(foe[0]), fv(foe[1])],
                );
            } else if has(f, "EN3") {
                let rot = f.rng.uniform(0.0, dmath::TAU);
                let mut n = 0;
                for (ring, (rad, count)) in [(2.1, 8), (1.15, 5)].into_iter().enumerate() {
                    for j in 0..count {
                        let ang = rot + dmath::TAU * f64::from(j) / f64::from(count) + 0.4 * ring as f64;
                        let land = [rad * dmath::cos(ang), rad * dmath::sin(ang)];
                        let fl = (2.0 + ring as f64) * beat;
                        lob(
                            f,
                            k,
                            Shot {
                                name: "ring_shell",
                                ..Shot::new(land, fl, [9.0, 0.6, 1.2])
                            },
                        );
                        n += 1;
                    }
                }
                lob(
                    f,
                    k,
                    Shot {
                        style: 1,
                        name: "ring_shell",
                        ..Shot::new([0.0, 0.0], 4.0 * beat, [18.0, 1.0, 1.8])
                    },
                );
                f.ev("barrage", k as i64, vec![Value::Int(n + 1), Value::Int(-1)]);
                f.ev("closing", k as i64, vec![]);
            } else {
                return false;
            }
            true
        }
        _ => false,
    }
}

/// What a EUPHONIUM with try-outs wants for this step, when a try-out has a say (`None`: its starter's footwork).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let lab = f.brain.euph[k].clone();
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    // it stands while it waits to change places
    if lab.switch.is_some() {
        return Some(stand);
    }
    if has(f, "ES1") {
        // the gunner: as far away as the ring allows, and its feet planted for each shot
        if t < lab.planted {
            return Some(stand);
        }
        return Some(blocks::keep(v, 3.6, 0.95));
    }
    if has(f, "ES2") {
        // shoot and scoot: a sprint sideways after every shot, a new hand each time
        let mut side = *v;
        side.tg = geom::scale(perp(v.u), if lab.hand < 0.0 { -1.0 } else { 1.0 });
        let near = side.me[0].abs().max(side.me[1].abs()) > v.lim - 0.5;
        if near {
            side.tg = v.tg;
        }
        let mut w = blocks::circle(&side, 2.7, if t < lab.scoot { 1.7 } else { 0.7 });
        w.accel = 30.0;
        w.turn = 720.0;
        return Some(w);
    }
    if has(f, "ES3") {
        // the parade: round the square on the beat, a step and a halt, away from the enemy
        let c = v.lim - 0.45;
        let corners = [[c, c], [-c, c], [-c, -c], [c, -c]];
        let mut i = lab.corner % 4;
        if geom::norm(geom::sub(corners[i], v.me)) < 0.35 {
            // on to the next corner, the way that leads away from the enemy
            let (fwd, back) = ((i + 1) % 4, (i + 3) % 4);
            let far = |j: usize| geom::norm(geom::sub(corners[j], v.foe));
            i = if far(fwd) >= far(back) { fwd } else { back };
            f.brain.euph[k].corner = i;
        }
        let ph = (v.cyc).rem_euclid(1.0);
        return Some(Want {
            dir: unit(geom::sub(corners[i], v.me)),
            pace: if ph < 0.5 { 1.9 } else { 0.25 },
            turn: 1440.0,
            accel: 40.0,
            ropes: true,
        });
    }
    None
}
