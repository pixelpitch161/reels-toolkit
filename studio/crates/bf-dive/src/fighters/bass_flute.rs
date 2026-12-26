//! Bass Flute, the gentleman with the umbrella: perfect manners, terrible weather, always for you and never for him.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS FLUTE",
    size: Size::Light,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pop-up",
            "Politely pokes its closed umbrella into an enemy up to 2 squares away and opens it inside. For a moment that ball is a tent, 3 squares wide with eight points, and every other enemy beside it gets poked.",
        ),
        Move::new(
            "JUST YOU",
            "A small black cloud follows an enemy up to 5 squares away and rains into its glass ball. After four turns, no matter whose, the ball is full and tips over: a hard hit, and the flood hits enemies beside it.",
        ),
        Move::new(
            "TAXI!",
            "Hails a taxi, which races down a row up to 3 squares away. Every enemy in it jumps aside just in time. Then the taxi hits a puddle, and the wave gets every enemy in the rows beside it. The Bass Flute stays dry.",
        ),
        Move::new(
            "CATS AND DOGS",
            "It rains a cat and a dog. The cat clings to an enemy's head, anywhere. The dog races after it and bowls over that enemy and any other in its way. But the cat is already on the next head. Four chases in a row.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(within_two, pop_up),
    Act::Foe(within_five, just_you),
    Act::Square(rows, taxi),
    Act::Foe(anybody, cats_and_dogs),
]);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The cloud of JUST YOU over somebody's head.
    Cloud {
        /// Over whom.
        on: u8,
        /// How many turns it has rained by now.
        turns: u8,
    },
    /// The boards where the wave of TAXI! came down are wet: that is only to be seen.
    Wet,
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Cloud { on, .. } => Some(on.into()),
            Own::Wet => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, _: usize) {
        if let Own::Cloud { on, turns } = *self {
            fight.becomes(it, Own::Cloud { on, turns: turns + 1 });
        }
    }

    /// The water rises with a `glug` on beat 2 of every turn (n: how full it is). In the fourth one the ball `wobbles` on
    /// beat 1 instead and tips over on beat 2.
    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        let Own::Cloud { on, turns } = *self else { return };
        let on = usize::from(on);
        // (nothing happens to somebody who is off the stage: it waits)
        if fight.of(on).away {
            return;
        }
        match (beat, turns) {
            (1, FULL..) => fight.does(it, say("wobbles").on(on)),
            (2, FULL..) => tips_over(fight, it, on),
            (2, n) => fight.does(it, say("glug").on(on).n(f64::from(n) / f64::from(FULL))),
            _ => {}
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            // (it always comes to that, unless one of the two goes out before; who is beside it may have gone by then)
            Own::Cloud { on, turns } => {
                0.85 + 0.04 * f64::from(turns) + 0.12 * beside(fight, it.by, on.into()).len() as f64
            }
            Own::Wet => 0.0,
        }
    }
}

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.near(me, FAR)
}

/// What each of `n` enemies gets of a move that takes them all.
fn part(n: usize) -> f64 {
    [1.0, 0.65, 0.5, 0.4][n.clamp(1, 4) - 1]
}

// ---- Pop-up

fn within_two(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 2)
}

/// Tells whose ball it `opens` in, and whom that one pokes.
fn pop_up(fight: &mut Fight, me: usize, foe: usize) {
    let poked = beside(fight, me, foe);
    fight.tell(me, say("opens").on(foe).at(fight.at(foe)));
    if !poked.is_empty() {
        fight.tell(me, say("pokes").whom(poked));
    }
    fight.hit(me, foe, 1.0);
    for v in poked {
        fight.hit(me, v, 0.4);
    }
}

/// The other enemies of `me` right beside `foe`.
fn beside(fight: &Fight, me: usize, foe: usize) -> Heads {
    fight.foes(me).only(|v| v != foe && fight.apart(v, foe) <= 1)
}

// ---- JUST YOU

/// After so many turns the ball is full.
const FULL: u8 = 4;

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// The first drops come with the big beat. There is only one cloud: an old one goes.
fn just_you(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassFlute(Own::Cloud { .. })));
    fight.hit(me, foe, 0.5);
    let cloud = Own::Cloud {
        on: foe as u8,
        turns: 0,
    };
    fight.comes_to_stay(me, cloud, Span::Open, say("cloud").on(foe).at(fight.at(foe)));
}

