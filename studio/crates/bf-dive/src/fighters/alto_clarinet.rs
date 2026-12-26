//! Alto Clarinet, the chairs: always a chair ready for you, always a better one, and no seat it offers is safe.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ALTO CLARINET",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Take a seat",
            "Pushes a chair under an enemy up to 3 squares away, a better one every time. The folding chair snaps shut, the office chair rolls away, the armchair throws it over its back, the sofa swallows it and burps it out.",
        ),
        Move::new(
            "LOOK BOTH WAYS",
            "Plants a red stop sign beside a row. For two rounds every enemy who stands there or steps in has to stop, look left, look right. Then an empty office chair races down the row and knocks it over; its walk is over.",
        ),
        Move::new(
            "ECONOMY CLASS",
            "Plane seats grow out behind it, up to 5 squares in a row, and every enemy there is belted in. It sits in front and leans back: each seat slams into the one behind, harder every time. The last can't lean back.",
        ),
        Move::new(
            "FIRST CHAIR",
            "Sits down on a golden throne. Up to four enemies within 4 squares must run over and carry it two squares, wherever it points. Then it lays one small cushion on top. That is too much: the throne crashes down on them.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Own(seats, take_a_seat),
    Act::Square(rows, look_both_ways),
    Act::Way(has_passengers, economy_class),
    Act::Way(carries_on, first_chair),
])
.walk(Slot::Ability, Walk::far(2))
.walk(Slot::Lv3, Walk::far(2))
.walk(Slot::Low, Walk::STILL)
// (the chair comes two beats early, and in the plane it sits down one beat before the button)
.lead(|slot, _| match slot {
    Slot::Ability => 2.0,
    Slot::Lv3 => 1.0,
    _ => 0.0,
});

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// Which chair comes next. Nobody sees that.
    Served {
        /// Its number among the [`CHAIRS`].
        next: u8,
    },
    /// The stop sign of LOOK BOTH WAYS, and the row beside it.
    Crossing(Crossing),
}

/// A row where everybody has to look both ways.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossing {
    /// Which row.
    row: i8,
    /// How many chairs still come.
    left: u8,
    /// How many more turns of its own fighter have to end until it is over.
    rounds: u8,
    /// The turn of the last chair.
    sn: u16,
    /// Who has stepped in so late that the chair comes after its hit.
    waits: Option<u8>,
}

impl Lasts for Own {
    fn turn_starts(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Crossing(crossing) = *self else { return };
        let busy = fight.of(who).freeze || fight.of(who).away || fight.taken(who).is_some();
        if fight.is_real() && !busy && fight.against(it.by, who) && row_of(fight, who) == crossing.row {
            looks(fight, it, crossing, who);
        }
    }

