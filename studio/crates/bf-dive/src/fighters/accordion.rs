//! Accordion, the folder: Nothing stays flat: it folds the floor, the enemy, and in the end the whole stage.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "ACCORDION",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Short cut",
            "Folds up the floor between itself and an enemy up to 4 squares away in a row, until the enemy bumps into it. Then the floor springs flat and everybody is back in place. Enemies in between get pinched.",
        ),
        Move::new(
            "PAPER DOLLS",
            "Folds up an enemy up to 3 squares away, snips, and pulls out a chain: three paper copies stand beside it for two rounds, wherever there is room. A hit on a copy tears it and hurts the real one.",
        ),
        Move::new(
            "DA CAPO",
            "Clips a bellows between an enemy up to 4 squares away and the square it stands on. On its next turn it walks off, and just before it strikes the bellows snaps it back to where it started.",
        ),
        Move::new(
            "PAGE TURNER",
            "Lifts one half of the stage like the page of a book and claps it down on the other half. Every enemy on it is slammed onto the square opposite, and onto whoever stands there. The half swings back empty.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(at_the_end_of_a_row, short_cut),
        Act::Foe(within_three, paper_dolls),
        Act::Foe(within_four, da_capo),
        Act::Way(somebody_on_the_page, page_turner),
    ])
    .walk(Slot::Lv2, Walk::far(1))
    .walk(Slot::Low, Walk::far(1))
    // (the enemy is folded on beat 2, and the stage opens on beat 2)
    .lead(|slot, _| match slot {
        Slot::Ability => 1.0,
        Slot::Lv2 | Slot::Low => 2.0,
        Slot::Lv3 => 0.0,
    }),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The paper copies of PAPER DOLLS.
    Dolls {
        /// Of whom.
        on: u8,
        /// Where they stand, as far as they aren't torn.
        copies: Squares,
    },
    /// The bellows of DA CAPO.
    Bellows {
        /// Whose back it holds.
        on: u8,
        /// The square it is bolted to.
        at: u8,
    },
}

/// What a copy does to the real one when it is torn.
const RIP: f64 = 0.45;
/// What it does when the bellows snap back.
const TWANG: f64 = 0.5;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Dolls { on, .. } | Own::Bellows { on, .. } => Some(on.into()),
        }
    }

    /// The copies stay where they are when the real one moves, and one on whose square it stands makes room for it.
    fn moved(&self, fight: &mut Fight, _: It, who: usize, _: At, _: At, _: How) {
        if let Own::Dolls { on, copies } = *self
            && usize::from(on) == who
        {
            fight.spread(who, copies);
        }
    }

    /// Whoever hits it from where a copy is nearer than the real one hits that copy, and tears it.
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, _: u16) {
        let Own::Dolls { on, copies } = *self else { return };
        if usize::from(on) != blow.foe || blow.from != Cause::Hit || !fight.against(blow.me, blow.foe) {
            return;
        }
        let from = fight.at(blow.me);
        let far = |q: At| f64::from(fight.dist(from, q)) + 0.1 * fight.straight(from, q);
        let there = copies.both(fight.of(blow.foe).also);
        let Some(nearest) = best_of(there, |q| -far(q)) else {
            return;
        };
        if far(nearest) < far(fight.at(blow.foe)) {
            tear(fight, it, Squares::just(nearest), 0.0);
        }
    }

    /// However far it has walked: the bellows pull it back just before it strikes.
    fn spoils(&self, fight: &mut Fight, it: It, who: usize, slot: Slot, aim: Aim) -> bool {
        let Own::Bellows { on, at } = *self else { return false };
        if usize::from(on) != who || fight.at(who) == usize::from(at) {
            return false;
        }
        // (it has just arrived when its move begins long before the big beat)
        let lead = fight.lead(who, slot, fight.now.steps);
        let when = if lead > 0.0 { -lead } else { -0.24 };
        fight.later(when, |fight| snap(fight, it, who, at.into()));
        let misses = !fight.alive(who) || !fight.act(who, slot).aims(fight, who).contains(&aim);
        if misses && fight.alive(who) {
            fight.does(it, say("thin air").at(fight.at(who)).on(who));
        }
        fight.end(it);
        misses
    }

    /// (One that doesn't strike is pulled back at the end of its turn.)
    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Bellows { on, at } = *self else { return };
        if usize::from(on) != who {
            return;
        }
        if fight.at(who) != usize::from(at) {
            snap(fight, it, who, at.into());
        }
        fight.end(it);
    }

    fn ends(&self, fight: &mut Fight, _: It) {
        if let Own::Dolls { on, .. } = *self {
            fight.spread(on.into(), Squares::NONE);
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let go = |q: At| to(q);
        Some(match *self {
            Own::Dolls { on, copies } => Own::Dolls {
                on,
                copies: copies.map(go).collect(),
            }
            .into(),
            Own::Bellows { on, at } => Own::Bellows {
                on,
                at: go(at.into()) as u8,
            }
            .into(),
        })
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match self {
            // (not all of them will be torn)
            Own::Dolls { copies, .. } => 0.3 * copies.many() as f64,
            // (its snap, and a strike into thin air)
            Own::Bellows { .. } => TWANG + 0.35,
        }
    }
}

