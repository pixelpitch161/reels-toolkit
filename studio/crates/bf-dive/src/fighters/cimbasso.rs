//! Cimbasso, the falling scenery: everything in this theatre falls down, always on the others, and it is always standing in exactly the right place.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CIMBASSO",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "House down",
            "A painted house front stands up behind the Cimbasso and falls right over it, flat on the 3 by 3 squares round it and on every enemy there. Only the Cimbasso is standing exactly where the open window comes down.",
        ),
        Move::new(
            "MIND THE GLASS",
            "Slides a very clean pane of glass, 3 squares wide, into an enemy up to 4 squares away. No enemy can see it: for two rounds whoever walks that way runs flat into it, and its walk is over. The third smack breaks it.",
        ),
        Move::new(
            "WRONG DOOR",
            "Four doors land on free squares. The Cimbasso chases an enemy up to 4 squares away in at one, out at another, twice; the second time it comes out in front. All shut. Then one flies open, right into the enemy's face.",
        ),
        Move::new(
            "INTERMISSION",
            "The red curtain closes in front of the whole stage. It bulges, it rattles, it shakes. When it opens again, all enemies lie in one heap where the Cimbasso wants them, badly hurt. Nobody saw how.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::All(somebody_beside, house_down),
    Act::Own(where_it_stands, mind_the_glass),
    Act::Foe(with_doors, wrong_door),
    Act::Own(where_they_lie, intermission),
])
.walk(Slot::Lv3, Walk::STILL)
.walk(Slot::Low, Walk::STILL);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// How many houses have come down so far: the next one is a grander one. (Nobody sees that.)
    Houses(u8),
    /// The glass of MIND THE GLASS.
    Pane(Pane),
}

impl Lasts for Own {
    fn in_the_way(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At) -> bool {
        let Own::Pane(p) = *self else { return false };
        if !p.parts(fight, from, to) {
            return false;
        }
        if !fight.against(it.by, who) {
            // (it hops out of the way of a friend)
            fight.does(it, say("lets").on(who).at(from).at(to));
            return false;
        }
        let smacks = p.smacks + 1;
        fight.does(it, say("smack").on(who).at(from).at(to).n(smacks.into()));
        fight.becomes(it, Own::Pane(Pane { smacks, ..p }));
        fight.bites(it, who, 0.5);
        if smacks == SMACKS {
            fight.end(it);
        }
        true
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Pane(p) = *self else { return None };
        let at = to(p.at.into()) as u8;
        (at != p.at).then_some(Own::Pane(Pane { at, ..p }).into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let Own::Pane(p) = *self else { return 0.0 };
        // (whoever is near it and wants to get to somebody behind it finds out)
        let finds = |v: usize| {
            let goal = fight.nearest(v).map(|w| fight.at(w));
            match goal.is_some_and(|to| p.parts(fight, fight.at(v), to)) {
                true => 0.35,
                false => 0.1,
            }
        };
        let near = fight.near_to(it.by, p.at.into(), 3).into_iter().map(finds);
        near.sum::<f64>().min(0.5 * f64::from(SMACKS - p.smacks))
    }
}

/// What each of so many enemies gets of a load they share, in the order of how many there are.
fn load(many: usize) -> f64 {
    match many {
        0 | 1 => 1.0,
        2 => 0.65,
        3 => 0.5,
        4 => 0.4,
        _ => 0.35,
    }
}

// ---- House down

fn somebody_beside(fight: &Fight, me: usize) -> bool {
    !fight.near(me, 1).is_empty()
}

/// Tells of the `house`: the square it falls round, the friends who get a window of their own, and n is how many houses there
/// were before this one.
fn house_down(fight: &mut Fight, me: usize) {
    let mut so_far = 0;
    let mine: Vec<(It, All)> = fight.stays_of(me).collect();
    for (it, own) in mine {
        if let All::Cimbasso(Own::Houses(n)) = own {
            so_far = n;
            fight.becomes(it, Own::Houses(n.saturating_add(1)));
        }
    }
    let (at, all) = (fight.at(me), fight.near(me, 1));
    let mates = fight.mates(me).only(|v| v != me && fight.apart(me, v) == 1);
    let house = say("house").at(at).whom(mates).n(so_far.into());
    fight.later(-3.0, |fight| fight.tell(me, house));
    for v in all {
        fight.hit(me, v, load(all.len()));
    }
    if so_far == 0 {
        fight.comes_to_stay(me, Own::Houses(1), Span::Open, say("houses"));
    }
}

// ---- MIND THE GLASS

/// How many smacks the glass takes, the one it comes with too.
const SMACKS: u8 = 3;

/// A clean pane of glass, three squares wide, that stands on the line between two rows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pane {
    /// The square before the middle of it.
    at: u8,
    /// Whether it stands on the front side of that square, not on its back.
    front: bool,
    /// How many have run into it.
    smacks: u8,
}

