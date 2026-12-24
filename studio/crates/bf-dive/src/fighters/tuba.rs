//! Tuba, the big eater: It eats everything in sight, people and floor, and nothing stays down for long.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TUBA",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Gulp",
            "Swallows an enemy up to 2 squares away and spits it out onto any free square up to 3 squares from the Tuba, over gaps too. Enemies next to where it lands get half.",
        ),
        Move::new(
            "OOMPAH",
            "OOM: it pulls three free squares next to it out of the floor and swallows them. PAH: it shoots them, one after the other, at an enemy up to 5 squares away. The holes stay for one round.",
        ),
        Move::new(
            "DINNER BELL",
            "Throws its bell over an enemy up to 4 squares away, like the cover over a hot dish. The enemy can walk under it, but its next attack stays inside and hits only itself. Then the bell flies home.",
        ),
        Move::new(
            "HICCUPS",
            "It ate too fast. Now, and right after each of the next three turns, no matter whose, a hiccup throws it high into the air and it comes down on the nearest enemy up to 3 squares away.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(whom_and_where, gulp),
        Act::Foe(whom_to_shoot, oompah),
        Act::Foe(under_the_bell, dinner_bell),
        Act::All(somebody_to_land_on, hiccups),
    ])
    .walk(Slot::Lv2, Walk::far(1))
    .lead(|slot, _| match slot {
        Slot::Ability => 1.5,
        Slot::Lv2 => 2.25,
        Slot::Lv3 => 1.25,
        Slot::Low => 1.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The holes that OOMPAH has torn into the floor.
    Holes(Squares),
    /// The bell of DINNER BELL.
    Bell {
        /// Over whom.
        on: u8,
    },
    /// The hiccups.
    Hiccups {
        /// How many are still to come.
        left: u8,
    },
}

/// What the attack of somebody under the bell does to itself.
const RINGS: f64 = 0.5;
/// What a hiccup does to whoever the Tuba comes down on, and how far away that may be.
const FLAT: f64 = 0.6;
const FAR_UP: u8 = 3;
/// When it comes down, in beats after the big one of somebody's turn, how many beats it is in the air before that, and how
/// long the one under it takes to pop out: all of it is over when the next one starts to walk.
const DOWN: f64 = 0.75;
const IN_THE_AIR: f64 = 0.7;
const POPS: f64 = 0.25;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Bell { on } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Holes(squares) => squares,
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Holes(squares) = *self else { return None };
        let moves = squares.into_iter().any(|q| to(q) != q);
        moves.then(|| Own::Holes(squares.into_iter().map(to).collect()).into())
    }

    /// (It calls its bell home when it is its turn again, if nobody has rung it.)
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Bell { .. }) && who == it.by {
            fight.end(it);
        }
    }

    /// Whoever is under the bell attacks nobody but itself. Tells of its `dents`, and it flies home.
    fn spoils(&self, fight: &mut Fight, it: It, who: usize, _: Slot, _: Aim) -> bool {
        if !matches!(*self, Own::Bell { on } if usize::from(on) == who) {
            return false;
        }
        fight.does(it, say("dents").on(who).at(fight.at(who)));
        fight.bites(it, who, RINGS);
        fight.later(1.0, |fight| fight.end(it));
        true
    }

    /// After the next three turns, whoever's they are, it has the hiccups. (Nobody sees a missed turn, and it takes no time:
    /// that one doesn't count.)
    fn turn_ends(&self, fight: &mut Fight, it: It, _: usize) {
        let Own::Hiccups { left } = *self else { return };
        if it.born == fight.now.sn || fight.now.beats < 4 {
            return;
        }
        fight.becomes(it, Own::Hiccups { left: left - 1 });
        hic(fight, it.by, DOWN, Some(it));
        if left == 1 {
            fight.later(DOWN, |fight| fight.end(it));
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Holes(_) => 0.1,
            Own::Bell { .. } => 0.8,
            Own::Hiccups { left } => 0.45 * f64::from(left),
        }
    }
}

/// `v` can be moved: it isn't down in a trench or the like.
fn loose(fight: &Fight, v: usize) -> bool {
    !fight.of(v).dug
}

// ---- Gulp

/// How far from the Tuba it spits somebody, and among how many squares it chooses for each.
const SPITS: u8 = 3;
const CHOICE: usize = 10;