/// These copies are torn, and the real one feels every one of them. `by`: 1 more than who has folded them in, or 0.
fn tear(fight: &mut Fight, it: It, gone: Squares, by: f64) {
    let own = fight.stays.iter().find(|s| s.id == it.id).map(|s| s.own);
    let Some(All::Accordion(Own::Dolls { on, copies })) = own else {
        return;
    };
    let (gone, left) = (copies.both(gone), copies.without(gone));
    if gone.none() {
        return;
    }
    let who = usize::from(on);
    fight.becomes(it, Own::Dolls { on, copies: left });
    fight.does(it, say("rip").all(gone).on(who).n(by));
    fight.spread(who, left);
    for _ in gone {
        if fight.alive(who) {
            fight.bites(it, who, RIP);
        }
    }
    if left.none() {
        fight.end(it);
    }
}

/// Twang: back to where the bellows are bolted down, or as near as there is room.
fn snap(fight: &mut Fight, it: It, who: usize, at: At) {
    let from = fight.at(who);
    let back = if fight.free(at) {
        Some(at)
    } else {
        best_of(fight.spots(at, FAR), |q| -fight.straight(q, at))
    };
    fight.does(it, say("snaps").at(from).at(back.unwrap_or(from)).on(who));
    if let Some(back) = back {
        fight.send(who, back, Way::slides(0.2));
    }
    fight.later(0.2, |fight| {
        fight.bites(it, who, TWANG);
    });
}

// ---- Short cut

/// The row in which `foe` stands, and its place there, from 0. Or the shortest one up to the last of its copies in it.
fn its_row(fight: &Fight, me: usize, foe: usize) -> Option<(Vec<At>, usize)> {
    let mut best: Option<(Vec<At>, usize)> = None;
    for dir in [0, 2, 4, 6].map(Dir) {
        let row: Vec<At> = fight.row(fight.at(me), dir, Line::runs(4)).into_iter().collect();
        let real = row.iter().position(|&q| q == fight.at(foe));
        let copy = row.iter().rposition(|&q| fight.body(foe).has(q));
        if real.is_some() {
            return real.map(|n| (row, n));
        }
        if let Some(n) = copy
            && best.as_ref().is_none_or(|b| n < b.1)
        {
            best = Some((row, n));
        }
    }
    best
}

fn at_the_end_of_a_row(fight: &Fight, me: usize) -> Heads {
    let foes = fight.foes(me);
    foes.only(|v| its_row(fight, me, v).is_some())
}

/// The floor in between `folds` up, with whoever stands on it, till the last one bumps into the keys.
fn short_cut(fight: &mut Fight, me: usize, foe: usize) {
    let Some((row, n)) = its_row(fight, me, foe) else {
        return;
    };
    let folded: Squares = row.iter().copied().take(n).collect();
    let say = row.iter().take(n).fold(say("folds").at(row[n]), |say, &q| say.at(q));
    // (who is at the end, and everybody else who stands on it)
    let with = fight.there().only(|v| v != foe && folded.has(fight.at(v)));
    fight.tell(me, with.into_iter().fold(say.on(foe), |say, v| say.on(v)));
    let whole = folded.and(Squares::just(row[n]));
    let pinched = fight.foes_on(me, folded).only(|v| v != foe);
    // (all paper in that row is folded in with it)
    let dolls: Vec<It> = fight
        .stays
        .iter()
        .filter(|s| matches!(s.own, All::Accordion(Own::Dolls { on, copies }) if !copies.both(whole).none() && fight.against(me, on.into())))
        .map(|s| s.it())
        .collect();
    for it in dolls {
        tear(fight, it, whole, 1.0 + me as f64);
    }
    if fight.alive(foe) {
        fight.hit(me, foe, 1.0);
    }
    for v in pinched {
        if fight.alive(v) {
            fight.hit(me, v, 0.5);
        }
    }
}

// ---- PAPER DOLLS

/// Not somebody who is on many squares already.
fn within_three(fight: &Fight, me: usize) -> Heads {
    let paper = |v: usize| {
        let its = |own: &All| matches!(own, All::Accordion(Own::Dolls { on, .. }) if usize::from(*on) == v);
        fight.stays.iter().any(|s| its(&s.own))
    };
    fight
        .near(me, 3)
        .only(|v| (fight.of(v).also.none() || paper(v)) && !fight.of(v).dug)
}

