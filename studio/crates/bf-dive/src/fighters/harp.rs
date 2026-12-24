//! Harp, the harp seal: A round, vain seal with a glass ball on its nose: it does circus tricks, and everything that comes out of its ice bites.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "HARP",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Glissando",
            "The seal throws its glass ball straight up, slides on its belly up to 3 squares in any straight line, slaps the first enemy there with its tail, and is back to catch the ball. Its track turns to ice.",
        ),
        Move::new(
            "HARP SEAL",
            "Its pup sits down on a free square up to 4 squares away. On their next turn all enemies within 3 squares must walk over and stroke it. It bites the first one. Then that one may still hit.",
        ),
        Move::new(
            "SEALED",
            "The floor round an enemy up to 4 squares away folds over it like an envelope, sealed with wax. The letter flies away. When the enemy's next turn starts, it falls out on a free square the Harp chose.",
        ),
        Move::new(
            "ORCA-STRA",
            "A black fin saws a ring, 3 by 3 squares, through the floor round one enemy, anywhere. On the big beat an orca bursts up in the middle: it tosses that enemy and throws other enemies out of the ring.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Way(somebody_to_slap, glissando),
    Act::Square(places_for_the_pup, harp_seal),
    Act::Own(letters, sealed),
    Act::Foe(anyone, orca_stra),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The seal's track, turned to ice.
    Ice {
        /// Its squares, from the Harp on, and how many they are.
        track: [u8; SLIDES as usize],
        n: u8,
    },
    /// The pup, that everybody has to stroke.
    Pup {
        /// Where it sits.
        at: u8,
        /// Whether it has bitten somebody and is about to go.
        fed: bool,
    },
    /// A letter with somebody in it, on its way.
    Letter {
        /// Who.
        on: u8,
        /// Where it is posted to.
        to: u8,
    },
    /// The hole that the orca came out of.
    Water {
        /// Where.
        at: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Letter { on, .. } => Some(on.into()),
            _ => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Pup { at, .. } | Own::Water { at } => Squares::just(at.into()),
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let new = |at: u8| to(at.into()) as u8;
        match *self {
            Own::Ice { track, n } => {
                let there = track.map(new);
                (there != track).then_some(Own::Ice { track: there, n }.into())
            }
            Own::Pup { at, fed } => (new(at) != at).then_some(Own::Pup { at: new(at), fed }.into()),
            Own::Letter { on, to } => (new(to) != to).then_some(Own::Letter { on, to: new(to) }.into()),
            Own::Water { at } => (new(at) != at).then_some(Own::Water { at: new(at) }.into()),
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            fight.end(it);
        }
    }

    /// Out of the letter, or left behind by one that never comes back.
    fn ends(&self, fight: &mut Fight, it: It) {
        if let Own::Letter { on, to } = *self {
            falls_out(fight, it, on.into(), to.into());
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        if let Own::Ice { track, n } = *self
            && how == How::Step
            && fight.at(who) == to
        {
            slips(fight, it, who, (from, to), &track[..n.into()]);
        }
    }

    fn floor(&self, fight: &Fight, _: It, who: usize, floor: &mut Floor) {
        if let Own::Ice { track, n } = *self {
            // (who stands on it already has slid as far as it goes)
            for &q in &track[..n.into()] {
                if fight.at(who) != usize::from(q) {
                    floor.stops.add(q.into());
                }
            }
        }
    }

    fn takes(&self, fight: &Fight, it: It, who: usize) -> Takes {
        match *self {
            Own::Pup { at, fed: false } if fight.against(it.by, who) && way_to_it(fight, who, at.into()).is_some() => {
                Takes::Walk
            }
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Pup { at, .. } = *self {
            how_sweet(fight, it, who, at.into());
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Ice { .. } => 0.05,
            Own::Pup { fed: true, .. } => 0.0,
            // (one of them comes and is bitten, unless they are all gone by then)
            Own::Pup { at, .. } => match fight.near_to(it.by, at.into(), CHARMS).is_empty() {
                true => 0.3,
                false => 1.05,
            },
            Own::Letter { .. } => 0.7,
            Own::Water { .. } => 0.1,
        }
    }
}

/// Ends what is left of an earlier one of `me`.
fn away_with(fight: &mut Fight, me: usize, which: fn(&Own) -> bool) {
    fight.end_all(|by, own| by == me && matches!(own, All::Harp(own) if which(own)));
}

fn anyone(fight: &Fight, me: usize) -> Heads {
    fight.foes(me)
}

// ---- Glissando

/// How far the seal slides.
const SLIDES: u8 = 3;
/// How many beats it takes to slide over a square of ice.
const GLIDES: f64 = 0.22;

fn somebody_to_slap(fight: &Fight, me: usize, dir: Dir) -> bool {
    !fight.in_row(me, dir, Line::runs(SLIDES)).is_empty()
}

/// The seal slides up to the first one there and slaps it. Tells how it `slides`: from where, over which squares, and whom it
/// slaps. The same squares are `ice` then.
fn glissando(fight: &mut Fight, me: usize, dir: Dir) {
    let Some(foe) = fight.in_row(me, dir, Line::runs(SLIDES)).first() else {
        return;
    };
    let (at, on) = (fight.at(me), fight.at(foe));
    let row = fight.row(at, dir, Line::runs(SLIDES));
    let far = row.into_iter().position(|q| fight.body(foe).has(q)).unwrap_or(0);
    let track: Vec<At> = row.into_iter().take(far + 1).collect();
    let slides = say("slides").at(at).all(track.iter().copied()).on(foe);
    fight.later(-1.0, |fight| fight.tell(me, slides));
    away_with(fight, me, |own| matches!(own, Own::Ice { .. }));
    fight.hit(me, foe, 1.0);
    let mut ice = [on as u8; SLIDES as usize];
    for (to, &q) in ice.iter_mut().zip(&track) {
        *to = q as u8;
    }
    let own = Own::Ice {
        track: ice,
        n: track.len() as u8,
    };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("ice").at(at).all(track));
}

/// `who` has stepped onto the `track` and slides on to its end: the one ahead of it, or the far one if it came from the side.
/// Tells who `slips`, from where and to where.
fn slips(fight: &mut Fight, it: It, who: usize, (from, to): (At, At), track: &[u8]) {
    let Some(here) = track.iter().position(|&q| usize::from(q) == to) else {
        return;
    };
    let sq = |q: At| fight.field.sq(q);
    let step = (sq(to).c - sq(from).c, sq(to).r - sq(from).r);
    let (first, last) = (sq(track[0].into()), sq(track[track.len() - 1].into()));
    let along = i32::from(step.0) * i32::from(last.c - first.c) + i32::from(step.1) * i32::from(last.r - first.r);
    let way: Vec<At> = if along < 0 {
        track[..here].iter().rev().map(|&q| q.into()).collect()
    } else {
        track[here + 1..].iter().map(|&q| q.into()).collect()
    };
    // (as far as nobody stands in its way, and the ice has no gap)
    let (mut end, mut n) = (to, 0);
    for q in way {
        if !fight.free(q) || fight.dist(end, q) > 1 || fight.parted(end, q) {
            break;
        }
        (end, n) = (q, n + 1);
    }
    if n > 0 {
        fight.halt(who);
        fight.does(it, say("slips").on(who).at(to).at(end));
        fight.send(who, end, Way::slides(GLIDES * f64::from(n)));
    }
}

// ---- HARP SEAL

/// How far away the pup sits down at most, and from how far everybody comes to stroke it.
const SITS: u8 = 4;
const CHARMS: u8 = 3;
/// How much it bites.
const BITES: f64 = 1.1;

/// Where it sits: where as many as can be see it, a bit away from them, so that they have to come.
fn places_for_the_pup(fight: &Fight, me: usize) -> Vec<At> {
    const MANY: usize = 6;
    let at = fight.at(me);
    let mut places: Vec<(i32, At)> = Vec::new();
    for q in fight.spots(at, SITS) {
        let near = fight.near_to(me, q, CHARMS);
        if near.is_empty() {
            continue;
        }
        let far: i32 = near.into_iter().map(|v| i32::from(fight.far(q, v))).sum();
        // (not at the very back, where the ribbon with its name hangs)
        let back = i32::from(fight.field.sq(q).r == 0);
        places.push((-(20 * near.len() as i32) - far + 2 * back, q));
    }
    places.sort_unstable();
    places.into_iter().take(MANY).map(|p| p.1).collect()
}

/// Tells of the `pup` when it comes: from where, and where it sits.
fn harp_seal(fight: &mut Fight, me: usize, q: At) {
    away_with(fight, me, |own| matches!(own, Own::Pup { .. }));
    let own = Own::Pup {
        at: q as u8,
        fed: false,
    };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("pup").at(q).at(fight.at(me)));
}

