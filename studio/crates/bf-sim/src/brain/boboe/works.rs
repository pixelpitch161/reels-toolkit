//! BASS OBOE's level 2 special, THE WORKS: the canvas opens on the clock's own movement, two brass gears in mesh, and
//! the enemy is fed between them a tooth at a time, beard first, with the shut bass oboe as the ratchet lever.
//!
//! It starts on the clap of the clock's hands ([`super::closing::clapped`]): that throws the enemy not into the ropes but
//! into the cradle over the nip, where both wheels turn down the screen. If no clap comes within [`PATIENCE`] beats of
//! the special being due, the fighter goes up to the enemy and bats it there with the shut instrument, a beat after the
//! start ([`Stage::Bat`]). From that blow on everything runs on quarter beats (`q`), always at the same place in the
//! ring, mirrored if the fighter is on the right:
//!
//! | q | |
//! |---|---|
//! | 0 to 4 | the enemy flies, dazed; the canvas opens, the wheels rise; the fighter steps to the lever |
//! | 4 | the enemy drops between the wheels, the lever onto its shaft |
//! | 6, 8, 10 | a tooth each ([`DMG_TOOTH`]); the third bites the glass itself |
//! | 12 | the crunch ([`DMG_CRUNCH`]): the wheels jam |
//! | 13 to 16 | the fighter leans right back and hauls |
//! | 16 | the last heave ([`DMG_LAST`]): the enemy pops out below and flies down the screen |
//! | 20 to 24 | the wheels sink, the canvas closes |
//!
//! From the cradle to the crunch the enemy goes on with its own attacks (unless they are its footwork: [`on_foot`]);
//! its specials wait. **A hard knock on the fighter** (a boost of [`TORN_OFF`] or more) in that time costs it the lever: the wheels whirl back and the enemy shoots out
//! up the screen, without what the teeth hold of its beard ([`DMG_RIP`] if they hold any). If anything else takes the
//! enemy or the fighter, the machine lets go and folds up.
//!
//! Events (all of fighter `k`):
//! - `bow_wind` (seconds until the blow at the earliest): no clap came, it winds up to bat the enemy;
//! - `bow_start` (the big wheel's side: 1 left as in the design, -1 mirrored; 1 thrown by the clap or 0 batted; the
//!   enemy's x, y; the fighter's x, y; seconds of a quarter beat): the blow, q 0. All later times follow from it;
//! - `bow_clank` (the enemy's x, y): it drops into the cradle, the wheels seat, the lever is on;
//! - `bow_tooth` (which, 1 to 3; the enemy's x, y): a tooth;
//! - `bow_crunch` (1 or 2; the enemy's x, y): the jam, then the last heave;
//! - `bow_mesh`: the wheels fall back into mesh behind it and run free;
//! - `bow_free` (the teeth so far; the enemy's x, y; the fighter's x, y): the lever is lost;
//! - `bow_shut`: the canvas has closed;
//! - `bow_end` (0 it is done, 1 something broke it off; q then): from here a machine that is still open folds up.
//!
//! Hits: `works` (a tooth), `crunch` (both crunches), `rip` (the beard).

use super::{TUNE, carry, driven, free, from_screen, fv, hindered, iv, release, seize, takeable, to_screen, walk};
use crate::brain::clamp;
use crate::fight::{Fight, rewinding};
use crate::geom::{self, V2};
use crate::roster::WeaponCfg;

/// Damage before the fighter's own scale, in points of 100: a tooth, the crunch, the last heave, the beard torn off.
const DMG_TOOTH: f64 = 5.0 * TUNE;
const DMG_CRUNCH: f64 = 32.0 * TUNE;
const DMG_LAST: f64 = 47.0 * TUNE;
const DMG_RIP: f64 = 12.0 * TUNE;

/// Beats it waits for a clap to throw the enemy; how many quarter beats more it stands there with the instrument drawn
/// back, if the enemy cannot be taken on the beat (in the middle of a hop).
const PATIENCE: f64 = 8.0;
const TRIES: i64 = 16;
/// Where it stands from the enemy to bat it, the furthest it reaches, how long before the blow it steps there, and its
/// longest step for it.
const BAT_FROM: f64 = 1.85;
const BAT_REACH: f64 = 2.6;
const BAT_STEP: f64 = 0.17;
const BAT_WAY: f64 = 2.6;

