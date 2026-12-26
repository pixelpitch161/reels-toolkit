//! Contra-Alto Clarinet, the office: the quietest colleague of all, who beats you with queues and stationery and never once looks up.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRA-ALTO CLARINET",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Rubber stamp",
            "Grabs an enemy up to 2 squares away as its rubber stamp and thumps it down three times, each time a square further, in any direction, also on other enemies' heads. It stays where the last thump was.",
        ),
        Move::new(
            "SEE ATTACHED",
            "Clips an enemy up to 4 squares away to the nearest one of its side with a giant paperclip. For one round, where one walks, the other is dragged along and bangs into it. One alone drags a filing cabinet.",
        ),
        Move::new(
            "TAKE A NUMBER",
            "Red belts on golden posts make a queue round an enemy up to 4 squares away. It spends its whole next turn walking the zigzag, though nobody else is waiting. At the counter the shutter slams down on it.",
        ),
        Move::new(
            "SHREDDER",
            "The floor turns to paper, and a shredder at one edge pulls it in, row by row, enemies and all, until at least one has gone through. It comes out at the opposite edge, in strips. Its own side holds on to a paperclip.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Own(whom_and_where, rubber_stamp),
    Act::Foe(within_four, see_attached),
    Act::Foe(with_time, take_a_number),
    Act::All(anybody, shredder),
])
.walk(Slot::Ability, Walk::far(2))
.walk(Slot::Low, Walk::STILL)
// (the handle sits down two beats early)
.lead(|slot, _| if slot == Slot::Ability { 2.0 } else { 0.0 });

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The red prints of Rubber stamp.
    Prints {
        /// Where they are.
        at: [u8; 3],
    },
    /// The paperclip of SEE ATTACHED.
    Clip(Clip),
    /// The belts of TAKE A NUMBER.
    Queue {
        /// Who waits.
        on: u8,
        /// The square it is round.
        at: u8,
    },
}

/// A paperclip that holds two enemies together, or one and a filing cabinet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clip {
    /// Whom it was meant for.
    a: u8,
    /// The one of its side that is attached to it (none: the cabinet).
    b: Option<u8>,
    /// How often they still bang together.
    left: u8,
    /// The turn in which they did so last.
    banged: u16,
}

impl Clip {
    /// Whether `v` is one of the two.
    fn holds(self, v: usize) -> bool {
        usize::from(self.a) == v || self.b.map(usize::from) == Some(v)
    }