impl Pane {
    /// Whether it stands between the squares `a` and `b`.
    fn parts(&self, fight: &Fight, a: At, b: At) -> bool {
        let [at, a, b] = [self.at.into(), a, b].map(|q| fight.field.sq(q));
        let line = f64::from(at.r) + if self.front { 0.5 } else { -0.5 };
        let (from, to) = (f64::from(a.r) - line, f64::from(b.r) - line);
        // (where the way from one to the other crosses its line)
        let c = f64::from(a.c) + f64::from(b.c - a.c) * from / (from - to);
        from * to < 0.0 && (c - f64::from(at.c)).abs() <= 1.5
    }
}

/// Before an enemy up to 4 squares away or behind it, on a side where the stage goes on: else nobody would ever get there.
fn where_it_stands(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 4) {
        let goes_on = |dir: Dir| {
            let beside = [-1, 0, 1].map(|k| fight.ahead(foe, dir.turned(k)));
            beside.iter().any(Option::is_some)
        };
        let sides = [Dir(2), Dir(6)].into_iter();
        aims.extend(sides.filter(|&dir| goes_on(dir)).map(|dir| Aim::Dance(foe, dir)));
    }
    aims
}

/// The `pane` stands where it has hit: its square, whom it hit, and n is 1 when it is on the front side of that square.
fn mind_the_glass(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    fight.end_all(|by, own| by == me && matches!(own, All::Cimbasso(Own::Pane(_))));
    let (at, front) = (fight.at(foe), dir == Dir(2));
    let own = Own::Pane(Pane {
        at: at as u8,
        front,
        smacks: 1,
    });
    let pane = say("pane").at(at).on(foe).n(f64::from(u8::from(front)));
    fight.comes_to_stay(me, own, Span::Rounds(2), pane);
    fight.hit(me, foe, 1.0);
}

// ---- WRONG DOOR

/// Where the four doors stand (with too little room the same two twice), and where everybody is when it is over.
#[derive(Clone, Copy, Debug)]
struct Doors {
    /// In at the first, out at the second, in at the third, out at the last.
    at: [At; 4],
    /// Where the enemy stands beside the last one.
    foe: At,
    /// Where the Cimbasso stands beside another one.
    me: At,
}

/// Four doors on free squares round `foe`, so that all of them can be seen.
fn doors(fight: &Fight, me: usize, foe: usize) -> Option<Doors> {
    let sq = |q: At| fight.field.sq(q);
    let (on, last_row) = (fight.at(foe), fight.field.stage.map.h() as i8 - 1);
    let its_own = |q: At| q == on || q == fight.at(me);
    let mut free: Vec<At> = fight.spots(on, 4).collect();
    if free.len() < 6 {
        free = fight.spots(on, FAR).collect();
    }
    // (a door hides what is right behind it: nobody, and no other door)
    let hides = |q: At, t: At| sq(q).c == sq(t).c && (1..=2).contains(&(sq(q).r - sq(t).r));
    let looks = |q: At| {
        let who = fight
            .there()
            .into_iter()
            .any(|v| !its_own(fight.at(v)) && hides(q, fight.at(v)));
        let front = match last_row - sq(q).r {
            0 => 3.0,
            1 => 1.0,
            _ => 0.0,
        };
        -front - if who { 1.5 } else { 0.0 } - 0.15 * fight.straight(q, on)
    };
    let room = |q: At, not: &[At]| (fight.free(q) || its_own(q)) && !not.contains(&q);
    // First the last one, with room for the enemy at its side (or else before it, or anywhere next to it).
    let beside = |q: At, not: &[At]| {
        let next = [0, 4, 2, 6, 1, 3, 5, 7].map(|k| fight.step(q, Dir(k)));
        let near = |t: At| if t == on { -0.3 } else { 0.0 };
        let sides = next[..2].iter().flatten().copied().filter(|&t| room(t, not));
        let first = best_of(sides, |t| near(t) - 0.05 * fight.straight(t, on));
        first.or_else(|| next[2..].iter().flatten().copied().find(|&t| room(t, not)))
    };
    let last = best_of(free.iter().copied().filter(|&q| beside(q, &[]).is_some()), |q| {
        let at_its_side = beside(q, &[]).is_some_and(|t| sq(t).r == sq(q).r);
        looks(q) + if at_its_side { 2.0 } else { 0.0 }
    })?;
    let its_end = beside(last, &[])?;
    // Then the others: far from the one before, so that there is something to run.
    let mut at = [last; 4];
    let mut taken = vec![last, its_end];
    for i in [2, 1, 0] {
        let good = |q: At| {
            let hidden = taken.iter().filter(|&&t| hides(q, t) || hides(t, q)).count();
            let far = f64::from(sq(q).c - sq(at[(i + 1) % 4]).c).abs().min(3.0);
            looks(q) + 0.7 * far - 4.0 * hidden as f64
        };
        let left = free.iter().copied().filter(|q| !taken.contains(q));
        // (the last free square is left for the Cimbasso)
        if left.clone().count() < 2 {
            at[i] = at[i + 1];
            continue;
        }
        at[i] = best_of(left, good)?;
        taken.push(at[i]);
    }
    if at[1] == at[2] || at[0] == at[1] {
        at = [at[2], at[3], at[2], at[3]];
    }
    if at[2] == at[3] {
        return None;
    }
    let end = |i: usize| beside(at[i], &taken);
    let mine = [2, 0, 1].into_iter().find_map(end);
    let mine = mine.or_else(|| Some(fight.at(me)).filter(|&q| q != its_end));
    Some(Doors {
        at,
        foe: its_end,
        me: mine?,
    })
}