// ------------------------------------------------------------------ the machine (the picture has the same numbers)

/// The nip: how far it is from the ring's middle across the screen, on the side away from the fighter.
pub const NIP: f64 = 0.75;
/// The two wheels' pitch radii, and how much of a parting each gives way by.
pub const WHEELS: [f64; 2] = [1.300, 0.975];
pub const GIVES: [f64; 2] = [0.40, 0.60];
/// The fighter's ball on the lever, from the big wheel's shaft.
pub const LEVER: f64 = 2.05;
/// Quarter beats: the enemy is in the cradle, the teeth, the jam, the last heave, the wheels in mesh again, the canvas
/// shut, the end; how long after the lever is lost it ends.
pub const CLANK: f64 = 4.0;
pub const TEETH: [f64; 3] = [6.0, 8.0, 10.0];
pub const JAM: f64 = 12.0;
pub const LAST: f64 = 16.0;
pub const MESH: f64 = 17.0;
pub const SHUT: f64 = 23.6;
pub const END: f64 = 24.0;
pub const FOLDS: f64 = 7.0;
/// A tooth goes by in this share of the two quarter beats it has.
const JERK: f64 = 0.45;
/// The enemy before the line of the shafts: in the cradle, bitten, jammed; how far past it the last heave carries it,
/// in how many quarter beats; how much it slips and scrabbles back at a tooth.
const CRADLE: f64 = 1.30;
const BITTEN: f64 = 0.79;
const JAMMED: f64 = 0.35;
const OUT: f64 = -0.55;
const POPS: f64 = 0.7;
const SLIPS: f64 = 0.10;
/// How far the shafts are forced apart at the most, and in how many quarter beats they fall back into mesh.
pub const PART: f64 = 0.42;
const FALLS: f64 = 0.4;
/// The lever's angles in degrees: at rest, after a haul, jammed, leant right back, after the last heave.
const REST: f64 = -12.0;
const HAULED: f64 = 12.0;
const STUCK: f64 = 8.0;
const LEANT: f64 = -20.0;
const HEAVED: f64 = 22.0;

/// The knock on the fighter that costs it the lever, the most a smaller one does, and the enemy's speeds: popped out
/// below, freed above.
const TORN_OFF: f64 = 2.0;
const BOLTED: f64 = 0.3;
const V_POP: f64 = 8.5;
const V_FREE: f64 = 6.5;

/// Where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// The windup to bat the enemy, and the blows still left to try.
    Bat { tries: i64, stepped: bool },
    /// The machine runs; `next` is the next thing of [`Works::happens`].
    Runs { next: usize },
    /// The lever was lost at this q.
    Lost(f64),
}

/// A THE WORKS under way.
#[derive(Clone, Debug)]
pub struct Works {
    stage: Stage,
    /// When the blow is or was that throws the enemy into the cradle.
    t0: f64,
    /// 1 with the fighter on the left, -1 mirrored.
    side: f64,
    /// Where the enemy was at the blow, and whether it is ours now.
    from: V2,
    holds: bool,
    /// Where it was put last, and whether it has moved by itself from there, held or not (a ride or a roll of its own
    /// attack): then it is dazed.
    at: V2,
    strays: bool,
}

/// `x` of the way through a tooth's two quarter beats: how much of the tooth has gone by.
fn jerk(x: f64) -> f64 {
    let u = 1.0 - clamp(x / JERK, 0.0, 1.0);
    1.0 - u * u * u
}

