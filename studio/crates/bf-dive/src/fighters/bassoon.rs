//! Bassoon, the sorcerer's naughty apprentice: Sneaks about on tiptoe, plays pranks, hates cleaning up, and everything it starts gets out of hand.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASSOON",
    size: Size::Medium,
    reach: 2,
    walk: 5,
    ghost: true,
    moves: [
        Move::new(
            "Under the rug",
            "Lifts the edge of a square like a carpet, sweeps an enemy up to 2 squares away under it and stamps on the lump. The lump runs on under the floor and comes out on any free square beside it.",
        ),
        Move::new(
            "BROOM SERVICE",
            "A broom hops up to 4 squares to the nearest enemy and empties its bucket over it. The enemy whacks it in two, and both halves are whole brooms. They all come again on the Bassoon's next two turns.",
        ),
        Move::new(
            "KICK ME",
            "Sticks a note with a picture of a boot on the back of an enemy next to it, and gives it the first kick. For two rounds everybody who walks past that enemy kicks it too, even its own friends.",
        ),
        Move::new(
            "MOUNTAIN KING",
            "A giant troll climbs up far from an enemy and stamps after it, over everybody and every gap: one step, next turn two, then four, then eight, always to the music. The last step is right on top of it.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Own(where_it_comes_out, under_the_rug),
    Act::All(somebody_within_four, broom_service),
    Act::Foe(next_to_it, kick_me),
    Act::Foe(anybody, mountain_king),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The brooms of BROOM SERVICE, beside the enemy they serve.
    Brooms {
        /// Who that is.
        on: u8,
        /// How many there are by now: two, then four.
        many: u8,
    },
    /// The note of KICK ME, on somebody's back.
    Note {
        /// Whose.
        on: u8,
        /// Who has kicked it in turn `sn`, a bit each: the fighters, then brooms and trolls.
        had: u16,
        sn: u16,
    },
    /// The troll of MOUNTAIN KING.
    Troll {
        /// Where he stands.
        at: u8,
        /// Whom he is after.
        after: u8,
        /// How many turns he has been at it, the one in which he climbed up not counted.
        turns: u8,
    },
}

/// Who kicks in passing besides the fighters: brooms and trolls.
const BROOMS: usize = HEADS;
const TROLL: usize = HEADS + 1;

/// How many steps the troll takes in each turn after the one in which he climbed up. With the last one he is there.
const STAMPS: [u8; 3] = [2, 4, 8];

/// When he takes them: how many beats after beat number `beat` of a turn that has so many of them. He is always there on the
/// big beat, faster and faster.
fn stamps(steps: u8, beat: u8) -> &'static [f64] {
    match (steps, beat) {
        (2, 2 | 4) | (4, _) | (8, 4) => &[0.0],
        (8, 3) => &[0.0, 0.25, 0.5],
        (8, _) => &[0.0, 0.5],
        _ => &[],
    }
}

/// What a kick in passing is worth.
const KICK: f64 = 0.4;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Brooms { on, .. } | Own::Note { on, .. } | Own::Troll { after: on, .. } => Some(on.into()),
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if it.born == fight.now.sn {
            return;
        }
        match *self {
            Own::Brooms { on, many } if who == it.by && beat == 2 => more_service(fight, it, on.into(), many),
            Own::Troll { at, after, turns } if !fight.of(after.into()).away => {
                let turns = turns + u8::from(beat == 1);
                fight.becomes(it, Own::Troll { at, after, turns });
                let Some(&steps) = STAMPS.get(usize::from(turns).wrapping_sub(1)) else {
                    return;
                };
                let last = usize::from(turns) == STAMPS.len() && beat == 4;
                for &beats in stamps(steps, beat) {
                    fight.later(beats, |fight| stamps_on(fight, it, beats == 0.0, last));
                }
            }
            _ => {}
        }
    }

    /// Whoever walks past a note can't help kicking.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, how: How) {
        if how == How::Step && self.on() != Some(who) {
            self.is_kicked(fight, it, who, to);
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Troll { at, after, turns } = *self else {
            return None;
        };
        let new = to(at.into()) as u8;
        (new != at).then(|| Own::Troll { at: new, after, turns }.into())
    }

    /// The other sides had better go past it. (Its friends can't help it: they go as they would.)
    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        if let Own::Note { on, .. } = *self
            && fight.against(who, on.into())
        {
            for q in fight.round_about(fight.at(on.into()), 1) {
                floor.cost[q] -= 0.5 * KICK * fight.field.average * fight.field.strength[it.by];
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Brooms { many: 2, .. } => 0.8,
            Own::Brooms { .. } => 0.35,
            Own::Note { .. } => {
                let until = fight.stays.iter().find(|s| s.id == it.id).map_or(0, |s| s.until);
                0.12 * f64::from(until.saturating_sub(fight.now.sn))
            }
            Own::Troll { at, after, .. } => {
                let after = usize::from(after);
                let hit = SPLAT * fight.field.average * fight.field.strength[it.by];
                let ends = if hit >= f64::from(fight.hp(after)) { 0.4 } else { 0.0 };
                1.95 + ends - 0.05 * f64::from(fight.far(at.into(), after))
            }
        }
    }
}