    /// The one that is attached to `v`.
    fn other(self, v: usize) -> Option<usize> {
        let other = if usize::from(self.a) == v { self.b } else { Some(self.a) };
        other.map(usize::from)
    }
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Prints { .. } => None,
            Own::Clip(Clip { a, .. }) => Some(a.into()),
            Own::Queue { on, .. } => Some(on.into()),
        }
    }

    fn turn_starts(&self, fight: &mut Fight, it: It, _: usize) {
        if let Own::Clip(clip) = *self
            && fight.living().into_iter().any(|v| clip.holds(v) && fight.of(v).away)
        {
            fight.end(it);
        }
    }

    fn out(&self, fight: &mut Fight, it: It, who: usize) {
        if matches!(*self, Own::Clip(clip) if clip.holds(who)) {
            fight.end(it);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, to: At, how: How) {
        match *self {
            Own::Clip(clip) if clip.holds(who) => match how {
                How::Step => drags(fight, it, clip, who, from),
                _ => goes_with_it(fight, it, clip, who, to),
            },
            // (it was pushed: the queue comes after it)
            Own::Queue { on, .. } if usize::from(on) == who && from != to => {
                fight.becomes(it, Own::Queue { on, at: to as u8 });
                fight.does(it, say("moves").at(from).at(to));
            }
            _ => {}
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Queue { on, .. } if usize::from(on) == who => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        stands_in_line(fight, it, who);
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        // (a turn it misses takes no time)
        let played = fight.now.beats >= 4;
        let wait = |beats: f64| if played { beats } else { 0.0 };
        match *self {
            Own::Prints { .. } if who == it.by && it.born != fight.now.sn => fight.end(it),
            Own::Clip(_) if who == it.by && it.born != fight.now.sn => {
                fight.later(wait(0.5), |fight| fight.end(it));
            }
            Own::Queue { on, .. } if usize::from(on) == who => {
                fight.later(wait(OPENS), |fight| fight.end(it));
            }
            _ => {}
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Prints { at } => {
                let new = at.map(|q| to(q.into()) as u8);
                (new != at).then(|| Own::Prints { at: new }.into())
            }
            Own::Queue { on, at } => {
                let new = to(at.into()) as u8;
                (new != at).then(|| Own::Queue { on, at: new }.into())
            }
            Own::Clip(_) => None,
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Prints { .. } => 0.0,
            // (they can stay where they are)
            Own::Clip(Clip { b, left, .. }) => {
                let bangs = if b.is_some() { left } else { left.min(1) };
                0.6 * BANG * f64::from(bangs)
            }
            // (a whole turn is gone)
            Own::Queue { .. } => 0.8 + SLAM,
        }
    }
}

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// What each of so many gets of a load they share.
fn each(many: usize) -> f64 {
    [1.0, 1.0, 0.65, 0.5, 0.4][many.min(4)]
}

// ---- Rubber stamp

/// When it comes down, in beats from the big one, and how hard.
const THUMPS: [(f64, f64); 3] = [(-1.0, 0.3), (-0.5, 0.3), (0.0, 0.5)];
/// How much it hurts to be stamped on.
const UNDER: f64 = 0.4;

/// Where it comes down when `foe` is stamped towards `dir`: every time on the next square that way, over a gap if there is
/// one, and at the edge it turns back.
fn stamped(fight: &Fight, foe: usize, dir: Dir) -> Option<[At; 3]> {
    let next = |q: At, dir: Dir| {
        let next = fight.row(q, dir, Line::flies(3)).first();
        next.filter(|&t| !fight.shut(t))
    };
    let (mut q, mut dir) = (next(fight.at(foe), dir)?, dir);
    let mut all = [q; 3];
    for spot in &mut all[1..] {
        q = next(q, dir).or_else(|| {
            dir = dir.turned(4);
            next(q, dir)
        })?;
        *spot = q;
    }
    Some(all)
}

/// One of them, and which way: not over its own side, if there is another one.
fn whom_and_where(fight: &Fight, me: usize) -> Vec<Aim> {
    let own = |q: At| fight.who(q).is_some_and(|v| !fight.against(me, v));
    let (mut clean, mut others) = (Vec::new(), Vec::new());
    for foe in fight.near(me, 2) {
        for dir in Dir::ALL {
            if let Some(all) = stamped(fight, foe, dir) {
                let some = if all.into_iter().any(own) {
                    &mut others
                } else {
                    &mut clean
                };
                some.push(Aim::Dance(foe, dir));
            }
        }
    }
    if clean.is_empty() { others } else { clean }
}

/// Tells of the `stamp` (where it picks it up, the three squares, and whom it uses) and of every `thump` (where, on whom, and
/// n is which one). The `prints` stay, one more for every `print`.
fn rubber_stamp(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let Some(all) = stamped(fight, foe, dir) else { return };
    let prints = |own: &All| matches!(own, All::ContraAltoClarinet(Own::Prints { .. }));
    fight.later(-2.0, |fight| fight.end_all(|by, own| by == me && prints(own)));
    fight.tell(me, say("stamp").at(fight.at(foe)).all(all).on(foe));
    let mut ink = None;
    for (i, (beats, share)) in THUMPS.into_iter().enumerate() {
        if !fight.alive(foe) {
            break;
        }
        let q = all[i];
        fight.later(beats, |fight| {
            let under = fight.foes_on(me, Squares::just(q)).only(|v| v != foe);
            fight.tell(me, say("thump").at(q).whom(under).n(i as f64));
            if i == 0 {
                let own = Own::Prints {
                    at: all.map(|q| q as u8),
                };
                ink = Some(fight.comes_to_stay(me, own, Span::Open, say("prints").on(foe)));
            }
            if let Some(it) = ink {
                fight.does(it, say("print").at(q));
            }
            fight.hit(me, foe, share);
            for v in under {
                fight.hit(me, v, UNDER);
            }
        });
    }
    // (up to here only the picture has carried it about)
    fight.send(foe, all[2], Way::AT_ONCE);
}

// ---- SEE ATTACHED

/// How much a bang hurts.
const BANG: f64 = 0.4;
/// How long after a step the other one comes along.
const DRAGS: f64 = 0.5;

/// The one that is clipped to `foe`, and where it stands then: on the square beside it that shows both best, left or right of
/// it. None when it is alone, or when there is no room.
fn attached(fight: &Fight, foe: usize) -> Option<(usize, At)> {
    let mates = fight.mates(foe).only(|v| v != foe);
    let b = mates.sorted_by(|v| (fight.apart(foe, v), fight.hp(v))).first()?;
    let (on, from) = (fight.at(foe), fight.at(b));
    if fight.dist(on, from) == 1 && !fight.parted(on, from) {
        return Some((b, from));
    }
    let beside = |q: At| {
        let level = f64::from(u8::from(fight.field.sq(q).r == fight.field.sq(on).r));
        1.5 * level - fight.straight(q, from)
    };
    let spots = fight.spots(on, 1).filter(|&q| !fight.shut_to(q, b));
    Some((b, best_of(spots, beside)?))
}

/// Tells of the `clip` (the squares of the two, or that of the one, and who they are). It stays as `clip`.
fn see_attached(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::ContraAltoClarinet(Own::Clip(_))));
    let with = attached(fight, foe);
    let on = fight.at(foe);
    let mut both = Heads::new();
    both.push(foe);
    let mut clip = say("clip").at(on).on(foe);
    if let Some((b, q)) = with {
        both.push(b);
        clip = clip.at(q).on(b).at(fight.at(b));
    }
    fight.tell(me, clip);
    if let Some((b, q)) = with {
        fight.later(-1.0, |fight| fight.send(b, q, Way::slides(0.45)));
    }
    for v in both {
        fight.hit(me, v, each(both.len()));
    }
    if both.into_iter().all(|v| fight.alive(v)) {
        let own = Own::Clip(Clip {
            a: foe as u8,
            b: with.map(|w| w.0 as u8),
            left: 2,
            banged: 0,
        });
        fight.comes_to_stay(me, own, Span::Open, say("clip").at(on).whom(both));
    }
}

