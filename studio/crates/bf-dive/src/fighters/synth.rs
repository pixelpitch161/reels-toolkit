//! Synth, the glitch: The stage is only a screen to it: it programs the squares, cuts pieces out of the picture and breaks it.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "SYNTH",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Step sequencer",
            "Switches on the square under an enemy up to 4 squares away. Then a bar of light sweeps over the stage, and all squares switched on in the last two rounds go off, under any enemy who stands there.",
        ),
        Move::new(
            "CUT AND PASTE",
            "Frames 2 by 2 squares with an enemy on them, up to 4 squares away, cuts them out and pastes them outside the stage: an island without a bridge. After one round they snap back.",
        ),
        Move::new(
            "SCREENSAVER",
            "An enemy up to 4 squares away floats off on the diagonal, one square on every beat for two turns. It bounces off the edges, and every bounce hurts. If it drifts right into a corner, the corner explodes.",
        ),
        Move::new(
            "WHITE NOISE",
            "The picture breaks: every row with an enemy slips sideways, up to 3 squares. That hurts; but whoever slides out on one side and comes back in on the other is hurt twice as much.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_four, step_sequencer),
        Act::Own(frames, cut_and_paste),
        Act::Own(ways_off, screensaver),
        Act::All(anybody, white_noise),
    ])
    .lead(|slot, steps| match slot {
        Slot::Ability | Slot::Lv2 => begins(steps),
        Slot::Lv3 | Slot::Low => 0.0,
    }),
);

/// How many beats before the big one it switches a square on or frames a piece, after so many steps.
fn begins(steps: u8) -> f64 {
    if steps < 2 { 2.0 } else { 1.5 }
}

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// A square that Step sequencer has switched on.
    Pad {
        /// Which.
        at: u8,
        /// How many turns of its fighter it has been there for.
        turns: u8,
    },
    /// What CUT AND PASTE has cut out of the stage.
    Island(Squares),
    /// Whom SCREENSAVER has set adrift.
    Drift(Drift),
}

