//! Blows and what they leave behind: health lost and won back, shields, and every sign a fighter can be under.

use crate::lasting::{Blow, It};
use crate::list::Squares;
use crate::record::{Cause, Guard, Sign, Stop, What};
use crate::state::{Cable, Fight, HEADS, HEALTH, Held, Kept, Number};

/// How much harder everybody hits a fighter in the spotlight.
const SPOTLIGHT: f64 = 1.5;

/// What the hornets of BUZZ OFF take off who hits their fighter, as a share of an average hit.
const STING: f64 = 0.45;

/// How hard a hit is.
#[derive(Clone, Copy, Debug)]
enum Hard {
    /// A share of an average one: whoever hits makes it harder or weaker, and luck does.
    Share(f64),
    /// So much health, whoever hits.
    Just(f64),
}

impl Fight {
    /// How hard `me` hits just now.
    fn force(&self, me: usize) -> f64 {
        let x = self.of(me);
        let when = |on: bool, force: f64| if on { force } else { 1.0 };
        self.field.strength[me]
            * x.strong
            * x.weak
            * when(x.small > 0, 0.5)
            * when(x.hot > 0, 1.5)
            * when(x.record > 0, 1.4)
    }

    /// `me` hits `foe` with `share` of an average hit; returns the health it took.
    pub fn hit(&mut self, me: usize, foe: usize, share: f64) -> u16 {
        self.blow(me, foe, Hard::Share(share), Cause::Hit, false)
    }

    /// The same, but no shield stops it.
    pub fn pierce(&mut self, me: usize, foe: usize, share: f64) -> u16 {
        self.blow(me, foe, Hard::Share(share), Cause::Hit, true)
    }

    /// The same as [`Fight::hit`], for just so much health, however strong or weak `me` is: a number that was counted before.
    pub fn hit_for(&mut self, me: usize, foe: usize, d: f64) -> u16 {
        self.blow(me, foe, Hard::Just(d), Cause::Hit, false)
    }

    /// The same as [`Fight::hit`], by something `me` set up or does on the side.
    pub fn hit_by(&mut self, me: usize, foe: usize, share: f64, from: Cause) -> u16 {
        self.blow(me, foe, Hard::Share(share), from, false)
    }

    /// What stays on the stage as `it` hits `foe` with `share` of an average hit; returns the health it took. How strong or
    /// weak its fighter is just now makes no difference to it.
    pub fn bites(&mut self, it: It, foe: usize, share: f64) -> u16 {
        self.blow(it.by, foe, Hard::Share(share), Cause::Own, false)
    }

    /// Any hit. Who goes out over its own move stops there.
    fn blow(&mut self, me: usize, foe: usize, hard: Hard, from: Cause, through: bool) -> u16 {
        // (what somebody leaves behind may still hit when that one is out already)
        let stood = self.alive(me);
        let took = self.land(me, foe, hard, from, through);
        if self.now.hitting && stood && !self.alive(me) {
            self.set_aside();
        }
        took
    }