fn smooth(x: f64) -> f64 {
    let x = clamp(x, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How far before the line of the shafts the enemy's middle is at `q`, from the cradle on.
fn depth(q: f64) -> f64 {
    if q >= LAST {
        let u = clamp((q - LAST) / POPS, 0.0, 1.0);
        return JAMMED + (OUT - JAMMED) * u * u;
    }
    if q >= JAM {
        return BITTEN + (JAMMED - BITTEN) * jerk((q - JAM) / 2.0);
    }
    if q >= TEETH[2] {
        return CRADLE + (BITTEN - CRADLE) * jerk((q - TEETH[2]) / 2.0);
    }
    // the beard is wound in: a jerk toward the nip, and it scrabbles back
    let slip = |at: f64| {
        let x = (q - at) / 2.0;
        if (0.0..1.0).contains(&x) {
            jerk(x) * (1.0 - smooth((x - JERK) / 0.5))
        } else {
            0.0
        }
    };
    CRADLE - SLIPS * (slip(TEETH[0]) + slip(TEETH[1]))
}

/// How far the shafts are forced apart at `q`: by the enemy between them, until they fall back into mesh behind it.
fn parted(q: f64) -> f64 {
    let wedged = 1.0 - clamp((depth(q) - 0.9) / (CRADLE - 0.9), 0.0, 1.0);
    PART * wedged * (1.0 - smooth((q - MESH + FALLS) / FALLS))
}

/// The lever's angle at `q`, in degrees off the line from the shaft to the fighter's side; more is further up the
/// screen.
fn lever(q: f64) -> f64 {
    if q >= LAST {
        return LEANT + (HEAVED - LEANT) * jerk((q - LAST) / 2.0);
    }
    if q >= JAM {
        let stuck = REST + (STUCK - REST) * jerk((q - JAM) / 2.0);
        return stuck + (LEANT - STUCK) * smooth((q - JAM - 1.0) / 1.6);
    }
    let Some(&at) = TEETH.iter().rev().find(|&&at| q >= at) else {
        return REST;
    };
    let x = (q - at) / 2.0;
    let hauled = REST + (HAULED - REST) * jerk(x);
    hauled + (REST - HAULED) * smooth((x - 0.5) / 0.5)
}

/// Whether fighter `o`'s own attack is its footwork (it hops, walks or whirls round a peg): between the wheels it has no
/// ground for that.
fn on_foot(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.hopper || b.walker || matches!(b.cfg.weapon, WeaponCfg::Anchor(_))
}

/// Whether fighter `o` is a VOICE on its way from word to word: nearly always in the air, but whatever takes hold of it
/// throws it off its line, so the blow can.
fn sings(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    crate::brain::voice::on(f, o) && b.air && !(b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, o))
}

impl Works {
    /// The ring's point `x` across and `z` down the screen, mirrored with the machine.
    fn at(&self, x: f64, z: f64) -> V2 {
        from_screen(self.side * x, z)
    }

    /// Quarter beats since the blow.
    fn q(&self, f: &Fight) -> f64 {
        (f.t - self.t0) * 4.0 / f.rules.beat
    }

    /// Where the fighter stands at the lever.
    fn stand(&self, q: f64) -> V2 {
        let a = geom::radians(lever(q));
        let shaft = NIP - WHEELS[0] - GIVES[0] * parted(q);
        let (s, c) = (bf_core::dmath::sin(a), bf_core::dmath::cos(a));
        self.at(shaft - LEVER * c, -LEVER * s)
    }

    /// Where the enemy is while the machine has it.
    fn feed(&self, q: f64) -> V2 {
        let d = depth(q);
        let across = 0.042 + 0.048 * clamp(d / CRADLE, 0.0, 1.0);
        let to = self.at(NIP + across, -d);
        if q >= CLANK {
            return to;
        }
        let u = clamp(q / CLANK, 0.0, 1.0);
        geom::add(self.from, geom::scale(geom::sub(to, self.from), u))
    }

    /// The blow: the enemy is ours and on its way.
    fn blow(&mut self, f: &mut Fight, k: usize, clap: bool) {
        let o = 1 - k;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        self.t0 = f.t;
        self.side = if to_screen(me)[0] <= 0.0 { 1.0 } else { -1.0 };
        (self.from, self.at) = (foe, foe);
        self.holds = true;
        self.stage = Stage::Runs { next: 0 };
        // (a knock of before is not one on the lever)
        f.balls[k].boost = f.balls[k].boost.min(BOLTED);
        seize(f, o);
        let data = vec![
            iv(self.side as i64),
            iv(i64::from(clap)),
            fv(foe[0]),
            fv(foe[1]),
            fv(me[0]),
            fv(me[1]),
            fv(f.rules.beat / 4.0),
        ];
        f.ev("bow_start", k as i64, data);
    }

    /// Lets the enemy go along `way`, if it is still ours.
    fn let_go(&mut self, f: &mut Fight, k: usize, way: V2, speed: f64) {
        if self.holds && !driven(f, 1 - k) {
            release(f, 1 - k, way, speed);
        } else if self.holds {
            f.balls[1 - k].held = false;
        }
        self.holds = false;
    }

    /// It is over (`why` 1: something broke it off).
    fn end(&mut self, f: &mut Fight, k: usize, why: i64) {
        let down = self.at(0.0, 1.0);
        let v = f.rules.v;
        self.let_go(f, k, down, v);
        let q = self.q(f);
        f.ev("bow_end", k as i64, vec![iv(why), fv(q)]);
    }

    /// One step of it; says whether it goes on.
    fn step(&mut self, f: &mut Fight, k: usize) -> bool {
        let q = self.q(f);
        match self.stage {
            Stage::Bat { tries, stepped } => return self.bat(f, k, tries, stepped),
            Stage::Lost(at) => {
                if q >= at + FOLDS {
                    f.ev("bow_shut", k as i64, Vec::new());
                    self.end(f, k, 0);
                    return false;
                }
                return true;
            }
            Stage::Runs { .. } => {}
        }
        if self.holds {
            let b = &f.balls[k];
            let taken = b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k);
            let working = (CLANK..JAM).contains(&q);
            if driven(f, 1 - k) || (taken && !working) {
                self.end(f, k, 1);
                return false;
            }
            if working && (hindered(f, k) || f.balls[k].boost >= TORN_OFF) {
                self.torn_off(f, k, q);
                return true;
            }
        }
        self.work(f, k, q);
        self.happens(f, k, q);
        if q >= END {
            self.end(f, k, 0);
            return false;
        }
        true
    }

    /// The windup: it steps up to the enemy and strikes on the beat; if something else has the enemy then, on the first
    /// quarter beat after that at which nothing does.
    fn bat(&mut self, f: &mut Fight, k: usize, tries: i64, stepped: bool) -> bool {
        let o = 1 - k;
        if hindered(f, k) {
            self.end(f, k, 1);
            return false;
        }
        let off = geom::sub(f.balls[k].p, f.balls[o].p);
        let d = geom::norm(off);
        if !stepped && f.t >= self.t0 - BAT_STEP {
            self.stage = Stage::Bat { tries, stepped: true };
            let go = clamp(d - BAT_FROM, -0.6, BAT_WAY);
            if go.abs() > 0.1 && d > 1e-6 {
                let to = geom::sub(f.balls[k].p, geom::scale(off, go / d));
                walk(f, k, to, super::STEP_SECS);
            }
        }
        if f.t < self.t0 - 1e-6 {
            return true;
        }
        if (takeable(f, o) || sings(f, o)) && d < BAT_REACH {
            self.blow(f, k, false);
            return true;
        }
        if tries == 0 {
            self.end(f, k, 1);
            return false;
        }
        self.t0 += f.rules.beat / 4.0;
        self.stage = Stage::Bat {
            tries: tries - 1,
            stepped: false,
        };
        true
    }

    /// Both balls where the machine has them.
    fn work(&mut self, f: &mut Fight, k: usize, q: f64) {
        f.balls[k].boost = f.balls[k].boost.min(BOLTED);
        if (CLANK..MESH + 1.0).contains(&q) {
            f.balls[k].p = self.stand(q);
        }
        if !self.holds {
            return;
        }
        let to = self.feed(q);
        self.strays |= geom::norm(geom::sub(f.balls[1 - k].p, self.at)) > 0.05;
        self.at = to;
        let dazed = !(CLANK..JAM).contains(&q) || self.strays || on_foot(f, 1 - k);
        carry(f, 1 - k, to, dazed);
        if q >= LAST + POPS {
            let down = self.at(0.04, 1.0);
            self.let_go(f, k, down, V_POP);
        }
    }

    /// What happens at its moment, each thing once.
    fn happens(&mut self, f: &mut Fight, k: usize, q: f64) {
        // (the fighter goes to the lever in two steps)
        const STEPS: [f64; 2] = [0.6, 2.4];
        const AT: [f64; 10] = [
            STEPS[0], STEPS[1], CLANK, TEETH[0], TEETH[1], TEETH[2], JAM, LAST, MESH, SHUT,
        ];
        let Stage::Runs { next } = self.stage else {
            return;
        };
        if next >= AT.len() || q < AT[next] - 1e-6 {
            return;
        }
        self.stage = Stage::Runs { next: next + 1 };
        let o = 1 - k;
        let foe = self.at;
        let who = k as i64;
        let place = vec![fv(foe[0]), fv(foe[1])];
        let told = |n: i64| [vec![iv(n)], place.clone()].concat();
        match next {
            0 | 1 => {
                let (me, to) = (f.balls[k].p, self.stand(CLANK));
                let way = geom::sub(to, me);
                let share = if next == 0 { 0.5 } else { 1.0 };
                if geom::norm(way) * share > 0.05 {
                    walk(f, k, geom::add(me, geom::scale(way, share)), super::STEP_SECS);
                }
            }
            2 => f.ev("bow_clank", who, place),
            3..=5 => {
                f.ev("bow_tooth", who, told(next as i64 - 2));
                f.damage(k, o, DMG_TOOTH, "works", foe, 0);
            }
            6 => {
                f.ev("bow_crunch", who, told(1));
                let dmg = super::rolled(f, DMG_CRUNCH);
                f.damage(k, o, dmg, "crunch", foe, 0);
            }
            7 => {
                f.ev("bow_crunch", who, told(2));
                let dmg = super::rolled(f, DMG_LAST);
                f.damage(k, o, dmg, "crunch", foe, 1);
            }
            8 => f.ev("bow_mesh", who, Vec::new()),
            _ => f.ev("bow_shut", who, Vec::new()),
        }
    }

    /// A hard knock: the lever is lost, the wheels whirl back, and the enemy shoots out the way it came in.
    fn torn_off(&mut self, f: &mut Fight, k: usize, q: f64) {
        let o = 1 - k;
        let teeth = TEETH.iter().filter(|&&at| q >= at).count();
        let (me, foe) = (f.balls[k].p, self.at);
        let data = vec![iv(teeth as i64), fv(foe[0]), fv(foe[1]), fv(me[0]), fv(me[1])];
        f.ev("bow_free", k as i64, data);
        if teeth > 0 {
            f.damage(k, o, DMG_RIP, "rip", foe, 0);
        }
        let up = self.at(-0.12, -1.0);
        self.let_go(f, k, up, V_FREE);
        self.stage = Stage::Lost(q);
    }
}

