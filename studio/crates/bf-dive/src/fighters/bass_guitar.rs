//! Bass Guitar, the pick and four strings: It plays billiards with its pick, and it knows a hundred things to do with four strings, all of them to you.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "BASS GUITAR",
    size: Size::Medium,
    reach: 6,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pick toss",
            "Throws its pick, only on the diagonals. It bounces off every edge, up to three times, and gets bigger with every bounce, until it hits an enemy. A straight hit is small, a trick shot is huge.",
        ),
        Move::new(
            "STRINGS ATTACHED",
            "Four strings hook onto an enemy up to 4 squares away. On its next turn it is a puppet: the Bass Guitar walks it up to 3 squares and makes it hit its own friend with its own attack. One alone has to hit itself.",
        ),
        Move::new(
            "ON THE ROPES",
            "Pulls four strings up round itself and an enemy up to 2 squares away: a little boxing ring, 3 by 3 squares. The enemy bounces from rope to rope. Until its next turn nobody and nothing gets in or out.",
        ),
        Move::new(
            "SLINGSHOT",
            "Loads an enemy up to 3 squares away into a giant slingshot at the front edge and shoots it into the video wall at the back, bowling over every enemy in that column. It lands below the wall.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Way(hits_somebody, pick_toss),
        Act::Foe(within_four, strings_attached),
        Act::Foe(within_a_ring, on_the_ropes),
        Act::Foe(within_three, slingshot),
    ])
    .lead(begins),
);

/// The pick needs its time for all its edges, and the ropes go up round both of them: it has to be there by then.
fn begins(slot: Slot, _: u8) -> f64 {
    if matches!(slot, Slot::Ability | Slot::Lv3) {
        -TIGHT
    } else {
        0.0
    }
}

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The four strings of STRINGS ATTACHED: the next turn of the one on them is the Bass Guitar's to play.
    Strings {
        /// Who that is.
        on: u8,
    },
    /// The boxing ring of ON THE ROPES, 3 by 3 squares.
    Ropes {
        /// The square in its middle.
        mid: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Strings { on } => Some(on.into()),
            Own::Ropes { .. } => None,
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Strings { on } if usize::from(on) == who => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        plays_the_puppet(fight, it, who);
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(self, Own::Ropes { .. }) && who == it.by {
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            fight.end(it);
        }
    }

    fn fence(&self, fight: &Fight, _: It) -> Squares {
        match *self {
            Own::Ropes { mid } => fight.round_about(mid.into(), 1),
            Own::Strings { .. } => Squares::NONE,
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        let ring = self.fence(fight, it);
        // (what is thrown bounces off the ropes, too)
        if blow.from == Cause::Hit && ring.has(fight.at(blow.me)) != ring.has(fight.at(blow.foe)) {
            blow.d = 0.0;
            fight.does(it, say("stops").on(blow.me).on(blow.foe));
        }
    }

    fn spoils(&self, fight: &mut Fight, it: It, who: usize, _: Slot, aim: Aim) -> bool {
        let (Aim::Foe(v) | Aim::Dance(v, _) | Aim::At(v, _)) = aim else {
            return false;
        };
        let ring = self.fence(fight, it);
        // (who runs into the ropes doesn't get at anybody behind them)
        let stops = ring.has(fight.at(who)) != ring.has(fight.at(v));
        if stops {
            fight.does(it, say("stops").on(who).on(v));
        }
        stops
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Ropes { mid } if to(mid.into()) != usize::from(mid) => {
                let mid = to(mid.into()) as u8;
                Some(Own::Ropes { mid }.into())
            }
            _ => None,
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match self {
            // (its hit, and a turn of the enemy that is gone)
            Own::Strings { .. } => 1.5,
            Own::Ropes { .. } => 0.3,
        }
    }
}

// ---- Pick toss

/// The most edges it bounces off, and what the hit is worth after none, one, two and three of them.
const EDGES: usize = 3;
const PICK: [f64; EDGES + 1] = [0.7, 1.0, 1.3, 1.6];

