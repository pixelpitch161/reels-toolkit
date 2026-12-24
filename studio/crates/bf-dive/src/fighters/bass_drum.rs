//! Bass Drum, the footballer: The most annoying footballer alive: you are the ball, the referee is a mole, and it falls over when nobody touches it.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS DRUM",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Kick drum",
            "Kicks a fighter next to it straight on until something stops it: an edge, a wall or somebody. There it bounces off and rolls all the way back to its boot. An enemy it bounces off is hurt too.",
        ),
        Move::new(
            "FOUL PLAY",
            "Falls over though nobody touched it. A mole with a whistle comes up beside an enemy, anywhere, and gives it a yellow card. If that enemy hits anybody on its next turn, the mole comes back with the red one.",
        ),
        Move::new(
            "DRUM HEAD",
            "Chips a fighter next to it up and heads it straight at the viewer: splat, on the inside of the phone. It slides down the glass and drops onto the front row of the stage, on whoever stands there.",
        ),
        Move::new(
            "SUDDEN DEATH",
            "Penalty! A goal rises at one end of the stage. One enemy, from anywhere, is put on the spot in the middle: it is the ball. Another one, if there is one, keeps goal. One shot, both in the net.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(at_its_feet, kick_drum),
        Act::Foe(anybody, foul_play),
        Act::Own(headers, drum_head),
        Act::Own(penalties, sudden_death),
    ])
    .walk(Slot::Low, Walk::STILL)
    // (it falls over two beats early, and chips somebody up a beat early)
    .lead(|slot, _| match slot {
        Slot::Lv2 => 2.0,
        Slot::Lv3 => 1.0,
        _ => 0.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The yellow card of FOUL PLAY: on whom it sticks, and whether that one has hit somebody since.
    Card { on: u8, hit: bool },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        let Own::Card { on, .. } = *self;
        Some(on.into())
    }

    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        let Own::Card { on, hit } = *self;
        if !hit && blow.me == usize::from(on) && blow.from == Cause::Hit {
            fight.becomes(it, Own::Card { on, hit: true });
        }
    }

    /// The turn of the one with the card is over: it falls off, or the mole comes back.
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Card { on, hit } = *self;
        if usize::from(on) != who {
            return;
        }
        if !hit || fight.of(who).away {
            fight.end(it);
            return;
        }
        let wait = fight.still_moves(who).max(fight.still_hit(who)).max(1.0);
        fight.later(wait, |fight| {
            fight.does(it, say("red").on(who).at(molehill(fight, who)));
            fight.bites(it, who, 1.0);
            fight.end(it);
        });
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        let Own::Card { hit, .. } = *self;
        if hit { 1.0 } else { 0.55 }
    }
}

/// The middle of the stage, in columns and rows.
fn middle(fight: &Fight) -> (f64, f64) {
    let map = &fight.field.stage.map;
    (f64::from(map.w() - 1) / 2.0, f64::from(map.h() - 1) / 2.0)
}

fn at_its_feet(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 1).only(|v| !fight.of(v).dug)
}

// ---- Kick drum

/// Tells of the `kick` (whom, from where, to where) and of the `bonk` half a beat later, where it bounces off: n is 0 at an
/// edge, 1 at something that stands there and 2 at somebody, whom it names then.
fn kick_drum(fight: &mut Fight, me: usize, foe: usize) {
    let (home, dir) = (fight.at(foe), fight.toward(me, foe));
    let (mut end, mut wall, mut head) = (home, 0.0, None);
    while let Some(next) = fight.step(end, dir) {
        head = fight.who(next).filter(|&v| v != foe);
        if head.is_some() || fight.shut_to(next, foe) {
            wall = if head.is_some() { 2.0 } else { 1.0 };
            break;
        }
        end = next;
    }
    fight.tell(me, say("kick").on(foe).at(home).at(end).n(f64::from(dir.0)));
    fight.hit(me, foe, 0.6);
    if !fight.alive(foe) || fight.at(foe) != home {
        return;
    }
    fight.send(foe, end, Way::flies(0.5, 0.35));
    fight.later(0.5, |fight| {
        fight.tell(me, say("bonk").whom(head.into_iter().collect()).at(end).n(wall));
        fight.hit(me, foe, 0.4);
        if let Some(v) = head.filter(|&v| fight.against(me, v)) {
            fight.hit(me, v, 0.5);
        }
        if fight.at(foe) == end {
            fight.send(foe, home, Way::slides(0.5));
        }
    });
}

// ---- FOUL PLAY