/// Where the chain of copies of `foe` stands: up to three squares, one next to the other, rather in one line along the row.
fn chain(fight: &Fight, foe: usize) -> Vec<At> {
    let mut best: (f64, Vec<At>) = (f64::MIN, Vec::new());
    for dir in (0..8).map(Dir) {
        let (mut dir, mut q, mut all, mut bends) = (dir, fight.at(foe), Vec::new(), 0.0);
        let level = f64::from(dir.dr().abs());
        for _ in 0..3 {
            let next = [0, 1, -1, 2, -2].map(|k| dir.turned(k)).into_iter().find_map(|d| {
                fight
                    .step(q, d)
                    .filter(|t| fight.free(*t) && !all.contains(t))
                    .map(|t| (d, t))
            });
            let Some((d, t)) = next else { break };
            bends += f64::from(u8::from(d != dir));
            (dir, q) = (d, t);
            all.push(t);
        }
        let good = 10.0 * all.len() as f64 - 2.0 * bends - level;
        if good > best.0 {
            best = (good, all);
        }
    }
    best.1
}

/// It is folded up, cut, and pulled open: the `dolls`, in their order from the real one on.
fn paper_dolls(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|_, own| matches!(own, All::Accordion(Own::Dolls { on, .. }) if usize::from(*on) == foe));
    fight.hit(me, foe, 0.5);
    let row = chain(fight, foe);
    if !fight.alive(foe) || row.is_empty() {
        fight.tell(me, say("folds up").at(fight.at(foe)).on(foe));
        return;
    }
    let copies: Squares = row.iter().copied().collect();
    let say = row.iter().fold(say("dolls").at(fight.at(foe)), |say, &q| say.at(q));
    fight.comes_to_stay(me, Own::Dolls { on: foe as u8, copies }, Span::Rounds(2), say.on(foe));
    fight.spread(foe, copies);
}

// ---- DA CAPO

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The `bellows` bite into its back, and are bolted to the square it stands on.
fn da_capo(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|_, own| matches!(own, All::Accordion(Own::Bellows { on, .. }) if usize::from(*on) == foe));
    let at = fight.at(foe);
    fight.hit(me, foe, 0.9);
    if fight.alive(foe) {
        let own = Own::Bellows {
            on: foe as u8,
            at: at as u8,
        };
        fight.comes_to_stay(me, own, Span::Open, say("bellows").at(at).on(foe));
    }
}

// ---- PAGE TURNER

/// The half of the stage that goes over towards `dir` (right or left), and where each of its squares comes down.
fn page(fight: &Fight, dir: Dir) -> Vec<(At, Option<At>)> {
    let stage = &fight.field.stage;
    let w = stage.map.w() as i8;
    let half = w / 2;
    let right = dir.dc() > 0;
    let inside = |q: At| {
        let c = fight.field.sq(q).c;
        if right { c < half } else { c >= w - half }
    };
    // (it goes over along its inner edge)
    let twice = if right { 2 * half - 1 } else { 2 * (w - half) - 1 };
    (0..stage.n())
        .filter(|&q| inside(q))
        .map(|q| {
            let sq = fight.field.sq(q);
            let over = Sq {
                c: twice - sq.c,
                r: sq.r,
            };
            (q, stage.find(over))
        })
        .collect()
}

fn somebody_on_the_page(fight: &Fight, me: usize, dir: Dir) -> bool {
    let sides = dir.dr() == 0;
    sides && {
        let all: Squares = page(fight, dir).into_iter().map(|l| l.0).collect();
        !on_it(fight, me, all).is_empty()
    }
}

/// The enemies who stand on one of these squares themselves.
fn on_it(fight: &Fight, me: usize, all: Squares) -> Heads {
    fight.foes(me).only(|v| all.has(fight.at(v)) && !fight.of(v).dug)
}

