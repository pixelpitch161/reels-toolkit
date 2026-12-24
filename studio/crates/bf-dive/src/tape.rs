//! What only the fight that is really played has: luck, the time, and everything that is written down for the record.
//!
//! Hits lead up to the big beat or ring on after it, so things are not written down in the order of their time; the
//! record sorts them. "Now" in this crate means: in the order they are played.

use crate::kit::Slot;
use crate::lights::Lights;
use crate::luck::Luck;
use crate::record::{Event, How, Light, Plant, Sign, What};
use crate::state::{Field, Fight, HEADS, Thing, ThingKind};

/// The video is four beats ahead of the fight's own time: its first bar is the line-up card.
pub(crate) const CARD: f64 = 4.0;

/// Something set up that is still there.
struct Open {
    thing: Thing,
    plant: Plant,
}

/// Luck, time and the log of a fight.
pub(crate) struct Tape {
    /// Its random numbers.
    pub luck: Box<dyn Luck>,
    /// Which specials are ready.
    pub lights: Lights,
    /// The turn being played, missed ones counted.
    sn: u32,
    /// The fight's time in beats: turn `n` hits at `4 * n`.
    t: f64,
    /// How much later the hit being played comes (below 0: sooner).
    later: f64,
    log: Vec<Event>,
    /// Every sign that is up, on everyone.
    up: [Vec<Sign>; HEADS],
    /// Those that nothing is drawn for.
    unseen: [Vec<Sign>; HEADS],
    /// Everything set up that is still there.
    open: Vec<Open>,
    planted: u16,
}

impl Tape {
    /// An empty one that takes its luck from `luck`.
    pub fn new(luck: Box<dyn Luck>) -> Tape {
        Tape {
            luck,
            lights: Lights::default(),
            sn: 0,
            t: 0.0,
            later: 0.0,
            log: Vec::new(),
            up: Default::default(),
            unseen: Default::default(),
            open: Vec::new(),
            planted: 0,
        }
    }

    /// The video's beat just now.
    pub fn beat(&self) -> f64 {
        (self.t + self.later) + CARD
    }

    /// Writes `what` down, and says at which beat.
    fn write(&mut self, what: What) -> f64 {
        /// How many beats before now it looks for something that is still to come: whatever was written before that is over.
        /// (Turns can't be counted instead: one that is missed takes no time, and several can be missed in a row.)
        const LATELY: f64 = 8.0;
        let (sn, now) = (self.sn, self.beat());
        let lately = self.log.iter().rev().take_while(|e| e.beat > now - LATELY);
        // (a later hit may have been played before this)
        let beat = lately
            .filter(|e| what.follows(&e.what))
            .map(|e| e.beat)
            .fold(now, f64::max);
        self.log.push(Event { beat, sn, what });
        beat
    }

    fn on(&mut self, who: usize, sign: Sign, n: u8, by: usize) {
        // (a shield takes the place of another one)
        let shield = |s: &Sign| matches!(s, Sign::Shield(_));
        let old = self.up[who]
            .iter()
            .copied()
            .find(|s| shield(&sign) && shield(s) && *s != sign);
        if let Some(old) = old {
            self.off(who, old);
        }
        let by = Some(by);
        self.write(What::On { who, sign, n, by });
        self.unseen[who].retain(|&s| s != sign);
        self.now_up(who, sign);
    }

    fn now_up(&mut self, who: usize, sign: Sign) {
        if !self.up[who].contains(&sign) {
            self.up[who].push(sign);
        }
    }

    fn off(&mut self, who: usize, sign: Sign) {
        self.unseen[who].retain(|&s| s != sign);
        if let Some(i) = self.up[who].iter().position(|&s| s == sign) {
            self.up[who].remove(i);
            self.write(What::Off { who, sign });
        }
    }

    /// Takes a thing off the list of those that are still there.
    fn close(&mut self, id: u16) -> Option<Open> {
        let i = self.open.iter().position(|o| o.thing.id == id)?;
        Some(self.open.remove(i))
    }

    fn gone(&mut self, id: u16) {
        if let Some(Open { thing, plant }) = self.close(id) {
            self.write(What::Gone {
                by: thing.by.into(),
                what: plant,
            });
        }
    }