/// Somebody that floats over the stage on the diagonal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drift {
    /// Who.
    on: u8,
    /// Where it is, over a gap or somebody's head too. (Its square is the last one with room for it on its way.)
    over: Sq,
    /// Which way it goes on, columns and rows.
    way: (i8, i8),
    /// How many beats are left.
    left: u8,
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Drift(drift) => Some(drift.on.into()),
            _ => None,
        }
    }

    fn fence(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Island(squares) => squares,
            _ => Squares::NONE,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Pad { at, turns } if to(at.into()) != usize::from(at) => {
                let at = to(at.into()) as u8;
                Some(Own::Pad { at, turns }.into())
            }
            _ => None,
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Island(squares) = *self
            && who == it.by
        {
            snaps_back(fight, it, squares);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Pad { at, turns } = *self
            && who == it.by
            && fight.now.sn > it.born
        {
            if turns + 1 == ROUNDS {
                fight.end(it);
            } else {
                fight.becomes(it, Own::Pad { at, turns: turns + 1 });
            }
        }
    }

    /// (who is adrift lifts off on the big beat, and is a square further with the next one)
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        match *self {
            Own::Drift(drift) if fight.now.sn > it.born => {
                let next = drift.next(fight);
                fight.becomes(it, Own::Drift(next));
                next.settles(fight);
                next.arrives(fight, it, drift);
            }
            Own::Island(squares) if beat % 3 == 1 && squares.has(fight.at(who)) => outside(fight, it.by, squares),
            _ => {}
        }
    }

    /// (whatever sends it elsewhere sends it on from there)
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        if let Own::Drift(drift) = *self
            && who == usize::from(drift.on)
        {
            let over = fight.field.sq(to);
            fight.becomes(it, Own::Drift(Drift { over, ..drift }));
            fight.does(it, say("shoved").at(to));
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Drift(drift) if usize::from(drift.on) == who => Takes::Walk,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        if let Own::Drift(drift) = *self {
            drifts_through_its_turn(fight, it, who, drift);
        }
    }

    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        if let Own::Drift(drift) = *self
            && who == usize::from(drift.on)
        {
            limits.steps = 0;
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Pad { at, turns } => {
                let near = fight.near_to(it.by, at.into(), 1).len() as f64;
                f64::from(ROUNDS - turns) * (0.04 + 0.08 * near)
            }
            Own::Island(squares) => 0.7 * fight.foes_on(it.by, squares).len() as f64,
            Own::Drift(drift) => 0.1 + drift.still_costs(fight),
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

// ---- Step sequencer

/// How many of its next turns a square stays on for.
const ROUNDS: u8 = 2;

/// Switches on the square under `foe`: that is a `pad` from then on. Then a `bar` of light comes from the side that is
/// further from there: how many beats it takes for a column, below 0 when it runs to the left. It is on the new square on
/// the big beat, and every square it passes `jumps`.
fn step_sequencer(fight: &mut Fight, me: usize, foe: usize) {
    let (new, on) = (fight.at(foe), begins(fight.now.steps));
    fight.later(-on, |fight| {
        let old = its_pads(fight, me).find(|&(_, at)| at == new);
        if let Some((it, _)) = old {
            fight.end(it);
        }
        let own = Own::Pad {
            at: new as u8,
            turns: 0,
        };
        fight.comes_to_stay(me, own, Span::Open, say("pad").at(new).on(foe));
    });
    let column = |q: At| f64::from(fight.field.sq(q).c);
    let (left, right) = (column(new), f64::from(fight.field.stage.map.w()) - 1.0 - column(new));
    let far = left.max(right) + 0.7;
    let beats = (0.25_f64).min((on - 0.2) / far) * if left >= right { 1.0 } else { -1.0 };
    let mut pads: Vec<(It, At, f64)> = its_pads(fight, me)
        .map(|(it, at)| (it, at, (column(at) - column(new)) * beats))
        .collect();
    pads.sort_by(|a, b| a.2.total_cmp(&b.2));
    fight.tell(me, say("bar").at(new).n(beats));
    for (it, at, when) in pads {
        fight.later(when, |fight| {
            fight.does(it, say("jumps"));
            if at == new {
                fight.hit(me, foe, 0.9);
                return;
            }
            for v in fight.near_to(me, at, 1) {
                let on_it = fight.body(v).has(at);
                fight.hit(me, v, if on_it { 0.5 } else { 0.2 });
            }
        });
    }
}

/// The squares `me` has switched on.
fn its_pads(fight: &Fight, me: usize) -> impl Iterator<Item = (It, At)> + '_ {
    fight.stays_of(me).filter_map(|(it, own)| match own {
        All::Synth(Own::Pad { at, .. }) => Some((it, usize::from(at))),
        _ => None,
    })
}

// ---- CUT AND PASTE

/// The piece of 2 by 2 squares with the one of `foe` in the corner that is furthest from `dir`: as much of it as there is.
fn piece(fight: &Fight, foe: usize, dir: Dir) -> Squares {
    let s = fight.field.sq(fight.at(foe));
    let corners = [(0, 0), (dir.dc(), 0), (0, dir.dr()), (dir.dc(), dir.dr())];
    let there = corners.map(|(c, r)| fight.field.stage.find(Sq::new(s.c + c, s.r + r)));
    there.into_iter().flatten().collect()
}

/// Every enemy up to 4 squares away with every piece round it that is as whole as there is one, with nobody of its own side.
fn frames(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut all = Vec::new();
    for foe in within_four(fight, me) {
        let ours = |some: Squares| fight.mates(me).into_iter().any(|v| some.has(fight.at(v)));
        let good = |a: u8| {
            Some(piece(fight, foe, Dir(a)))
                .filter(|&some| !ours(some))
                .map(|some| (a, some.many()))
        };
        let some: Vec<(u8, usize)> = [1, 3, 5, 7].into_iter().filter_map(good).collect();
        let most = some.iter().map(|s| s.1).max().unwrap_or(0);
        all.extend(
            some.into_iter()
                .filter(|s| s.1 == most)
                .map(|(a, _)| Aim::Dance(foe, Dir(a))),
        );
    }
    all
}

