//! Contrabassoon, the worst plumber: Very proud, very big wrench, and after every job there is more water.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASSOON",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Lefty loosey",
            "Unscrews the square under an enemy up to 2 squares away with its giant wrench, like the cap of a shaken bottle. Pop: a jet of water shoots the enemy up, and it comes down on a square beside it.",
        ),
        Move::new(
            "SPIN CYCLE",
            "A washing machine drops over an enemy up to 3 squares away and washes it. When that enemy's next turn starts comes the last spin: the machine rattles three squares across the stage, bumps everybody in its way and spits the enemy out.",
        ),
        Move::new(
            "PIPE DREAM",
            "Screws a crooked copper pipe from the bell of an enemy up to 4 squares away to the nearest other enemy. For two rounds every hit on one of them shoots out of the other one too, half as hard. One alone gets both ends.",
        ),
        Move::new(
            "ROYAL FLUSH",
            "Pulls a chain, and 3 x 3 squares round an enemy up to 4 squares away become a whirlpool. Every enemy in it goes round, down the hole, gone. A beat later they fall from the sky beside the plumber.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Own(whom_and_where_to, lefty_loosey),
    Act::Foe(within_three, spin_cycle),
    Act::Foe(within_four, pipe_dream),
    Act::Foe(whom_to_flush, royal_flush),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The leak that Lefty loosey leaves behind.
    Leak {
        /// In which square.
        at: u8,
        /// The last turn it has squirted in.
        sn: u16,
    },
    /// The washing machine of SPIN CYCLE.
    Washer {
        /// Who is in it.
        on: u8,
        /// Whether its last spin is over.
        spun: bool,
    },
    /// The copper pipe of PIPE DREAM.
    Pipe {
        /// Who has its two ends (the same one twice, when that one was alone).
        ends: [u8; 2],
        /// Whether a hit just runs through it.
        runs: bool,
    },
}

/// What a leak does to the one it squirts at.
const SQUIRT: f64 = 0.2;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Leak { .. } => None,
            Own::Washer { on, .. } => Some(on.into()),
            Own::Pipe { ends, .. } => Some(ends[0].into()),
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Pipe { ends, .. } if usize::from(ends[1]) == who) {
            fight.end(it);
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Leak { at, sn } if to(at.into()) != usize::from(at) => {
                let at = to(at.into()) as u8;
                Some(Own::Leak { at, sn }.into())
            }
            _ => None,
        }
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        match *self {
            // (its own move hits somebody: once in every turn)
            Own::Leak { at, sn } if blow.me == it.by && blow.from == Cause::Hit && took > 0 && sn != fight.now.sn => {
                let Some(foe) = fight.near_to(it.by, at.into(), 1).first() else {
                    return;
                };
                fight.becomes(it, Own::Leak { at, sn: fight.now.sn });
                fight.later(ANSWERS, |fight| {
                    fight.does(it, say("squirts").on(foe).at(at.into()).at(fight.at(foe)));
                    fight.bites(it, foe, SQUIRT);
                });
            }
            Own::Pipe { ends, .. } => runs_through(fight, it, ends, blow, took),
            _ => {}
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Washer { on, spun: false } = *self
            && usize::from(on) == who
        {
            last_spin(fight, it, who);
        }
    }

    /// (The rattle was its walk.)
    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Washer { on, .. } if usize::from(on) == who => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, _: usize) {
        fight.later(OUT, |fight| fight.end(it));
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (that turn was missed, or something else had it)
        if matches!(*self, Own::Washer { on, spun: true } if usize::from(on) == who) {
            fight.end(it);
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Leak { at, .. } => 0.05 + 0.1 * fight.near_to(it.by, at.into(), 1).len().min(2) as f64,
            Own::Washer { on, .. } => {
                let friends = fight.near_to(it.by, fight.at(on.into()), 3).len().saturating_sub(1);
                0.65 + 0.12 * friends as f64
            }
            Own::Pipe { ends, .. } if ends[0] == ends[1] => 0.3,
            Own::Pipe { .. } => 0.7,
        }
    }
}

// ---- Lefty loosey

/// How many beats after the hit that wakes it a leak squirts.
const ANSWERS: f64 = 0.5;
/// How the enemy gets off the jet again: up in no time, a dance on top of it, and down.
const DOWN: Way = Way::flies(1.0, 1.3);

/// Whom, and on which free square beside its own it comes down (on its own, if there is none).
fn whom_and_where_to(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 2) {
        let on = fight.at(foe);
        let spots = fight.spots(on, 1);
        if spots.none() || fight.of(foe).dug {
            aims.push(Aim::At(foe, on));
        } else {
            aims.extend(spots.map(|q| Aim::At(foe, q)));
        }
    }
    aims
}