fn next_to_it(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 1)
}

fn somebody_within_four(fight: &Fight, me: usize) -> bool {
    !fight.near(me, 4).is_empty()
}

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

// ---- Under the rug

/// Every enemy up to 2 squares away with every free square beside it; if there is none, or if nothing moves it, it comes out
/// where it was.
fn where_it_comes_out(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 2) {
        let at = fight.at(foe);
        let beside = if fight.of(foe).dug {
            Squares::NONE
        } else {
            fight.spots(at, 1)
        };
        if beside.none() {
            aims.push(Aim::At(foe, at));
        }
        aims.extend(beside.map(|q| Aim::At(foe, q)));
    }
    aims
}

/// Tells of the `rug`: whom it goes over, on which square, and where the lump comes out.
fn under_the_rug(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, out) = aim else { return };
    let at = fight.at(foe);
    fight.tell(me, say("rug").on(foe).at(at).at(out));
    fight.hit(me, foe, 1.0);
    if fight.alive(foe) && out != at {
        fight.send(foe, out, Way::slides(RUNS));
    }
}

/// For how many beats the lump runs under the floor.
const RUNS: f64 = 0.75;

// ---- BROOM SERVICE

/// Tells of the `broom`: from where it hops off on the first beat, to where, and to whom. The two that come of it stay beside
/// that one, and come with the square it hopped off from.
fn broom_service(fight: &mut Fight, me: usize) {
    let Some(foe) = fight.near(me, 4).first() else { return };
    let start = usize::from(fight.now.start);
    fight.tell(me, say("broom").on(foe).at(start).at(fight.at(foe)));
    fight.hit(me, foe, 0.5);
    kick_in_passing(fight, BROOMS, fight.at(foe));
    if fight.alive(foe) && fight.alive(me) {
        let own = Own::Brooms { on: foe as u8, many: 2 };
        fight.comes_to_stay(me, own, Span::Open, say("brooms").on(foe).at(start));
    }
}

/// All of them empty their buckets over `foe` again, one after the other; n is how many. Two of them are whacked in two
/// again, and four of them have had enough.
fn more_service(fight: &mut Fight, it: It, foe: usize, many: u8) {
    if fight.of(foe).away {
        return;
    }
    kick_in_passing(fight, BROOMS, fight.at(foe));
    fight.does(it, say("service").on(foe).n(many.into()));
    for i in 0..many {
        let share = if many == 2 { 0.25 } else { 0.1 };
        fight.later(POURS * f64::from(i), |fight| {
            fight.bites(it, foe, share);
        });
    }
    match many {
        2 => fight.becomes(it, Own::Brooms { on: foe as u8, many: 4 }),
        _ => fight.later(POURS * f64::from(many), |fight| fight.end(it)),
    }
}

/// How many beats lie between one bucket and the next.
const POURS: f64 = 0.25;

// ---- KICK ME