fn with_doors(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4).only(|foe| doors(fight, me, foe).is_some())
}

/// When the two come out of the second door and out of the last one, and what the slam of that costs the enemy.
const OUT: [f64; 2] = [-2.5, -1.5];

/// Tells of the `doors`: the four squares in the order they run through them, then where the enemy and the Cimbasso are when all
/// is over.
fn wrong_door(fight: &mut Fight, me: usize, foe: usize) {
    let Some(d) = doors(fight, me, foe) else { return };
    let (mine, its) = (fight.at(me), fight.at(foe));
    let said = say("doors").all(d.at).at(d.foe).at(d.me).at(its).at(mine).on(foe);
    fight.later(-3.5, |fight| fight.tell(me, said));
    for b in OUT {
        fight.later(b, |fight| {
            fight.hit(me, foe, 0.3);
        });
    }
    // (nobody sees them just then)
    fight.later(-1.62, |fight| {
        fight.send_all(&[(foe, d.foe, Way::AT_ONCE), (me, d.me, Way::AT_ONCE)]);
    });
    fight.hit(me, foe, 1.3);
}

// ---- INTERMISSION

/// Where the heap can lie: next to the Cimbasso, far from its friends, or where most of them are already.
fn where_they_lie(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.foes(me);
    if foes.is_empty() {
        return Vec::new();
    }
    let all = (0..fight.field.stage.n()).filter(|&q| fight.free(q) || fight.who(q).is_some_and(|v| foes.has(v)));
    // (not inside a small fence, where there is no room for all of them)
    let open = |q: At| (0..fight.field.stage.n()).filter(|&t| !fight.parted(q, t)).count() > 2 * HEADS;
    let small = fight.field.stage.n() <= 2 * HEADS;
    let all: Vec<At> = all.filter(|&q| !fight.shut(q) && (small || open(q))).collect();
    let mine = fight.at(me);
    let to = |some: Heads, q: At| some.into_iter().map(|v| fight.straight(q, fight.at(v))).sum::<f64>();
    // (a heap in the middle of the floor is seen best)
    let room = |q: At| {
        let back = if fight.field.sq(q).r == 0 { 0.8 } else { 0.0 };
        0.25 * fight.round_about(q, 1).many() as f64 - back
    };
    let wishes: [&dyn Fn(At) -> f64; 4] = [
        &|q| room(q) - (fight.straight(q, mine) - 1.5).abs(),
        &|q| room(q) - (fight.straight(q, mine) - 3.0).abs(),
        &|q| room(q) + to(fight.mates(me), q),
        &|q| room(q) - to(foes, q),
    ];
    let mut aims: Vec<Aim> = Vec::new();
    for wish in wishes {
        if let Some(q) = best_of(all.iter().copied(), wish).map(Aim::Square)
            && !aims.contains(&q)
        {
            aims.push(q);
        }
    }
    aims
}