    /// `who` is out: with that every sign on it ends, and everything that sits on it or is its own is gone.
    fn out(&mut self, who: usize, by: Option<usize>) {
        let beat = self.write(What::Out { who, by });
        self.up[who].clear();
        self.unseen[who].clear();
        let gone = |t: &Thing| t.kind.on() == Some(who) || usize::from(t.by) == who;
        let all = self.open.iter().map(|o| o.thing);
        for thing in all.filter(gone).collect::<Vec<_>>() {
            self.gone(thing.id);
        }
        self.lights.out(beat, who);
    }

    /// The log and the lights, in time order.
    pub fn finished(mut self) -> (Vec<Event>, Vec<Light>) {
        self.log.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        (self.log, self.lights.list())
    }
}

/// What the tests look at after every turn.
#[cfg(test)]
impl Tape {
    /// The signs that are up on `who`.
    pub fn up(&self, who: usize) -> &[Sign] {
        &self.up[who]
    }

    /// The signs that `who` is under without anybody seeing it.
    pub fn unseen(&self, who: usize) -> &[Sign] {
        &self.unseen[who]
    }

    /// Everything set up that is still there: whose, as the record says it, and its number.
    pub fn still_there(&self) -> impl Iterator<Item = (usize, &Plant, u16)> {
        self.open.iter().map(|o| (o.thing.by.into(), &o.plant, o.thing.id))
    }

    /// What is written down so far, in the order it was played.
    pub fn written(&self) -> &[Event] {
        &self.log
    }
}

impl What {
    /// Whether this can't come before `other`, that is written down already, in the time of the fight either: nobody goes
    /// back to where it was, and nothing goes away before the last thing it did.
    fn follows(&self, other: &What) -> bool {
        let moves = |what: &What| match *what {
            What::Move { who, .. } => [Some(who), None],
            What::Swap { who, with } => [Some(who), Some(with)],
            _ => [None; 2],
        };
        match (self, other) {
            (What::Move { .. } | What::Swap { .. }, _) => {
                let mine = moves(self);
                moves(other).iter().any(|who| who.is_some() && mine.contains(who))
            }
            (What::Goes { id, .. }, What::Does { id: Some(it), .. } | What::Comes { id: it, .. }) => id == it,
            (What::Does { id: Some(id), .. }, What::Comes { id: it, .. }) => id == it,
            // (the hit that knocks somebody out is its last one)
            (What::Hurt { who, hp: 0, .. } | What::Out { who, .. }, What::Hurt { who: it, .. }) => who == it,
            _ => false,
        }
    }
}

impl ThingKind {
    /// How the record says it.
    fn plant(self, field: &Field) -> Plant {
        match self {
            ThingKind::Pop { on } => Plant::Pop { on: on.into() },
            ThingKind::Chord { on } => Plant::Chord { on: on.into() },
            ThingKind::Coil { on, .. } => Plant::Coil { on: on.into() },
            ThingKind::Echo { row, .. } => Plant::Echo {
                sq: row.map(|r| field.sqs(r)),
            },
            ThingKind::Beam { row } => Plant::Beam { sq: field.sqs(row) },
            ThingKind::Buzz => Plant::Buzz,
            ThingKind::Pool { at } => Plant::Pool {
                at: field.sq(at.into()),
            },
            ThingKind::Years { squares } => Plant::Years { sq: field.sqs(squares) },
            ThingKind::Kettle { at, slid } => Plant::Kettle {
                at: field.sq(at.into()),
                slid,
            },
            ThingKind::Hive { at, until } => Plant::Hive {
                at: field.sq(at.into()),
                until: until.into(),
            },
            ThingKind::Spout { at, until } => Plant::Spout {
                at: field.sq(at.into()),
                until: until.into(),
            },
            ThingKind::Spring => Plant::Spring,
        }
    }
}

impl Fight {
    /// Sets the time to `t` beats (turn `n` hits at `4 * n`).
    pub fn set_time(&mut self, t: f64) {
        let sn = self.now.sn.into();
        if let Some(tape) = &mut self.tape {
            (tape.sn, tape.t, tape.later) = (sn, t, 0.0);
        }
    }

    /// A random number, if this fight is really played: nobody knows them before.
    pub fn luck(&mut self) -> Option<f64> {
        self.tape.as_mut().map(|t| t.luck.random())
    }