/// `who` has taken a step from `from`: half a beat later what is attached to it gets there too, and the first time in every
/// walk it bangs into it. Tells how it is `dragged` (who walks, then who comes along, from where, to where, and n is 1 for a
/// bang).
fn drags(fight: &mut Fight, it: It, clip: Clip, who: usize, from: At) {
    let bang = clip.left > 0 && clip.banged != fight.now.sn;
    if bang {
        let (left, banged) = (clip.left - 1, fight.now.sn);
        fight.becomes(it, Own::Clip(Clip { left, banged, ..clip }));
    }
    let n = f64::from(u8::from(bang));
    let other = clip.other(who);
    fight.later(DRAGS, |fight| {
        let Some(b) = other else {
            fight.does(it, say("dragged").on(who).at(from).at(fight.at(who)).n(n));
            if bang {
                fight.bites(it, who, BANG);
            }
            return;
        };
        fight.does(it, say("dragged").on(who).on(b).at(fight.at(b)).at(from).n(n));
        fight.send(b, from, Way::slides(0.3).landing());
        if bang {
            fight.bites(it, b, BANG);
        }
    });
}

/// `who` was sent to `to` by somebody's move: the other one comes after it.
fn goes_with_it(fight: &mut Fight, _: It, clip: Clip, who: usize, to: At) {
    let Some(b) = clip.other(who) else { return };
    if fight.of(b).away || fight.dist(to, fight.at(b)) <= 1 {
        return;
    }
    if let Some(q) = fight.beside(to, fight.at(b)) {
        fight.later(fight.still_comes(who).max(fight.still_moves(b)), |fight| {
            fight.send(b, q, Way::slides(0.4));
        });
    }
}