/// Puts a `frame` round the piece, and on the big beat that is an `island`.
fn cut_and_paste(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let squares = piece(fight, foe, dir);
    let there = fight.foes_on(me, squares);
    let on = begins(fight.now.steps);
    fight.later(-on, |fight| {
        fight.tell(me, say("frame").all(squares).whom(there));
    });
    // (what it has switched on goes along)
    let pads: Vec<(It, At)> = its_pads(fight, me).filter(|p| squares.has(p.1)).collect();
    let lie = || say("pads").all(pads.iter().map(|p| p.1));
    fight.tell(me, lie());
    for &(pad, _) in &pads {
        fight.later(-0.5 * on, |fight| fight.does(pad, say("leaves")));
    }
    let it = fight.comes_to_stay(
        me,
        Own::Island(squares),
        Span::Open,
        say("island").all(squares).whom(there),
    );
    fight.does(it, lie());
    outside(fight, me, squares);
    for v in there {
        fight.hit(me, v, 0.8);
    }
}

/// The piece hangs before the stage: tells of the front squares of its columns, so that they are in the picture.
fn outside(fight: &mut Fight, me: usize, squares: Squares) {
    let sq = |q: At| fight.field.sq(q);
    let columns = |q: At| squares.into_iter().any(|p| sq(p).c == sq(q).c);
    let all: Vec<At> = (0..fight.field.stage.n()).filter(|&q| columns(q)).collect();
    let front = |&q: &At| !all.iter().any(|&p| sq(p).c == sq(q).c && sq(p).r > sq(q).r);
    fight.tell(me, say("outside").all(all.iter().copied().filter(front)));
}

/// The piece jumps back into its hole: tells whom that `slams`.
fn snaps_back(fight: &mut Fight, it: It, squares: Squares) {
    outside(fight, it.by, squares);
    let there = fight.foes_on(it.by, squares);
    fight.does(it, say("slams").whom(there));
    let pads: Vec<(It, At)> = its_pads(fight, it.by).filter(|p| squares.has(p.1)).collect();
    for (pad, _) in pads {
        fight.does(pad, say("is_back"));
    }
    for v in there {
        fight.bites(it, v, 0.4);
    }
    fight.end(it);
}

// ---- SCREENSAVER

/// How many beats somebody drifts.
const DRIFTS: u8 = 8;

impl Drift {
    /// Where it is a beat later.
    fn next(self, fight: &Fight) -> Drift {
        let map = &fight.field.stage.map;
        let on = |v: i8, d: i8, n: u8| {
            let v = v + d;
            let turns = if d > 0 { v + 1 >= n as i8 } else { v <= 0 };
            (v, if turns { -d } else { d })
        };
        let (c, dc) = on(self.over.c, self.way.0, map.w());
        let (r, dr) = on(self.over.r, self.way.1, map.h());
        Drift {
            over: Sq::new(c, r),
            way: (dc, dr),
            left: self.left.saturating_sub(1),
            ..self
        }
    }

    /// At how many edges it has turned since it was as `before`.
    fn turned(self, before: Drift) -> u8 {
        u8::from(self.way.0 != before.way.0) + u8::from(self.way.1 != before.way.1)
    }

    /// Its square is the one below it, if there is one with room for it.
    fn settles(self, fight: &mut Fight) {
        let below = fight.field.stage.find(self.over);
        if let Some(q) = below.filter(|&q| fight.free(q)) {
            fight.send(self.on.into(), q, Way::AT_ONCE);
        }
    }

    /// It `glides` to where it is now: says over which column and row (100 each) that is. At an edge it `bounces`, and in a
    /// `corner` it is over.
    fn arrives(self, fight: &mut Fight, it: It, before: Drift) {
        let (on, turned) = (usize::from(self.on), self.turned(before));
        let place = 100.0 * f64::from(self.over.r) + f64::from(self.over.c);
        fight.does(it, say("glides").n(place));
        if turned > 0 {
            let (name, share) = if turned == 1 { ("bounces", 0.4) } else { ("corner", 1.2) };
            fight.does(it, say(name).n(place));
            fight.bites(it, on, share);
        }
        if turned == 2 || self.left == 0 {
            fight.end(it);
        }
    }

    /// What is still in front of it, in average hits.
    fn still_costs(mut self, fight: &Fight) -> f64 {
        let mut all = 0.0;
        while self.left > 0 {
            let next = self.next(fight);
            match next.turned(self) {
                0 => {}
                1 => all += 0.4,
                _ => return all + 1.2,
            }
            self = next;
        }
        all
    }
}

