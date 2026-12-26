//! Bass Oboe, old Father Time: slow, kind, a hundred years old, and time is always on its side.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS OBOE",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Closing time",
            "It stands in the middle of a clock, whose two hands are 2 squares long. Beat by beat they close from both sides and sweep up every enemy they meet. On the big beat they clap shut, with all of them in between.",
        ),
        Move::new(
            "STEP ON IT",
            "An enemy up to 4 squares away grows a long white beard, and the Bass Oboe steps on it: down it goes. For two rounds it trails behind. Whoever steps on it yanks it down again, until the third time: then it comes off.",
        ),
        Move::new(
            "HAPPY RETURNS",
            "It is the birthday of an enemy up to 5 squares away: a cake in the face. And because time flies, it is its birthday again on each of its next two turns: one candle more, and the cake comes from another side.",
        ),
        Move::new(
            "THE LAST GRAIN",
            "Puts an enemy, from anywhere, into a giant hourglass. It squeezes through the neck, drops onto the nearest one of its side, gets up and turns to go. The music stops. One last grain of sand falls: it weighs a ton.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::All(somebody_to_sweep, closing_time),
    Act::Foe(within_four, step_on_it),
    Act::Foe(within_five, happy_returns),
    Act::Foe(anyone, the_last_grain),
])
// (the clock ticks from beat 2 on, and it stands in the middle of it by then)
.lead(|slot, _| if slot == Slot::Ability { TICKS } else { 0.0 })
// (the glass comes on the first beat)
.walk(Slot::Low, Walk::STILL);

/// The beard of STEP ON IT.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beard {
    /// Whose it is.
    on: u8,
    /// The squares it lies on, from the one next to its owner on.
    lies: Row,
    /// How often somebody can still step on it.
    left: u8,
    /// The turn in which somebody stepped on it last.
    last: u16,
    /// How many turns the Bass Oboe still has while it is on.
    turns: u8,
}

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The long white beard of an enemy.
    Beard(Beard),
    /// HAPPY RETURNS: whose birthday it is, and how many cakes it has had.
    Hat { on: u8, had: u8 },
}

impl Lasts for Own {
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        // (a turn it misses takes no time: the cake waits for the next one)
        if let Own::Hat { on, had } = *self
            && usize::from(on) == who
            && !fight.of(who).freeze
        {
            one_more_cake(fight, it, who, had);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Beard(beard) = *self
            && who == it.by
            && it.born != fight.now.sn
        {
            if beard.turns > 1 {
                let turns = beard.turns - 1;
                fight.becomes(it, Own::Beard(Beard { turns, ..beard }));
            } else {
                fight.end(it);
            }
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        if let Own::Beard(beard) = *self {
            beard.is_met(fight, it, who, from, to, how);
        }
    }

    fn on(&self) -> Option<usize> {
        let (Own::Beard(Beard { on, .. }) | Own::Hat { on, .. }) = *self;
        Some(on.into())
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Beard(beard) = *self else { return None };
        let lies: Row = beard.lies.into_iter().map(to).collect();
        let same = lies.into_iter().eq(beard.lies);
        (!same).then(|| Own::Beard(Beard { lies, ..beard }).into())
    }

    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let Own::Beard(beard) = *self else { return };
        if beard.last == fight.now.sn {
            return;
        }
        let yank = YANK * fight.field.average * fight.field.strength[it.by];
        // (its own side minds it only half as much, or nobody would ever step on it)
        let cost = if fight.against(it.by, who) { 0.5 * yank } else { -yank };
        beard.lies.into_iter().for_each(|q| floor.cost[q] += cost);
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Beard(beard) => 0.15 * f64::from(beard.left) * f64::from(beard.turns),
            Own::Hat { had: 1, .. } => 0.95,
            Own::Hat { .. } => 0.5,
        }
    }
}