fn anybody(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

/// Where the mole comes up beside `v`: rather left or right of it than in front of it, and never behind it or behind somebody
/// else if it can, where nobody would see it; and on the side where there is more room.
fn molehill(fight: &Fight, v: usize) -> At {
    let on = fight.at(v);
    let (at, middle) = (fight.field.sq(on), middle(fight).0);
    let seen = |q: At| {
        let hides = fight
            .step(q, Dir(2))
            .is_some_and(|before| fight.who(before).is_some_and(|w| w != v));
        let q = fight.field.sq(q);
        let row = [0.0, 3.0, 2.0][usize::from((q.r - at.r + 1) as u8)];
        row - 0.1 * (f64::from(q.c) - middle).abs() - if hides { 1.5 } else { 0.0 }
    };
    best_of(fight.spots(on, 1), seen).unwrap_or(on)
}

/// It lies there from two beats before the big one on. The `card` names whom it is for, and where the mole comes up; and see
/// [`Own::Card`].
fn foul_play(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassDrum(Own::Card { .. })));
    let hill = molehill(fight, foe);
    fight.hit(me, foe, 0.7);
    if fight.alive(foe) {
        let card = Own::Card {
            on: foe as u8,
            hit: false,
        };
        fight.comes_to_stay(me, card, Span::Open, say("card").on(foe).at(hill));
    } else {
        fight.tell(me, say("card").on(foe).at(hill));
    }
}

// ---- DRUM HEAD

/// The squares of the row at one end of the stage: the one in front, or the one at the back.
fn end_row(fight: &Fight, front: bool) -> Vec<At> {
    let row = |q: &At| i16::from(fight.field.sq(*q).r) * if front { 1 } else { -1 };
    let all = 0..fight.field.stage.n();
    let end = all.clone().map(|q| row(&q)).max();
    all.filter(|q| Some(row(q)) == end).collect()
}

/// Whom it can head at the glass, and where that one comes down: on every enemy in the front row, or straight below its place.
fn headers(fight: &Fight, me: usize) -> Vec<Aim> {
    let front = end_row(fight, true);
    let mut aims = Vec::new();
    for foe in at_its_feet(fight, me) {
        let below = |q: At| -(f64::from(fight.field.sq(q).c - fight.field.sq(fight.at(foe)).c)).abs();
        let under = front.iter().filter(|&&q| falls_on(fight, me, foe, q).is_some());
        aims.extend(under.map(|&q| Aim::At(foe, q)));
        let free = front.iter().filter(|&&q| fight.free(q) || fight.at(foe) == q);
        let q = best_of(free.copied(), below).or_else(|| best_of(front.iter().copied(), below));
        aims.extend(q.map(|q| Aim::At(foe, q)));
        aims.dedup();
    }
    aims
}

/// The enemy that `foe` lands on when it drops onto `q`.
fn falls_on(fight: &Fight, me: usize, foe: usize, q: At) -> Option<usize> {
    let hurt = |&v: &usize| v != foe && fight.against(me, v) && !fight.of(v).dug;
    fight.who(q).filter(hurt)
}

/// Tells of the `chip` a beat early (whom, from where), of the `splat` on the glass, and of the `drop` onto the front row (whom,
/// on which square, and on whom if somebody is hurt there).
fn drum_head(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, q) = aim else { return };
    let from = fight.at(foe);
    fight.later(-1.0, |fight| fight.tell(me, say("chip").on(foe).at(from)));
    fight.tell(me, say("splat").on(foe));
    fight.hit(me, foe, 1.3);
    if !fight.alive(foe) {
        return;
    }
    let under = falls_on(fight, me, foe, q);
    fight.later(0.95, |fight| fight.send(foe, q, Way::flies(0.35, 0.0)));
    fight.later(1.3, |fight| {
        let drop = say("drop").on(foe).at(fight.at(foe)).at(q);
        fight.tell(me, under.map_or(drop, |v| drop.on(v)));
        if let Some(v) = under {
            fight.hit(me, v, 0.8);
        }
        fight.hit(me, foe, 0.5);
    });
}

// ---- SUDDEN DEATH

/// Who is the ball, and who keeps goal, if there are two of them.
fn penalties(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.foes(me).only(|v| !fight.of(v).dug);
    if foes.len() < 2 {
        return foes.into_iter().map(Aim::Foe).collect();
    }
    let keepers = |ball| foes.only(|v| v != ball).into_iter().map(move |v| Aim::Pair(ball, v));
    foes.into_iter().flat_map(keepers).collect()
}

/// How far `q` is from the middle of the stage.
fn off_middle(fight: &Fight, q: At) -> f64 {
    let (q, to) = (fight.field.sq(q), middle(fight));
    (f64::from(q.c) - to.0).abs() + (f64::from(q.r) - to.1).abs()
}

/// The square in front of the goal that somebody falls onto.
fn out_of_the_net(fight: &Fight, goal: At) -> Option<At> {
    let row = |q: At| fight.field.sq(q).r;
    let before = fight.spots(goal, 1).into_iter().filter(|&q| row(q) > row(goal));
    best_of(before, |q| -off_middle(fight, q))
}