/// Tells of the `wrench`: from where, round which square, where the enemy comes down, and whom. Then of the `leak` that stays
/// there.
fn lefty_loosey(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, to) = aim else { return };
    let (from, on) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("wrench").at(from).at(on).at(to).on(foe));
    fight.hit(me, foe, 0.8);
    if to != on {
        fight.send(foe, to, DOWN);
    }
    // (over the leak that is there already)
    fight.end_all(|_, own| matches!(*own, All::Contrabassoon(Own::Leak { at, .. }) if usize::from(at) == on));
    let own = Own::Leak {
        at: on as u8,
        sn: fight.now.sn,
    };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("leak").at(on).at(to).at(from));
}

// ---- SPIN CYCLE

/// How many squares the machine rattles over, when it lands on the first of them and on every other one, and when it spits the
/// enemy out: in beats after that enemy's turn has started.
const RATTLES: usize = 3;
const FIRST: f64 = 0.5;
const EACH: f64 = 0.5;
const OUT: f64 = 2.0;
/// How it gets from one to the next, and how somebody in its way gets off its square.
const HOPS: Way = Way::flies(0.42, 0.3).landing();
const ASIDE: Way = Way::flies(0.4, 0.35);

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// It `drops` on the enemy: the `washer` is there from the first beat on.
fn spin_cycle(fight: &mut Fight, me: usize, foe: usize) {
    let on = foe as u8;
    fight.tell(me, say("drops").on(foe).at(fight.at(foe)));
    fight.end_all(|by, own| matches!(*own, All::Contrabassoon(Own::Washer { on: v, .. }) if by == me || v == on));
    let own = Own::Washer { on, spun: false };
    fight.later(-3.0, |fight| {
        fight.comes_to_stay(me, own, Span::Open, say("washer").on(foe).at(fight.at(foe)));
    });
    fight.hit(me, foe, 0.9);
}

/// How far the machine round `on` gets towards `dir`: how many squares, and what it is worth to the side of `by`.
fn rattles(fight: &Fight, by: usize, on: usize, dir: Dir) -> (usize, f64) {
    let (mut q, mut n, mut worth) = (fight.at(on), 0, 0.0);
    while n < RATTLES {
        let Some(next) = fight.step(q, dir).filter(|&t| !fight.shut_to(t, on)) else {
            break;
        };
        if let Some(v) = fight.who(next).filter(|&v| v != on) {
            // (it runs into somebody who has nowhere to go, and stops there)
            worth += if fight.against(by, v) { 1.0 } else { -0.6 };
            if beside_the_way(fight, v, next, dir).is_none() {
                break;
            }
        }
        (q, n) = (next, n + 1);
    }
    // (of ways as good, the one that ends furthest from everybody it might want to hit)
    let far = fight.mates(by).into_iter().map(|v| fight.far(q, v)).min().unwrap_or(0);
    (n, worth + 0.15 * n as f64 + 0.04 * f64::from(far))
}

/// Where `v` on `q` makes room for something that comes along towards `dir`: beside its way, if it can.
fn beside_the_way(fight: &Fight, v: usize, q: At, dir: Dir) -> Option<At> {
    let spots = fight.spots(q, 1);
    let aside = |t: At| -f64::from(fight.field.stage.dir_to(q, t).apart(dir).abs_diff(2));
    best_of(spots, aside).filter(|_| !fight.of(v).dug)
}

/// It hops over the squares by itself, bumps everybody in its way and spits `on` out. Tells of every `hop` (from where, to where), of
/// everybody it `bumps` (whom, where, and where that one jumps), and whom it `spits` out, and where.
fn last_spin(fight: &mut Fight, it: It, on: usize) {
    fight.becomes(
        it,
        Own::Washer {
            on: on as u8,
            spun: true,
        },
    );
    let best = best_of(Dir::ALL, |dir| rattles(fight, it.by, on, dir).1);
    let mut had = Heads::new();
    for i in 0..RATTLES {
        let from = fight.at(on);
        let next = best.and_then(|dir| Some((dir, fight.step(from, dir)?)));
        let Some((dir, to)) = next.filter(|&(_, q)| !fight.shut_to(q, on)) else {
            break;
        };
        fight.later(FIRST + EACH * i as f64, |fight| {
            if let Some(v) = fight.who(to).filter(|&v| v != on) {
                bumps(fight, it, v, to, dir, &mut had);
            }
            if fight.who(to).is_none_or(|v| v == on) && fight.stays_on(it) {
                fight.does(it, say("hop").at(from).at(to));
                fight.send(on, to, HOPS);
            }
        });
        // (something on its way may have got hold of it)
        if !fight.stays_on(it) || fight.at(on) != to {
            break;
        }
    }
    fight.later(OUT, |fight| {
        fight.does(it, say("spits").on(on).at(fight.at(on)));
        fight.bites(it, on, 0.4);
    });
}

