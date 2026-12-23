//! EUPHONIUM's second form, its rework of Dec 9, 2026 (design `docs/studio/2026-12-09-euphonium-rework-design.md`):
//! the parade gunner. A EUPHONIUM fights this way in a rework fight whose `forms` gives it form 2; form 1 (its
//! starter) and every fight without `rework` keep the `mortar` kind and the roster's abilities untouched. A form
//! is frozen once it is merged: a later rework of the Euphonium is a form 3 beside this file.
//!
//! **Form 3** (Aedan, 2026-12-11: the point blank "doesn't really fit the kit. Just make it shoot close to itself")
//! is form 2 without point blank: an enemy in touch as a shell comes due gets the shell like any other, its mark
//! on the enemy right beside the Euphonium (a shell never hurts its owner). Everything else is form 2's, so form 2
//! fights replay as they always have.
//!
//! - **Style** ([`want`]): the parade march. It keeps to the ropes and goes from corner to corner, a step on the
//!   beat and a halt off it, and at each corner it turns toward whichever next corner is further from the enemy.
//! - **The shell** ([`tick`]): one big shell every two beats. Its landing mark creeps after the enemy at a walk
//!   and locks half a beat before it lands; every hit makes the next blast a little wider, every miss a little
//!   narrower.
//! - **Point blank**: an enemy in touch as a shell comes due gets the bell flat in its face instead, a throw
//!   across the ring and a recoil for the Euphonium.
//! - **Craters**: every landing leaves a crater for six beats, seven at most. The enemy wades through one at half
//!   speed, the Euphonium does not.
//! - **MARCHING ORDERS, the band marches in** (in place of the speed-up): a rank of four marchers crosses the ring
//!   in four beats from the Euphonium's side; the lane of five furthest from the enemy is left open.
//! - **IDENTITY CRISIS, the switch** (in place of the copy): a bomb above its own head, and half a beat before it
//!   lands the two fighters change places. A hit on the Euphonium while it holds its note calls the switch off.
//! - **NOT A TUBA, the big one** (in place of the scattered barrage): one giant shell, four beats in the air; its
//!   mark follows the enemy exactly, then locks a beat and a quarter before it lands.
//!
//! Every shell here is one of the mortar's own ([`mortar::Shell`]), so it flies, lands and is recorded as form 1's
//! do (`mortar`, `shell`). Events beyond those: `fx_shell` (the salvo, its radius on the floor, its size: 1 a big
//! shell, 3 the giant, and 1), `fx_arc` and `blast` (point blank: x, y, aim, half-angle, from, to, seconds, 0; the
//! aim), `fx_crater` (x, y, radius, seconds), `band` (axis, way, where the rank starts, its speed, the open lane,
//! then the marchers' lanes), `band_hit` (x, y) and `fx_band_end`, `switch_call` (seconds, x, y), `switch` (the
//! mark, where the enemy stood, where the Euphonium stood) and `switch_off`, `switch_shell` (x, y) and
//! `switch_shell_hit` (the bomb's landing), `big_one` (the salvo, its flight, when it locks) and `big_boom` (x, y,
//! radius). Hits: `mortar` (the shell and the bomb), `blast`, `march`, `own_shell`, `big_one`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, lead, unit};
use crate::fight::Fight;
use crate::geom::{self, V2};
use crate::kinds::mortar::{Shell, ShellKind};
use crate::roster::{AbilityCfg, AbilityKind};

#[cfg(test)]
mod tests;

/// The newest form of the Euphonium this file is (form 3: form 2 without point blank), and the form it grew from.
pub const FORM: i64 = 3;
pub const FORM_2: i64 = 2;