/// Tells of the `pitch` four beats early (the square the goal stands on, the spot, and who is the ball and who keeps goal), and
/// of the `shot`. Everybody is in place two beats before it, and in the net a quarter of a beat after it; then the net drops
/// them in front of the goal.
fn sudden_death(fight: &mut Fight, me: usize, aim: Aim) {
    let (ball, keeper) = match aim {
        Aim::Foe(ball) => (ball, None),
        Aim::Pair(ball, keeper) => (ball, Some(keeper)),
        _ => return,
    };
    let they = |v: usize| v == ball || Some(v) == keeper;
    let room = |q: &At| fight.free(*q) || fight.who(*q).is_some_and(they) && !fight.shut(*q);
    let goals: Vec<At> = end_row(fight, false).into_iter().filter(room).collect();
    let goal = best_of(goals, |q| -off_middle(fight, q)).unwrap_or(0);
    let spots = (0..fight.field.stage.n()).filter(|q| *q != goal && room(q));
    // (of two as near to the middle the one that gives the shot more way)
    let far =
        |q: At| -off_middle(fight, q) + 0.5 * f64::from(fight.field.sq(q).r) / f64::from(fight.field.stage.map.h());
    let Some(spot) = best_of(spots, far) else {
        return;
    };
    let whom = |say: Say| keeper.map_or(say.on(ball), |v| say.on(ball).on(v));
    fight.later(-4.0, |fight| fight.tell(me, whom(say("pitch").at(goal).at(spot))));
    let mut go = vec![(ball, spot, Way::flies(0.4, 1.6))];
    go.extend(keeper.map(|v| (v, goal, Way::flies(0.4, 1.2))));
    fight.later(-2.4, |fight| fight.send_all(&go));
    fight.tell(me, whom(say("shot").at(goal).at(spot)));
    // (into the goal, beside who stands in it, and then out in front of it)
    fight.send(ball, goal, Way::flies(0.25, 0.3));
    fight.hit(me, ball, if keeper.is_some() { 2.0 } else { 2.5 });
    if let Some(v) = keeper {
        fight.later(0.25, |fight| {
            fight.hit(me, v, 1.3);
        });
    }
    fight.later(0.95, |fight| {
        for v in std::iter::once(ball).chain(keeper) {
            if let Some(q) = out_of_the_net(fight, goal).filter(|_| fight.alive(v)) {
                fight.send(v, q, Way::flies(0.35, 0.0));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_kicks_somebody_against_somebody_and_gets_it_back() {
        let who = [
            ("BASS DRUM", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (2, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((2, 3), (5, 3)), "back at its boot");
        let bonk = log(&fight).iter().find_map(|e| match &e.what {
            What::Does { name, sq, n, .. } if name == "bonk" => Some((sq[0], *n)),
            _ => None,
        });
        assert_eq!(bonk, Some((crate::stage::Sq::new(4, 3), 2.0)));
    }

    #[test]
    fn a_kick_against_a_friend_hurts_only_the_ball() {
        let who = [
            ("BASS DRUM", (1, 3)),
            ("FLUTE", (3, 3)),
            ("TUBA", (2, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 1).len(), losses(&fight, 2).len()), (0, 2));
    }

    #[test]
    fn who_hits_with_the_yellow_card_gets_the_red_one() {
        let who = [("BASS DRUM", (0, 0)), ("TUBA", (1, 0))];
        let mut good = on_stage(&who);
        play(&mut good, 0, Slot::Lv2);
        assert_eq!((losses(&good, 1).len(), good.stays.len()), (1, 1));
        walks(&mut good, 1, &[]);
        assert_eq!((losses(&good, 1).len(), good.stays.len()), (1, 0), "it has been good");
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv2);
        let aim = fight.act(1, Slot::Ability).aims(&fight, 1)[0];
        turn(&mut fight, 1, &[], Some((Slot::Ability, aim)));
        let took = losses(&fight, 1);
        assert_eq!((took.len(), fight.stays.len()), (2, 0));
        assert!(took[1].1 > took[0].1, "the red one costs more");
    }

    #[test]
    fn off_the_glass_it_drops_onto_the_front_row() {
        let who = [
            ("BASS DRUM", (1, 1)),
            ("FLUTE", (0, 0)),
            ("TUBA", (2, 1)),
            ("HARP", (5, 6)),
        ];
        let mut fight = on_stage(&who);
        let on = q(&fight, 5, 6);
        play_at(&mut fight, 0, Slot::Lv3, Aim::At(2, on));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert_eq!(sq(&fight, 2).1.max(5), sq(&fight, 2).1, "beside the one it fell on");
        let mut fight = on_stage(&who);
        let below = q(&fight, 2, 6);
        play_at(&mut fight, 0, Slot::Lv3, Aim::At(2, below));
        assert_eq!((sq(&fight, 2), losses(&fight, 3).len()), ((2, 6), 0));
    }

    #[test]
    fn one_shot_and_both_are_in_the_net() {
        let who = [
            ("BASS DRUM", (0, 6)),
            ("FLUTE", (6, 6)),
            ("TUBA", (0, 0)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Pair(2, 3));
        let share = |fight: &Fight, v| {
            let took = losses(fight, v);
            assert_eq!(took.len(), 1);
            f64::from(took[0].1) / fight.field.average / fight.field.strength[0]
        };
        let ball = share(&fight, 2);
        assert!(ball > share(&fight, 3));
        assert_eq!((sq(&fight, 2).1, sq(&fight, 3).1), (1, 1), "in front of the goal");
        let mut fight = on_stage(&[("BASS DRUM", (0, 6)), ("TUBA", (0, 0))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        assert!(share(&fight, 1) > ball, "all of it, when it is alone");
    }
}