/// The machine runs into `v` on `q`, which jumps aside.
fn bumps(fight: &mut Fight, it: It, v: usize, q: At, dir: Dir, had: &mut Heads) {
    let to = beside_the_way(fight, v, q, dir);
    fight.does(it, say("bumps").on(v).at(q).at(to.unwrap_or(q)));
    if fight.against(it.by, v) && !had.has(v) {
        had.push(v);
        fight.bites(it, v, 0.5);
    }
    if let Some(t) = to.filter(|_| fight.alive(v) && fight.at(v) == q) {
        fight.send(v, t, ASIDE);
    }
}

// ---- PIPE DREAM

/// How long a hit runs through the pipe, in beats.
const RUNS: f64 = 0.5;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells how it `builds` the pipe: from where to where, and between whom. The `pipe` comes with the same, or it `breaks` at once
/// (somebody went out).
fn pipe_dream(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Contrabassoon(Own::Pipe { .. })));
    let others = fight.near_to(me, fight.at(foe), FAR).only(|v| v != foe);
    let other = others.first().unwrap_or(foe);
    let between = |fight: &Fight, name| say(name).on(foe).on(other).at(fight.at(foe)).at(fight.at(other));
    let builds = between(fight, "builds");
    fight.tell(me, builds);
    if other == foe {
        fight.hit(me, foe, 1.5);
    } else {
        fight.hit(me, foe, 0.9);
        fight.hit(me, other, 0.9);
    }
    if fight.alive(me) && fight.alive(foe) && fight.alive(other) {
        let own = Own::Pipe {
            ends: [foe as u8, other as u8],
            runs: false,
        };
        let pipe = between(fight, "pipe");
        fight.comes_to_stay(me, own, Span::Rounds(2), pipe);
    } else {
        fight.tell(me, say("breaks"));
    }
}

/// Whether a hit runs through a pipe just now, whosever it is: it comes out at the other end, and that is all (or two pipes between the
/// same two would send it round and round).
fn one_runs(fight: &Fight) -> bool {
    let mut pipes = fight.stays.iter();
    pipes.any(|s| matches!(s.own, All::Contrabassoon(Own::Pipe { runs: true, .. })))
}

/// Half of a hit on the one at one end shoots out at the other end; a quarter comes back to who has both. Tells of the `bulge` as it sets
/// off: at whom, and to whom it runs.
fn runs_through(fight: &mut Fight, it: It, ends: [u8; 2], blow: &Blow, took: u16) {
    let [a, b] = ends.map(usize::from);
    if took == 0 || blow.foe != a && blow.foe != b || one_runs(fight) {
        return;
    }
    let to = if blow.foe == a { b } else { a };
    let part = if a == b { 0.25 } else { 0.5 };
    let share = part * f64::from(took) / (fight.field.average * fight.field.strength[it.by]);
    fight.becomes(it, Own::Pipe { ends, runs: true });
    fight.does(it, say("bulge").on(blow.foe).on(to).n(f64::from(took)));
    fight.later(RUNS, |fight| {
        fight.bites(it, to, share);
    });
    fight.becomes(it, Own::Pipe { ends, runs: false });
}

// ---- ROYAL FLUSH

/// How many beats after they have gone down the last one lands, and how much sooner every one before that.
const LANDS: f64 = 1.0;
const SOONER: f64 = 0.2;
/// How they come back. (The picture lets them fall out of the sky.)
const FALLS: Way = Way::flies(0.4, 0.02).landing();

fn whom_to_flush(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4).only(|v| !fight.of(v).dug)
}

/// Tells of the `bowl` (the square in its middle, and who is in it), of all that go `down`, and of every `splat` (who, and where).
fn royal_flush(fight: &mut Fight, me: usize, foe: usize) {
    let mid = fight.at(foe);
    let all = fight.near_to(me, mid, 1).only(|v| !fight.of(v).dug);
    let each = if all.len() > 1 { 2.0 / 3.0 } else { 1.0 };
    fight.tell(me, say("bowl").at(mid).whom(all));
    for v in all {
        fight.hit(me, v, each);
    }
    let down = all.only(|v| fight.alive(v));
    fight.tell(me, say("down").whom(down));
    for v in down {
        fight.leave(v);
    }
    let last = down.len().saturating_sub(1) as f64;
    let when = |i: usize| LANDS - SOONER * (last - i as f64);
    // (all of them are back before the first one is hurt)
    for (i, v) in down.into_iter().enumerate() {
        fight.later(when(i), |fight| {
            fight.back(v, beside_the_plumber(fight, me), FALLS);
            fight.tell(me, say("splat").on(v).at(fight.at(v)));
        });
    }
    for (i, v) in down.into_iter().enumerate() {
        fight.later(when(i), |fight| {
            fight.hit(me, v, 1.5 * each);
        });
    }
}