/// The full ball `splashes` (whom the flood gets).
fn tips_over(fight: &mut Fight, it: It, on: usize) {
    let wet = beside(fight, it.by, on);
    fight.does(it, say("splashes").on(on).at(fight.at(on)));
    if !wet.is_empty() {
        fight.does(it, say("floods").whom(wet));
    }
    fight.bites(it, on, 1.0);
    for v in wet {
        fight.bites(it, v, 0.4);
    }
    fight.end(it);
}

// ---- TAXI!

/// When the taxi comes in at the right edge, and when its wheels are in the puddle: there it stands until the big beat.
const COMES: f64 = -2.5;
const PUDDLE: f64 = -0.5;
/// How long somebody is in the air who jumps out of its way.
const JUMP: Way = Way::flies(0.5, 0.45).landing();

/// The last squares of the rows up to 3 away in which it gets somebody wet.
fn rows(fight: &Fight, me: usize) -> Vec<At> {
    let (stage, mine) = (&fight.field.stage, fight.field.sq(fight.at(me)).r);
    let row = |r: i8| (0..stage.n()).filter(move |&q| stage.sq[q].r == r);
    let some = |r: i8| {
        let near = |v: usize| fight.body(v).into_iter().any(|q| (stage.sq[q].r - r).abs() <= 1);
        fight.foes(me).into_iter().any(near)
    };
    let rows = (mine - 3..=mine + 3).filter(|&r| some(r));
    rows.filter_map(|r| row(r).max_by_key(|&q| stage.sq[q].c)).collect()
}

/// Tells of the `taxi` in its row (n: the column of the puddle), of everybody who `jumps` (from where to where), and of whom
/// the wave gets.
fn taxi(fight: &mut Fight, me: usize, last: At) {
    let sq = |fight: &Fight, q: At| fight.field.sq(q);
    let r = sq(fight, last).r;
    let row: Squares = (0..fight.field.stage.n()).filter(|&q| sq(fight, q).r == r).collect();
    let both: Squares = (0..fight.field.stage.n())
        .filter(|&q| (sq(fight, q).r - r).abs() == 1)
        .collect();
    // (from the right, as it comes)
    let column = |fight: &Fight, v: usize| sq(fight, fight.at(v)).c;
    let jump = fight.foes_on(me, row).sorted_by(|v| -column(fight, v));
    let stand = fight.foes_on(me, both).only(|v| !jump.has(v));
    let left = jump
        .into_iter()
        .chain(stand)
        .map(|v| column(fight, v))
        .min()
        .unwrap_or(0);
    let puddle = (left - i8::from(!jump.is_empty())).max(0);
    let edge = f64::from(fight.field.stage.map.w()) + 0.8;
    fight.tell(me, say("taxi").all(row).n(f64::from(puddle)));
    for v in jump {
        let from = fight.at(v);
        // (just before its bumper is there)
        let way = (edge - f64::from(column(fight, v)) - 1.5) / (edge - f64::from(puddle));
        let lands = (4.0 * (COMES + (PUDDLE - COMES) * way)).floor() / 4.0;
        let to = aside(fight, v, both);
        fight.later(lands.max(COMES), |fight| {
            fight.tell(me, say("jumps").on(v).at(from).at(to.unwrap_or(from)));
            if let Some(to) = to {
                fight.send(v, to, JUMP);
            }
        });
    }
    let wet = jump
        .into_iter()
        .chain(stand)
        .filter(|&v| fight.alive(v))
        .collect::<Heads>();
    fight.tell(me, say("wave").whom(wet));
    for v in wet {
        let share = if jump.has(v) { 1.8 } else { 1.0 };
        fight.hit(me, v, share * part(wet.len()));
    }
    fight.comes_to_stay(me, Own::Wet, Span::Rounds(1), say("wet").all(both).all(row));
}