    /// How hard a hit is, what stops, halves or turns it, and who else feels it.
    fn land(&mut self, me: usize, foe: usize, hard: Hard, from: Cause, through: bool) -> u16 {
        let share = match hard {
            Hard::Share(share) => share,
            Hard::Just(d) => d / self.field.average,
        };
        if !self.alive(foe) || self.of(foe).away || share <= 0.0 {
            return 0;
        }
        // (up to 8 % of luck either way; a brain counts on the middle)
        let luck = self.luck().map_or(1.0, |r| 0.92 + 0.16 * r);
        let hitting = self.now.hitting;
        let x = self.of_mut(me);
        x.hit |= hitting && from != Cause::Own;
        let bank = if hitting { std::mem::take(&mut x.bank) } else { 0.0 };
        let force = if from == Cause::Own {
            self.field.strength[me]
        } else {
            self.force(me)
        };
        let mut d = match hard {
            Hard::Share(share) => share * self.field.average * force * luck + bank * 0.5,
            Hard::Just(d) => d,
        };
        let close = self.apart(me, foe) <= 1;
        let x = *self.of(foe);
        if x.mark.is_some() {
            d *= SPOTLIGHT;
        }
        if x.fog.is_some() && !close {
            self.stopped(me, foe, Stop::Fog, true);
            return 0;
        }
        if x.shut {
            self.stopped(me, foe, Stop::Shut, true);
            return 0;
        }
        if !through {
            // A shield holds for the whole attack, even if that has ten hits.
            let attack = |h: &Held| h.sn == self.now.sn && usize::from(h.by) == me;
            let held = x.held.filter(attack).map(|h| h.guard);
            if let Some(guard) = held.or(x.shield) {
                d = self.shielded(me, foe, d, guard, held.is_none(), close);
            }
        }
        if x.arch.is_some() {
            d *= 0.5;
        }
        if d <= 0.0 {
            return 0;
        }
        let mut blow = Blow {
            me,
            foe,
            share,
            d,
            from,
            close,
        };
        self.about_to_land(&mut blow);
        if blow.d <= 0.0 {
            self.has_landed(&blow, 0);
            return 0;
        }
        d = blow.d;
        // (a sting comes after the hit it is for)
        let stung = x.shield == Some(Guard::Sting) && self.of(foe).shield.is_none();
        if let Some(held) = x.hug.map(usize::from).filter(|&w| self.alive(w)) {
            self.hurt(held, d / 2.0, Some(foe), Cause::Hug);
            d /= 2.0;
        }
        let at = self.of(foe).at;
        let took = self.hurt(foe, d, Some(me), from);
        if took > 0 {
            self.now.number = Some(Number { d: took, at });
        }
        let x = self.of_mut(foe);
        x.taken += 1;
        x.since += 1;
        let mates = self.mates(me);
        for mate in mates {
            if let Some(rings) = &mut self.of_mut(mate).rings {
                rings[foe] += took;
            }
        }
        if mates.into_iter().any(|m| self.of(m).flam.is_some()) && self.alive(foe) {
            self.nudge(0.25);
            self.hurt(foe, d * 0.5, Some(me), Cause::Flam);
            self.nudge(-0.25);
        }
        if self.is_real() {
            self.now.last_hit[usize::from(self.field.side[me])] = share;
        }
        if stung && self.alive(foe) {
            self.sting(foe, me);
        }
        self.has_landed(&blow, took);
        took
    }

    /// The hornets round `v` sting `foe` back.
    fn sting(&mut self, v: usize, foe: usize) {
        let d = STING * self.field.average * self.field.strength[v];
        self.hurt(foe, d, Some(v), Cause::Sting);
    }

    /// Writes down that a hit of `me` on `foe` is stopped or halved.
    fn stopped(&mut self, me: usize, foe: usize, how: Stop, first: bool) {
        self.note(|_| What::Block {
            who: foe,
            by: me,
            how,
            first,
        });
    }

    /// The shield of `foe` does its part with a hit of `d`; `first`: the first hit of the attack. What is left of it.
    fn shielded(&mut self, me: usize, foe: usize, d: f64, guard: Guard, first: bool, close: bool) -> f64 {
        let sn = self.now.sn;
        let x = self.of_mut(foe);
        x.shield = None;
        x.held = Some(Held {
            sn,
            by: me as u8,
            guard,
        });
        self.stopped(me, foe, Stop::Shield(guard), first);
        self.off(foe, Sign::Shield(guard));
        let own = self.field.average;
        let own = |share: f64| share * own * self.field.strength[foe];
        match guard {
            Guard::Block | Guard::Half => d * 0.5,
            Guard::Skin => 0.0,
            Guard::Bank => {
                self.of_mut(foe).bank += d;
                0.0
            }
            Guard::Back => {
                self.hurt(me, d, Some(foe), Cause::Back);
                0.0
            }
            Guard::Crash => {
                let crash = own(0.7);
                if first {
                    for w in self.near(foe, 1) {
                        self.hurt(w, crash, Some(foe), Cause::Crash);
                        self.push_away(foe, w, 1);
                    }
                }
                0.0
            }
            Guard::Fire => {
                if close {
                    self.burn(foe, me);
                }
                d * 0.5
            }
            Guard::Sting => d * 0.5,
        }
    }