// ---- TAKE A NUMBER

/// How hard the shutter is.
const SLAM: f64 = 0.6;
/// How many beats after that the belts open.
const OPENS: f64 = 0.75;

/// Those who have a turn to lose: nobody loses two at once.
fn with_time(fight: &Fight, me: usize) -> Heads {
    let has = |v: usize| !fight.of(v).freeze && !matches!(fight.taken(v), Some((_, Takes::Turn)));
    fight.near(me, 4).only(has)
}

/// Tells of the `posts` that shoot up round it. The `queue` stays.
fn take_a_number(fight: &mut Fight, me: usize, foe: usize) {
    let at = fight.at(foe);
    fight.tell(me, say("posts").at(at).on(foe));
    fight.hit(me, foe, 0.6);
    if fight.alive(foe) {
        let own = Own::Queue {
            on: foe as u8,
            at: at as u8,
        };
        fight.comes_to_stay(me, own, Span::Open, say("queue").at(at).on(foe));
    }
}

/// Its turn: it `walks` left, right and left, all on its own square, and on the big beat the shutter `slams`.
fn stands_in_line(fight: &mut Fight, it: It, who: usize) {
    fight.does(it, say("walks").on(who));
    fight.beats(who, 3);
    fight.set_time(fight.now.hit);
    fight.does(it, say("slams").on(who));
    fight.bites(it, who, SLAM);
}

// ---- SHREDDER

/// How many beats after it has gone in somebody comes out on the other side.
const COMES_OUT: f64 = 0.5;

/// How many rows have to go in towards `dir` until `v` is through.
fn rows_left(fight: &Fight, v: usize, dir: Dir) -> u8 {
    let (s, map) = (fight.field.sq(fight.at(v)), &fight.field.stage.map);
    let left = match dir {
        Dir(0) => map.w() as i8 - s.c,
        Dir(4) => s.c + 1,
        _ => map.h() as i8 - s.r,
    };
    left as u8
}

/// The edge that is nearest to an enemy, of two as near the one that gets more of them, and how many rows go in there. Never
/// the back one, where nobody would see it.
fn edge(fight: &Fight, me: usize) -> Option<(Dir, u8)> {
    let foes = fight.foes(me);
    let rows = |dir: Dir| foes.into_iter().map(|v| rows_left(fight, v, dir)).min();
    let all = [Dir(2), Dir(0), Dir(4)]
        .into_iter()
        .filter_map(|dir| Some((dir, rows(dir)?)));
    best_of(all, |(dir, n)| {
        let through = foes.only(|v| rows_left(fight, v, dir) == n).len();
        0.1 * through as f64 - f64::from(n)
    })
}