/// Where `v` jumps to: the free square beside its own in one of the rows `both` sides of the taxi, or the nearest there is. Not onto
/// one that whose turn it is has just walked over, if there is another one.
fn aside(fight: &Fight, v: usize, both: Squares) -> Option<At> {
    let from = fight.at(v);
    let free = fight.spots(from, FAR);
    let walked = |q: At| fight.now.path.has(q) || usize::from(fight.now.start) == q;
    let next = free.both(both);
    let some = if next.none() { free } else { next };
    best_of(some, |q| {
        let mind = if walked(q) { 1.5 } else { 0.0 };
        -fight.straight(q, from) - mind
    })
}

// ---- CATS AND DOGS

/// When the cat comes down, when the dog does, and when it runs into the first head; then once every beat.
const CAT: f64 = -3.0;
const DOG: f64 = -2.5;
const CRASHES: f64 = -2.0;

/// Tells of the `cat` (on whose head), of the `dog` (where it lands), and of every crash (n: which one): on whose head the cat is, from
/// where the dog comes and where it runs to, and then of all it bowls over on its way. At the end they sit under the `umbrella`.
fn cats_and_dogs(fight: &mut Fight, me: usize, first: usize) {
    let at = fight.at(first);
    let lands = where_the_dog_lands(fight, at);
    fight.later(CAT, |fight| fight.tell(me, say("cat").on(first).at(at)));
    fight.later(DOG, |fight| fight.tell(me, say("dog").at(lands.unwrap_or(at))));
    let (mut on, mut from) = (first, lands.unwrap_or(at));
    let mut had = [0_u8; HEADS];
    for i in 0..4_u8 {
        let to = fight.at(on);
        had[on] += 1;
        let crash = CRASHES + f64::from(i);
        let way = in_the_way(fight, me, (from, to), on);
        fight.later(crash, |fight| {
            fight.tell(me, say("crash").on(on).at(from).at(to).n(f64::from(i)));
            fight.hit(me, on, 0.65);
        });
        for v in way {
            fight.later(crash - 0.25, |fight| {
                fight.tell(me, say("bowls").on(v).at(fight.at(v)).n(f64::from(i)));
                fight.hit(me, v, 0.35);
            });
        }
        // the cat goes to one that had it least, the nearest of them; or up and down again
        let next = fight.foes(me).only(|v| v != on);
        let next = best_of(next, |v| -10.0 * f64::from(had[v]) - fight.straight(to, fight.at(v)));
        from = to;
        match next.or(Some(on)).filter(|&v| fight.alive(v)) {
            Some(v) => on = v,
            None => break,
        }
    }
    let mine = fight.at(me);
    let dry = fight.spots(mine, 1).into_iter();
    // (beside it, where everybody sees them; before it rather than behind it)
    let dry = best_of(dry, |q| {
        let (q, me) = (fight.field.sq(q), fight.field.sq(mine));
        let before = f64::from(q.r - me.r);
        -f64::from((q.c - me.c).abs()) * 0.1 - if before < 0.0 { 2.0 } else { before }
    });
    fight.tell(me, say("umbrella").all(dry));
}

/// A free square two or three away from `at`, best in its row: the dog has to see the cat.
fn where_the_dog_lands(fight: &Fight, at: At) -> Option<At> {
    let row = |q: At| fight.field.sq(q).r;
    let walked = |q: At| fight.now.path.has(q) || usize::from(fight.now.start) == q;
    best_of(fight.spots(at, 3), |q| {
        let off = f64::from((row(q) - row(at)).unsigned_abs());
        let far = f64::from(fight.dist(q, at));
        -off - 2.0 * (far - 2.2).abs() - if walked(q) { 3.0 } else { 0.0 }
    })
}