/// How the pick of `me` flies towards `dir`: over which squares, its first one too, off how many edges, and whom it hits at
/// the end of that. As a ball on a billiard table it comes off a side on the square beside the last one, and out of a corner
/// the way it came. The side of a gap is an edge like any other.
fn flight(fight: &Fight, me: usize, dir: Dir) -> Option<(Vec<At>, usize, usize)> {
    let next = |q: At, dc: i8, dr: i8| {
        let s = fight.field.sq(q);
        let t = fight.field.stage.find(Sq::new(s.c + dc, s.r + dr))?;
        (!fight.walled(t) && !fight.parted(q, t)).then_some(t)
    };
    let (mut dc, mut dr, mut q) = (dir.dc(), dir.dr(), fight.at(me));
    let (mut path, mut edges) = (vec![q], 0);
    loop {
        if let Some(t) = next(q, dc, dr) {
            q = t;
        } else {
            edges += 1;
            if edges > EDGES {
                return None;
            }
            match (next(q, dc, 0), next(q, 0, dr)) {
                (None, Some(t)) => (q, dc) = (t, -dc),
                (Some(t), None) => (q, dr) = (t, -dr),
                _ => (dc, dr) = (-dc, -dr),
            }
        }
        path.push(q);
        if let Some(foe) = fight.who(q).filter(|&v| fight.against(me, v)) {
            return Some((path, edges, foe));
        }
    }
}

fn hits_somebody(fight: &Fight, me: usize, dir: Dir) -> bool {
    dir.slant() && flight(fight, me, dir).is_some()
}

/// Tells of the `pick`: over which squares, whom it hits, and the direction it set off in.
fn pick_toss(fight: &mut Fight, me: usize, dir: Dir) {
    let Some((path, edges, foe)) = flight(fight, me, dir) else {
        return;
    };
    fight.tell(me, say("pick").on(foe).all(path).n(dir.0.into()));
    fight.hit(me, foe, PICK[edges]);
}

// ---- STRINGS ATTACHED

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `hooks`: on whom. The `strings` come with the same.
fn strings_attached(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassGuitar(Own::Strings { .. })));
    fight.tell(me, say("hooks").on(foe));
    fight.hit(me, foe, 0.4);
    if fight.alive(foe) {
        let own = Own::Strings { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Open, say("strings").on(foe));
    }
}

/// `who` is walked up to a friend, of those it can hit the one with the least health, and hits it with its own attack. If
/// there is none, it is walked up to the Bass Guitar and hits itself. The strings tell that it `dances` and `strikes`: whom.
fn plays_the_puppet(fight: &mut Fight, it: It, who: usize) {
    let (walks, reach) = (fight.walks(who, 3, Walk::USUAL), fight.reach(who).max(1));
    let comes_near = |v: usize| walks.ends.into_iter().any(|q| fight.far(q, v) <= reach);
    let friends = fight.mates(who).only(|v| v != who && comes_near(v));
    let whom = friends.sorted_by(|v| fight.hp(v)).first().unwrap_or(who);
    let to = if whom == who { it.by } else { whom };
    let end = best_of(walks.ends, |q| {
        -f64::from(fight.far(q, to)) - 0.1 * f64::from(walks.steps[q]) - 0.05 * fight.straight(q, fight.at(to))
    });
    fight.does(it, say("dances").on(whom));
    fight.walk(who, walks.path(end.unwrap_or(fight.at(who))), 0.0, None);
    fight.beats(who, 3);
    fight.set_time(fight.now.hit);
    if fight.alive(who) && fight.stays_on(it) {
        fight.does(it, say("strikes").on(whom));
        fight.bites(it, whom, if whom == who { 0.6 } else { 0.8 });
    }
}

// ---- ON THE ROPES

/// When the ropes are tight, and when the enemy flies into one and into the one across from it, against the big beat.
const TIGHT: f64 = -2.0;
const TWANGS: [f64; 2] = [-1.0, -0.5];

/// The middle of a ring round both of them, where there is the most floor for one and the fewest others are in it.
fn ring_round(fight: &Fight, me: usize, foe: usize) -> Option<At> {
    let fits = |&q: &At| fight.far(q, me) <= 1 && fight.far(q, foe) <= 1;
    best_of((0..fight.field.stage.n()).filter(fits), |q| {
        let ring = fight.round_about(q, 1);
        let others = fight.there().only(|v| v != me && v != foe && ring.has(fight.at(v)));
        let off = fight.straight(q, fight.at(me)) + fight.straight(q, fight.at(foe));
        ring.many() as f64 - 2.0 * others.len() as f64 - 0.1 * off
    })
}

fn within_a_ring(fight: &Fight, me: usize) -> Heads {
    let near = fight.near(me, 2);
    near.only(|v| !fight.parted(fight.at(me), fight.at(v)) && ring_round(fight, me, v).is_some())
}

/// The `ropes` come with the square in their middle, the enemy, and its square. They tell of everybody whose hit `stops` there: who, and
/// whom it was meant for.
fn on_the_ropes(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::BassGuitar(Own::Ropes { .. })));
    let Some(mid) = ring_round(fight, me, foe) else { return };
    let (own, at) = (Own::Ropes { mid: mid as u8 }, fight.at(foe));
    fight.later(TIGHT, |fight| {
        fight.comes_to_stay(me, own, Span::Open, say("ropes").on(foe).at(mid).at(at));
    });
    for beat in TWANGS {
        fight.later(beat, |fight| {
            fight.hit(me, foe, 0.3);
        });
    }
    fight.hit(me, foe, 0.9);
}