/// Tells of the `paper` (n is the way it goes), of the `rows` that go in on beats 2, 3 and 4 (n is how many), who goes
/// `through` (from where, and where it comes out) and who is `dragged` (to where, from where), and of everybody who is
/// `out` again.
fn shredder(fight: &mut Fight, me: usize) {
    let Some((dir, n)) = edge(fight, me) else { return };
    fight.tell(me, say("paper").n(f64::from(dir.0)));
    // (the last row goes in on the big beat, the others before that)
    let rest = n - 1;
    for (beats, rows) in [(-2.0, rest / 2), (-1.0, rest - rest / 2), (0.0, 1)] {
        fight.later(beats, |fight| fight.tell(me, say("rows").n(f64::from(rows))));
    }
    let foes = fight.furthest_first(fight.foes(me), dir);
    let through = foes.only(|v| rows_left(fight, v, dir) == n);
    let mut outs = Vec::new();
    for v in through {
        let from = fight.at(v);
        let out = fight.row(from, dir.turned(4), Line::flies(12)).last().unwrap_or(from);
        fight.tell(me, say("through").on(v).at(from).at(out));
        outs.push((v, out));
    }
    let (mut go, mut from) = (Vec::new(), Vec::new());
    for v in foes.only(|v| !through.has(v)) {
        let on = fight.at(v);
        let to = fight.row(on, dir, Line::flies(n)).last().unwrap_or(on);
        go.push((v, to, Way::AT_ONCE));
        from.push(on);
    }
    fight.send_all(&go);
    for (&(v, ..), from) in go.iter().zip(from) {
        fight.tell(me, say("dragged").on(v).at(fight.at(v)).at(from));
    }
    for v in through {
        fight.hit(me, v, 2.3 * each(through.len()));
    }
    for (v, ..) in go {
        fight.hit(me, v, 0.4);
    }
    fight.later(COMES_OUT, |fight| {
        for (v, out) in outs {
            if fight.alive(v) {
                fight.send(v, out, Way::AT_ONCE);
                fight.tell(me, say("out").on(v).at(fight.at(v)));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn it_stamps_three_times_and_on_heads_too() {
        let who = [
            ("CONTRA-ALTO CLARINET", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (2, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(2, Dir(0)));
        let (on, under) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((on.len(), under.len()), (3, 1));
        assert!(on[2].1 > on[0].1);
        assert_eq!(sq(&fight, 2), (5, 3), "it stays where the last one was");
        assert_eq!(fight.stays.len(), 1);
        turn(&mut fight, 2, &[], None);
        turn(&mut fight, 0, &[], None);
        assert_eq!(fight.stays.len(), 0, "the ink has dried");
    }

    #[test]
    fn at_the_edge_it_thumps_back() {
        let mut fight = on_stage(&[("CONTRA-ALTO CLARINET", (3, 3)), ("TUBA", (5, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(1, Dir(0)));
        assert_eq!(sq(&fight, 1), (4, 3), "6, back to 5, and on to 4");
    }

    #[test]
    fn where_one_walks_the_other_is_dragged() {
        let who = [
            ("CONTRA-ALTO CLARINET", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        assert_eq!(sq(&fight, 3), (5, 3), "side by side");
        walks(&mut fight, 2, &[(3, 4), (2, 5)]);
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((2, 5), (3, 4)));
        assert_eq!(losses(&fight, 3).len(), 2, "one bang a walk");
        walks(&mut fight, 1, &[]);
        walks(&mut fight, 3, &[(4, 4)]);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 4), 2));
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 0, "it pings off");
    }

    #[test]
    fn who_is_sent_off_takes_the_other_one_along() {
        let who = [
            ("CONTRA-ALTO CLARINET", (2, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Dance(2, Dir(2)))));
        assert_eq!((sq(&fight, 2), fight.apart(2, 3)), ((4, 6), 1));
    }

    #[test]
    fn one_alone_gets_a_filing_cabinet() {
        let mut fight = on_stage(&[("CONTRA-ALTO CLARINET", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        walks(&mut fight, 1, &[(4, 4), (4, 5), (4, 6)]);
        assert_eq!(losses(&fight, 1).len(), 2, "the drawers, once");
    }

    #[test]
    fn it_queues_all_alone_and_the_counter_shuts() {
        let mut fight = on_stage(&[("CONTRA-ALTO CLARINET", (0, 3)), ("TUBA", (4, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(turn(&mut fight, 1, &[(3, 3)], None), Play::Taken);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((4, 3), 2));
        assert_eq!(fight.stays.len(), 0);
        assert_eq!(turn(&mut fight, 1, &[(3, 3)], None), Play::Walk, "then it is free");
    }

    #[test]
    fn the_shredder_pulls_until_one_is_through() {
        let who = [
            ("CONTRA-ALTO CLARINET", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 4)),
            ("HARP", (2, 1)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        // (three rows go in at the front; the Tuba comes out at the back)
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((3, 0), (2, 4)));
        assert!(losses(&fight, 2)[0].1 > 4 * losses(&fight, 3)[0].1);
    }

    #[test]
    fn it_goes_through_in_the_front_row_at_once() {
        let mut fight = on_stage(&[("CONTRA-ALTO CLARINET", (0, 3)), ("TUBA", (3, 6))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!((sq(&fight, 1), sq(&fight, 0)), ((3, 0), (0, 3)));
        assert_eq!(losses(&fight, 1).len(), 1);
    }
}