/// The way of `who` to a square next to the pup on `q`, if it sees it and gets there. None at all: it is there already.
fn way_to_it(fight: &Fight, who: usize, q: At) -> Option<Row> {
    if fight.of(who).away || fight.far(q, who) > CHARMS {
        return None;
    }
    if fight.dist(fight.at(who), q) <= 1 {
        return Some(Row::new());
    }
    let walks = fight.walks(who, fight.most_steps(who), Walk::USUAL);
    let next = walks.ends.only(|t| fight.dist(t, q) == 1);
    let end = best_of(next, |t| -f64::from(walks.steps[t]) - 0.1 * fight.straight(t, q));
    end.map(|t| walks.path(t))
}

/// `who` walks over to it and strokes it, and it bites. Tells whom it has `charmed`, whom it `bites`, and where that one is.
fn how_sweet(fight: &mut Fight, it: It, who: usize, q: At) {
    fight.does(it, say("charmed").on(who).at(fight.at(who)));
    if let Some(way) = way_to_it(fight, who, q).filter(|w| w.len() > 0) {
        // (it is there by the second beat, and strokes it for one)
        fight.walk(who, way, 1.5, None);
    }
    fight.set_time(fight.now.hit - 1.0);
    if fight.alive(who) && fight.dist(fight.at(who), q) <= 1 {
        fight.becomes(it, Own::Pup { at: q as u8, fed: true });
        fight.does(it, say("bites").on(who).at(fight.at(who)));
        fight.bites(it, who, BITES);
        fight.later(1.0, |fight| fight.end(it));
    }
}