fn anyone(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// How much of a load each of `n` gets who share it.
fn load(n: usize) -> f64 {
    [1.0, 1.0, 0.65, 0.5, 0.4][n.min(4)]
}

// ---- Closing time

/// How many beats before the big one its hands start.
const TICKS: f64 = 2.0;

/// Where the hands of a clock round `mid` lead whoever they meet, by where that is: columns to the side of the hand, and rows up from
/// the middle. Of the squares the first one with a floor. At twelve they are through.
fn next_on_dial(aside: i8, up: i8) -> &'static [(i8, i8)] {
    match (aside, up) {
        (2, 0) => &[(2, 1), (1, 1)],
        (2, 1) => &[(1, 2), (1, 1)],
        (1, 2) => &[(0, 2), (0, 1)],
        (1, 0) => &[(1, 1)],
        (1, 1) => &[(0, 1)],
        _ => &[],
    }
}

/// Every enemy on the clock round `me`, and the square to which its hands sweep it: the upper half of the dial, as far as the hands
/// reach. Those nearest to twelve come first.
fn swept(fight: &Fight, me: usize) -> Vec<(usize, At)> {
    let stage = &fight.field.stage;
    let mid = fight.field.sq(fight.at(me));
    let mut all = Vec::new();
    for v in fight.foes(me) {
        let on = fight.field.sq(fight.at(v));
        let (mut aside, mut up) = (on.c - mid.c, mid.r - on.r);
        let side = if aside < 0 { -1 } else { 1 };
        aside = aside.abs();
        if up < 0 || aside > 2 || up > 2 || (aside, up) == (2, 2) {
            continue;
        }
        let ahead = 3 * aside - up;
        let mut q = fight.at(v);
        // (a gap or a wall on its way stops it)
        loop {
            let next = next_on_dial(aside, up).iter().find_map(|&(a, u)| {
                let t = stage.find(crate::stage::Sq::new(mid.c + side * a, mid.r - u))?;
                let there = fight.step(q, stage.dir_to(q, t)) == Some(t) && !fight.shut_to(t, v);
                there.then_some((t, a, u))
            });
            let Some(next) = next else { break };
            (q, aside, up) = next;
        }
        all.push((ahead, v, q));
    }
    all.sort_by_key(|&(ahead, v, _)| (ahead, v));
    all.into_iter().map(|(_, v, q)| (v, q)).collect()
}

/// Whether there is a square at twelve, and an enemy that the hands meet.
fn somebody_to_sweep(fight: &Fight, me: usize) -> bool {
    fight.step(fight.at(me), Dir(6)).is_some() && !swept(fight, me).is_empty()
}

/// Tells of the `clock`: whom the hands sweep up, and from where; the big beat claps them shut.
fn closing_time(fight: &mut Fight, me: usize) {
    let swept = swept(fight, me);
    let some: Heads = swept.iter().map(|s| s.0).collect();
    fight.later(-3.0, |fight| {
        let from: Vec<At> = some.into_iter().map(|v| fight.at(v)).collect();
        fight.tell(me, say("clock").all(from).whom(some));
    });
    fight.later(-TICKS, |fight| {
        let way = Way::slides(TICKS);
        let all: Vec<(usize, At, Way)> = swept.iter().map(|&(v, q)| (v, q, way)).collect();
        fight.send_all(&all);
    });
    for v in some {
        fight.hit(me, v, load(some.len()));
    }
}

// ---- STEP ON IT

/// What it costs to fall over a beard, now and later.
const FALL: f64 = 0.7;
const YANK: f64 = 0.4;
/// How many squares it trails behind at most, and for how many turns of the Bass Oboe.
const LONG: usize = 5;
const TURNS: u8 = 2;
/// How long somebody flies back along it, beats.
const FLOP: f64 = 0.5;

/// The squares in a line from `from` to `to`, without the first one.
fn line(fight: &Fight, from: At, to: At) -> Row {
    let stage = &fight.field.stage;
    let mut row = Row::new();
    let mut q = from;
    while q != to && row.len() < 11 {
        // (over a gap in one go)
        let next = stage.step(q, stage.dir_to(q, to));
        q = next.filter(|&t| stage.dist(t, to) < stage.dist(q, to)).unwrap_or(to);
        row.push(q);
    }
    row
}