    /// Half of what hurt `v` with `d` goes on through its cable.
    fn hand_on(&mut self, v: usize, d: f64, by: Option<usize>) {
        if let Some(cable) = self.of(v).cable.filter(|_| !self.busy) {
            self.busy = true;
            self.hurt(usize::from(cable.to), d * 0.5, by, Cause::Link);
            self.busy = false;
        }
    }

    /// Takes `d` health off `v`, whatever it comes from, and hands half of it on where a cable goes; returns how much it
    /// was.
    pub fn hurt(&mut self, v: usize, d: f64, by: Option<usize>, from: Cause) -> u16 {
        let took = self.lose(v, d, by, from);
        if took > 0 {
            self.hand_on(v, d, by);
        }
        took
    }

    fn lose(&mut self, v: usize, d: f64, by: Option<usize>, from: Cause) -> u16 {
        let hp = self.hp(v);
        if hp == 0 || d <= 0.0 || self.of(v).shut || self.now.won {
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
    fn knock_out(&mut self, v: usize, by: Option<usize>) {
        let q = self.at(v);
        if self.who(q) == Some(v) {
            self.stand(q, None);
        }
        self.spread(v, Squares::NONE);
        self.show_out(v, by);
        self.now.won = self.over_without(v);
        self.let_go(v);
        self.stays_without(v);
        if !self.is_real() {
            return;
        }
        for w in self.living() {
            if self.of(w).hug == Some(v as u8) {
                self.off(w, Sign::Hug);
            }
        }
        self.unplugged();
        if let Some(stung) = self.of(v).queen {
            self.queen_leaves(usize::from(stung));
        }
    }

    /// `v` is out: what it kept up on others ends, and everything it set up is gone.
    fn let_go(&mut self, v: usize) {
        let its = |by: u8| usize::from(by) == v;
        for w in self.living() {
            let x = self.of_mut(w);
            let ends = [
                (Sign::Arch, x.arch.take_if(|by| its(*by)).is_some()),
                (Sign::Fog, x.fog.take_if(|by| its(*by)).is_some()),
                (Sign::Mark, x.mark.take_if(|kept| its(kept.by)).is_some()),
                (Sign::Scared, x.scared.take_if(|by| its(*by)).is_some()),
                (Sign::Stuck, x.held_by.take_if(|by| its(*by)).is_some()),
            ];
            x.cable.take_if(|c| its(c.kept.by));
            if ends[4].1 {
                x.stuck = 0;
            }
            for (sign, _) in ends.into_iter().filter(|&(_, ends)| ends) {
                self.off(w, sign);
            }
        }
        self.clear_things(|t| its(t.by) || t.kind.on() == Some(v));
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

    // ---- signs

    /// Puts `sign` on `v` by `by`, `n` turns long where a sign lasts turns. Nothing happens to who is out.
    ///
    /// The signs that need a number of their own have their own ways: [`Fight::burn`], [`Fight::poison`],
    /// [`Fight::weaken`], [`Fight::strengthen`], [`Fight::strengthen_next`], [`Fight::shiver`], [`Fight::satellite`],
    /// [`Fight::queen`], [`Fight::hug`] and [`Fight::plug_in`].
    pub fn sign(&mut self, v: usize, sign: Sign, n: u8, by: usize) {
        if self.under(v, sign, n, by) {
            self.on(v, sign, n, by);
        }
    }

    /// The same, but nothing is drawn for it: the move that does it shows it in its own way.
    pub fn sign_unseen(&mut self, v: usize, sign: Sign, n: u8, by: usize) {
        if self.under(v, sign, n, by) {
            self.on_unseen(v, sign);
        }
    }

    /// `v` is under `sign` from now on, unless it is out.
    fn under(&mut self, v: usize, sign: Sign, n: u8, by: usize) -> bool {
        if !self.alive(v) {
            return false;
        }
        let (sn, by_whom) = (self.now.sn, Some(by as u8));
        let x = self.of_mut(v);
        match sign {
            Sign::Freeze => x.freeze = true,
            // (a longer one that is on it already goes on)
            Sign::Stuck if n >= x.stuck => (x.stuck, x.held_by) = (n, None),
            Sign::Stuck => {}
            Sign::Slow => x.slow = true,
            Sign::Hat => x.hat = true,
            Sign::Scared => x.scared = by_whom,
            // (it counts the turn it is over with, too)
            Sign::Mute => x.mute = n + 1,
            Sign::Small => x.small = n,
            Sign::Hot => x.hot = n,
            Sign::Record => x.record = n,
            Sign::Shield(guard) => x.shield = Some(guard),
            Sign::Arch => x.arch = by_whom,
            Sign::Fog => x.fog = by_whom,
            Sign::Shut => x.shut = true,
            Sign::Dug => x.dug = true,
            Sign::Skank => x.skank = true,
            Sign::Mark => x.mark = Some(Kept { by: by as u8, sn }),
            Sign::Flam => x.flam = Some(sn),
            Sign::Sustain => x.rings = Some([0; HEADS]),
            Sign::Burn
            | Sign::Poison
            | Sign::Strong
            | Sign::Next
            | Sign::Weak
            | Sign::Shiver
            | Sign::Sat
            | Sign::Queen
            | Sign::Hug
            | Sign::Link => unreachable!("{sign:?} comes with a number of its own"),
        }
        true
    }

    /// `me` holds `v`, so that it can't walk on its next turn, or until `me` goes out.
    pub fn hold(&mut self, me: usize, v: usize) {
        let longer = self.of(v).stuck > 1;
        self.sign(v, Sign::Stuck, 1, me);
        if self.alive(v) && !longer {
            self.of_mut(v).held_by = Some(me as u8);
        }
    }

    /// Sets `v` on fire: on each of its next three turns it loses 0.22 of a hit.
    pub fn burn(&mut self, by: usize, v: usize) {
        if !self.alive(v) {
            return;
        }
        let cost = 0.22 * self.field.average * self.field.strength[by];
        let x = self.of_mut(v);
        (x.burn, x.burn_cost) = (3, cost);
        self.on(v, Sign::Burn, 3, by);
    }

    /// Poisons `v` some more: 0.085 of a hit on every one of its turns, for good.
    pub fn poison(&mut self, by: usize, v: usize) {
        if !self.alive(v) {
            return;
        }
        let more = 0.085 * self.field.average * self.field.strength[by];
        let x = self.of_mut(v);
        x.poison += more;
        x.poison_by = by as u8;
        self.on(v, Sign::Poison, 0, by);
    }

    /// The next hit of `v` does only `left` of what it would, or its next `n` ones: a whole attack is one hit here.
    pub fn weaken(&mut self, v: usize, left: f64, n: u8, by: usize) {
        if !self.alive(v) {
            return;
        }
        let x = self.of_mut(v);
        // (what is on it already goes on if it is worse, or longer)
        x.weak = left.min(x.weak);
        if n > 1 {
            x.weak_for = n;
        }
        x.weak_waits = true;
        self.on(v, Sign::Weak, n, by);
    }

    /// The same, but only on its next turn, whether it hits somebody then or not.
    pub fn weaken_a_turn(&mut self, v: usize, left: f64, by: usize) {
        let waits = self.of(v).weak < 1.0 && self.of(v).weak_waits;
        self.weaken(v, left, 1, by);
        self.of_mut(v).weak_waits = waits;
    }

    /// The hits of `v` on this turn, or on its next one when this isn't its turn, are `force` times as hard.
    pub fn strengthen(&mut self, v: usize, force: f64, by: usize) {
        if self.alive(v) {
            let x = self.of_mut(v);
            x.strong = force.max(x.strong);
            self.on(v, Sign::Strong, 1, by);
        }
    }

    /// The hits of `me` on the turn after this one are `force` times as hard.
    pub fn strengthen_next(&mut self, me: usize, force: f64) {
        if self.alive(me) {
            self.of_mut(me).next = force;
            self.on(me, Sign::Next, 1, me);
        }
    }

    /// The same, but if it hits nobody on that turn, it is good for the next one on which it does.
    pub fn strengthen_next_hit(&mut self, me: usize, force: f64) {
        self.strengthen_next(me, force);
        self.of_mut(me).strong_waits = true;
    }

    /// `v` has just come to its square: whoever glows red-hot next to it sets it on fire.
    pub fn comes(&mut self, v: usize) {
        if !self.alive(v) || self.of(v).burn > 2 {
            return;
        }
        let hot = self
            .foes(v)
            .into_iter()
            .find(|&w| self.of(w).hot > 0 && self.apart(v, w) <= 1);
        if let Some(w) = hot {
            self.burn(w, v);
        }
    }

    /// Every step of `v` on its next turn costs it `share` of a hit.
    pub fn shiver(&mut self, v: usize, share: f64, by: usize) {
        if self.alive(v) {
            self.of_mut(v).shiver = share * self.field.average * self.field.strength[by];
            self.on(v, Sign::Shiver, 1, by);
        }
    }

    /// A satellite takes 0.36 of a hit off `v` on each of its next three turns.
    pub fn satellite(&mut self, by: usize, v: usize) {
        if self.alive(v) {
            let cost = 0.36 * self.field.average * self.field.strength[by];
            let x = self.of_mut(v);
            (x.sat, x.sat_cost) = (3, cost);
            self.on(v, Sign::Sat, 3, by);
        }
    }

    /// The queen of `me` takes 0.38 of a hit off `v` on every one of its turns, until one of the two is out.
    pub fn queen(&mut self, me: usize, v: usize) {
        if !self.alive(v) {
            return;
        }
        let cost = 0.38 * self.field.average * self.field.strength[me];
        let x = self.of_mut(me);
        let before = x.queen.replace(v as u8);
        x.queen_cost = cost;
        if let Some(w) = before {
            self.queen_leaves(usize::from(w));
        }
        self.on(v, Sign::Queen, 0, me);
        // (`me` may have gone out over the hit that came with it)
        self.queen_leaves(v);
    }

    /// A queen has left `v`: the sign goes, unless another one still stings it.
    fn queen_leaves(&mut self, v: usize) {
        if !self.living().into_iter().any(|w| self.of(w).queen == Some(v as u8)) {
            self.off(v, Sign::Queen);
        }
    }

    /// `me` takes `v` in its arms until its next turn.
    pub fn hug(&mut self, me: usize, v: usize) {
        if self.alive(me) {
            self.of_mut(me).hug = Some(v as u8);
            self.on(me, Sign::Hug, 0, me);
        }
    }

    /// `me` plugs a cable into `a` and `b`: until its next turn is over, half of what hurts `a` hurts `b` too, and (`both`)
    /// the other way round.
    pub fn plug_in(&mut self, me: usize, a: usize, b: usize, both: bool) {
        let kept = Kept {
            by: me as u8,
            sn: self.now.sn,
        };
        self.of_mut(a).cable = Some(Cable { to: b as u8, kept });
        if both {
            self.of_mut(b).cable = Some(Cable { to: a as u8, kept });
        }
        self.show_cable(a, b, me);
        self.unplugged();
    }

    /// The sign goes from everybody who isn't on the end of a cable any more.
    pub fn unplugged(&mut self) {
        if !self.is_real() {
            return;
        }
        let ends = |w: usize| {
            let to = self.of(w).cable.map(|c| usize::from(c.to));
            to.filter(|&v| self.alive(v)).map(|v| [w, v])
        };
        let plugged: Vec<usize> = self.living().into_iter().filter_map(ends).flatten().collect();
        for v in self.living().only(|v| !plugged.contains(&v)) {
            self.off(v, Sign::Link);
        }
    }

    /// `v` loses its shield and whatever makes its hits stronger.
    pub fn strip(&mut self, v: usize) {
        self.unshield(v);
        self.of_mut(v).strong = 1.0;
        self.off(v, Sign::Strong);
        self.off(v, Sign::Next);
    }

    /// `v` loses its shield.
    pub fn unshield(&mut self, v: usize) {
        if let Some(guard) = self.of_mut(v).shield.take() {
            self.off(v, Sign::Shield(guard));
        }
    }
}
