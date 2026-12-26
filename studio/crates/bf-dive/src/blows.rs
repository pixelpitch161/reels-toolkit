//! Blows: how much health a hit takes, who goes out over that, and health won back.

use crate::lasting::{Blow, It};
use crate::list::Squares;
use crate::record::{Cause, What};
use crate::state::{Fight, HEALTH, Number};

/// How hard a hit is.
#[derive(Clone, Copy, Debug)]
enum Hard {
    /// A share of an average one: how strong its fighter is counts, and so does luck.
    Share(f64),
    /// So much health, whoever hits.
    Just(f64),
}

impl Fight {
    /// `me` hits `foe` with `share` of an average hit; returns the health it took.
    pub fn hit(&mut self, me: usize, foe: usize, share: f64) -> u16 {
        self.blow(me, foe, Hard::Share(share), Cause::Hit)
    }

    /// The same, for just so much health, however strong `me` is: a number that was counted before.
    pub fn hit_for(&mut self, me: usize, foe: usize, d: f64) -> u16 {
        self.blow(me, foe, Hard::Just(d), Cause::Hit)
    }

    /// What stays on the stage as `it` hits `foe` with `share` of an average hit; returns the health it took.
    pub fn bites(&mut self, it: It, foe: usize, share: f64) -> u16 {
        self.bites_for(it.by, foe, share)
    }

    /// The same, but it does that for `me`, whosever it is.
    pub fn bites_for(&mut self, me: usize, foe: usize, share: f64) -> u16 {
        self.blow(me, foe, Hard::Share(share), Cause::Own)
    }

    /// Any hit. Who goes out over its own move stops there.
    fn blow(&mut self, me: usize, foe: usize, hard: Hard, from: Cause) -> u16 {
        // (what somebody leaves behind may still hit when that one is out already)
        let stood = self.alive(me);
        let took = self.land(me, foe, hard, from);
        if self.now.hitting && stood && !self.alive(me) {
            self.set_aside();
        }
        took
    }

    /// How hard a hit is, and what everything that stays on the stage makes of it.
    fn land(&mut self, me: usize, foe: usize, hard: Hard, from: Cause) -> u16 {
        let (Hard::Share(much) | Hard::Just(much)) = hard;
        if !self.alive(foe) || self.of(foe).away || much <= 0.0 {
            return 0;
        }
        // (up to 8 % of luck either way; a brain counts on the middle)
        let luck = self.luck().map_or(1.0, |r| 0.92 + 0.16 * r);
        let d = match hard {
            Hard::Share(share) => share * self.field.average * self.field.strength[me] * luck,
            Hard::Just(d) => d,
        };
        self.of_mut(me).hit |= self.now.hitting && from == Cause::Hit;
        let mut blow = Blow { me, foe, d, from };
        self.about_to_land(&mut blow);
        if blow.d <= 0.0 {
            self.has_landed(&blow, 0);
            return 0;
        }
        let at = self.of(foe).at;
        let took = self.hurt(foe, blow.d, me, from);
        if took > 0 {
            self.now.number = Some(Number { d: took, at });
        }
        self.has_landed(&blow, took);
        took
    }

    /// Takes `d` health off `v`, which `by` is behind; returns how much it was.
    pub fn hurt(&mut self, v: usize, d: f64, by: usize, from: Cause) -> u16 {
        let hp = self.hp(v);
        if hp == 0 || d <= 0.0 || self.now.won {
            return 0;
        }
        let mut d = (d + 0.5).floor().min(f64::from(hp)) as u16;
        // Only a hit of the one whose turn it is ends a fight; anything else leaves 1 health.
        let too_soon = !self.now.hitting && d >= hp && self.over_without(v);
        let left = if d < hp {
            None
        } else if too_soon {
            Some(1)
        } else {
            self.saved(v)
        };
        if let Some(left) = left {
            d = hp.saturating_sub(left);
            if d == 0 {
                return 0;
            }
        }
        let hp = hp - d;
        self.of_mut(v).hp = hp;
        self.remember_hit(v, by, d);
        self.later(self.still_hit(v), |fight| {
            fight.note(|_| What::Hurt {
                who: v,
                by,
                dmg: d,
                hp,
                from,
            });
            fight.show_health(v);
            if hp == 0 {
                fight.knock_out(v, by);
            }
        });
        d
    }

    /// `v` goes into the crowd, and what hangs on it ends.
    fn knock_out(&mut self, v: usize, by: usize) {
        self.lift(v);
        self.spread(v, Squares::NONE);
        self.show_out(v, by);
        self.now.won = self.over_without(v);
        self.stays_without(v);
    }

    /// Gives `v` back `share` of an average hit in health, up to full health.
    pub fn heal(&mut self, v: usize, share: f64, by: usize) {
        if !self.alive(v) {
            return;
        }
        let more = (share * self.field.average + 0.5).floor();
        let amount = more.min(f64::from(HEALTH - self.hp(v))) as u16;
        if amount == 0 {
            return;
        }
        let x = self.of_mut(v);
        x.hp += amount;
        let hp = x.hp;
        self.note(|_| What::Heal { who: v, by, amount, hp });
        self.show_health(v);
    }
}