    /// Back from what comes later than its time, or sooner.
    pub fn on_time(&mut self) {
        if let Some(tape) = &mut self.tape {
            tape.later = 0.0;
        }
    }

    /// Does something `beats` later (below 0: sooner) than now.
    pub fn later(&mut self, beats: f64, what: impl FnOnce(&mut Fight)) {
        let before = self.tape.as_ref().map(|t| t.later);
        self.nudge(beats);
        what(self);
        if let (Some(tape), Some(before)) = (&mut self.tape, before) {
            tape.later = before;
        }
    }

    /// For how many more beats the move being played still hits `v`: what goes off over that move (an echo, somebody's
    /// waterspout) hurts it after that, not in the middle. Nothing for the move's own hits.
    pub fn still_hit(&self, v: usize) -> f64 {
        let Some(tape) = self.tape.as_ref().filter(|_| !self.now.hitting) else {
            return 0.0;
        };
        let now = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        let hits = now.filter(|e| matches!(e.what, What::Hurt { who, .. } if who == v));
        hits.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// For how many more beats `v` still moves, as written down so far: a move may have played a later one of its hits before
    /// this one, and nobody goes back in time. What sends it somewhere over that waits for so long.
    pub fn still_moves(&self, v: usize) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let lately = tape.log.iter().rev().take_while(|e| e.sn + 1 >= tape.sn);
        let its = lately.filter(|e| match e.what {
            What::Move { who, .. } => who == v,
            What::Swap { who, with } => who == v || with == v,
            _ => false,
        });
        its.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// When `v` took the steps of its walk in this turn, in beats from now, the first one first: for what has come along behind
    /// it and only gets onto the stage with its move. (In a head no time goes by, and there are none.)
    pub fn stepped(&self, v: usize) -> Vec<f64> {
        let Some(tape) = &self.tape else { return Vec::new() };
        let lately = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        let its = |e: &&Event| matches!(e.what, What::Move { who, how: How::Step, .. } if who == v);
        let mut steps: Vec<f64> = lately.filter(its).map(|e| e.beat - tape.beat()).collect();
        steps.reverse();
        steps
    }

    /// For how many more beats `v` is on its way to where it was sent last, as written down so far: when it gets there, not when
    /// it sets off as [`Fight::still_moves`] has it. What stands there meets it after that, but no later than the next turn
    /// begins: that one may be its own.
    pub fn still_comes(&self, v: usize) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let there = tape.log.iter().rev().find_map(|e| match e.what {
            What::Move { who, way: Some(w), .. } if who == v => Some(e.beat + if w.lands { 0.0 } else { w.beats }),
            What::Move {
                who, how: How::Step, ..
            } if who == v => Some(e.beat),
            // (the picture takes half a beat for any other way)
            What::Move { who, .. } if who == v => Some(e.beat + 0.5),
            _ => None,
        });
        let next = self.now.hit + 1.0 + CARD;
        there.map_or(0.0, |t| (t.min(next) - tape.beat()).max(0.0))
    }

    /// For how many more beats this turn goes on, as written down so far: a move may have played all that comes later already.
    /// What comes over whoever plays it waits for so long.
    pub fn still_plays(&self) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let now = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        now.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// Moves the time on by a few `beats`, or back.
    pub fn nudge(&mut self, beats: f64) {
        if let Some(tape) = &mut self.tape {
            tape.later += beats;
        }
    }

    /// How much is written down so far, for [`Fight::note_before`].
    pub fn written_so_far(&self) -> usize {
        self.tape.as_ref().map_or(0, |t| t.log.len())
    }

    /// Writes something down before what came after the first `so_far` things.
    pub fn note_before(&mut self, so_far: usize, what: What) {
        if let Some(tape) = &mut self.tape {
            tape.write(what);
            tape.log[so_far..].rotate_right(1);
        }
    }

    /// Writes something down, if this fight is really played.
    pub fn note(&mut self, what: impl FnOnce(&Field) -> What) {
        if let Some(tape) = &mut self.tape {
            tape.write(what(&self.field));
        }
    }

    /// Writes down that a sign comes up on `who`.
    pub fn on(&mut self, who: usize, sign: Sign, n: u8, by: usize) {
        if let Some(tape) = &mut self.tape {
            tape.on(who, sign, n, by);
        }
    }