/// What its hits take, in the engine's HP before the fight's damage scale and handicap (a tenth of what the app
/// shows). They are this form's own (the roster's `dmg` numbers are form 1's): the try-outs' numbers (12, 6, 7,
/// 14, 7, 40) times [`TUNE`], where the re-balance after the build put it inside the ground rules' band (rule 9,
/// GH5: 35% to 65% of its fights against the other 45 at even handicaps; `ballfight pairs --only EUPHONIUM --dmg
/// 0.45`).
const TUNE: f64 = 0.42;
const DMG_SHELL: f64 = 12.0 * TUNE;
const DMG_BLAST: f64 = 6.0 * TUNE;
const DMG_MARCH: f64 = 7.0 * TUNE;
const DMG_BOMB: f64 = 14.0 * TUNE;
const DMG_OWN: f64 = 7.0 * TUNE;
const DMG_GIANT: f64 = 40.0 * TUNE;

/// The shell: how often it fires and how long it flies in beats, its blast's radius and its knock, how fast its
/// mark creeps after the enemy, and how many beats before the landing the mark locks (the enemy's brain reads the
/// danger from then on).
const SHELL_EVERY_16THS: i64 = 8;
const SHELL_BEATS: f64 = 2.0;
const SHELL_R: f64 = 0.85;
const SHELL_KNOCK: f64 = 1.6;
const SHELL_CREEP: f64 = 2.0;
const LOCK_BEATS: f64 = 0.5;
/// Finding the range: what a hit adds to the next blast's radius, what a miss takes off it, and the most it adds.
const GROW_HIT: f64 = 0.1;
const GROW_MISS: f64 = 0.05;
const GROW_MAX: f64 = 0.4;
/// Point blank: how much further than touching the enemy may be, the blast's half-angle and how far it shows on
/// the floor past the ball, for how long, the enemy's knock and the Euphonium's recoil.
const BLANK_GAP: f64 = 0.55;
const BLANK_HALF: f64 = 0.75;
const BLANK_REACH: f64 = 2.2;
const BLANK_SECS: f64 = 0.3;
const BLANK_KNOCK: f64 = 2.6;
const RECOIL: f64 = 0.9;
/// A crater: its radius, how many beats it stays, how many the floor holds, and what is left of a step through it.
const CRATER_R: f64 = 0.7;
const CRATER_BEATS: f64 = 6.0;
const CRATERS: usize = 7;
const CRATER_SLOW: f64 = 0.5;
/// The band: how many beats it takes to cross, how far inside the ropes it starts and ends, its five lanes'
/// spacing, how close a marcher's middle comes to the enemy's edge to hit, and its shove.
const BAND_BEATS: f64 = 4.0;
const BAND_INSET: f64 = 0.3;
const LANE: f64 = 1.2;
const MARCHER_R: f64 = 0.38;
const MARCH_KNOCK: f64 = 1.8;
/// The switch: the bomb's flight and when the two change places, in beats, the bomb's radius and knock, its
/// radius and knock against the Euphonium itself, and the hit on the Euphonium (in dealt HP) that calls it off.
const BOMB_BEATS: f64 = 3.0;
const SWAP_BEATS: f64 = 2.5;
const BOMB_R: f64 = 0.9;
const BOMB_KNOCK: f64 = 1.8;
const OWN_R: f64 = 0.9;
const OWN_KNOCK: f64 = 1.4;
const CALL_OFF: f64 = 1.0;
/// The big one: its flight and how long before the landing it locks, in beats, the least warning in seconds the
/// enemy's brain gets at a fast tempo, how fast its mark follows (faster than anything runs), its radius, what
/// share of its damage is left at the edge, and its knock.
const GIANT_BEATS: f64 = 4.0;
const GIANT_LOCK_BEATS: f64 = 1.25;
const GIANT_WARN: f64 = 0.36;
const GIANT_CHASE: f64 = 30.0;
const GIANT: f64 = 2.0;
const GIANT_EDGE: f64 = 0.4;
const GIANT_KNOCK: f64 = 2.6;
/// The parade: how far inside the ropes its corners are, how near one counts as reached, and its pace on the
/// beat's first half and on its second.
const CORNER_INSET: f64 = 0.45;
const CORNER_NEAR: f64 = 0.35;
const STEP_PACE: f64 = 1.9;
const HALT_PACE: f64 = 0.25;

