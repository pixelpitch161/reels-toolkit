//! Viola, the one nobody notices: Nobody ever looks at it, and that is exactly how it gets everybody.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VIOLA",
    size: Size::Light,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Shoulder tap",
            "Taps an enemy next to it on the far shoulder. The enemy whirls round: if another enemy stands there, the two bump heads. If nobody is there, the Viola whacks it while it looks the wrong way.",
        ),
        Move::new(
            "BEHIND YOU",
            "Slips behind an enemy up to 3 squares away, where nobody can see or hit it. On that enemy's turn it sneaks along behind, then scares it on the big beat. An enemy that is alone searches and hits nobody.",
        ),
        Move::new(
            "MELODY AT LAST",
            "At last it plays the tune, and up to three enemies within 4 squares have to run round one chair to it. On the big beat the music stops. The Viola is already sitting; the others sit down on nothing.",
        ),
        Move::new(
            "VIOLA JOKE",
            "A door lands next to an enemy up to 5 squares away. Knock, knock. The enemy opens it, and the whole viola section storms out, over it and down the row to the end, over every enemy in the way.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(beside_it, shoulder_tap),
        Act::Foe(within_three, behind_you),
        Act::All(can_play, melody_at_last),
        Act::Own(doors, viola_joke),
    ])
    .walk(Slot::Lv3, Walk::far(2))
    // (it taps on beat 3, and the tune begins on beat 2)
    .lead(|slot, _| match slot {
        Slot::Ability => 1.0,
        Slot::Lv3 => PLAYS,
        _ => 0.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Itself, right behind an enemy.
    Behind {
        /// Behind whom.
        on: u8,
        /// Where it stood before: that is where everybody looks for it.
        from: u8,
        /// Whether that one has just hit somebody.
        hit: bool,
        /// Whether it has jumped out already.
        out: bool,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        let Own::Behind { on, out, .. } = *self;
        (!out).then_some(on.into())
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Behind {
            on, from, out: false, ..
        } = *self
        else {
            return;
        };
        if who == usize::from(on) {
            // (n is 1 when that one has nobody else to hit, and looks for it)
            let n = f64::from(u8::from(alone(fight, it.by, who)));
            fight.does(it, say("sneaks").on(who).n(n));
        } else if who == it.by {
            // (its own turn comes first: it can't wait any longer)
            let (hit, out) = (false, true);
            fight.becomes(it, Own::Behind { on, from, hit, out });
            jumps_out(fight, it, on.into(), 0.0);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        let Own::Behind { on, from, out, .. } = *self;
        // (once its turn is over nobody knows that any more)
        if beat == 4 && who == usize::from(on) && fight.of(who).hit {
            fight.becomes(
                it,
                Own::Behind {
                    on,
                    from,
                    hit: true,
                    out,
                },
            );
        }
    }

    fn takes(&self, fight: &Fight, it: It, who: usize) -> Takes {
        match *self {
            // (its jump was its walk)
            Own::Behind { out: true, .. } if who == it.by => Takes::Walk,
            Own::Behind { on, out: false, .. } if who == usize::from(on) && alone(fight, it.by, who) => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if who == it.by {
            fight.end(it);
        } else {
            let Own::Behind { from, .. } = *self;
            looks_for_it(fight, who, from.into());
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Behind { on, hit, out, .. } = *self;
        if !out && who == usize::from(on) {
            // (all of that one's own move is seen first, but the next turn doesn't wait)
            let more = fight.still_plays();
            let wait = if hit || more > 0.0 {
                (more + 0.25).clamp(AFTER_A_HIT, 0.8)
            } else {
                0.0
            };
            jumps_out(fight, it, who, wait);
            fight.end(it);
        } else if out && who == it.by {
            fight.end(it);
        }
    }

    fn ends(&self, fight: &mut Fight, it: It) {
        // (the one before it is out)
        let Own::Behind { on, .. } = *self;
        let q = fight.beside_towards(fight.at(on.into()), BACK);
        fight.back(it.by, q.unwrap_or(fight.at(it.by)), Way::AT_ONCE);
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Behind { out: true, .. } => 0.0,
            // (nobody can hit it meanwhile)
            Own::Behind { on, .. } if alone(fight, it.by, on.into()) => FRIGHT_ALONE + 0.9,
            Own::Behind { .. } => FRIGHT + 0.2,
        }
    }
}

/// Up the stage: behind somebody, for all who look on.
const BACK: Dir = Dir(6);

// ---- Shoulder tap

fn beside_it(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 1)
}

/// The friend that `foe` runs into when it whirls round to its far side: right behind it as `me` sees it, or next to that.
fn friend_behind(fight: &Fight, me: usize, foe: usize) -> Option<usize> {
    let way = fight.toward(me, foe);
    let on = |k| fight.step(fight.at(foe), way.turned(k)).and_then(|q| fight.who(q));
    let friend = |&v: &usize| v != foe && fight.against(me, v);
    [0, 1, -1].into_iter().filter_map(on).find(friend)
}

/// Tells of the `taps`: whom, and with whom that one bumps heads (n is the direction in which it turns round).
fn shoulder_tap(fight: &mut Fight, me: usize, foe: usize) {
    let friend = friend_behind(fight, me, foe);
    let both: Heads = [foe].into_iter().chain(friend).collect();
    let way = fight.toward(me, foe);
    fight.tell(me, say("taps").at(fight.at(foe)).whom(both).n(way.0.into()));
    let share = if friend.is_some() { 0.7 } else { 1.0 };
    for v in both {
        fight.hit(me, v, share);
    }
}

// ---- BEHIND YOU

/// What the fright does, and what is left of it for somebody who has lost its own hit already.
const FRIGHT: f64 = 1.2;
const FRIGHT_ALONE: f64 = 0.5;
/// How long after its hit somebody is frightened, in beats.
const AFTER_A_HIT: f64 = 0.5;

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Whether `foe` has nobody but `me` to hit.
fn alone(fight: &Fight, me: usize, foe: usize) -> bool {
    fight.foes(foe).only(|v| v != me).is_empty()
}

/// It `slips` away, and stays right `behind` somebody. Their squares: where it stood, and where that one does.
fn behind_you(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.tell(me, say("slips").at(from).at(at).on(foe));
    fight.leave(me);
    let own = Own::Behind {
        on: foe as u8,
        from: from as u8,
        hit: false,
        out: false,
    };
    fight.comes_to_stay(me, own, Span::Open, say("behind").at(from).at(at).on(foe));
}

/// `foe` walks to where it saw the Viola last, as far as it gets, and stands there.
fn looks_for_it(fight: &mut Fight, foe: usize, from: At) {
    let walks = fight.walks(foe, fight.most_steps(foe), Walk::USUAL);
    let ends = walks.ends.into_iter().filter(|&q| walks.steps[q] > 0);
    let near = |q: At| {
        let hurts = walks.cost[q] / fight.field.average;
        0.4 * f64::from(walks.steps[q]) - fight.straight(q, from) - 4.0 * hurts
    };
    if let Some(end) = best_of(ends, near) {
        fight.walk(foe, walks.path(end), 0.0, None);
    }
}

/// `wait` beats from now it jumps out from behind `foe`. Tells whom it frightens: `boo`, with the squares of that one and of
/// itself.
fn jumps_out(fight: &mut Fight, it: It, foe: usize, wait: f64) {
    let me = it.by;
    let share = if alone(fight, me, foe) { FRIGHT_ALONE } else { FRIGHT };
    fight.later(wait, |fight| {
        let at = fight.at(foe);
        let q = fight.beside_towards(at, BACK).unwrap_or(fight.at(me));
        // (or it has left the stage itself)
        if fight.of(foe).away {
            fight.back(me, q, Way::AT_ONCE);
            return;
        }
        fight.does(it, say("boo").at(at).at(q).on(foe));
        fight.back(me, q, Way::AT_ONCE);
        fight.bites(it, foe, share);
    });
}

// ---- MELODY AT LAST

/// When the tune begins, when they are all at the chair, and when the Viola sits down, in beats before the big one.
const PLAYS: f64 = 2.0;
const RUN_THERE: f64 = 0.8;
const SITS: Way = Way::flies(0.35, 0.5).landing();

/// Up to three of them, the nearest.
fn who_comes(fight: &Fight, me: usize) -> Heads {
    let all = fight.near(me, 4).only(|v| !fight.of(v).dug);
    all.into_iter().take(3).collect()
}

/// The square beside it for the chair: the one with the most room round it.
fn for_the_chair(fight: &Fight, me: usize) -> Option<At> {
    let room = |q: At| fight.spots(q, 1).many() as f64 + 0.01 * f64::from(fight.field.along(q, Dir(2)));
    best_of(fight.spots(fight.at(me), 1), room)
}

fn can_play(fight: &Fight, me: usize) -> bool {
    !who_comes(fight, me).is_empty() && for_the_chair(fight, me).is_some()
}

/// All of them run round the chair, and only the Viola sits down on it. Tells of the `chair`: its square and where they end up
/// round it, and who runs.
fn melody_at_last(fight: &mut Fight, me: usize) {
    let (all, Some(chair)) = (who_comes(fight, me), for_the_chair(fight, me)) else {
        return;
    };
    let its_own = |q: At| all.into_iter().any(|v| fight.at(v) == q);
    let round = fight.round_about(chair, 1).filter(|&q| q != chair);
    let mut free: Vec<At> = round.filter(|&q| fight.free(q) || its_own(q)).collect();
    // each as far from the others as there is room, or as near to where it comes from
    let mut seats: Vec<(usize, At)> = Vec::new();
    for v in all {
        let stage = &fight.field.stage;
        let apart = |q: At| {
            let way = |t: At| stage.dir_to(chair, t);
            let next = seats.iter().map(|s| way(s.1).apart(way(q))).min();
            2.0 * f64::from(next.unwrap_or(0)) - fight.straight(q, fight.at(v))
        };
        if let Some(q) = best_of(free.iter().copied(), apart) {
            free.retain(|&t| t != q);
            seats.push((v, q));
        }
    }
    let whom: Heads = seats.iter().map(|s| s.0).collect();
    let said = say("chair").at(chair).all(seats.iter().map(|s| s.1)).whom(whom);
    fight.later(-PLAYS, |fight| fight.tell(me, said));
    fight.later(RUN_THERE - PLAYS, |fight| {
        let runs = Way::slides(RUN_THERE).landing();
        let all: Vec<(usize, At, Way)> = seats.iter().map(|&(v, q)| (v, q, runs)).collect();
        fight.send_all(&all);
    });
    fight.later(-0.02, |fight| fight.send(me, chair, SITS));
    let share = match whom.len() {
        1 => 1.8,
        2 => 1.1,
        _ => 0.9,
    };
    for v in whom {
        fight.hit(me, v, share);
    }
}

// ---- VIOLA JOKE

/// How long the violas take from one square to the next, in beats.
const PACE: f64 = 0.14;

/// How they run down a row: to the end of the floor.
const HERD: Line = Line::runs(FAR);

/// Next to every enemy in reach a door or two: on a free square beside it, so that the herd runs over as many as it can, or
/// as far. It opens to the four sides.
fn doors(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 5) {
        let at = fight.at(foe);
        let good = |dir: Dir| {
            let more = fight.in_row_from(me, at, dir, HERD).len() as f64;
            let far = fight.row(at, dir, HERD).len() as f64;
            let looks = match dir.dr() {
                0 => 1.5,
                // (the door would stand before who opens it)
                _ if dir == BACK => -2.0,
                _ => 0.0,
            };
            10.0 * more + far + looks
        };
        // (not where it has just walked: the door comes down while it is still on its way)
        let walked = |q: At| q == usize::from(fight.now.start) || fight.now.path.has(q);
        let room = |dir: &Dir| {
            let door = fight.step(at, dir.turned(4));
            door.is_some_and(|q| fight.free(q) && !walked(q))
        };
        let mut ways: Vec<Dir> = [0, 4, 2, 6].map(Dir).into_iter().filter(room).collect();
        ways.sort_by(|&a, &b| good(b).total_cmp(&good(a)));
        aims.extend(ways.into_iter().take(2).map(|dir| Aim::Dance(foe, dir)));
    }
    aims
}

/// Knock, knock. Tells of the `door` on beat 1: its square, that of who opens it, and all the others that the herd runs over;
/// n is the direction it runs in.
fn viola_joke(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let at = fight.at(foe);
    let Some(door) = fight.step(at, dir.turned(4)) else {
        return;
    };
    let row = fight.row(at, dir, HERD);
    let said = say("door").at(door).at(at).all(row).on(foe).n(dir.0.into());
    fight.later(-3.0, |fight| fight.tell(me, said));
    let others = fight.in_row_from(me, at, dir, HERD).only(|v| v != foe);
    fight.hit(me, foe, 2.2);
    for v in others {
        fight.later(PACE * f64::from(fight.far(at, v)), |fight| {
            fight.hit(me, v, 0.8);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::{Play, What};

    /// The beat of the last thing in the record that is `such`.
    fn when(fight: &Fight, such: impl Fn(&What) -> bool) -> f64 {
        log(fight).iter().rfind(|e| such(&e.what)).expect("it happens").beat
    }

    #[test]
    fn it_turns_round_and_bumps_into_its_friend() {
        let tapped = |flute: (i8, i8)| {
            let who = [("VIOLA", (2, 3)), ("HARP", (0, 0)), ("TUBA", (3, 3)), ("FLUTE", flute)];
            let mut fight = on_stage(&who);
            play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
            [2, 3].map(|v| losses(&fight, v).iter().map(|l| l.1).sum::<u16>())
        };
        let ([its, friends], [all, none]) = (tapped((4, 4)), tapped((3, 5)));
        assert!(its > 0 && friends > 0, "both heads");
        assert!(all > its && none == 0, "nobody stands there: the case is all for it");
    }

    #[test]
    fn one_that_is_alone_looks_for_it_in_vain() {
        let mut fight = on_stage(&[("VIOLA", (1, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert!(fight.of(0).away && losses(&fight, 1).is_empty());
        let play = turn(&mut fight, 1, &[], Some((Slot::Low, Aim::All)));
        assert_eq!(play, Play::Taken);
        assert_eq!(fight.hp(0), 1000);
        assert!(fight.at(1) != q(&fight, 4, 3), "off to where it saw it last");
        assert_eq!(losses(&fight, 1).len(), 1);
        assert!(!fight.of(0).away && fight.stays.is_empty());
        assert_eq!(fight.apart(0, 1), 1);
        let (its, mine) = (sq(&fight, 1), sq(&fight, 0));
        assert_eq!(mine, (its.0, its.1 - 1), "from right behind");
    }

    #[test]
    fn with_friends_there_it_is_frightened_after_its_own_hit() {
        let who = [("VIOLA", (1, 3)), ("HARP", (3, 4)), ("TUBA", (3, 3)), ("FLUTE", (6, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        let aims = fight.act(2, Slot::Ability).aims(&fight, 2);
        assert!(!aims.contains(&Aim::Foe(0)), "nobody can aim at it");
        turn(&mut fight, 2, &[], Some((Slot::Ability, aims[0])));
        assert_eq!((losses(&fight, 1).len(), losses(&fight, 2).len()), (1, 1));
        let hurt = |v: usize| when(&fight, |w| matches!(w, What::Hurt { who, .. } if *who == v));
        assert!(
            (hurt(2) - hurt(1) - AFTER_A_HIT).abs() < 1e-9,
            "its own hit is seen first"
        );
        assert!(!fight.of(0).away);
    }

    #[test]
    fn whoever_it_scares_off_the_stage_has_played_its_move() {
        // Its kettles come down on somebody, or on nobody: the flute stands on the only square they need for that.
        for (harp, hits) in [((3, 3), 2), ((5, 5), 0)] {
            let who = [
                ("VIOLA", (1, 3)),
                ("HARP", harp),
                ("TIMPANI", (1, 1)),
                ("FLUTE", (4, 4)),
            ];
            let mut fight = on_stage(&who);
            play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
            fight.of_mut(2).hp = 1;
            turn(&mut fight, 2, &[], Some((Slot::Ability, Aim::All)));
            assert!(!fight.alive(2));
            assert_eq!(losses(&fight, 1).len(), hits);
            let comes = when(&fight, |w| matches!(w, What::Plant { .. }));
            let goes = when(&fight, |w| matches!(w, What::Gone { .. }));
            assert!(goes >= comes, "its last kettle comes at {comes} and goes at {goes}");
        }
    }

    #[test]
    fn on_its_own_turn_it_can_not_wait_any_longer() {
        let who = [("VIOLA", (1, 3)), ("HARP", (3, 4)), ("TUBA", (3, 3)), ("FLUTE", (6, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        walks(&mut fight, 3, &[]);
        let done = turn(&mut fight, 0, &[(3, 0)], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!(done, Play::Move(Slot::Ability));
        assert_eq!(losses(&fight, 2).len(), 2, "boo, and a tap on its shoulder");
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn whoever_it_hides_behind_goes_out() {
        let who = [("VIOLA", (1, 3)), ("HARP", (3, 4)), ("TUBA", (3, 3)), ("FLUTE", (6, 0))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        fight.of_mut(2).hp = 1;
        turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Foe(2))));
        assert!(!fight.alive(2));
        assert!(!fight.of(0).away && fight.stays.is_empty());
    }

    #[test]
    fn only_the_viola_has_a_chair() {
        let who = [("VIOLA", (3, 4)), ("HARP", (0, 0)), ("TUBA", (1, 2)), ("FLUTE", (5, 1))];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        for v in [2, 3] {
            assert_eq!(losses(&fight, v).len(), 1);
            assert_eq!(fight.apart(0, v), 1, "all of them round the chair");
        }
        assert_ne!(sq(&fight, 0), (3, 4), "it sits");
    }

    #[test]
    fn the_whole_section_runs_down_the_row() {
        let who = [("VIOLA", (0, 5)), ("HARP", (4, 3)), ("TUBA", (2, 3)), ("FLUTE", (6, 3))];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Dance(2, Dir(0)));
        let lost = |v: usize| losses(&fight, v).iter().map(|l| l.1).sum::<u16>();
        assert!(lost(2) > 2 * lost(3) && lost(3) > 0, "who opens gets the most of it");
        assert_eq!(lost(1), 0);
        // There is no room for a door on its left in this corner.
        let mut fight = on_stage(&[("VIOLA", (2, 2)), ("TUBA", (0, 0))]);
        let aims = fight.act(0, Slot::Low).aims(&fight, 0);
        assert_eq!(aims, [Aim::Dance(1, Dir(4)), Aim::Dance(1, Dir(6))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 1).len(), 1);
    }
}