/// Whom, and where to: next to its friends, or as far as it gets in every direction.
fn whom_and_where(fight: &Fight, me: usize) -> Vec<Aim> {
    let at = fight.at(me);
    let there = fight.spots(at, SPITS);
    let foes = fight.foes(me);
    let mut aims = Vec::new();
    for foe in fight.near(me, 2).only(|v| loose(fight, v)) {
        let others = foes.only(|v| v != foe);
        let beside = |q: At| others.into_iter().filter(|&v| fight.far(q, v) <= 1).count();
        let mut some = List::<SQUARES>::new();
        there.into_iter().filter(|&q| beside(q) > 0).for_each(|q| some.push(q));
        let some = some.sorted_by(|q| std::cmp::Reverse(beside(q)));
        let mut squares: Vec<At> = some.into_iter().take(CHOICE / 2).collect();
        for dir in Dir::ALL {
            let row = fight.row(at, dir, Line::flies(SPITS));
            let far = row.into_iter().filter(|&q| there.has(q)).last();
            squares.extend(far.filter(|q| !squares.contains(q)));
        }
        aims.extend(squares.into_iter().take(CHOICE).map(|q| Aim::At(foe, q)));
    }
    aims
}

/// Tells whom it `eats`: from where, on which square that one stands, and onto which it is spat, on the big beat. (It is hit
/// before it is there: whoever is out over that stays where it was eaten.)
fn gulp(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, to) = aim else { return };
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.later(-1.5, |fight| {
        fight.tell(me, say("eats").at(from).at(at).at(to).on(foe));
    });
    let beside = fight.near_to(me, to, 1).only(|v| v != foe);
    fight.hit(me, foe, 1.0);
    if fight.alive(foe) {
        fight.send(foe, to, Way::AT_ONCE);
    }
    for v in beside.only(|_| fight.alive(me)) {
        fight.hit(me, v, 0.5);
    }
}

// ---- OOMPAH

/// How many squares it tears out, when the first one hits and how many beats later the next ones do.
const BITS: usize = 3;
const CLACK: f64 = 0.25;

/// The squares it can tear out for `foe`: free ones next to it, the nearest to that one first.
fn loose_squares(fight: &Fight, me: usize, foe: usize) -> List<BITS> {
    let to = fight.at(foe);
    let mut all = List::<SQUARES>::new();
    fight.spots(fight.at(me), 1).into_iter().for_each(|q| all.push(q));
    let mut some = List::new();
    let near = all.sorted_by(|q| (100.0 * fight.straight(q, to)) as u32);
    near.into_iter().take(BITS).for_each(|q| some.push(q));
    some
}

fn whom_to_shoot(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5).only(|v| !loose_squares(fight, me, v).is_empty())
}

/// Tells of the squares it `tears` out, in the order in which it shoots them, from where, and at whom. That leaves `holes`.
fn oompah(fight: &mut Fight, me: usize, foe: usize) {
    let (from, bits) = (fight.at(me), loose_squares(fight, me, foe));
    fight.later(-2.25, |fight| fight.tell(me, say("tears").at(from).all(bits).on(foe)));
    let holes: Squares = bits.into_iter().collect();
    fight.end_all(|by, own| by == me && matches!(own, All::Tuba(Own::Holes(_))));
    fight.later(-2.0, |fight| {
        fight.comes_to_stay(me, Own::Holes(holes), Span::Rounds(1), say("holes").all(bits));
    });
    for i in 0..bits.len() {
        if fight.alive(foe) && fight.alive(me) {
            fight.later(CLACK * i as f64, |fight| {
                fight.hit(me, foe, 0.5);
            });
        }
    }
}

// ---- DINNER BELL

fn under_the_bell(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells whom it `covers`: from where, and on which square. The `bell` stays over that one.
fn dinner_bell(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.end_all(|by, own| by == me && matches!(own, All::Tuba(Own::Bell { .. })));
    fight.later(-1.25, |fight| fight.tell(me, say("covers").at(from).at(at).on(foe)));
    fight.hit(me, foe, 0.4);
    if fight.alive(foe) && fight.alive(me) {
        fight.comes_to_stay(me, Own::Bell { on: foe as u8 }, Span::Open, say("bell").on(foe).at(at));
    }
}

// ---- HICCUPS

fn somebody_to_land_on(fight: &Fight, me: usize) -> bool {
    !fight.near(me, FAR_UP).is_empty()
}

fn hiccups(fight: &mut Fight, me: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Tuba(Own::Hiccups { .. })));
    hic(fight, me, 0.0, None);
    if fight.alive(me) {
        fight.comes_to_stay(me, Own::Hiccups { left: 3 }, Span::Open, say("hiccups"));
    }
}