    fn moved(&self, fight: &mut Fight, it: It, who: usize, from: At, _: At, how: How) {
        let Own::Crossing(crossing) = *self else { return };
        // (their brain sees the row as free: nothing of this happens in a head)
        let comes = how == How::Step && fight.is_real() && fight.against(it.by, who);
        let steps_in = row_of(fight, who) == crossing.row && fight.field.sq(from).r != crossing.row;
        if comes && steps_in && crossing.sn != fight.now.sn {
            fight.halt(who);
            looks(fight, it, crossing, who);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if let Own::Crossing(crossing) = *self
            && beat == 4
            && crossing.waits == Some(who as u8)
        {
            let after = fight.still_moves(who).max(0.5);
            fight.becomes(
                it,
                Own::Crossing(Crossing {
                    waits: None,
                    ..crossing
                }),
            );
            fight.later(after, |fight| chair_comes(fight, it, crossing.row, who));
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Crossing(crossing) = *self else { return };
        // (a turn it misses takes no time)
        let late = if fight.now.beats >= 4 { 1.0 } else { 0.0 };
        if crossing.left == 0 {
            fight.later(late, |fight| fight.end(it));
        } else if who == it.by && it.born != fight.now.sn {
            let rounds = crossing.rounds.saturating_sub(1);
            fight.becomes(it, Own::Crossing(Crossing { rounds, ..crossing }));
            if rounds == 0 {
                fight.later(0.5 * late, |fight| fight.end(it));
            }
        }
    }

    fn limits(&self, fight: &Fight, it: It, who: usize, limits: &mut Limits) {
        // (its walk is over: it has just been run over)
        if let Own::Crossing(crossing) = *self
            && crossing.sn == fight.now.sn
            && it.born != fight.now.sn
            && fight.against(it.by, who)
        {
            limits.steps = 0;
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match *self {
            Own::Served { .. } => 0.0,
            Own::Crossing(crossing) => 0.15 * f64::from(crossing.left),
        }
    }
}

/// What each of so many gets of a load they share.
fn each(many: usize) -> f64 {
    [1.0, 1.0, 0.65, 0.5, 0.4][many.min(4)]
}

fn row_of(fight: &Fight, v: usize) -> i8 {
    fight.field.sq(fight.at(v)).r
}

// ---- Take a seat

/// The chairs, each a better one than the one before.
const CHAIRS: u8 = 4;
const FOLDING: u8 = 0;
const OFFICE: u8 = 1;
const ARMCHAIR: u8 = 2;
/// How much it hurts whoever somebody is rolled or thrown into.
const INTO: f64 = 0.4;

/// Which chair is next.
fn next_chair(fight: &Fight, me: usize) -> u8 {
    let next = |own: Own| match own {
        Own::Served { next } => Some(next),
        Own::Crossing(_) => None,
    };
    let mine = fight.stays_of(me).filter_map(|(_, own)| match own {
        All::AltoClarinet(own) => next(own),
        _ => None,
    });
    mine.last().unwrap_or(FOLDING)
}

/// Where a chair of this kind takes `foe` when it is turned towards `dir`, and into whom. None: nowhere.
fn taken_to(fight: &Fight, chair: u8, foe: usize, dir: Dir) -> Option<(At, Option<usize>)> {
    let from = fight.at(foe);
    if chair != OFFICE {
        // (thrown two squares away, over whoever is on the first one)
        let to = fight
            .row(from, dir, Line::flies(2))
            .last()
            .filter(|&q| !fight.shut(q))?;
        return Some((to, fight.who(to)));
    }
    let mut end = from;
    for q in fight.row(from, dir, Line::runs(3)) {
        if fight.shut(q) {
            break;
        }
        if let Some(v) = fight.who(q) {
            return Some((end, Some(v)));
        }
        end = q;
    }
    (end != from).then_some((end, None))
}

/// Whom it offers its next chair, and which way that one is turned: not into its own side, if there is another way.
fn seats(fight: &Fight, me: usize) -> Vec<Aim> {
    let (chair, near) = (next_chair(fight, me), fight.near(me, 3));
    if chair == FOLDING {
        return near.into_iter().map(Aim::Foe).collect();
    }
    let (mut clean, mut others) = (Vec::new(), Vec::new());
    for foe in near {
        for dir in Dir::ALL {
            if let Some((_, into)) = taken_to(fight, chair, foe, dir) {
                let some = if into.is_some_and(|v| !fight.against(me, v)) {
                    &mut others
                } else {
                    &mut clean
                };
                some.push(Aim::Dance(foe, dir));
            }
        }
    }
    // (in a corner full of its own side it goes nowhere)
    if clean.is_empty() && others.is_empty() {
        return near.into_iter().map(Aim::Foe).collect();
    }
    if clean.is_empty() { others } else { clean }
}

/// Tells of the `chair` (where it stands and where it takes whom; n is ten times its number and which way it is turned), then
/// of the `bump` of the office chair (where, into whom), or of where somebody `lands` (on whom), and the `burp` before that.
fn take_a_seat(fight: &mut Fight, me: usize, aim: Aim) {
    let chair = next_chair(fight, me);
    let (foe, dir) = match aim {
        Aim::Foe(foe) => (foe, Dir(2)),
        Aim::Dance(foe, dir) => (foe, dir),
        _ => return,
    };
    let from = fight.at(foe);
    let turned = matches!(aim, Aim::Dance(..)) && chair != FOLDING;
    let (to, into) = Some(()).filter(|()| turned).map_or((from, None), |()| {
        taken_to(fight, chair, foe, dir).unwrap_or((from, None))
    });
    let into = into.filter(|&v| fight.against(me, v));
    let served = |own: &All| matches!(own, All::AltoClarinet(Own::Served { .. }));
    fight.end_all(|by, own| by == me && served(own));
    let next = (chair + 1) % CHAIRS;
    fight.comes_to_stay(me, Own::Served { next }, Span::Open, say("served"));
    let n = f64::from(10 * chair + dir.0);
    fight.tell(me, say("chair").at(from).at(to).on(foe).n(n));
    match chair {
        FOLDING => {
            fight.hit(me, foe, 1.0);
        }
        OFFICE => {
            fight.send(foe, to, Way::slides(0.5));
            fight.later(0.5, |fight| {
                fight.tell(me, say("bump").at(to).whom(only(into)));
                fight.hit(me, foe, 1.0);
                if let Some(v) = into {
                    fight.hit(me, v, INTO);
                }
            });
        }
        _ => {
            // (the armchair throws it at once; the sofa keeps it for a while)
            let (first, comes, beats) = if chair == ARMCHAIR {
                (0.5, 1.0, 1.0)
            } else {
                (1.0, 1.5, 0.5)
            };
            fight.hit(me, foe, first);
            if !fight.alive(foe) {
                return;
            }
            if chair != ARMCHAIR {
                fight.later(comes - beats, |fight| {
                    fight.tell(me, say("burp").at(from).at(to).on(foe))
                });
            }
            fight.later(comes, |fight| {
                fight.send(foe, to, Way::flies(beats, 1.3).landing());
                fight.tell(me, say("lands").at(fight.at(foe)).whom(only(into)));
                if chair == ARMCHAIR {
                    fight.hit(me, foe, 0.5);
                }
                if let Some(v) = into {
                    fight.hit(me, v, INTO);
                }
            });
        }
    }
}

/// A list of one, or of nobody.
fn only(v: Option<usize>) -> Heads {
    let mut some = Heads::new();
    if let Some(v) = v {
        some.push(v);
    }
    some
}

// ---- LOOK BOTH WAYS

/// How hard a later chair is, and how many there are.
const LATER: f64 = 0.6;
const CHAIRS_LATER: u8 = 3;

/// The rows up to four squares away with an enemy in them: the square of one that stands there.
fn rows(fight: &Fight, me: usize) -> Vec<At> {
    let mine = row_of(fight, me);
    let mut some: Vec<(i8, At)> = Vec::new();
    for v in fight.foes(me).only(|v| !fight.of(v).away) {
        let row = row_of(fight, v);
        if (row - mine).abs() <= 4 && some.iter().all(|s| s.0 != row) {
            some.push((row, fight.at(v)));
        }
    }
    some.into_iter().map(|s| s.1).collect()
}

/// All the squares of a row.
fn squares_of(fight: &Fight, row: i8) -> Squares {
    (0..fight.field.stage.n())
        .filter(|&q| fight.field.sq(q).r == row)
        .collect()
}

/// The square where `v` is knocked to: beside the row, rather in front of it than behind.
fn aside(fight: &Fight, v: usize, row: i8) -> Option<At> {
    let on = fight.at(v);
    let out = fight.spots(on, 2).filter(|&q| fight.field.sq(q).r != row);
    best_of(out, |q| {
        let front = f64::from(u8::from(fight.field.sq(q).r > row));
        0.3 * front - fight.straight(on, q)
    })
}

/// Tells of the `sign` (all squares of the row, whom it stops; n is 1 when the sign stands at the left end, else 0), of the
/// `chair` that comes by (where the first one stands, whom it hits), and it stays as `sign`.
fn look_both_ways(fight: &mut Fight, me: usize, at: At) {
    let mine = |own: &All| matches!(own, All::AltoClarinet(Own::Crossing(_)));
    fight.later(-3.0, |fight| fight.end_all(|by, own| by == me && mine(own)));
    let row = fight.field.sq(at).r;
    let all = squares_of(fight, row);
    let whom = fight.foes_on(me, all);
    // (at the end where it hides fewer fighters)
    let hides = |left: bool| {
        let hidden = |v: &usize| {
            let (s, last) = (fight.field.sq(fight.at(*v)), fight.field.stage.map.w() as i8 - 1);
            s.c == if left { 0 } else { last } && (row - 3..=row).contains(&s.r)
        };
        fight.living().into_iter().filter(hidden).count()
    };
    let side = if hides(true) < hides(false) { 1.0 } else { 0.0 };
    fight.tell(me, say("sign").all(all).whom(whom).n(side));
    if let Some(v) = fight.furthest_first(whom, Dir(4)).first() {
        fight.tell(me, say("chair").at(fight.at(v)).whom(whom));
    }
    let share = each(whom.len());
    let mut go = Vec::new();
    for v in fight.furthest_first(whom, Dir(4)) {
        fight.hit(me, v, share);
        if let Some(q) = aside(fight, v, row).filter(|_| fight.alive(v)) {
            go.push((v, q));
        }
    }
    for (v, q) in go {
        // (the one before it may have taken that square)
        let q = if fight.free(q) { Some(q) } else { aside(fight, v, row) };
        if let Some(q) = q {
            fight.send(v, q, KNOCKED);
        }
    }
    let own = Own::Crossing(Crossing {
        row,
        left: CHAIRS_LATER,
        rounds: 2,
        sn: fight.now.sn,
        waits: None,
    });
    fight.comes_to_stay(me, own, Span::Open, say("sign").all(all).whom(whom).n(side));
}

/// How the chair knocks somebody over.
const KNOCKED: Way = Way::flies(0.5, 0.6).turning(1.0);

/// `who` stops in the row, `looks` left now and right half a beat later, and on the next beat the chair comes; when that would
/// be the beat of its own hit, or just before it, the chair comes half a beat after that one.
fn looks(fight: &mut Fight, it: It, crossing: Crossing, who: usize) {
    let on = fight.now.sn;
    let early = fight.now_is().is_some_and(|now| now <= fight.now.hit - 2.0 + 1e-6);
    let waits = (!early).then_some(who as u8);
    let left = crossing.left.saturating_sub(1);
    fight.does(it, say("looks").at(fight.at(who)).on(who));
    fight.becomes(
        it,
        Own::Crossing(Crossing {
            left,
            sn: on,
            waits,
            ..crossing
        }),
    );
    if early {
        fight.later(1.0, |fight| chair_comes(fight, it, crossing.row, who));
    }
}

/// The `chair` comes from the left and knocks `who` out of the row, if it is still there.
fn chair_comes(fight: &mut Fight, it: It, row: i8, who: usize) {
    let there = fight.alive(who) && !fight.of(who).away && row_of(fight, who) == row;
    let on = only(there.then_some(who));
    let to = on.first().and_then(|v| aside(fight, v, row));
    fight.does(it, say("chair").at(fight.at(who)).all(to).whom(on));
    if there {
        fight.bites(it, who, LATER);
        if let Some(q) = to.filter(|_| fight.alive(who)) {
            fight.send(who, q, KNOCKED);
        }
    }
}

// ---- ECONOMY CLASS

/// The squares of the seats behind it, up to the last enemy there.
fn cabin(fight: &Fight, me: usize, dir: Dir) -> Row {
    let row = fight.row(fight.at(me), dir, Line::flies(5));
    let foe = |q: At| fight.who(q).is_some_and(|v| fight.against(me, v));
    let mut seats = Row::new();
    for q in row {
        if row.into_iter().skip_while(|&t| t != q).any(foe) {
            seats.push(q);
        }
    }
    seats
}

fn has_passengers(fight: &Fight, me: usize, dir: Dir) -> bool {
    dir.0.is_multiple_of(4) && !cabin(fight, me, dir).is_empty()
}

/// Tells of the `seats` (every square; whom; n is the way the row goes) and of every `whump` (into whom, n is how loud).
fn economy_class(fight: &mut Fight, me: usize, dir: Dir) {
    let seats = cabin(fight, me, dir);
    let mut whom = Heads::new();
    for q in seats {
        for v in fight.foes_on(me, Squares::just(q)) {
            if !whom.has(v) {
                whom.push(v);
            }
        }
    }
    fight.tell(me, say("seats").all(seats).whom(whom).n(f64::from(dir.0)));
    if let (Some(v), 1) = (whom.first(), whom.len()) {
        // (it leans back in three notches)
        for (i, share) in [0.4, 0.6, 0.8].into_iter().enumerate() {
            fight.later(0.5 * i as f64, |fight| {
                if fight.alive(v) {
                    fight.tell(me, say("whump").at(fight.at(v)).on(v).n(0.6 + 0.2 * i as f64));
                    fight.hit(me, v, share);
                }
            });
        }
        return;
    }
    let part = if whom.len() >= 3 { 0.75 } else { 1.0 };
    for (i, v) in whom.into_iter().enumerate() {
        fight.later(0.5 * i as f64, |fight| {
            fight.tell(me, say("whump").at(fight.at(v)).on(v).n(1.0));
            fight.hit(me, v, part * (1.0 + 0.25 * i as f64));
        });
    }
}

// ---- FIRST CHAIR

/// Who has to carry the throne: up to four enemies within four squares, or else the nearest one.
fn carriers(fight: &Fight, me: usize) -> Heads {
    let near = fight.near(me, 4).sorted_by(|v| fight.apart(me, v));
    if near.is_empty() {
        return only(fight.nearest(me));
    }
    near.at_most(4)
}

/// Where they carry it towards `dir`: two squares away, or as far as there is a square that none of its own side stands on.
fn carried_to(fight: &Fight, me: usize, dir: Dir) -> At {
    let free = |q: At| !fight.shut_to(q, me) && fight.who(q).is_none_or(|v| v == me || fight.against(me, v));
    let mut to = fight.at(me);
    for q in fight.row(to, dir, Line::flies(2)) {
        if free(q) {
            to = q;
        }
    }
    to
}

/// As far as it gets in any direction.
fn carries_on(fight: &Fight, me: usize, dir: Dir) -> bool {
    let far = |dir: Dir| fight.dist(fight.at(me), carried_to(fight, me, dir));
    let most = Dir::ALL.into_iter().map(far).max().unwrap_or(0);
    // (nowhere at all: one way is as good as the other)
    far(dir) == most && (most > 0 || dir == Dir(2)) && !fight.foes(me).is_empty()
}

/// Tells of the `throne` (from where, to where, and where each of those who carry it ends) and of the `crash` (where, on
/// whom).
fn first_chair(fight: &mut Fight, me: usize, dir: Dir) {
    let (from, to) = (fight.at(me), carried_to(fight, me, dir));
    let carry = carriers(fight, me);
    // (whoever stands where it comes down is under it too)
    let mut under = carry;
    for v in fight.foes_on(me, Squares::just(to)) {
        if !under.has(v) {
            under.push(v);
        }
    }
    // they stick out at its sides: left and right of it, then in front and behind
    let row = fight.field.sq(to).r;
    let takes = |q: At| fight.who(q).is_none_or(|v| v == me || under.has(v));
    let mut room: Vec<At> = fight.round_about(to, 1).filter(|&q| q != to).collect();
    room.retain(|&q| !fight.shut(q) && !fight.parted(q, to) && takes(q));
    let mut go = vec![(me, to, Way::AT_ONCE)];
    for v in under {
        let level = |q: At| f64::from(u8::from(fight.field.sq(q).r == row));
        let near = |&q: &At| 3.0 * level(q) - fight.straight(q, fight.at(v));
        let best = best_of(room.iter().copied(), |q| near(&q)).unwrap_or(to);
        room.retain(|&q| q != best);
        go.push((v, best, Way::AT_ONCE));
    }
    fight.send_all(&go);
    let ends: Vec<At> = carry.into_iter().map(|v| fight.at(v)).collect();
    fight.tell(me, say("throne").at(from).at(to).all(ends).whom(carry));
    fight.tell(me, say("crash").at(to).whom(under));
    let share = 2.3 * each(under.len());
    for v in under {
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    const DUEL: [(&str, (i8, i8)); 2] = [("ALTO CLARINET", (1, 3)), ("TUBA", (3, 3))];

    #[test]
    fn a_better_chair_every_time() {
        let who = [
            ("ALTO CLARINET", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 3), 1), "snap");
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Dance(2, Dir(0)))));
        assert_eq!(sq(&fight, 2), (5, 3), "it rolls until it bumps into the Harp");
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        turn(&mut fight, 0, &[(2, 3)], Some((Slot::Ability, Aim::Dance(2, Dir(4)))));
        assert_eq!((sq(&fight, 2), losses(&fight, 2).len()), ((3, 3), 4), "boing, and down");
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Dance(2, Dir(2)))));
        assert_eq!(
            (sq(&fight, 2), losses(&fight, 2).len()),
            ((3, 5), 5),
            "gulp, and out again"
        );
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(2))));
        assert_eq!(losses(&fight, 2).len(), 6, "the folding chair again");
        assert_eq!(fight.stays.len(), 1);
    }

    #[test]
    fn thrown_onto_somebody_both_are_hurt() {
        let who = [
            ("ALTO CLARINET", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        let own = Own::Served { next: ARMCHAIR };
        fight.comes_to_stay(0, own, Span::Open, say("served"));
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(2, Dir(0)));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 1));
        assert_eq!((fight.apart(2, 3), sq(&fight, 3)), (1, (5, 3)));
    }

    #[test]
    fn who_steps_into_the_row_is_run_over() {
        let mut fight = on_stage(&DUEL);
        play(&mut fight, 0, Slot::Lv2);
        assert_eq!(
            (sq(&fight, 1), losses(&fight, 1).len()),
            ((3, 4), 1),
            "into the next row"
        );
        // its walk ends in the row; the chair knocks it out of there, and it still has its move
        let hits = Some((Slot::Ability, Aim::Foe(0)));
        turn(&mut fight, 1, &[(3, 3), (3, 2)], hits);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((3, 4), 2));
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 1);
        // (this one steps in on beat 3: the chair waits until after its hit)
        walks(&mut fight, 1, &[(3, 5), (4, 4), (4, 3)]);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((4, 4), 3));
        walks(&mut fight, 0, &[]);
        assert_eq!(fight.stays.len(), 0, "two rounds");
    }

    #[test]
    fn who_starts_its_turn_there_does_not_get_away() {
        let mut fight = on_stage(&DUEL);
        play(&mut fight, 0, Slot::Lv2);
        let there = q(&fight, 5, 3);
        fight.put(1, there);
        assert_eq!(turn(&mut fight, 1, &[], None), Play::Walk);
        assert_eq!((sq(&fight, 1), fight.limits(1, 3).steps), ((5, 4), 0));
        assert_eq!(losses(&fight, 1).len(), 2);
    }

    #[test]
    fn the_sign_falls_over_after_the_third_chair() {
        let who = [
            ("ALTO CLARINET", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 5)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv2);
        for (v, from) in [(2, (3, 4)), (3, (5, 5)), (2, (3, 4))] {
            assert_eq!(fight.stays.len(), 1);
            let path = if from.1 == 5 {
                vec![(5, 4), (5, 3)]
            } else {
                vec![(3, 3)]
            };
            walks(&mut fight, v, &path);
        }
        assert_eq!((fight.stays.len(), losses(&fight, 2).len()), (0, 3));
    }

    #[test]
    fn each_seat_slams_harder_into_the_next_one() {
        let who = [
            ("ALTO CLARINET", (1, 3)),
            ("FLUTE", (3, 3)),
            ("TUBA", (2, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        let (first, second) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((first.len(), second.len(), losses(&fight, 1).len()), (1, 1, 0));
        let mut fight = on_stage(&DUEL);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(losses(&fight, 1).len(), 3, "one alone: in three notches");
    }

    #[test]
    fn they_carry_it_two_squares_and_it_comes_down_on_them() {
        let who = [
            ("ALTO CLARINET", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (3, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(0)));
        assert_eq!(sq(&fight, 0), (3, 3));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((4, 3), (2, 3)), "out at its sides");
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
    }

    #[test]
    fn from_far_away_the_nearest_one_comes_anyway() {
        let mut fight = on_stage(&[("ALTO CLARINET", (0, 0)), ("TUBA", (6, 6))]);
        play_at(&mut fight, 0, Slot::Low, Aim::Way(Dir(1)));
        assert_eq!((sq(&fight, 0), fight.apart(0, 1)), ((2, 2), 1));
        assert_eq!(losses(&fight, 1).len(), 1);
    }
}