/// Every enemy up to 4 squares away that isn't adrift, with all the ways it can go off.
fn ways_off(fight: &Fight, me: usize) -> Vec<Aim> {
    let map = &fight.field.stage.map;
    let adrift = |v: usize| {
        let mut all = fight.stays.iter();
        all.any(|s| matches!(s.own, All::Synth(Own::Drift(drift)) if usize::from(drift.on) == v))
    };
    let some = within_four(fight, me).only(|v| !adrift(v));
    let on = |v: i8, n: u8| (0..n as i8).contains(&v);
    let mut all = Vec::new();
    for foe in some {
        let s = fight.field.sq(fight.at(foe));
        let ways = [1, 3, 5, 7].map(Dir).into_iter();
        let ways = ways.filter(|dir| on(s.c + dir.dc(), map.w()) && on(s.r + dir.dr(), map.h()));
        all.extend(ways.map(|dir| Aim::Dance(foe, dir)));
    }
    all
}

/// It lifts off and `drifts`.
fn screensaver(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let drift = Drift {
        on: foe as u8,
        over: fight.field.sq(fight.at(foe)),
        way: (dir.dc(), dir.dr()),
        left: DRIFTS,
    };
    fight.comes_to_stay(
        me,
        Own::Drift(drift),
        Span::Open,
        say("drifts").at(fight.at(foe)).on(foe),
    );
    fight.hit(me, foe, 0.5);
}

/// Its own turn: it goes on drifting up to the big beat. (For the rules it is where it gets by then from the start, so that it
/// can do there whatever takes a while.)
fn drifts_through_its_turn(fight: &mut Fight, it: It, who: usize, mut drift: Drift) {
    let from = fight.now.hit - 4.0;
    let (mut ahead, mut turned) = (drift, 0);
    for _ in 1..4 {
        if ahead.left > 0 && turned < 2 {
            let next = ahead.next(fight);
            turned = next.turned(ahead);
            ahead = next;
            ahead.settles(fight);
        }
    }
    for k in 1..4 {
        fight.beats(who, k);
        if !fight.stays_on(it) {
            continue;
        }
        fight.set_time(from + f64::from(k));
        let next = drift.next(fight);
        fight.becomes(it, Own::Drift(next));
        next.arrives(fight, it, drift);
        drift = next;
    }
}

// ---- WHITE NOISE

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// When the picture is whole again.
const WHOLE: f64 = 0.9;