/// How many beats before the first kick the note is stuck on.
const SLAP: f64 = 0.75;

/// The note comes with the squares of both.
fn kick_me(fight: &mut Fight, me: usize, foe: usize) {
    let its = |own: &All| matches!(own, All::Bassoon(Own::Note { on, .. }) if usize::from(*on) == foe);
    fight.end_all(|_, own| its(own));
    let (on, had, sn) = (foe as u8, 0, 0);
    let note = say("note").on(foe).at(fight.at(me)).at(fight.at(foe));
    fight.later(-SLAP, |fight| {
        fight.comes_to_stay(me, Own::Note { on, had, sn }, Span::Rounds(2), note);
    });
    fight.hit(me, foe, 0.9);
}

impl Own {
    /// Somebody gets to `q`: if that is next to the one with the note, it kicks it, once a turn. Tells of the `kick`: who gets
    /// it and who gives it, if that is a fighter, from which square, and with what (n is 0 for a fighter, 1 for a broom and 2 for a
    /// troll).
    fn is_kicked(&self, fight: &mut Fight, it: It, by: usize, q: At) {
        let Own::Note { on, had, sn } = *self else { return };
        let foe = usize::from(on);
        let had = if sn == fight.now.sn { had } else { 0 };
        let there = fight.far(q, foe) <= 1 && !fight.parted(q, fight.at(foe)) && !fight.of(foe).away;
        if !there || had >> by & 1 == 1 {
            return;
        }
        let (had, sn) = (had | 1 << by, fight.now.sn);
        fight.becomes(it, Own::Note { on, had, sn });
        let kick = say("kick").on(foe).at(q);
        let kick = if by < HEADS { kick.on(by) } else { kick };
        fight.does(it, kick.n((by + 1).saturating_sub(HEADS) as f64));
        fight.bites(it, foe, KICK);
    }
}

/// Brooms or a troll get to `q`: they kick every note they pass, too.
fn kick_in_passing(fight: &mut Fight, by: usize, q: At) {
    for stay in fight.stays.clone() {
        if let All::Bassoon(note @ Own::Note { .. }) = stay.own {
            note.is_kicked(fight, stay.it(), by, q);
        }
    }
}

// ---- MOUNTAIN KING

/// What the troll's last step is worth, and one on somebody else.
const SPLAT: f64 = 2.2;
const TREADS: f64 = 0.4;

/// The square on the outer edge of the stage that is farthest from `foe`, and over which edge the troll gets there: at the
/// sides rather than at the front (never at the back, where the wall is), where nobody stands, if that can be.
fn where_he_climbs_up(fight: &Fight, foe: usize) -> (At, Dir) {
    let (stage, to) = (&fight.field.stage, fight.at(foe));
    let edges = (0..stage.n()).flat_map(|q| [Dir(0), Dir(4), Dir(2)].map(|dir| (q, dir)));
    let edges = edges.filter(|&(q, dir)| stage.ray(q, dir).is_empty());
    let good = |(q, dir): (At, Dir)| {
        let far = 10.0 * f64::from(fight.dist(q, to)) + 0.1 * fight.straight(q, to);
        let free = if fight.who(q).is_none() { 5.0 } else { 0.0 };
        // (and where one sees him best)
        far + free + if dir.dr() == 0 { 1.0 } else { 0.0 } + 0.01 * f64::from(fight.field.sq(q).r)
    };
    best_of(edges, good).unwrap_or((to, Dir(2)))
}

/// The nearest edge from `q`, or a gap, and rather to the front, where one sees him best: the square there and the way over it. There
/// he wipes his foot and jumps down.
fn where_he_goes_home(fight: &Fight, q: At) -> (At, Dir) {
    let line = |dir: Dir| std::iter::successors(Some(q), move |&a| fight.field.stage.step(a, dir)).take(12);
    let edges = [Dir(0), Dir(4), Dir(2)].map(|dir| (line(dir).last().unwrap_or(q), dir));
    let far = |dir: Dir| line(dir).count() as f64 - if dir == Dir(2) { 2.5 } else { 0.0 };
    best_of(edges, |(_, dir)| -far(dir)).unwrap_or((q, Dir(2)))
}