/// It `turns` the page, and everybody on it is slammed onto the square opposite, or the nearest floor.
fn page_turner(fight: &mut Fight, me: usize, dir: Dir) {
    let page = page(fight, dir);
    let all: Squares = page.iter().map(|l| l.0).collect();
    let under: Squares = page.iter().filter_map(|l| l.1).collect();
    let (on, below) = (on_it(fight, me, all), fight.foes_on(me, under));
    let below = below.only(|v| !on.has(v));
    let turns = say("turns").all(all).whom(on).n(f64::from(u8::from(dir.dc() > 0)));
    fight.tell(me, turns);
    let mut taken = Squares::NONE;
    let mut go = Vec::new();
    for v in on {
        let from = fight.at(v);
        let over = page.iter().find(|l| l.0 == from).and_then(|l| l.1);
        // (a gap opposite: as near to it as there is floor)
        let sq = fight.field.sq(from);
        let near = |q: At| {
            let (a, c) = (fight.field.sq(q), fight.field.stage.map.w() as i8 - 1 - sq.c);
            -(f64::from(a.c - c).powi(2) + f64::from(a.r - sq.r).powi(2))
        };
        let free = |q: &At| fight.free(*q) && !taken.has(*q) && !all.has(*q);
        let to = over.filter(free).or_else(|| {
            let spots: Squares = (0..fight.field.stage.n()).filter(free).collect();
            best_of(spots, |q| over.map_or(near(q), |o| -fight.straight(q, o)))
        });
        if let Some(to) = to {
            taken.add(to);
            go.push((v, to, Way::AT_ONCE));
        }
    }
    let slam = say("claps")
        .all(go.iter().map(|g| g.1))
        .whom(go.iter().map(|g| g.0).collect());
    fight.tell(me, slam);
    fight.send_all(&go);
    let share = f64::max(2.4 / on.len().max(1) as f64, 1.0);
    for v in on {
        fight.hit(me, v, share);
    }
    for v in below {
        fight.hit(me, v, 0.8);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn told(fight: &Fight, what: &str) -> usize {
        let named = |e: &&crate::record::Event| matches!(&e.what, What::Does { name, .. } if name == what);
        log(fight).iter().filter(named).count()
    }

    #[test]
    fn the_floor_folds_up_to_the_end_of_the_row() {
        let who = [
            ("ACCORDION", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (5, 3)),
            ("HARP", (3, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        let (far, between) = (losses(&fight, 2)[0].1, losses(&fight, 3)[0].1);
        assert!(far > between, "bonk: {far}, pinched: {between}");
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((5, 3), (3, 3)), "and back in place");
        let aims = |fight: &Fight| fight.act(0, Slot::Ability).aims(fight, 0);
        assert_eq!(aims(&fight).len(), 2);
        // Not over the corner, and not five squares away.
        let mut fight = on_stage(&[("ACCORDION", (1, 1)), ("TUBA", (2, 2))]);
        assert!(aims(&fight).is_empty());
        let far = q(&fight, 6, 1);
        fight.send(1, far, Way::AT_ONCE);
        assert!(aims(&fight).is_empty());
    }

    #[test]
    fn whoever_tears_a_paper_doll_hurts_the_real_one() {
        let mut fight = on_stage(&[("ACCORDION", (1, 3)), ("TUBA", (2, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        let copies = |fight: &Fight| fight.of(1).also;
        assert_eq!(
            copies(&fight).into_iter().collect::<Vec<At>>(),
            [(3, 3), (4, 3), (5, 3)].map(|(c, r)| q(&fight, c, r)),
            "a chain along the row"
        );
        // It walks away from them, and they stay.
        fight.now.sn += 1;
        let there = q(&fight, 2, 5);
        fight.send(1, there, Way::AT_ONCE);
        assert_eq!(copies(&fight).many(), 3);
        // Whoever stands nearer to a copy tears it.
        fight.now.sn += 1;
        fight.hit(0, 1, 1.0);
        assert_eq!(
            (copies(&fight).many(), told(&fight, "rip"), losses(&fight, 1).len()),
            (2, 1, 3)
        );
        // And the ones in a row are folded in all at once.
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!((copies(&fight).many(), losses(&fight, 1).len()), (0, 6));
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn the_bellows_pull_it_back_before_it_strikes() {
        let mut fight = on_stage(&[("ACCORDION", (0, 3)), ("ACCORDION", (4, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let strikes = Some((Slot::Lv2, Aim::Foe(0)));
        turn(&mut fight, 1, &[(3, 3)], strikes);
        assert_eq!((sq(&fight, 1), told(&fight, "snaps")), ((4, 3), 1));
        assert_eq!(losses(&fight, 1).len(), 2, "the bite and the twang");
        assert_eq!((losses(&fight, 0).len(), told(&fight, "thin air")), (0, 1));
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn one_half_of_the_stage_claps_down_on_the_other() {
        let who = [
            ("ACCORDION", (3, 0)),
            ("OBOE", (1, 1)),
            ("TUBA", (0, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(0)));
        // (seven columns: the page is three of them, and comes down on the next three)
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((5, 2), 1), "beside the Harp");
        assert_eq!(
            (sq(&fight, 3), losses(&fight, 3).len()),
            ((5, 3), 1),
            "it stood underneath"
        );
        assert_eq!(
            (sq(&fight, 1), losses(&fight, 1).len()),
            ((1, 1), 0),
            "a friend swings back with it"
        );
    }
}