/// The free square next to it that is seen best: left or right of it, then before it, then behind it.
fn beside_the_plumber(fight: &Fight, me: usize) -> At {
    let from = fight.field.sq(fight.at(me));
    let seen = |q: At| {
        let s = fight.field.sq(q);
        let (c, r) = (f64::from(s.c - from.c), f64::from(s.r - from.r));
        // (in the middle of the stage rather than at its edge)
        let edge = fight.field.stage.map.w() as f64 / 2.0 - 0.5;
        -r.abs() - 0.3 * f64::from(u8::from(c == 0.0)) + 0.1 * r - 0.01 * (f64::from(s.c) - edge).abs()
    };
    best_of(fight.spots(fight.at(me), 1), seen).unwrap_or(fight.at(me))
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn it_comes_down_beside_its_square_and_that_one_leaks() {
        let who = [
            ("CONTRABASSOON", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        let to = q(&fight, 4, 2);
        play_at(&mut fight, 0, Slot::Ability, Aim::At(2, to));
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((4, 2), 1));
        assert_eq!(fight.stays.len(), 1);
        // Its friend's hit doesn't wake the leak, but its own next one does, wherever that lands.
        turn(&mut fight, 1, &[], None);
        assert_eq!(losses(&fight, 2).len(), 1);
        let far = q(&fight, 5, 5);
        fight.put(0, q(&fight, 5, 6), How::Push);
        assert_eq!(
            turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::At(3, far)))),
            Play::Move(Slot::Ability)
        );
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert_eq!(losses(&fight, 2)[1].0, Cause::Own);
    }

    #[test]
    fn the_machine_walks_off_with_the_enemy_and_bumps_its_friend() {
        let who = [
            ("CONTRABASSOON", (0, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        // Its walk is over with that, and from there it can't get at anybody.
        let walked = turn(&mut fight, 2, &[(2, 4)], None);
        assert_eq!((walked, sq(&fight, 2)), (Play::Walk, (5, 3)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert!(sq(&fight, 3) != (4, 3), "it has jumped aside");
        assert!(fight.stays.is_empty());
        walks(&mut fight, 2, &[(5, 4)]);
        assert_eq!(sq(&fight, 2), (5, 4));
    }

    #[test]
    fn what_hits_one_end_of_the_pipe_comes_out_at_the_other() {
        let who = [
            ("CONTRABASSOON", (0, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        // A second pipe between the same two: a hit goes through each of them once.
        fight.comes_to_stay(
            1,
            Own::Pipe {
                ends: [3, 2],
                runs: false,
            },
            Span::Rounds(2),
            say("pipe"),
        );
        let took = fight.hit(1, 3, 1.0);
        let (tuba, harp) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((tuba.len(), harp.len()), (3, 2));
        let half = f64::from(tuba[1].1) / f64::from(took);
        assert!((0.44..0.56).contains(&half), "{half}");
        // Whoever goes out takes it along.
        fight.of_mut(3).hp = 1;
        fight.hit(1, 3, 1.0);
        assert!(!fight.alive(3) && fight.stays.is_empty());
    }

    #[test]
    fn one_alone_gets_both_ends() {
        let mut fight = on_stage(&[("CONTRABASSOON", (0, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let took = fight.hit(0, 1, 1.0);
        let all = losses(&fight, 1);
        assert_eq!(all.len(), 3);
        let back = f64::from(all[2].1) / f64::from(took);
        assert!((0.2..0.3).contains(&back), "{back}");
    }

    #[test]
    fn they_go_down_there_and_come_down_here() {
        let who = [
            ("CONTRABASSOON", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (5, 3)),
            ("HARP", (6, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        for v in [2, 3] {
            assert_eq!((losses(&fight, v).len(), fight.apart(0, v)), (2, 1));
            assert!(!fight.of(v).away);
        }
        // One alone gets it all, two of them get a third less each.
        let hard =
            |fight: &Fight, v: usize| f64::from(losses(fight, v)[1].1) / fight.field.average / fight.field.strength[0];
        assert!((0.9..1.1).contains(&hard(&fight, 2)));
        let mut fight = on_stage(&[("CONTRABASSOON", (1, 3)), ("TUBA", (5, 3))]);
        play(&mut fight, 0, Slot::Low);
        assert!((1.35..1.65).contains(&hard(&fight, 1)));
    }
}