/// He comes with the first beat of the turn (n is the direction from the square to the edge he climbs over), and on the big beat
/// he sets the first foot on the stage.
fn mountain_king(fight: &mut Fight, me: usize, foe: usize) {
    let (at, dir) = where_he_climbs_up(fight, foe);
    let own = Own::Troll {
        at: at as u8,
        after: foe as u8,
        turns: 0,
    };
    let mut it = None;
    fight.later(-3.0, |fight| {
        it = Some(fight.comes_to_stay(me, own, Span::Open, say("troll").on(foe).at(at).n(dir.0.into())));
    });
    if let Some(it) = it {
        treads(fight, it, at, at);
    }
}

/// One step after his enemy, over everybody and every gap, and on somebody else on the way if he can. He only gets onto his enemy on a
/// beat. With the `last` one he is there, however far it is.
fn stamps_on(fight: &mut Fight, it: It, on_beat: bool, last: bool) {
    let Some(All::Bassoon(Own::Troll { at, after, turns })) = fight.stays.iter().find(|s| s.id == it.id).map(|s| s.own)
    else {
        return;
    };
    let (from, foe) = (usize::from(at), usize::from(after));
    let to = fight.at(foe);
    let left = fight.dist(from, to);
    let nearer = (0..fight.field.stage.n()).filter(|&q| fight.dist(q, to) < left);
    let next = best_of(nearer, |q| {
        let steps = f64::from(fight.dist(from, q));
        let on = fight.who(q).is_some_and(|v| v != foe && fight.against(it.by, v));
        -10.0 * steps + f64::from(u8::from(on)) - 0.1 * fight.straight(q, to)
    });
    let next = next.filter(|_| !last).unwrap_or(to);
    let there = fight.far(next, foe) == 0;
    if there && !on_beat {
        return;
    }
    let at = next as u8;
    fight.becomes(it, Own::Troll { at, after, turns });
    if !there {
        treads(fight, it, from, next);
        return;
    }
    let (home, dir) = where_he_goes_home(fight, next);
    fight.does(it, say("splat").on(foe).at(from).at(next).at(home).n(dir.0.into()));
    fight.bites(it, foe, SPLAT);
    fight.end(it);
}

