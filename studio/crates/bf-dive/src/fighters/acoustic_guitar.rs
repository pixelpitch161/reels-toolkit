//! Acoustic Guitar, where's my pick?: He has lost his pick and breaks everything open to find it, and the whole time it sits on top of his own head.

use std::f64::consts::TAU;

use bf_core::dmath::atan2;

use super::prelude::*;
use crate::lasting::Stay;

pub(crate) const KIT: Kit = Kit {
    key: "ACOUSTIC",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Smash hit",
            "Breaks a guitar over an enemy up to 2 squares away; it wears the guitar. Next turn, if that one is still that near, he grabs the neck sticking out and swings it once round himself, into its friends.",
        ),
        Move::new(
            "NOT MINE",
            "Takes the instrument out of an enemy up to 2 squares away, shakes it and throws it 2 squares off. The enemy's ball is empty: it has to walk there and pick it up before it can hit.",
        ),
        Move::new(
            "PRESS F",
            "A giant finger lies down across any one row, from edge to edge. Every enemy there is stuck under it and cannot walk, and nobody gets past, until his next turn. Then he strums again, and the finger lifts.",
        ),
        Move::new(
            "LOST PICK",
            "Dives head first into the ball of an enemy up to 2 squares away and throws out what he finds, at it and all enemies within 2 squares, bigger on every beat. The last thing is a sofa.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_two, smash_hit),
        Act::Foe(with_its_own, not_mine),
        Act::Square(rows, press_f),
        Act::Foe(within_two, lost_pick),
    ])
    // (he needs both hands and some time for each of them)
    .lead(|slot, _| match slot {
        Slot::Ability => 1.25,
        Slot::Lv2 => 2.25,
        Slot::Lv3 => 0.0,
        Slot::Low => 2.5,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The guitar of Smash hit, round a neck.
    Worn {
        /// Who wears it.
        on: u8,
    },
    /// What NOT MINE took out of a ball.
    Lies {
        /// Whose it is.
        on: u8,
        /// Where it lies.
        at: u8,
        /// Whether somebody can be on that square: its owner on its way there, and whoever something sent there meanwhile.
        open: bool,
    },
    /// The finger of PRESS F.
    Finger {
        /// The row it lies across.
        row: i8,
        /// The squares there with somebody on them.
        under: Squares,
    },
    /// The sofa of LOST PICK, on two squares side by side.
    Sofa([u8; 2]),
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Worn { on } | Own::Lies { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, fight: &Fight, _: It) -> Squares {
        match *self {
            Own::Lies { at, open: false, .. } => Squares::just(at.into()),
            Own::Finger { row, under } => all_of(fight, row).without(under),
            Own::Sofa(at) => at.map(usize::from).into_iter().collect(),
            _ => Squares::NONE,
        }
    }

    /// (nothing flies through a sofa, either)
    fn fence(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Sofa(at) => at.map(usize::from).into_iter().collect(),
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let to = |q: u8| to(q.into()) as u8;
        match *self {
            Own::Lies { on, at, open } if to(at) != at => Some(Own::Lies { on, at: to(at), open }.into()),
            Own::Sofa(at) if at.map(to) != at => Some(Own::Sofa(at.map(to)).into()),
            // (the finger comes from outside: the boards slide along under it)
            _ => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Finger { row, .. } = *self
            && who == it.by
        {
            strums_again(fight, it, row);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, _: usize, _: At, _: At, _: How) {
        match *self {
            Own::Finger { row, .. } => {
                let under = stood_on(fight, row);
                fight.becomes(it, Own::Finger { row, under });
            }
            Own::Lies { on, at, open: true } => {
                let open = fight.who(at.into()).is_some();
                fight.becomes(it, Own::Lies { on, at, open });
            }
            _ => {}
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        self.moved(fight, it, who, 0, 0, How::Own);
    }

    /// (it had its chance to be swung round, and falls off)
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Worn { .. }) && who == it.by && fight.now.sn > it.born {
            fight.end(it);
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Lies { on, .. } if usize::from(on) == who => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    /// (who has to climb out of a hole first, or can't choose its way, fetches it on its next turn)
    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        let takes = |s: &&Stay| s.id != it.id && s.own.lasts().takes(fight, s.it(), who) != Takes::Nothing;
        if let Some(other) = fight.stays.iter().find(takes).map(Stay::it) {
            return fight.let_play(other, who);
        }
        if let Own::Lies { on, at, .. } = *self {
            fight.becomes(it, Own::Lies { on, at, open: true });
            runs_after_it(fight, it, who, at.into());
            let open = fight.who(at.into()).is_some();
            fight.becomes(it, Own::Lies { on, at, open });
        }
    }

    fn limits(&self, fight: &Fight, it: It, who: usize, limits: &mut Limits) {
        match *self {
            // (there is nothing in its ball to play on)
            Own::Lies { on, .. } if usize::from(on) == who => limits.hits = false,
            Own::Finger { row, .. } if fight.against(it.by, who) && row_of(fight, who) == row => limits.steps = 0,
            _ => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Worn { .. } => 0.1 + 0.15 * fight.foes(it.by).len() as f64,
            Own::Lies { on, at, .. } => 0.2 + 0.1 * f64::from(fight.far(at.into(), on.into()).min(5)),
            Own::Finger { row, .. } => 0.6 * fight.foes_on(it.by, all_of(fight, row)).len() as f64,
            Own::Sofa(_) => 0.05,
        }
    }
}

fn within_two(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 2)
}

// ---- Smash hit

/// How many beats a swing once round himself takes: it ends on the big one.
const ROUND: f64 = 0.9;

/// The guitar of his that `foe` wears, if it does.
fn worn_by(fight: &Fight, me: usize, foe: usize) -> Option<It> {
    let mut its = fight.stays_of(me);
    let worn = its.find(|(_, own)| matches!(own, All::AcousticGuitar(Own::Worn { on }) if usize::from(*on) == foe));
    worn.map(|(it, _)| it)
}

/// Whoever wears no guitar gets one. Whoever does goes round: tells of the `swing`, and so does the guitar.
fn smash_hit(fight: &mut Fight, me: usize, foe: usize) {
    if let Some(it) = worn_by(fight, me, foe) {
        fight.later(-ROUND, |fight| fight.does(it, say("swing").on(foe)));
        swing(fight, me, foe);
        fight.end(it);
        return;
    }
    let on = foe as u8;
    fight.comes_to_stay(me, Own::Worn { on }, Span::Open, say("guitar").on(foe));
    fight.hit(me, foe, 0.9);
}

/// Its friends near him are hit as it comes past them, the first of them first.
fn swing(fight: &mut Fight, me: usize, foe: usize) {
    fight.later(-ROUND, |fight| fight.tell(me, say("swing").on(foe)));
    let way = |v: usize| (part_of_the_way(fight, me, foe, v) * 1000.0) as u32;
    let others = fight.near(me, 2).only(|v| v != foe).sorted_by(way);
    for v in others {
        let still = ROUND * (1.0 - part_of_the_way(fight, me, foe, v));
        fight.later(-still, |fight| _ = fight.hit(me, v, 0.6));
    }
    fight.hit(me, foe, 1.1);
}

/// How much of the way once round `me`, clockwise from `foe`, lies before `v`: 0 to 1.
fn part_of_the_way(fight: &Fight, me: usize, foe: usize, v: usize) -> f64 {
    let angle = |v: usize| {
        let (a, b) = (fight.field.sq(fight.at(me)), fight.field.sq(fight.at(v)));
        atan2(f64::from(b.r - a.r), f64::from(b.c - a.c))
    };
    let part = (angle(v) - angle(foe)) / TAU;
    let part = part - part.floor();
    // (whoever stands in the same direction is the last one)
    if part < 0.01 { 1.0 } else { part }
}

// ---- NOT MINE

/// How many beats before the big one its owner has it back.
const PICKS_UP: f64 = 1.75;

/// Those up to 2 squares away with something in their ball, if there is a place to throw it to.
fn with_its_own(fight: &Fight, me: usize) -> Heads {
    let empty = |v: usize| {
        let mut all = fight.stays.iter();
        all.any(|s| matches!(s.own, All::AcousticGuitar(Own::Lies { on, .. }) if usize::from(on) == v))
    };
    let some = within_two(fight, me).only(|v| !empty(v) && !fight.of(v).dug);
    some.only(|v| over_his_shoulder(fight, me, v).is_some())
}

/// Where it comes down: 2 squares from its owner, if there is one it can walk to, and as much behind him as there is.
fn over_his_shoulder(fight: &Fight, me: usize, foe: usize) -> Option<At> {
    let (on, back) = (fight.at(foe), fight.toward(foe, me));
    let walks = fight.walks(foe, 6, Walk::USUAL);
    let there = |far: u8| walks.ends.only(|q| fight.free(q) && fight.dist(on, q) == far);
    let some = [2, 3, 1].into_iter().map(there).find(|some| !some.is_empty())?;
    best_of(some, |q| {
        let aside = fight.field.stage.dir_to(on, q).apart(back);
        -f64::from(aside) - 0.2 * f64::from(walks.steps[q])
    })
}

/// Tells of what he has `taken` out of the ball, and then where it is `thrown`: from where, and to where.
fn not_mine(fight: &mut Fight, me: usize, foe: usize) {
    let Some(q) = over_his_shoulder(fight, me, foe) else {
        return;
    };
    let own = Own::Lies {
        on: foe as u8,
        at: q as u8,
        open: false,
    };
    let say = say("thrown").at(fight.at(me)).at(q).on(foe);
    fight.comes_to_stay(me, own, Span::Rounds(3), say);
    fight.hit(me, foe, 1.0);
}

/// `who` runs to what lies on `q`, or as near to it as it gets, and `picks` it up.
fn runs_after_it(fight: &mut Fight, it: It, who: usize, q: At) {
    let walks = fight.walks(who, 9, Walk::USUAL);
    let near = |t: At| -fight.straight(t, q) - 0.01 * f64::from(walks.steps[t]);
    let end = if walks.steps[q] < FAR {
        Some(q)
    } else {
        best_of(walks.ends, near)
    };
    let path = end.map_or(Row::new(), |end| walks.path(end));
    let steps = fight.most_steps(who);
    fight.walk(who, path.at_most(steps.into()), PICKS_UP, None);
    if fight.alive(who) && fight.at(who) == q {
        fight.beats(who, 2);
        fight.set_time(fight.now.hit - PICKS_UP);
        fight.does(it, say("picks").at(q).on(who));
        fight.end(it);
    }
}

// ---- PRESS F

fn row_of(fight: &Fight, v: usize) -> i8 {
    fight.field.sq(fight.at(v)).r
}

/// All squares of row `r`.
fn all_of(fight: &Fight, r: i8) -> Squares {
    let there = |&q: &At| fight.field.sq(q).r == r;
    (0..fight.field.stage.n()).filter(there).collect()
}

/// Those with somebody on them.
fn stood_on(fight: &Fight, r: i8) -> Squares {
    all_of(fight, r).filter(|&q| fight.who(q).is_some()).collect()
}

/// The first square of every row with an enemy and nobody of his own side.
fn rows(fight: &Fight, me: usize) -> Vec<At> {
    let ours = |r: i8| fight.mates(me).into_iter().any(|v| row_of(fight, v) == r);
    let mut all: Vec<At> = Vec::new();
    for foe in fight.foes(me) {
        let r = row_of(fight, foe);
        let first = all_of(fight, r).into_iter().next();
        all.extend(first.filter(|q| !ours(r) && !all.contains(q)));
    }
    all
}

/// It lies there on the big beat.
fn press_f(fight: &mut Fight, me: usize, q: At) {
    let row = fight.field.sq(q).r;
    let (all, under) = (all_of(fight, row), stood_on(fight, row));
    let there = fight.foes_on(me, all);
    let say = say("finger").all(all).whom(there);
    fight.comes_to_stay(me, Own::Finger { row, under }, Span::Open, say);
    for foe in there {
        fight.hit(me, foe, 1.1);
    }
}

/// This time it rings: tells whom that `strum` hurts, and the finger lifts.
fn strums_again(fight: &mut Fight, it: It, row: i8) {
    let there = fight.foes_on(it.by, all_of(fight, row));
    fight.does(it, say("strum").whom(there));
    for foe in there {
        fight.bites(it, foe, 0.5);
    }
    fight.end(it);
}

// ---- LOST PICK

/// What he finds in that ball: when, and what it takes off that one and off every other enemy near it.
const FINDS: [(&str, f64, f64, f64); 3] = [
    ("dives", -2.0, 0.3, 0.0),
    ("boot", -1.5, 0.25, 0.15),
    ("lamp", -1.0, 0.45, 0.2),
];

/// He `dives` in and throws out a `boot` (and a sandwich), then a `lamp` (and a bicycle), and last the `sofa`: that lands on two
/// squares, or on none where there is no room for it. It is over when nothing is left of the ball he is in.
fn lost_pick(fight: &mut Fight, me: usize, foe: usize) {
    let others = fight.near_to(me, fight.at(foe), 2).only(|v| v != foe);
    for (name, beats, its, theirs) in FINDS {
        fight.later(beats, |fight| {
            fight.tell(me, say(name).on(foe).at(fight.at(foe)));
            fight.hit(me, foe, its);
            if theirs > 0.0 {
                others.into_iter().for_each(|v| _ = fight.hit(me, v, theirs));
            }
        });
        if !fight.alive(foe) || !fight.alive(me) {
            return;
        }
    }
    let lands = room_for_a_sofa(fight, me, foe);
    fight.tell(me, say("sofa").on(foe).all(lands.into_iter().flatten()));
    if let Some(at) = lands {
        let sofa = say("sofa").at(fight.at(foe)).all(at).on(foe);
        fight.comes_to_stay(me, Own::Sofa(at.map(|q| q as u8)), Span::Rounds(2), sofa);
    }
    fight.hit(me, foe, 1.0);
    for v in others {
        fight.hit(me, v, 0.35);
    }
}

/// Two free squares side by side, at most 2 from `foe`, where it stands behind somebody rather than in front of one, and
/// cuts nobody off from anybody.
fn room_for_a_sofa(fight: &Fight, me: usize, foe: usize) -> Option<[At; 2]> {
    let (stage, on) = (&fight.field.stage, fight.at(foe));
    let fits = |q: At| fight.free(q) && !stage.map.bridge(fight.field.sq(q)) && fight.dist(on, q) <= 2;
    let pair = |q: At| fight.step(q, Dir(0)).filter(|&t| fits(q) && fits(t)).map(|t| [q, t]);
    let gets = |but: &[At]| {
        let steps = stage.walk_from(fight.at(me), |t| but.contains(&t) || fight.shut(t));
        steps.into_iter().flatten().count()
    };
    let all = gets(&[]);
    let some = (0..stage.n()).filter_map(pair);
    best_of(some.filter(|at| gets(at) + 2 == all), |at| {
        let hides = |q: At| fight.step(q, Dir(6)).is_some_and(|t| fight.who(t).is_some());
        let far: f64 = at.iter().map(|&q| fight.straight(q, on)).sum();
        -far - if at.into_iter().any(hides) { 5.0 } else { 0.0 }
    })
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// He is 0 with a friend, 2 stands next to him and 3 further round.
    fn four(third: (i8, i8), fourth: (i8, i8)) -> Fight {
        on_stage(&[
            ("ACOUSTIC", (3, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", third),
            ("HARP", fourth),
        ])
    }

    #[test]
    fn who_wears_the_guitar_is_swung_into_its_friends() {
        let mut fight = four((4, 3), (3, 5));
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        walks(&mut fight, 2, &[]);
        assert_eq!(fight.stays.len(), 1, "it still wears it");
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert!(fight.stays.is_empty(), "and it is in splinters");
        // Whoever gets away from him loses it for nothing.
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(2))));
        walks(&mut fight, 2, &[(5, 3), (6, 3)]);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn who_is_robbed_has_to_fetch_it_first() {
        let mut fight = four((4, 3), (6, 6));
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        let lies = (2, 3);
        assert!(fight.shut(q(&fight, 2, 3)), "it flew over his shoulder");
        assert!(!fight.limits(2, 3).hits, "its ball is empty");
        // It would rather have run away.
        walks(&mut fight, 2, &[(5, 3), (6, 3)]);
        assert_eq!(sq(&fight, 2), lies);
        assert!(fight.stays.is_empty() && fight.limits(2, 3).hits);
    }

    #[test]
    fn nobody_gets_away_from_under_the_finger_or_past_it() {
        let mut fight = four((4, 5), (1, 6));
        let row = q(&fight, 0, 5);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(row));
        assert_eq!(losses(&fight, 2).len(), 1);
        assert_eq!(fight.most_steps(2), 0);
        let ends = fight.walks(3, 5, Walk::USUAL).ends;
        assert!(
            ends.into_iter().all(|q| fight.field.sq(q).r == 6),
            "they can't step over it"
        );
        // Whoever is shoved out leaves nothing but the finger there.
        fight.put(2, q(&fight, 4, 4), How::Push);
        assert!(fight.shut(q(&fight, 4, 5)));
        fight.put(3, q(&fight, 4, 5), How::Push);
        assert_ne!(sq(&fight, 3).1, 5, "nobody gets under it any more");
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty(), "he strums, and it lifts");
    }

    #[test]
    fn whom_it_still_holds_the_second_strum_hurts() {
        let mut fight = four((4, 5), (1, 5));
        let row = q(&fight, 0, 5);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(row));
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 2));
        assert_eq!(fight.most_steps(2), 3);
    }

    #[test]
    fn the_sofa_is_in_the_way_for_two_rounds() {
        let mut fight = four((4, 3), (6, 3));
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (4, 3));
        let Some(All::AcousticGuitar(Own::Sofa(at))) = fight.stays.first().map(|s| s.own) else {
            panic!("a sofa");
        };
        let [a, b] = at.map(usize::from);
        assert_eq!(fight.field.stage.step(a, Dir(0)), Some(b));
        assert!(fight.shut(a) && fight.shut(b));
        let before = fight.field.stage.step(a, Dir(4)).unwrap();
        assert!(
            !fight.row(before, Dir(0), Line::flies(5)).has(a),
            "nothing flies through it"
        );
        for v in [2, 1, 3, 0, 2, 1, 3] {
            assert_eq!(fight.stays.len(), 1);
            walks(&mut fight, v, &[]);
        }
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }
}