/// The other enemies of `me` whom the dog runs over on its way from the first square to the second, where `on` has the cat.
fn in_the_way(fight: &Fight, me: usize, (from, to): (At, At), on: usize) -> Heads {
    let place = |q: At| {
        let s = fight.field.sq(q);
        (f64::from(s.c), f64::from(s.r))
    };
    let (p, q) = (place(from), place(to));
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let long = dx * dx + dy * dy;
    let is_in_it = |v: usize| {
        let c = place(fight.at(v));
        let u = ((c.0 - p.0) * dx + (c.1 - p.1) * dy) / long.max(1.0);
        let off = ((c.0 - p.0) * dy - (c.1 - p.1) * dx).abs() / long.max(1.0).sqrt();
        v != on && u > 0.05 && u < 0.95 && off < 0.6
    };
    fight.foes(me).only(is_in_it)
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What `v` lost so far, in average hits of `me`.
    fn lost(fight: &Fight, me: usize, v: usize) -> f64 {
        let all: u16 = losses(fight, v).iter().map(|l| l.1).sum();
        f64::from(all) / (fight.field.average * fight.field.strength[me])
    }

    fn is_about(is: f64, share: f64) {
        assert!((is - share).abs() <= 0.09 * share, "{is} is not {share}");
    }

    #[test]
    fn it_opens_in_one_and_pokes_the_others_beside() {
        let who = [
            ("BASS FLUTE", (0, 3)),
            ("OBOE", (2, 2)),
            ("TUBA", (2, 3)),
            ("HARP", (3, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        is_about(lost(&fight, 0, 2), 1.0);
        is_about(lost(&fight, 0, 3), 0.4);
        assert!(losses(&fight, 1).is_empty(), "never its own side");
    }

    #[test]
    fn the_ball_is_full_after_four_turns() {
        let who = [
            ("BASS FLUTE", (0, 0)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        is_about(lost(&fight, 0, 2), 0.5);
        // (it goes along with it, and whose turns they are is all the same)
        walks(&mut fight, 2, &[(5, 4)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(6, 5)]);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        walks(&mut fight, 0, &[]);
        is_about(lost(&fight, 0, 2), 1.5);
        is_about(lost(&fight, 0, 3), 0.4);
        assert!(fight.stays.is_empty());
        let drops = log(&fight)
            .iter()
            .filter(|e| matches!(&e.what, What::Does { name, .. } if name == "glug"));
        assert_eq!(drops.count(), 3);
    }

    #[test]
    fn a_missed_turn_counts_too() {
        let mut fight = on_stage(&[("BASS FLUTE", (0, 0)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        for _ in 0..3 {
            walks(&mut fight, 1, &[]);
        }
        fight.of_mut(1).freeze = true;
        walks(&mut fight, 1, &[]);
        assert_eq!(losses(&fight, 1).len(), 1);
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (2, 0));
    }

    #[test]
    fn who_jumps_out_of_the_taxis_way_is_wet_all_the_more() {
        let who = [
            ("BASS FLUTE", (0, 0)),
            ("OBOE", (2, 4)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        let row = q(&fight, 6, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(row));
        assert_eq!(
            sq(&fight, 2).1,
            4 - 2 * i8::from(sq(&fight, 2).1 == 2),
            "aside, into a row beside it"
        );
        is_about(lost(&fight, 0, 2), 1.8);
        assert!(losses(&fight, 3).is_empty() && losses(&fight, 1).is_empty());
        // One who stands in a row beside it already isn't as wet, and two of them share the wave.
        let who = [
            ("BASS FLUTE", (0, 0)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (1, 2)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(row));
        is_about(lost(&fight, 0, 2), 1.8 * 0.65);
        is_about(lost(&fight, 0, 3), 0.65);
        // In the last row there is only one beside it.
        let mut fight = on_stage(&[("BASS FLUTE", (3, 4)), ("TUBA", (3, 6))]);
        let row = q(&fight, 6, 6);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Square(row));
        assert_eq!(sq(&fight, 1).1, 5);
        is_about(lost(&fight, 0, 1), 1.8);
    }

    #[test]
    fn the_dog_runs_after_the_cat_four_times() {
        let mut fight = on_stage(&[("BASS FLUTE", (0, 0)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        assert_eq!(losses(&fight, 1).len(), 4, "up and down on the same head");
        is_about(lost(&fight, 0, 1), 2.6);
        // From head to head, and over one who stands in between.
        let who = [
            ("BASS FLUTE", (0, 0)),
            ("OBOE", (0, 1)),
            ("FLUTE", (6, 0)),
            ("TUBA", (3, 5)),
            ("HARP", (2, 5)),
            ("VIOLA", (6, 5)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(3));
        let hits = [3, 4, 5].map(|v| losses(&fight, v).len());
        assert_eq!(hits, [3, 2, 1], "over 4 to 3, 4, over 3 to 5, and back to 3");
        assert!(losses(&fight, 1).is_empty());
    }
}