/// He sets his foot down on `q`: a `step`, from where to where. Whoever is there gets it, unless it is just walking away.
fn treads(fight: &mut Fight, it: It, from: At, q: At) {
    let under = fight.foes_on(it.by, Squares::just(q));
    let under = under.only(|v| fight.now.walks != Some(v as u8));
    fight.does(it, say("step").at(from).at(q).whom(under));
    for v in under {
        fight.bites(it, v, TREADS);
    }
    kick_in_passing(fight, TROLL, q);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What `v` has lost to one thing after another, in average hits.
    fn shares(fight: &Fight, v: usize) -> Vec<f64> {
        let one = fight.field.average * fight.field.strength[0];
        losses(fight, v).iter().map(|l| f64::from(l.1) / one).collect()
    }

    /// Whether `v` has lost these shares, in this order (up to 8 % of luck in each).
    fn lost(fight: &Fight, v: usize, some: &[f64]) -> bool {
        let shares = shares(fight, v);
        shares.len() == some.len() && shares.iter().zip(some).all(|(a, b)| (a / b - 1.0).abs() < 0.12)
    }

    /// Where the troll is.
    fn troll(fight: &Fight) -> Option<(i8, i8)> {
        fight.stays.iter().find_map(|s| match s.own {
            All::Bassoon(Own::Troll { at, .. }) => {
                let s = fight.field.sq(at.into());
                Some((s.c, s.r))
            }
            _ => None,
        })
    }

    #[test]
    fn the_lump_comes_out_beside_the_rug() {
        let mut fight = on_stage(&[("BASSOON", (1, 3)), ("TUBA", (3, 3))]);
        let aims = fight.act(0, Slot::Ability).aims(&fight, 0);
        assert_eq!(aims.len(), 8, "every square beside it is free");
        let out = q(&fight, 4, 2);
        play_at(&mut fight, 0, Slot::Ability, Aim::At(1, out));
        assert_eq!(sq(&fight, 1), (4, 2));
        assert!(lost(&fight, 1, &[1.0]));
    }

    #[test]
    fn one_broom_becomes_two_and_then_four() {
        let mut fight = on_stage(&[("BASSOON", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert!(lost(&fight, 1, &[0.5]));
        walks(&mut fight, 1, &[(5, 3)]);
        assert!(lost(&fight, 1, &[0.5]), "they only come on its own turns");
        walks(&mut fight, 0, &[]);
        assert!(lost(&fight, 1, &[0.5, 0.25, 0.25]));
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 1).len(), 7);
        assert!(fight.stays.is_empty(), "all four of them have fallen over");
    }

    #[test]
    fn everybody_who_walks_past_the_note_kicks() {
        let who = [
            ("BASSOON", (2, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert!(lost(&fight, 2, &[0.9]));
        walks(&mut fight, 2, &[(4, 3)]);
        assert!(lost(&fight, 2, &[0.9]), "it doesn't kick itself");
        // Its own friend, but only once on its way.
        walks(&mut fight, 3, &[(5, 5), (5, 4), (5, 3)]);
        assert!(lost(&fight, 2, &[0.9, 0.4]));
        walks(&mut fight, 1, &[(1, 6)]);
        assert!(lost(&fight, 2, &[0.9, 0.4]), "too far away");
        walks(&mut fight, 0, &[(3, 3)]);
        assert!(lost(&fight, 2, &[0.9, 0.4, 0.4]));
        walks(&mut fight, 2, &[]);
        walks(&mut fight, 3, &[]);
        walks(&mut fight, 1, &[]);
        assert!(!fight.stays.is_empty(), "the second round");
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "two rounds are over");
    }

    #[test]
    fn brooms_and_trolls_kick_too() {
        let mut fight = on_stage(&[("BASSOON", (2, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        fight.now.sn += 1;
        play(&mut fight, 0, Slot::Lv2);
        assert!(lost(&fight, 1, &[0.9, 0.5, 0.4]));
        for r in [4, 3] {
            let past = q(&fight, 4, r);
            kick_in_passing(&mut fight, TROLL, past);
        }
        assert!(lost(&fight, 1, &[0.9, 0.5, 0.4, 0.4]), "once a turn");
    }

    #[test]
    fn the_troll_comes_faster_and_faster() {
        let who = [
            ("BASSOON", (0, 0)),
            ("OBOE", (0, 1)),
            ("TUBA", (0, 3)),
            ("HARP", (3, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let (c, _) = troll(&fight).unwrap();
        assert_eq!(c, 6, "as far away as he can be");
        walks(&mut fight, 2, &[]);
        assert_eq!(troll(&fight).unwrap().0, 4, "two steps");
        assert!(losses(&fight, 2).is_empty());
        walks(&mut fight, 1, &[]);
        assert!(troll(&fight).is_none(), "he has gone home");
        assert!(lost(&fight, 2, &[2.2]));
        assert!(lost(&fight, 3, &[0.4]), "it was in his way");
    }

    #[test]
    fn nobody_gets_away_from_his_last_step() {
        let mut fight = on_stage(&[("BASSOON", (3, 0)), ("TUBA", (0, 3))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        let (it, own) = fight.stays_of(0).next().unwrap();
        stamps_on(&mut fight, it, false, false);
        assert_eq!(troll(&fight).unwrap().0, 5, "a step like any other");
        fight.becomes(it, own);
        stamps_on(&mut fight, it, true, true);
        assert!(lost(&fight, 1, &[2.2]), "from the other end of the stage");
        assert!(troll(&fight).is_none());
        // How often he steps in each turn, and that the last step is always on the big beat.
        for steps in STAMPS {
            let all: usize = (1..=4).map(|beat| stamps(steps, beat).len()).sum();
            assert_eq!((all, stamps(steps, 4)), (steps.into(), &[0.0][..]));
        }
    }
}