// ---- SEALED

/// How far away whoever gets into an envelope is at most.
const POSTS: u8 = 4;
/// What it does to fall out of it.
const FALLS: f64 = 0.5;

/// Every enemy near enough, and the free square for it that is farthest from everybody on the Harp's side.
fn letters(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.near(me, POSTS).only(|v| !fight.of(v).dug);
    let mates = fight.mates(me);
    let far = |q: At| {
        let near = mates.into_iter().map(|v| fight.dist(q, fight.at(v))).min();
        f64::from(near.unwrap_or(0))
    };
    let to = |foe: usize| {
        let at = fight.at(foe);
        best_of(fight.spots(at, FAR), |q| far(q) + 0.1 * fight.straight(q, fight.at(me)))
    };
    let all = foes.into_iter().filter_map(|foe| Some(Aim::At(foe, to(foe)?)));
    all.collect()
}

/// Tells of the `envelope` as the floor folds: on which square, and round whom. If it is still in the fight, that one is in the
/// `letter` then: from where, and to where it goes.
fn sealed(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, to) = aim else { return };
    let at = fight.at(foe);
    fight.later(-3.0, |fight| fight.tell(me, say("envelope").at(at).on(foe)));
    fight.hit(me, foe, 1.1);
    if fight.alive(foe) && fight.alive(me) {
        fight.leave(foe);
        let letter = Own::Letter {
            on: foe as u8,
            to: to as u8,
        };
        fight.comes_to_stay(me, letter, Span::Open, say("letter").on(foe).at(at).at(to));
    }
}

/// `on` is back on the stage, out of the torn letter. Tells where it `falls`.
fn falls_out(fight: &mut Fight, it: It, on: usize, to: At) {
    if !fight.alive(on) || !fight.of(on).away {
        return;
    }
    fight.back(on, to, Way::AT_ONCE);
    fight.does(it, say("falls").on(on).at(fight.at(on)));
    // (not when the Harp is out: then nobody has bitten it off)
    if fight.alive(it.by) {
        fight.bites(it, on, FALLS);
    }
}

// ---- ORCA-STRA