/// They are where it wants them before the curtain opens. Tells of the `heap`: its square and those where they all lie, and who.
fn intermission(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Square(q) = aim else { return };
    let foes = fight.foes(me);
    fight.later(-1.5, |fight| {
        let all: Vec<(usize, At, Way)> = foes.into_iter().map(|v| (v, q, Way::AT_ONCE)).collect();
        fight.send_all(&all);
    });
    let lie: Vec<At> = foes.into_iter().map(|v| fight.at(v)).collect();
    fight.tell(me, say("heap").at(q).all(lie).whom(foes));
    for v in foes {
        fight.hit(me, v, 2.3 * load(foes.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn lost(fight: &Fight, v: usize) -> u16 {
        losses(fight, v).iter().map(|l| l.1).sum()
    }

    #[test]
    fn a_house_falls_on_everybody_round_it_and_on_nobody_else() {
        let who = [
            ("CIMBASSO", (3, 3)),
            ("HARP", (3, 4)),
            ("TUBA", (4, 3)),
            ("FLUTE", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Ability);
        let [mine, friends, its, far] = [0, 1, 2, 3].map(|v| losses(&fight, v).len());
        assert_eq!((mine, friends, its, far), (0, 0, 1, 0));
        // The next one is a grander one.
        let next = |fight: &Fight| {
            fight.stays.iter().find_map(|s| match s.own {
                All::Cimbasso(Own::Houses(n)) => Some(n),
                _ => None,
            })
        };
        assert_eq!(next(&fight), Some(1));
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((next(&fight), fight.stays.len()), (Some(2), 1));
    }

    #[test]
    fn nobody_sees_the_glass_until_it_has_run_into_it() {
        let mut fight = on_stage(&[("CIMBASSO", (3, 6)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Dance(1, Dir(2)));
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (1, (3, 3)));
        // Whoever thinks its next walk through knows nothing of it.
        let mut thought = fight.imagined();
        walks(&mut thought, 1, &[(4, 4), (4, 5)]);
        assert_eq!((thought.of(1).hp, sq(&thought, 1)), (fight.of(1).hp, (4, 5)));
        // Straight on, and it stays where it is; along the glass and round it there is nothing.
        walks(&mut fight, 1, &[(4, 4), (4, 5)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (3, 3)));
        walks(&mut fight, 1, &[(4, 3), (5, 3)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (5, 3)));
        // From the other side it is as hard, and the third one breaks it.
        fight.put(1, q(&fight, 2, 4));
        walks(&mut fight, 1, &[(2, 3), (2, 2)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (3, (2, 4)));
        assert!(fight.stays.is_empty(), "it is broken");
        walks(&mut fight, 1, &[(2, 3), (2, 2)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (3, (2, 2)));
    }

    #[test]
    fn the_glass_lets_friends_through_and_goes_after_two_rounds() {
        let who = [
            ("CIMBASSO", (3, 6)),
            ("HARP", (3, 4)),
            ("TUBA", (3, 3)),
            ("FLUTE", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Dance(2, Dir(2)));
        walks(&mut fight, 1, &[(2, 3), (2, 2)]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (0, (2, 2)));
        for v in [2, 3, 0, 1, 2, 3] {
            walks(&mut fight, v, &[]);
            assert_eq!(fight.stays.len(), 1);
        }
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn three_slams_and_they_stand_beside_two_doors() {
        let mut fight = on_square(5, &[("CIMBASSO", (0, 2)), ("TUBA", (4, 2))]);
        let d = doors(&fight, 0, 1).expect("there is room");
        let mut all = d.at.to_vec();
        all.extend([d.foe, d.me]);
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 6, "nobody and nothing on the same square");
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((fight.at(0), fight.at(1)), (d.me, d.foe));
        assert_eq!(fight.dist(d.at[3], d.foe), 1);
        let its: Vec<u16> = losses(&fight, 1).iter().map(|l| l.1).collect();
        assert!(its.len() == 3 && its[2] > 2 * (its[0] + its[1]) - 20);
    }

    #[test]
    fn with_little_room_there_are_two_doors() {
        let who = [
            ("CIMBASSO", (0, 0)),
            ("HARP", (0, 1)),
            ("TUBA", (1, 0)),
            ("FLUTE", (1, 1)),
        ];
        let mut fight = on_square(4, &who);
        // (there is nothing free but the four squares at their side)
        for q in 0..16 {
            if fight.free(q) && !(q % 4 == 2 && q < 12 || q == 3) {
                fight.stood.shut.add(q);
            }
        }
        let d = doors(&fight, 0, 2).expect("there is room");
        assert!(d.at[2] != d.at[3] && d.foe != d.me);
        assert!(!d.at.contains(&d.foe) && !d.at.contains(&d.me));
        let taken = |q: At| [1, 3].iter().any(|&v| fight.at(v) == q);
        assert!(!d.at.into_iter().chain([d.foe, d.me]).any(taken));
    }

    #[test]
    fn they_all_lie_in_one_heap() {
        let who = [
            ("CIMBASSO", (0, 0)),
            ("HARP", (6, 6)),
            ("TUBA", (6, 0)),
            ("FLUTE", (0, 6)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(fight.apart(2, 3), 1);
        assert!(lost(&fight, 2) > 0 && lost(&fight, 3) > 0 && lost(&fight, 1) == 0);
        assert_eq!(sq(&fight, 0), (0, 0));
    }
}