/// Every row with an enemy `slips` as many of its squares to the right as that says, below 0 to the left: it tells of those
/// that do. Whoever slides out at one end and comes in again at the other goes `round`.
fn white_noise(fight: &mut Fight, me: usize) {
    let mut moved: Vec<(At, At)> = Vec::new();
    for r in 0..fight.field.stage.map.h() as i8 {
        let all: Vec<At> = (0..fight.field.stage.n())
            .filter(|&q| fight.field.sq(q).r == r)
            .collect();
        let there = fight.foes_on(me, all.iter().copied().collect());
        if there.is_empty() {
            continue;
        }
        // (what stands in it stays where it is, and what has a fence round it: the others slip past)
        let fenced = |q: At| fight.stood.fences.iter().any(|f| f.has(q));
        let slips = |&q: &At| (fight.who(q).is_some() || fight.free(q)) && !fenced(q);
        let row: Vec<At> = all.iter().copied().filter(slips).collect();
        let (n, place) = (row.len() as i8, |v: usize| row.iter().position(|&q| q == fight.at(v)));
        let goes_round = |v: usize, by: i8| place(v).is_some_and(|i| !(0..n).contains(&(i as i8 + by)));
        let ways = [-3, -2, -1, 1, 2, 3].into_iter().filter(|by: &i8| by.abs() < n);
        // (as many of them as there can, as far as it goes, and the next row the other way)
        let by = best_of(ways, |by| {
            let round = there.only(|v| goes_round(v, by)).len() as f64;
            let other_way = (by > 0) == (r % 2 == 0);
            round + 0.1 * f64::from(by.abs()) + if other_way { 0.05 } else { 0.0 }
        });
        let by = by.unwrap_or(0);
        let round = there.only(|v| goes_round(v, by));
        fight.tell(me, say("slips").all(row.iter().copied()).n(by.into()));
        fight.tell(me, say("round").whom(round).n(by.into()));
        let to = |i: usize| row[(i as i8 + by).rem_euclid(n) as usize];
        moved.extend(row.iter().enumerate().map(|(i, &q)| (q, to(i))).filter(|m| m.0 != m.1));
        for v in there {
            fight.hit(me, v, if round.has(v) { 2.4 } else { 1.2 });
        }
    }
    fight.later(WHOLE, |fight| fight.carry(&moved, Way::AT_ONCE));
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// It is 0 with a friend, against two others.
    fn four(third: (i8, i8), fourth: (i8, i8)) -> Fight {
        on_stage(&[("SYNTH", (3, 3)), ("OBOE", (0, 6)), ("TUBA", third), ("HARP", fourth)])
    }

    #[test]
    fn the_squares_stay_on_and_go_off_with_the_next_ones() {
        let mut fight = four((5, 3), (6, 6));
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), fight.stays.len()), (1, 1));
        // The other one walks onto the old square, and the first one next to it.
        walks(&mut fight, 2, &[(5, 4)]);
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(6, 5), (6, 4), (5, 3)]);
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (3, 1));
        assert_eq!(fight.stays.len(), 2);
        // Two of its turns later the first one is off, and one after that the second.
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(3))));
        assert_eq!(fight.stays.len(), 2, "the new one is where the first one was");
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn who_is_cut_out_stays_on_its_island_for_a_round() {
        let mut fight = four((5, 3), (5, 5));
        play_at(&mut fight, 0, Slot::Lv2, Aim::Dance(2, Dir(1)));
        assert_eq!(losses(&fight, 2).len(), 1);
        let ends = fight.walks(2, 3, Walk::USUAL).ends;
        assert_eq!(ends.len(), 4, "it gets round its four squares, and that's it");
        assert!(!fight.walks(3, 5, Walk::USUAL).ends.has(q(&fight, 6, 4)));
        walks(&mut fight, 2, &[(6, 3)]);
        walks(&mut fight, 0, &[]);
        assert_eq!(losses(&fight, 2).len(), 2, "it slams back");
        assert!(fight.stays.is_empty() && fight.walks(2, 3, Walk::USUAL).ends.len() > 4);
    }

    #[test]
    fn it_drifts_a_square_a_beat_and_bounces_off_the_edges() {
        let mut fight = four((5, 3), (3, 5));
        // (down to the right, and there it turns to the left)
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(1)));
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((5, 3), 1));
        // Its own turn: it can't steer.
        walks(&mut fight, 2, &[(4, 3)]);
        // (6, 4), (5, 5), (4, 6), and right after its move (3, 5): somebody is there.
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((4, 6), 3));
        walks(&mut fight, 1, &[]);
        assert_eq!(sq(&fight, 2), (1, 1), "over somebody's head");
        assert!(fight.stays.is_empty() && fight.most_steps(2) == 3, "it is down again");
    }

    #[test]
    fn in_a_corner_it_explodes() {
        let mut fight = four((4, 4), (0, 0));
        play_at(&mut fight, 0, Slot::Lv3, Aim::Dance(2, Dir(1)));
        walks(&mut fight, 3, &[]);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((6, 6), 2));
        assert!(fight.stays.is_empty());
        let all = losses(&fight, 2);
        assert!(all[1].1 > 2 * all[0].1);
    }

    #[test]
    fn a_row_slips_and_who_goes_round_the_edge_is_hurt_twice_as_much() {
        let mut fight = four((5, 1), (3, 5));
        play_at(&mut fight, 0, Slot::Low, Aim::All);
        assert_eq!(sq(&fight, 2), (1, 1), "out on the right, in on the left");
        assert_eq!(sq(&fight, 3).1, 5);
        assert_ne!(sq(&fight, 3).0, 3);
        assert_eq!(
            (sq(&fight, 0), sq(&fight, 1)),
            ((3, 3), (0, 6)),
            "their rows stand still"
        );
        let (round, straight) = (losses(&fight, 2)[0].1, losses(&fight, 3)[0].1);
        assert!(f64::from(round) > 1.6 * f64::from(straight));
    }
}