/// The orca comes up under one enemy. Tells of the `orca` as its fin starts: where, for whom, and who else is in the ring. The
/// hole it leaves is `water`.
fn orca_stra(fight: &mut Fight, me: usize, foe: usize) {
    away_with(fight, me, |own| matches!(own, Own::Water { .. }));
    let mid = fight.at(foe);
    let others = fight.near_to(me, mid, 1).only(|v| v != foe);
    fight.later(-3.0, |fight| fight.tell(me, say("orca").at(mid).on(foe)));
    fight.hit(me, foe, 2.1);
    for v in others {
        fight.hit(me, v, 0.8);
    }
    let me_at = fight.at(me);
    if fight.alive(foe) {
        // (up on its nose, and away from the Harp)
        let out = fight.spots(mid, FAR).filter(|&q| fight.dist(q, mid) >= 2);
        let to = best_of(out, |q| {
            f64::from(fight.dist(q, me_at).min(4)) - 0.6 * f64::from(fight.dist(q, mid))
                + 0.01 * fight.straight(q, me_at)
        });
        if let Some(q) = to {
            fight.send(foe, q, Way::flies(1.1, 2.0));
        }
    }
    for v in others {
        let at = fight.at(v);
        let out = fight.spots(mid, FAR).filter(|&q| fight.dist(q, mid) >= 2);
        let to = best_of(out, |q| -fight.straight(q, at) + 0.3 * fight.straight(q, mid));
        if let Some(q) = to {
            fight.send(v, q, Way::flies(0.7, 0.9));
        }
    }
    if fight.alive(me) && fight.free(mid) {
        fight.comes_to_stay(me, Own::Water { at: mid as u8 }, Span::Rounds(2), say("water").at(mid));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    fn own(fight: &Fight, me: usize) -> Vec<Own> {
        let its = |(_, own): (It, All)| match own {
            All::Harp(own) => Some(own),
            _ => None,
        };
        fight.stays_of(me).filter_map(its).collect()
    }

    #[test]
    fn the_seal_slaps_the_first_one_and_leaves_ice() {
        let mut fight = on_stage(&[("HARP", (1, 3)), ("OBOE", (0, 6)), ("TUBA", (4, 3)), ("TUBA", (4, 6))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Way(Dir(0)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 0));
        assert_eq!(sq(&fight, 0), (1, 3));
        // Its own friend comes from below, steps onto it in its middle and slides on, up to who stands there.
        walks(&mut fight, 1, &[(1, 5), (2, 4), (2, 3)]);
        assert_eq!(sq(&fight, 1), (3, 3));
        // The other way it goes back to the first square.
        walks(&mut fight, 1, &[(2, 3)]);
        assert_eq!(sq(&fight, 1), (2, 3));
        // And nobody plans a walk right through it.
        let walks = fight.walks(3, 5, Walk::USUAL);
        assert_eq!((walks.steps[q(&fight, 3, 3)], walks.steps[q(&fight, 3, 2)]), (3, 5));
    }

    #[test]
    fn a_new_track_melts_the_old_one() {
        let mut fight = on_stage(&[("HARP", (3, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Ability);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!(own(&fight, 0).len(), 1);
        for who in [1, 0, 1, 0, 1] {
            walks(&mut fight, who, &[]);
        }
        assert!(own(&fight, 0).is_empty());
    }

    #[test]
    fn whoever_strokes_the_pup_is_bitten_and_may_still_hit() {
        let mut fight = on_stage(&[("HARP", (0, 3)), ("TRUMPET", (5, 3))]);
        let there = q(&fight, 2, 3);
        assert!(
            fight
                .act(0, Slot::Lv2)
                .aims(&fight, 0)
                .iter()
                .any(|a| *a == Aim::Square(there))
        );
        play_at(&mut fight, 0, Slot::Lv2, Aim::Square(there));
        assert!(!fight.free(there));
        // It has to walk over there, wherever it wants to go, and then it plays its move from there.
        let done = turn(&mut fight, 1, &[(6, 3)], Some((Slot::Ability, Aim::Way(Dir(4)))));
        assert_eq!(sq(&fight, 1), (3, 3));
        assert_eq!(losses(&fight, 1).len(), 1);
        assert!(matches!(done, Play::Move(Slot::Ability)));
        assert!(own(&fight, 0).is_empty() && fight.free(there));
        // Nobody else is charmed any more.
        walks(&mut fight, 1, &[(4, 3)]);
        assert_eq!(sq(&fight, 1), (4, 3));
    }

    #[test]
    fn the_pup_goes_home_by_itself() {
        let mut fight = on_stage(&[("HARP", (0, 0)), ("TRUMPET", (4, 0))]);
        let corner = q(&fight, 6, 6);
        play(&mut fight, 0, Slot::Lv2);
        // Too far away to see it.
        fight.put(1, corner, How::Push);
        for who in [1, 0, 1, 0] {
            assert_eq!(own(&fight, 0).len(), 1);
            walks(&mut fight, who, &[]);
        }
        assert!(own(&fight, 0).is_empty());
        assert!(losses(&fight, 1).is_empty());
    }

    #[test]
    fn the_letter_comes_back_far_away() {
        let mut fight = on_stage(&[("HARP", (0, 3)), ("TUBA", (2, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(losses(&fight, 1).len(), 1);
        assert!(fight.of(1).away && fight.free(q(&fight, 2, 3)) && fight.near(0, FAR).is_empty());
        // As its turn starts it is back, and walks from there.
        walks(&mut fight, 1, &[]);
        assert!(!fight.of(1).away && fight.apart(0, 1) == 6);
        assert_eq!(losses(&fight, 1).len(), 2);
        assert!(own(&fight, 0).is_empty());
    }

    #[test]
    fn the_orca_clears_the_ring_and_leaves_a_hole() {
        let mut fight = on_stage(&[("HARP", (0, 0)), ("OBOE", (4, 4)), ("TUBA", (3, 3)), ("FLUTE", (2, 4))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let mid = q(&fight, 3, 3);
        let far = |v: usize| fight.dist(fight.at(v), mid);
        assert!(far(2) >= 2 && far(3) == 2 && far(1) == 1);
        assert_eq!(
            (
                losses(&fight, 2).len(),
                losses(&fight, 3).len(),
                losses(&fight, 1).len()
            ),
            (1, 1, 0)
        );
        assert!(!fight.free(mid));
        for who in [2, 1, 3, 0, 2, 1, 3, 0] {
            walks(&mut fight, who, &[]);
        }
        assert!(fight.free(mid));
    }
}
