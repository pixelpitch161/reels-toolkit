//! Which specials everybody may play, and the lights on the tokens that show it.

use crate::kit::Slot;
use crate::record::Light;
use crate::state::HEADS;

/// At this health, and below, a fighter's LOW is ready.
const LOW: u16 = 300;

/// How many turns of its own a fighter waits for the same LV2 or LV3 again, the one it plays it on counted.
const REST: u8 = 3;

/// Every fighter's three specials: lit while it may play them.
#[derive(Default)]
pub(crate) struct Lights {
    lit: [[bool; 4]; HEADS],
    /// How many turns are left of [`REST`].
    rest: [[u8; 4]; HEADS],
    /// Who has had its LOW.
    had_low: [bool; HEADS],
    list: Vec<Light>,
}

impl Lights {
    /// Whether `who` has `slot` ready.
    pub fn lit(&self, who: usize, slot: Slot) -> bool {
        self.lit[who][slot as usize]
    }

    fn switch(&mut self, beat: f64, who: usize, slot: Slot, on: bool) {
        if self.lit[who][slot as usize] == on {
            return;
        }
        self.lit[who][slot as usize] = on;
        // (the hits of a move aren't played in the order of their time, but a light goes on before it goes dark)
        let its = |l: &&Light| l.who == who && l.slot == slot;
        let last = self.list.iter().rev().find(its);
        let beat = last.map_or(beat, |l| beat.max(l.beat));
        self.list.push(Light { beat, who, slot, on });
    }

    /// From now on `who` may play `slot`.
    pub fn open(&mut self, beat: f64, who: usize, slot: Slot) {
        self.switch(beat, who, slot, true);
    }

    /// `who` has `hp` health now.
    pub fn health(&mut self, beat: f64, who: usize, hp: u16) {
        let ready = hp > 0 && hp <= LOW && !self.had_low[who];
        self.switch(beat, who, Slot::Low, ready);
    }

    /// `who` plays `slot`.
    pub fn played(&mut self, beat: f64, who: usize, slot: Slot) {
        self.switch(beat, who, slot, false);
        if slot == Slot::Low {
            self.had_low[who] = true;
        } else {
            self.rest[who][slot as usize] = REST;
        }
    }

    /// A turn of `who` is over.
    pub fn turn_over(&mut self, beat: f64, who: usize) {
        for slot in [Slot::Lv2, Slot::Lv3] {
            let rest = &mut self.rest[who][slot as usize];
            if *rest > 0 {
                *rest -= 1;
                if *rest == 0 {
                    self.switch(beat, who, slot, true);
                }
            }
        }
    }

    /// `who` is out: all of its lights go dark, and none it would have got a moment later comes up.
    pub fn out(&mut self, beat: f64, who: usize) {
        self.list.retain(|l| l.who != who || l.beat < beat);
        for slot in Slot::ALL {
            let last = self.list.iter().rev().find(|l| l.who == who && l.slot == slot);
            self.lit[who][slot as usize] = last.is_some_and(|l| l.on);
            self.switch(beat, who, slot, false);
        }
    }

    /// All of them, in time order.
    pub fn list(mut self) -> Vec<Light> {
        self.list.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        self.list
    }
}