/// Whether it would rather wait for a better beat: for a clap that throws the enemy, up to [`PATIENCE`] beats.
pub fn waits(f: &Fight, k: usize) -> bool {
    let due = f.balls[k].ready[0].unwrap_or(f.t);
    !super::closing::clapped(f, k) && f.t < due + PATIENCE * f.rules.beat - 1e-6
}

/// Starts it: thrown by the clap of this very beat, or with the windup of a blow.
pub fn start(f: &mut Fight, k: usize) {
    if f.brain.boboe[k].works.is_some() {
        return;
    }
    let mut s = Works {
        stage: Stage::Bat {
            tries: TRIES,
            stepped: false,
        },
        t0: f.t,
        side: 1.0,
        from: [0.0; 2],
        holds: false,
        at: [0.0; 2],
        strays: false,
    };
    if super::closing::clapped(f, k) && free(f, 1 - k) {
        s.blow(f, k, true);
    } else {
        s.t0 = f.t + f.rules.beat;
        f.ev("bow_wind", k as i64, vec![fv(f.rules.beat)]);
    }
    f.brain.boboe[k].works = Some(s);
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    let Some(mut s) = f.brain.boboe[k].works.take() else {
        return;
    };
    if s.step(f, k) {
        f.brain.boboe[k].works = Some(s);
    }
}

#[cfg(test)]
mod tests;