    /// Remembers that `who` is under a sign that isn't drawn, unless that one is up already.
    pub fn on_unseen(&mut self, who: usize, sign: Sign) {
        if let Some(tape) = &mut self.tape
            && !tape.up[who].contains(&sign)
            && !tape.unseen[who].contains(&sign)
        {
            tape.unseen[who].push(sign);
        }
    }

    /// Writes down that a sign goes, if it is up.
    pub fn off(&mut self, who: usize, sign: Sign) {
        if let Some(tape) = &mut self.tape {
            tape.off(who, sign);
        }
    }

    /// Writes down a cable between two fighters; that is the sign on them, too.
    pub fn show_cable(&mut self, a: usize, b: usize, by: usize) {
        let ends = self.living().only(|v| v == a || v == b);
        if let Some(tape) = &mut self.tape {
            tape.write(What::Link { a, b, by });
            for v in ends {
                tape.now_up(v, Sign::Link);
            }
        }
    }

    /// Writes down that `who` is out, and what ends with that.
    pub fn show_out(&mut self, who: usize, by: Option<usize>) {
        if let Some(tape) = &mut self.tape {
            tape.out(who, by);
        }
    }

    /// From now on everybody may play `slot`.
    pub fn open(&mut self, slot: Slot) {
        let living = self.living();
        if let Some(tape) = &mut self.tape {
            for who in living {
                tape.lights.open(tape.beat(), who, slot);
            }
        }
    }

    /// The specials `who` may play now, the one it would rather play first: LOW, and unless its side's last turn was an
    /// LV2 or LV3 (`rests`), those.
    pub fn specials(&self, who: usize, rests: bool) -> Vec<Slot> {
        let muted = self.of(who).mute > 1;
        let lit = |slot: &Slot| self.tape.as_ref().is_some_and(|t| t.lights.lit(who, *slot));
        let may = |slot: &Slot| !muted && lit(slot) && (*slot == Slot::Low || !rests);
        [Slot::Low, Slot::Lv2, Slot::Lv3].into_iter().filter(may).collect()
    }

    /// The big beat: `who` plays `slot`.
    pub fn strike(&mut self, who: usize, slot: Slot) {
        self.note(|_| What::Strike { who, slot });
        if let Some(tape) = &mut self.tape
            && slot.special()
        {
            tape.lights.played(tape.beat(), who, slot);
        }
    }

    /// The light of `who`'s LOW follows its health.
    pub fn show_health(&mut self, who: usize) {
        let hp = self.hp(who);
        // (all lights of one that goes out do so with the word of it)
        if let Some(tape) = self.tape.as_mut().filter(|_| hp > 0) {
            tape.lights.health(tape.beat(), who, hp);
        }
    }

    /// `me` sets something up that goes off, or goes on, later and hits with `share` of an average hit.
    pub fn plant(&mut self, me: usize, kind: ThingKind, share: f64) {
        let id = self.tape.as_ref().map_or(0, |t| t.planted);
        let by = me as u8;
        let thing = Thing { kind, by, share, id };
        // (its fighter may have gone out over the hit that came with it)
        let lost = self.lost(&thing);
        if let Some(tape) = &mut self.tape {
            let plant = kind.plant(&self.field);
            let what = plant.clone();
            tape.write(What::Plant { by: me, what });
            tape.open.push(Open { thing, plant });
            tape.planted += 1;
            if lost {
                tape.gone(id);
            }
        }
        self.things.push(thing);
    }

    /// Writes down that a thing is gone, if it was still there.
    pub fn gone(&mut self, thing: &Thing) {
        if let Some(tape) = &mut self.tape {
            tape.gone(thing.id);
        }
    }

    /// Takes away everything set up that `which` picks.
    pub fn clear_things(&mut self, which: impl Fn(&Thing) -> bool) {
        for thing in self.things.extract_if(.., |t| which(t)).collect::<Vec<_>>() {
            self.gone(&thing);
        }
    }

    /// Writes down that a thing goes off, and is gone with that.
    pub fn boom(&mut self, thing: &Thing) {
        if let Some(tape) = &mut self.tape {
            tape.close(thing.id);
            let (by, what) = (thing.by.into(), thing.kind.plant(&self.field));
            tape.write(What::Boom { by, what });
        }
    }
}