/// What a shell does when it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    /// Nothing more.
    Plain,
    /// The big one: its own damage by distance.
    Giant,
    /// The switch's bomb, called on its own feet: it hurts the Euphonium too when it still stands there.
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

/// What a EUPHONIUM in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The first event not yet read.
    ev_i: usize,
    /// What each flying shell does on landing, by salvo.
    tags: Vec<(i64, Tag)>,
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
    /// The switch: when the two change places, and the mark the enemy is put on.
    switch: Option<(f64, V2)>,
    /// The parade: the corner it marches to.
    corner: usize,
}

impl State {
    /// Whether the switch is called and the two are about to change places.
    pub(super) fn switching(&self) -> bool {
        self.switch.is_some()
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

/// Whether fighter `k` is a EUPHONIUM in its second form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && matches!(f.rules.form(k), FORM_2 | FORM) && f.balls[k].cfg.name == "EUPHONIUM"
}

/// Where the enemy will be `secs` from now, as the rework aims.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    geom::add(f.balls[o].p, lead(f, f.balls[k].p, o, secs))
}

/// One shell.
#[derive(Clone, Copy)]
struct Shot {
    /// Where it lands, and how long it flies.
    land: V2,
    flight: f64,
    /// Its damage, its splash and its knock.
    hit: [f64; 3],
    /// Its size for the picture: 1 a big shell, 3 the giant.
    style: i64,
    tag: Tag,
    /// How long before it lands the enemy's brain can read where (the mark is on the floor all along).
    warn: f64,
    /// Its mark chases the enemy at this speed until `lock` seconds before it lands (0: it does not).
    chase: f64,
    lock: f64,
}

/// Fires one shell out of the bell; returns its salvo number.
fn lob(f: &mut Fight, k: usize, s: Shot) -> i64 {
    let lim = f.rules.a - 0.2;
    let [dmg, splash, knock] = s.hit;
    let salvo = f.next_salvo;
    f.next_salvo += 1;
    let p1 = [clamp(s.land[0], -lim, lim), clamp(s.land[1], -lim, lim)];
    let (t0, t1) = (f.t, f.t + s.flight);
    f.shells.push(Shell {
        owner: k,
        p0: f.balls[k].p,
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
        vec![Value::Int(salvo), fv(shown), Value::Int(s.style), Value::Int(1)],
    );
    let st = &mut f.brain.euph[k];
    if s.chase > 0.0 {
        st.chases.push((salvo, t1 - s.lock, s.chase));
    }
    st.warns.push((salvo, t1 - s.warn.max(s.lock), shown + 0.3, t1));
    if s.tag != Tag::Plain {
        st.tags.push((salvo, s.tag));
    }
    salvo
}

/// The mortar's turn for a EUPHONIUM in its second form, on every 16th: one big shell every two beats, or the
/// bell in the face of an enemy that stands on top of it.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    let beat = f.rules.beat;
    let r = f.rules.r;
    let o = 1 - k;
    if crate::fight::stunned(f, k) {
        return;
    }
    // it holds its fire while it waits to change places
    if k16 % SHELL_EVERY_16THS != 0 || f.brain.euph[k].switch.is_some() {
        return;
    }
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let dist = geom::norm(geom::sub(foe, me));
    // ---- point blank (form 2 only): an enemy on top of it gets the bell in its face; form 3 shells it
    if f.rules.form(k) == FORM_2 && dist < 2.0 * r + BLANK_GAP && !f.balls[o].held {
        let u = unit(geom::sub(foe, me));
        let th = dmath::atan2(u[1], u[0]);
        let data = vec![
            fv(me[0]),
            fv(me[1]),
            fv(th),
            fv(BLANK_HALF),
            fv(r),
            fv(r + BLANK_REACH),
            fv(BLANK_SECS),
            Value::Int(0),
        ];
        f.ev("fx_arc", k as i64, data);
        f.ev("blast", k as i64, vec![fv(th)]);
        let mid = geom::add(me, geom::scale(u, dist * 0.5));
        if f.balls[o].shield <= 0.0 && f.damage(k, o, DMG_BLAST, "blast", mid, 0) {
            f.knock(o, u, BLANK_KNOCK);
        }
        // the recoil
        f.knock(k, geom::scale(u, -1.0), RECOIL);
        return;
    }
    // ---- one big shell: its mark creeps after the enemy and locks half a beat before it lands
    let fl = SHELL_BEATS * beat;
    let tgt = ahead(f, k, fl);
    let grow = f.brain.euph[k].grow;
    let salvo = lob(
        f,
        k,
        Shot {
            land: tgt,
            flight: fl,
            hit: [DMG_SHELL, SHELL_R + grow, SHELL_KNOCK],
            style: 1,
            tag: Tag::Plain,
            warn: LOCK_BEATS * beat,
            chase: SHELL_CREEP,
            lock: LOCK_BEATS * beat,
        },
    );
    f.ev(
        "mortar",
        k as i64,
        vec![Value::Int(1), Value::Int(salvo), fv(tgt[0]), fv(tgt[1])],
    );
}