/// The `beard` grows over the floor to the one who steps on it.
fn step_on_it(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassOboe(Own::Beard(_))));
    let lies = line(fight, fight.at(foe), fight.at(me)).at_most(LONG);
    let beard = Beard {
        on: foe as u8,
        lies,
        left: 3,
        last: fight.now.sn,
        turns: TURNS,
    };
    let from = fight.at(foe);
    fight.later(-3.0, |fight| fight.tell(me, say("grows").at(from).all(lies).on(foe)));
    fight.comes_to_stay(me, Own::Beard(beard), Span::Open, say("beard").all(lies).on(foe).n(3.0));
    fight.hit(me, foe, FALL);
}

impl Beard {
    /// Somebody has moved: if it is its owner, it trails behind; whoever has stepped on it yanks it. Tells of the `beard` as it lies
    /// then.
    fn is_met(self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        let mut beard = self;
        if who == usize::from(self.on) {
            // (its end is dragged along)
            let new = line(fight, to, from).into_iter().chain(self.lies);
            beard.lies = new.take(LONG).collect();
            fight.becomes(it, Own::Beard(beard));
            fight.does(it, say("beard").all(beard.lies).on(who).n(beard.left.into()));
        }
        if how != How::Step || self.last == fight.now.sn {
            return;
        }
        if let Some(k) = beard.lies.into_iter().position(|q| q == to) {
            beard.is_yanked(fight, it, who, k);
        }
    }

    /// `who` stands on the `k`-th square of it: down goes the one it hangs on, and lands beside the foot. Tells of the `yank`: where the
    /// foot is, where that one was and where it lands; whom it is about and who stepped on it, and how often that can still happen.
    fn is_yanked(mut self, fight: &mut Fight, it: It, who: usize, k: usize) {
        let on = usize::from(self.on);
        let (foot, was) = (self.lies.get(k), fight.at(on));
        let beside = k.checked_sub(1).and_then(|i| self.lies.get(i)).unwrap_or(was);
        self.lies = self.lies.into_iter().skip(k).collect();
        (self.left, self.last) = (self.left - 1, fight.now.sn);
        fight.becomes(it, Own::Beard(self));
        // (a brain on its own side minds it only half as much, or nobody would ever step on it)
        let minds = if fight.is_real() || !fight.against(it.by, who) {
            1.0
        } else {
            0.5
        };
        let told = say("yank").at(foot.unwrap_or(was)).at(was).at(beside);
        fight.does(it, told.on(on).on(who).n(self.left.into()));
        fight.bites(it, on, YANK * minds);
        if beside != was {
            fight.send(on, beside, Way::flies(FLOP, 0.6));
        }
        fight.later(FLOP, |fight| {
            fight.does(it, say("beard").all(self.lies).on(on).n(self.left.into()));
            if self.left == 0 {
                fight.end(it);
            }
        });
    }
}

// ---- HAPPY RETURNS

/// What the three cakes cost.
const CAKES: [f64; 3] = [0.9, 0.5, 0.6];
/// The third one comes that much later than its turn starts: it ducks first.
const LATE: f64 = 0.5;

/// The first `cake`, and a `hat` that stays on.
fn happy_returns(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassOboe(Own::Hat { .. })));
    let hat = Own::Hat { on: foe as u8, had: 1 };
    fight.comes_to_stay(me, hat, Span::Open, say("hat").on(foe));
    fight.hit(me, foe, CAKES[0]);
}

/// Its turn starts, and it is its birthday again. Tells of the `cake` and which one it is.
fn one_more_cake(fight: &mut Fight, it: It, who: usize, had: u8) {
    fight.does(it, say("cake").on(who).n(f64::from(had) + 1.0));
    if had == 1 {
        fight.becomes(it, Own::Hat { on: who as u8, had: 2 });
        fight.bites(it, who, CAKES[1]);
        return;
    }
    fight.later(LATE, |fight| {
        fight.bites(it, who, CAKES[2]);
        fight.end(it);
    });
}