/// A hiccup throws `me` up, and `beats` from now it comes down on the nearest enemy, if one is near enough: that one pops out
/// from under it. Tells of the `hic` as it leaves the floor: from where, onto which square, on whom, where that one goes, and
/// n is how many beats it is in the air.
fn hic(fight: &mut Fight, me: usize, beats: f64, it: Option<It>) {
    if fight.of(me).away {
        return;
    }
    let near = fight.near(me, FAR_UP);
    let foe = near.only(|v| loose(fight, v)).first().or(near.first());
    let from = fight.at(me);
    let at = foe.map_or(from, |v| fight.at(v));
    // (where there is no room, or that one can't be moved, it bounces back to where it was)
    let out = foe.filter(|&v| loose(fight, v));
    let out = out.and_then(|_| {
        best_of(fight.spots(at, 2), |q| {
            fight.straight(q, from) - 3.0 * fight.straight(q, at)
        })
    });
    let hic = say("hic").at(from).at(if out.is_some() { at } else { from });
    let hic = foe.map_or(hic, |v| hic.on(v).at(out.unwrap_or(at)));
    let still = foe.map_or(0.0, |v| fight.still_moves(v).max(fight.still_hit(v)));
    let down = beats.max(still.max(fight.still_moves(me)).min(0.98));
    fight.later(down - IN_THE_AIR, |fight| match it {
        Some(it) => fight.does(it, hic.n(IN_THE_AIR)),
        None => fight.tell(me, hic.n(IN_THE_AIR)),
    });
    let Some(foe) = foe else { return };
    fight.later(down, |fight| {
        match it {
            Some(it) => fight.bites(it, foe, FLAT),
            None => fight.hit(me, foe, FLAT),
        };
        if let Some(out) = out.filter(|_| fight.alive(me)) {
            if fight.alive(foe) {
                fight.send(foe, out, Way::flies(POPS, 0.3));
            }
            fight.send(me, at, Way::AT_ONCE);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_spits_one_next_to_another_who_gets_half() {
        let mut fight = on_stage(&[("TUBA", (3, 3)), ("OBOE", (0, 0)), ("FLUTE", (3, 1)), ("HARP", (5, 5))]);
        let next_to_it = Aim::At(2, q(&fight, 4, 4));
        play_at(&mut fight, 0, Slot::Ability, next_to_it);
        assert_eq!(sq(&fight, 2), (4, 4));
        let (one, half) = (losses(&fight, 2)[0].1, losses(&fight, 3)[0].1);
        assert!(one > half && 3 * half > one, "{one} {half}");
    }

    #[test]
    fn three_squares_fly_and_leave_a_moat_for_a_round() {
        let mut fight = on_stage(&[("TUBA", (3, 3)), ("FLUTE", (6, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(losses(&fight, 1).len(), 3);
        let moat = [(4, 2), (4, 3), (4, 4)].map(|(c, r)| q(&fight, c, r));
        assert!(moat.iter().all(|&q| fight.shut(q)));
        turn(&mut fight, 1, &[], None);
        turn(&mut fight, 0, &[], None);
        assert!(moat.iter().all(|&q| fight.free(q)), "they fall back into the floor");
    }

    #[test]
    fn under_the_bell_an_attack_hits_only_who_plays_it() {
        let mut fight = on_stage(&[("TUBA", (1, 3)), ("FLUTE", (4, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(losses(&fight, 1).len(), 1);
        turn(&mut fight, 1, &[(3, 3)], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!((losses(&fight, 0).len(), losses(&fight, 1).len()), (0, 2));
        assert!(fight.stays.is_empty(), "the bell flies home");
    }

    #[test]
    fn four_landings_one_after_each_turn() {
        let mut fight = on_stage(&[("TUBA", (1, 3)), ("FLUTE", (4, 3))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!((sq(&fight, 0), losses(&fight, 1).len()), ((4, 3), 1));
        for (i, who) in [1, 0, 1].into_iter().enumerate() {
            let before = sq(&fight, 1);
            turn(&mut fight, who, &[], None);
            assert_eq!((sq(&fight, 0), losses(&fight, 1).len()), (before, i + 2));
        }
        assert!(fight.stays.is_empty());
        turn(&mut fight, 0, &[], None);
        assert_eq!(losses(&fight, 1).len(), 4);
    }
}