/// Everything else it does in a step: what the landed shells set off, the craters, the band, the switch and the
/// marks that follow the enemy.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let mut st = std::mem::take(&mut f.brain.euph[k]);
    // ---- what happened since the last step
    let news: Vec<_> = f.events[st.ev_i.min(f.events.len())..].to_vec();
    st.ev_i = f.events.len();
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
            let tag = st
                .tags
                .iter()
                .position(|(s, _)| *s == salvo)
                .map(|i| st.tags.swap_remove(i).1);
            if tag == Some(Tag::Own) {
                f.ev("switch_shell", k as i64, vec![fv(at[0]), fv(at[1])]);
                if hit {
                    f.ev("switch_shell_hit", k as i64, vec![]);
                }
            }
            if tag.is_none() {
                // the big shell finds the range
                st.grow = if hit {
                    (st.grow + GROW_HIT).min(GROW_MAX)
                } else {
                    (st.grow - GROW_MISS).max(0.0)
                };
            }
            if tag != Some(Tag::Giant) {
                st.craters.push((at, t + CRATER_BEATS * beat));
                if st.craters.len() > CRATERS {
                    st.craters.remove(0);
                }
                f.ev(
                    "fx_crater",
                    k as i64,
                    vec![fv(at[0]), fv(at[1]), fv(CRATER_R), fv(CRATER_BEATS * beat)],
                );
            }
            match tag {
                Some(Tag::Giant) => {
                    let rel = geom::sub(f.balls[o].p, at);
                    let d = geom::norm(rel);
                    f.ev("big_boom", k as i64, vec![fv(at[0]), fv(at[1]), fv(GIANT)]);
                    let reach = GIANT + r * 0.6;
                    if d < reach {
                        let dmg = DMG_GIANT * (1.0 - (1.0 - GIANT_EDGE) * d / reach);
                        if f.damage(k, o, dmg, "big_one", f.balls[o].p, 0) {
                            let away = if d > 1e-3 { rel } else { f.balls[o].v };
                            f.knock(o, away, GIANT_KNOCK);
                        }
                    }
                }
                Some(Tag::Own) => {
                    let rel = geom::sub(f.balls[k].p, at);
                    if geom::norm(rel) < OWN_R + r * 0.6 && f.damage(o, k, DMG_OWN, "own_shell", f.balls[k].p, 0) {
                        f.knock(k, if geom::norm(rel) > 1e-3 { rel } else { [0.0, 1.0] }, OWN_KNOCK);
                    }
                }
                _ => {}
            }
        }
        // a hit on it breaks the switch it called
        if e.kind == "hit"
            && int(&e.fields[1]) == k as i64
            && num(&e.fields[2]) >= CALL_OFF
            && st.switch.take().is_some()
        {
            f.ev("switch_off", k as i64, vec![]);
        }
    }
    // ---- the craters slow the enemy
    st.craters.retain(|c| t < c.1);
    let foe = f.balls[o].p;
    if let Some(was) = st.foe_was
        && !f.balls[o].held
        && st.craters.iter().any(|c| geom::norm(geom::sub(foe, c.0)) < CRATER_R)
    {
        let moved = geom::sub(foe, was);
        if geom::norm(moved) < 0.3 {
            f.balls[o].p = geom::add(was, geom::scale(moved, CRATER_SLOW));
        }
    }
    // ---- the band marches across
    if let Some(mut b) = st.band.take() {
        b.pos += b.way * (2.0 * (a - BAND_INSET) / (BAND_BEATS * beat)) * dt;
        let foe = f.balls[o].p;
        let mut push = [0.0, 0.0];
        push[b.axis] = b.way;
        for m in &mut b.men {
            let mut at = [0.0, 0.0];
            at[b.axis] = b.pos;
            at[1 - b.axis] = m.0;
            if !m.1 && geom::norm(geom::sub(foe, at)) < MARCHER_R + r && !f.balls[o].held {
                m.1 = true;
                if f.balls[o].shield <= 0.0 && f.damage(k, o, DMG_MARCH, "march", at, 0) {
                    f.knock(o, push, MARCH_KNOCK);
                }
                f.ev("band_hit", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
        if b.pos.abs() <= a - BAND_INSET {
            st.band = Some(b);
        } else {
            f.ev("fx_band_end", k as i64, vec![]);
        }
    }
    // ---- the switch
    if let Some((at, mark)) = st.switch
        && t >= at
    {
        st.switch = None;
        if !f.balls[o].held {
            // the enemy stands on the mark now, whatever has shoved the Euphonium off it since
            let (q, was) = (f.balls[o].p, f.balls[k].p);
            f.balls[k].p = q;
            f.balls[o].p = mark;
            f.ev(
                "switch",
                k as i64,
                vec![fv(mark[0]), fv(mark[1]), fv(q[0]), fv(q[1]), fv(was[0]), fv(was[1])],
            );
        }
    }
    // ---- the marks that chase the enemy, and the dangers it can read by now
    let (to, lim) = (f.balls[o].p, a - 0.2);
    st.chases.retain(|c| t < c.1);
    for &(salvo, _, speed) in &st.chases {
        if let Some(sh) = f.shells.iter_mut().find(|s| s.salvo == salvo) {
            let d = geom::sub(to, sh.p1);
            let n = geom::norm(d);
            if n > 1e-6 {
                let p = geom::add(sh.p1, geom::scale(d, (speed * dt).min(n) / n));
                sh.p1 = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
            }
        }
    }
    let (due, later): (Vec<_>, Vec<_>) = st.warns.iter().partition(|w| t >= w.1);
    st.warns = later;
    for (salvo, _, rad, t_hit) in due {
        if let Some(c) = f.shells.iter().find(|s| s.salvo == salvo).map(|s| s.p1) {
            tells::publish(f, k, Shape::Circle { c, r: rad }, t_hit);
        }
    }
    st.foe_was = Some(f.balls[o].p);
    f.brain.euph[k] = st;
}

/// The axis and the way the band marches: from the Euphonium's side toward the enemy's.
fn roll_way(f: &Fight, k: usize) -> (usize, f64) {
    let d = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let axis = if d[0].abs() >= d[1].abs() { 0 } else { 1 };
    (axis, if d[axis] >= 0.0 { 1.0 } else { -1.0 })
}

/// A special move of the roster's that this form replaces; `false`: the roster's move goes ahead (a fighter that
/// is not a EUPHONIUM in its second form, or a kind this form leaves alone).
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    match ab.kind {
        AbilityKind::Haste => {
            // MARCHING ORDERS, the band marches in: five lanes across, and the one furthest from the enemy stays
            // at home (that is the gap)
            let (axis, way) = roll_way(f, k);
            let across = foe[1 - axis];
            let mut slots: Vec<f64> = (0..5).map(|i| -2.0 * LANE + LANE * f64::from(i)).collect();
            let far = (0..5)
                .max_by(|&i, &j| (slots[i] - across).abs().total_cmp(&(slots[j] - across).abs()))
                .unwrap_or(0);
            let gap = slots.remove(far);
            let pos = -way * (a - BAND_INSET);
            let mut data = vec![
                Value::Int(axis as i64),
                fv(way),
                fv(pos),
                fv(2.0 * (a - BAND_INSET) / (BAND_BEATS * beat)),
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
                    t + BAND_BEATS * beat,
                );
            }
            f.brain.euph[k].band = Some(Band {
                axis,
                way,
                pos,
                men: slots.into_iter().map(|s| (s, false)).collect(),
            });
            true
        }
        AbilityKind::Copy => {
            // IDENTITY CRISIS, the switch: a bomb on its own feet, and the two change places just before it lands
            if f.brain.euph[k].switch.is_some() {
                return true;
            }
            let salvo = lob(
                f,
                k,
                Shot {
                    land: me,
                    flight: BOMB_BEATS * beat,
                    hit: [DMG_BOMB, BOMB_R, BOMB_KNOCK],
                    style: 1,
                    tag: Tag::Own,
                    warn: LOCK_BEATS * beat,
                    chase: 0.0,
                    lock: 0.0,
                },
            );
            f.ev(
                "mortar",
                k as i64,
                vec![Value::Int(1), Value::Int(salvo), fv(me[0]), fv(me[1])],
            );
            f.brain.euph[k].switch = Some((t + SWAP_BEATS * beat, me));
            f.ev(
                "switch_call",
                k as i64,
                vec![fv(SWAP_BEATS * beat), fv(me[0]), fv(me[1])],
            );
            true
        }
        AbilityKind::Barrage => {
            // NOT A TUBA, the big one: its mark follows the enemy, then locks
            let lock = GIANT_LOCK_BEATS * beat;
            let salvo = lob(
                f,
                k,
                Shot {
                    land: foe,
                    flight: GIANT_BEATS * beat,
                    hit: [0.0, -1.0, 0.0],
                    style: 3,
                    tag: Tag::Giant,
                    warn: GIANT_WARN,
                    chase: GIANT_CHASE,
                    lock,
                },
            );
            f.ev(
                "big_one",
                k as i64,
                vec![Value::Int(salvo), fv(GIANT_BEATS * beat), fv(GIANT_BEATS * beat - lock)],
            );
            f.ev(
                "mortar",
                k as i64,
                vec![Value::Int(1), Value::Int(salvo), fv(foe[0]), fv(foe[1])],
            );
            true
        }
        _ => false,
    }
}

/// What a EUPHONIUM in its second form wants for this step (`None`: it is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    // it stands while it waits to change places
    if f.brain.euph[k].switch.is_some() {
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 720.0,
            accel: 30.0,
            ropes: true,
        });
    }
    // the parade: round the square on the beat, a step and a halt, away from the enemy
    let c = v.lim - CORNER_INSET;
    let corners = [[c, c], [-c, c], [-c, -c], [c, -c]];
    let mut i = f.brain.euph[k].corner % 4;
    if geom::norm(geom::sub(corners[i], v.me)) < CORNER_NEAR {
        // on to the next corner, the way that leads away from the enemy
        let (fwd, back) = ((i + 1) % 4, (i + 3) % 4);
        let far = |j: usize| geom::norm(geom::sub(corners[j], v.foe));
        i = if far(fwd) >= far(back) { fwd } else { back };
        f.brain.euph[k].corner = i;
    }
    let ph = (v.cyc).rem_euclid(1.0);
    Some(Want {
        dir: unit(geom::sub(corners[i], v.me)),
        pace: if ph < 0.5 { STEP_PACE } else { HALT_PACE },
        turn: 1440.0,
        accel: 40.0,
        ropes: true,
    })
}