// ---- SLINGSHOT

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 3)
}

/// Tells of the `shot`: from where to where, and whom. And of those it `bowls` over on its way to the wall.
fn slingshot(fight: &mut Fight, me: usize, foe: usize) {
    let from = fight.at(foe);
    let row = |fight: &Fight, q: At| fight.field.sq(q).r;
    let its = |&q: &At| fight.field.sq(q).c == fight.field.sq(from).c;
    let column: Squares = (0..fight.field.stage.n()).filter(its).collect();
    let lands = |&q: &At| q == from || fight.free(q) && !fight.parted(from, q);
    let to = best_of(column.into_iter().filter(lands), |q| -f64::from(row(fight, q))).unwrap_or(from);
    let others = fight.foes_on(me, column).only(|v| v != foe);
    fight.tell(me, say("shot").on(foe).at(from).at(to));
    if !others.is_empty() {
        fight.tell(me, say("bowls").whom(others));
    }
    // (it is the wall that hurts, so it is there first)
    fight.send(foe, to, Way::AT_ONCE);
    fight.hit(me, foe, 2.1);
    for v in others {
        fight.hit(me, v, 0.8);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// What `v` lost last, in average hits of `me`.
    fn last_share(fight: &Fight, me: usize, v: usize) -> f64 {
        let d = losses(fight, v).last().unwrap().1;
        f64::from(d) / (fight.field.average * fight.field.strength[me])
    }

    #[test]
    fn every_edge_makes_the_pick_bigger() {
        // Straight at it, and round two edges at one it can't get at straight.
        for (tuba, dir, share) in [((4, 5), 1, 0.7), ((4, 3), 1, 1.3), ((4, 3), 7, 1.3)] {
            let mut fight = on_stage(&[("BASS GUITAR", (2, 3)), ("TUBA", tuba)]);
            play_at(&mut fight, 0, Slot::Ability, Aim::Way(Dir(dir)));
            let is = last_share(&fight, 0, 1);
            assert!((is - share).abs() < 0.12, "{is} is not {share}");
        }
        // Never along a row.
        let fight = on_stage(&[("BASS GUITAR", (2, 3)), ("TUBA", (4, 3))]);
        assert!(!fight.act(0, Slot::Ability).aims(&fight, 0).contains(&Aim::Way(Dir(0))));
    }

    #[test]
    fn the_puppet_hits_its_own_friend() {
        let who = [
            ("BASS GUITAR", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 1)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        let play = turn(&mut fight, 2, &[(3, 4)], Some((Slot::Ability, Aim::All)));
        assert_eq!(play, Play::Taken, "it isn't asked");
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!(fight.apart(2, 3), 1, "it was walked up to it");
        assert!((losses(&fight, 0).len(), fight.stays.len()) == (0, 0), "and it is over");
    }

    #[test]
    fn one_alone_hits_itself() {
        let mut fight = on_stage(&[("BASS GUITAR", (0, 3)), ("TUBA", (4, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        walks(&mut fight, 1, &[]);
        assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (2, (1, 3)));
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn nobody_and_nothing_gets_into_the_ring() {
        let who = [
            ("BASS GUITAR", (2, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("EUPHONIUM", (3, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
        assert_eq!(losses(&fight, 2).len(), 3, "two ropes and the neck");
        let ring = fight.round_about(q(&fight, 3, 3), 1);
        let ends = fight.walks(2, 3, Walk::USUAL).ends;
        assert!(ends.into_iter().all(|q| ring.has(q)), "it can't get out");
        assert!(!fight.walks(3, 3, Walk::USUAL).ends.into_iter().any(|q| ring.has(q)));
        let play = turn(&mut fight, 3, &[(2, 5)], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!(play, Play::Spoilt(Slot::Ability), "it bounces off the ropes");
        assert!(losses(&fight, 0).is_empty());
        walks(&mut fight, 0, &[(1, 3)]);
        assert_eq!((sq(&fight, 0), fight.stays.len()), ((1, 3), 0));
    }

    #[test]
    fn it_shoots_one_into_the_wall_and_bowls_the_others_over() {
        let who = [
            ("BASS GUITAR", (4, 6)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 4)),
            ("HARP", (3, 1)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((3, 0), (3, 1)));
        assert!(losses(&fight, 2)[0].1 > 2 * losses(&fight, 3)[0].1);
    }
}