// ---- THE LAST GRAIN

/// What the neck costs, the fall on somebody's head, and the grain (for one of them alone).
const NECK: f64 = 0.6;
const PLOP: f64 = 0.4;
const GRAIN: f64 = 1.8;

/// Who stands under the neck: the nearest one of its side.
fn who_is_under(fight: &Fight, foe: usize) -> Option<usize> {
    let far = |v: usize| {
        (
            fight.apart(foe, v),
            (100.0 * fight.straight(fight.at(foe), fight.at(v))) as u32,
        )
    };
    fight.mates(foe).only(|v| v != foe).sorted_by(far).first()
}

/// Tells of the `glass`: where it stands and from where it takes the enemy, and who gets it on the head; and of the `grain`: all squares
/// that it shakes, and who is there.
fn the_last_grain(fight: &mut Fight, me: usize, foe: usize) {
    let (under, from) = (who_is_under(fight, foe), fight.at(foe));
    let mid = under.map_or(from, |v| fight.at(v));
    fight.later(-3.0, |fight| {
        let glass = say("glass").at(mid).at(from).on(foe);
        fight.tell(me, under.map_or(glass, |v| glass.on(v)));
        // (it drops onto that one's head, and beside it)
        if fight.dist(from, mid) > 1 {
            let to = fight.beside(mid, from).unwrap_or(mid);
            fight.send(foe, to, Way::slides(0.9));
        }
    });
    fight.later(-2.0, |fight| {
        fight.hit(me, foe, NECK);
    });
    if let Some(v) = under {
        fight.later(-1.5, |fight| {
            fight.hit(me, v, PLOP);
        });
    }
    let nine = fight.round_about(mid, 1);
    let there = fight.foes_on(me, nine);
    fight.tell(me, say("grain").at(mid).all(nine).whom(there));
    for v in there {
        fight.hit(me, v, GRAIN * load(there.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What `v` lost so far, in average hits of `by`.
    fn shares(fight: &Fight, v: usize, by: usize) -> Vec<f64> {
        let one = fight.field.average * fight.field.strength[by];
        losses(fight, v).iter().map(|l| f64::from(l.1) / one).collect()
    }

    /// Whether they are these, but for the luck.
    fn about(got: &[f64], these: &[f64]) -> bool {
        got.len() == these.len() && got.iter().zip(these).all(|(a, b)| (0.9 * b..1.1 * b).contains(a))
    }

    #[test]
    fn two_hands_sweep_them_together() {
        let who = [
            ("BASS OBOE", (3, 3)),
            ("FLUTE", (4, 3)),
            ("TUBA", (1, 3)),
            ("HARP", (4, 2)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Ability);
        // The Harp is on its way first, the Tuba comes from outside. The Flute is a friend.
        assert_eq!((sq(&fight, 3), sq(&fight, 2)), ((3, 2), (3, 1)));
        assert!(about(&shares(&fight, 2, 0), &[0.65]) && about(&shares(&fight, 3, 0), &[0.65]));
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (0, (4, 3)));
    }

    #[test]
    fn the_hands_reach_two_squares_up_and_not_behind() {
        let one = |at: (i8, i8)| {
            let fight = on_square(7, &[("BASS OBOE", (3, 3)), ("TUBA", at)]);
            somebody_to_sweep(&fight, 0)
        };
        for at in [(5, 3), (1, 3), (5, 2), (4, 1), (3, 1), (2, 2)] {
            assert!(one(at), "{at:?}");
        }
        for at in [(5, 1), (3, 4), (4, 4), (6, 3), (3, 0)] {
            assert!(!one(at), "{at:?}");
        }
        // With the wall behind it, there is no twelve.
        let wall = on_square(5, &[("BASS OBOE", (2, 0)), ("TUBA", (3, 0))]);
        assert!(!somebody_to_sweep(&wall, 0));
        // Along the wall where the dial ends.
        let mut fight = on_square(5, &[("BASS OBOE", (2, 1)), ("TUBA", (4, 1))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!(sq(&fight, 1), (2, 0));
    }

    #[test]
    fn a_beard_trails_behind_and_is_stepped_on() {
        let mut fight = on_square(7, &[("BASS OBOE", (0, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        assert!(about(&shares(&fight, 1, 0), &[FALL]));
        walks(&mut fight, 1, &[(4, 3), (5, 4)]);
        let lies = |fight: &Fight| match fight.stays.first().map(|s| s.own) {
            Some(All::BassOboe(Own::Beard(beard))) => {
                let all = beard.lies.into_iter().map(|q| fight.field.sq(q));
                all.map(|s| (s.c, s.r)).collect::<Vec<_>>()
            }
            _ => Vec::new(),
        };
        assert_eq!(lies(&fight), [(4, 3), (3, 3), (2, 3), (1, 3), (0, 3)]);
        // The Bass Oboe steps on it: back it flies, and lands beside the foot.
        walks(&mut fight, 0, &[(1, 3), (2, 3)]);
        assert_eq!(sq(&fight, 1), (2, 3));
        assert_eq!(lies(&fight), [(1, 3), (0, 3)]);
        assert!(about(&shares(&fight, 1, 0), &[FALL, YANK]));
        // Over its own feet: it doesn't get anywhere.
        walks(&mut fight, 1, &[(1, 2), (0, 3)]);
        assert_eq!(sq(&fight, 1), (1, 2));
        assert!(about(&shares(&fight, 1, 0), &[FALL, YANK, YANK]));
        // The third time it comes off.
        walks(&mut fight, 0, &[(0, 3)]);
        assert_eq!((shares(&fight, 1, 0).len(), fight.stays.len()), (4, 0));
    }

    #[test]
    fn a_beard_is_gone_after_two_rounds() {
        let who = [
            ("BASS OBOE", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        for v in [2, 1, 3, 0, 2, 1, 3] {
            walks(&mut fight, v, &[]);
        }
        assert_eq!(fight.stays.len(), 1);
        // A friend of its own steps on it, too.
        walks(&mut fight, 3, &[(2, 3)]);
        assert!(about(&shares(&fight, 2, 0), &[FALL, YANK]));
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn it_is_its_birthday_again_and_again() {
        let mut fight = on_square(7, &[("BASS OBOE", (0, 3)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(1));
        walks(&mut fight, 1, &[(5, 3)]);
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 1);
        // (a turn it misses is no birthday)
        fight.of_mut(1).freeze = true;
        walks(&mut fight, 1, &[]);
        assert!(about(&shares(&fight, 1, 0), &CAKES[..2]));
        walks(&mut fight, 1, &[]);
        assert!(about(&shares(&fight, 1, 0), &CAKES));
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn the_last_grain_weighs_a_ton() {
        let who = [
            ("BASS OBOE", (0, 0)),
            ("FLUTE", (4, 4)),
            ("TUBA", (0, 6)),
            ("HARP", (5, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        // Onto the Harp, and beside it: the grain gets both of them.
        assert_eq!((sq(&fight, 3), fight.apart(2, 3)), ((5, 4), 1));
        assert!(about(&shares(&fight, 2, 0), &[NECK, 0.65 * GRAIN]));
        assert!(about(&shares(&fight, 3, 0), &[PLOP, 0.65 * GRAIN]));
        assert_eq!(losses(&fight, 1).len(), 0);
        // One alone.
        let mut fight = on_square(5, &[("BASS OBOE", (0, 0)), ("TUBA", (4, 4))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(1));
        assert!(about(&shares(&fight, 1, 0), &[NECK, GRAIN]));
        assert_eq!(sq(&fight, 1), (4, 4));
    }
}
