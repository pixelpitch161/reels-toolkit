//! Clarinet, the knight: It never comes straight at you: two squares ahead, one to the side, and it stands where you stood.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CLARINET",
    size: Size::Light,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Knight move",
            "Jumps like the knight in chess, two squares straight and one to the side, over anybody and any gap, but only onto an enemy. It takes that square, and the enemy is knocked onto the next one.",
        ),
        Move::new(
            "SQUEAK",
            "Squeaks like a mouse, and the squeak gets stuck in an enemy up to 5 squares away: a giant cat’s paw swats it. Until the Clarinet has played again, every hit makes that enemy squeak, and the paw is back.",
        ),
        Move::new(
            "PROMOTION",
            "Sets a little chess pawn beside an enemy up to 3 squares away; it stabs, then marches straight on, one square every turn. When it reaches the edge it becomes a queen and sweeps through a whole line.",
        ),
        Move::new(
            "RHAPSODY",
            "3 by 3 squares under an enemy anywhere grow into blue skyscrapers, the middle one the highest, the others lower like steps. Then it falls from roof to roof, onto a friend if one is near.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(a_knights_jump_away, knight_move),
    Act::Foe(within_five, squeak),
    Act::Own(pawns, promotion),
    Act::Own(streets, rhapsody),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The squeak that is stuck in an enemy, with a mouse's ears and tail.
    Mouse(Mouse),
    /// The pawn of PROMOTION, and the queen it becomes.
    Pawn(Pawn),
}

/// The squeak that is stuck in an enemy.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mouse {
    /// In whom.
    on: u8,
    /// How often the cat's paw still comes back.
    paws: u8,
    /// The last turn in which it was hit, and squeaked.
    heard: u16,
}

/// The little pawn, or the queen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pawn {
    /// Where it stands, and which way it marches.
    at: u8,
    dir: Dir,
    /// Whether it is a queen already.
    queen: bool,
    /// The turn in which its time is up: the pawn's to march, or the queen's to wait for somebody in her line.
    until: u16,
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Mouse(m) => Some(m.on.into()),
            Own::Pawn(_) => None,
        }
    }

    fn stands(&self, _: &Fight, _: It) -> Squares {
        match *self {
            Own::Mouse(_) => Squares::NONE,
            Own::Pawn(p) => Squares::just(p.at.into()),
        }
    }

    /// Whoever hits it makes it squeak, once in a turn. (What stays on the stage itself doesn't: the paw is one of those.)
    fn landed(&self, fight: &mut Fight, it: It, blow: &Blow, took: u16) {
        let sn = fight.now.sn;
        let Own::Mouse(m) = *self else { return };
        let foe = usize::from(m.on);
        if blow.foe != foe || blow.from == Cause::Own || took == 0 || m.heard == sn || it.born == sn || m.paws == 0 {
            return;
        }
        fight.becomes(it, Own::Mouse(Mouse { heard: sn, ..m }));
        // (a brain doesn't wait for the turn's end)
        if !fight.is_real() {
            swats_again(fight, it, foe);
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        if let Own::Pawn(p) = *self
            && beat == 4
            && it.born != fight.now.sn
        {
            if p.queen {
                p.sweeps(fight, it);
            } else {
                p.marches(fight, it);
            }
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let Own::Mouse(m) = *self else { return };
        let (sn, foe) = (fight.now.sn, usize::from(m.on));
        if it.born == sn {
            return;
        }
        let mut over = 0.0;
        if m.heard == sn {
            let at = fight.still_hit(foe).max(0.0) + 0.7;
            fight.later(at, |fight| swats_again(fight, it, foe));
            over = at + 0.5;
        }
        // (a turn that is missed goes by without beats: the Clarinet hasn't played again then)
        let played = who == it.by && fight.now.beats > 0;
        if played || m.heard == sn && m.paws <= 1 {
            fight.later(over, |fight| fight.end(it));
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        match *self {
            Own::Mouse(_) => None,
            Own::Pawn(p) => Some(
                Own::Pawn(Pawn {
                    at: to(p.at.into()) as u8,
                    ..p
                })
                .into(),
            ),
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Mouse(m) => 0.2 * f64::from(m.paws.min(2)),
            Own::Pawn(p) if p.queen => 1.1 * p.line(fight, it.by).1.len().max(1) as f64 - 0.4,
            // (the sooner it gets there the better)
            Own::Pawn(p) => 0.85 - 0.07 * f64::from(to_the_edge(fight, p.at.into(), p.dir)),
        }
    }
}

// ---- Knight move

/// The enemies two squares straight and one to the side from it.
fn a_knights_jump_away(fight: &Fight, me: usize) -> Heads {
    let from = fight.at(me);
    let jump = |v: usize| {
        let (p, q) = (fight.field.sq(from), fight.field.sq(fight.at(v)));
        let (dc, dr) = ((q.c - p.c).abs(), (q.r - p.r).abs());
        dc.min(dr) == 1 && dc.max(dr) == 2
    };
    let stands = |v: usize| !fight.of(v).dug && !fight.shut_to(fight.at(v), me) && !fight.parted(from, fight.at(v));
    fight.foes(me).only(|v| jump(v) && stands(v))
}

/// Tells of its `jump`: from where, onto which square, and where whoever stood there rolls to.
fn knight_move(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on, dir) = (fight.at(me), fight.at(foe), fight.toward(me, foe));
    let next = fight.beside_towards(on, dir).unwrap_or(from);
    fight.tell(me, say("jump").on(foe).at(from).at(on).at(next));
    fight.hit(me, foe, 1.0);
    // (how it gets there is drawn: it is in the air for the last beat)
    let rolls = Way::slides(0.5).turning(1.0);
    fight.send_all(&[(foe, next, rolls), (me, on, Way::AT_ONCE)]);
}

// ---- SQUEAK

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// Tells of the `mouse` it makes of an enemy. The paw's first swat is the hit itself.
fn squeak(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.9);
    if !fight.alive(foe) {
        return;
    }
    fight.end_all(|_, own| matches!(own, All::Clarinet(Own::Mouse(m)) if usize::from(m.on) == foe));
    let mouse = Mouse {
        on: foe as u8,
        paws: 3,
        heard: fight.now.sn,
    };
    fight.later(-1.0, |fight| {
        fight.comes_to_stay(
            me,
            Own::Mouse(mouse),
            Span::Open,
            say("mouse").on(foe).at(fight.at(foe)),
        );
    });
}

/// Tells of the `paw`: whom it swats, and on which square.
fn swats_again(fight: &mut Fight, it: It, foe: usize) {
    if !fight.alive(foe) || fight.of(foe).away {
        return;
    }
    let mouse = |(i, own): (It, All)| match own {
        All::Clarinet(Own::Mouse(m)) if i.id == it.id => Some(m),
        _ => None,
    };
    let now = fight.stays_of(it.by).find_map(mouse);
    if let Some(m) = now {
        fight.becomes(
            it,
            Own::Mouse(Mouse {
                paws: m.paws.saturating_sub(1),
                ..m
            }),
        );
    }
    fight.does(it, say("paw").on(foe).at(fight.at(foe)));
    fight.bites(it, foe, 0.4);
}

// ---- PROMOTION

/// How many squares it is from `q` to the last one towards `dir`.
fn to_the_edge(fight: &Fight, q: At, dir: Dir) -> u8 {
    fight.row(q, dir, Line::runs(FAR)).len() as u8
}

/// Where a pawn that marches towards `dir` stands to stab `foe`: as in chess he is the next one slantwise, or else beside it.
fn stabs_from(fight: &Fight, foe: usize, dir: Dir) -> Option<At> {
    let on = fight.at(foe);
    let free = |side: i8| fight.step(on, dir.turned(side)).filter(|&q| fight.free(q));
    [[3, -3], [2, -2]].iter().find_map(|both| {
        let all = both.iter().filter_map(|&side| free(side));
        // (of two as good the one nearer to the viewer: a pawn is small, and an enemy hides it)
        let front = |q: At| 0.1 * f64::from(fight.field.sq(q).r - fight.field.sq(on).r);
        best_of(all, |q| f64::from(to_the_edge(fight, q, dir).min(2)) + front(q))
    })
}

/// Up to three ways it can march past each enemy near enough: best of all with two squares before it. It only stands behind him,
/// where he hides it, if there is nowhere else.
fn pawns(fight: &Fight, me: usize) -> Vec<Aim> {
    let ways = |foe: usize| {
        let row = |q: At| fight.field.sq(q).r;
        let mut all: Vec<(bool, u8, Dir)> = ([0, 2, 4, 6].map(Dir).into_iter())
            .filter_map(|dir| {
                let q = stabs_from(fight, foe, dir)?;
                let hidden = row(q) < row(fight.at(foe));
                Some((hidden, to_the_edge(fight, q, dir).abs_diff(2), dir))
            })
            .collect();
        all.sort_by_key(|w| (w.0, w.1));
        let hidden = all.first().is_some_and(|w| w.0);
        all.retain(|w| w.0 == hidden);
        all.into_iter().take(3).map(move |w| Aim::Dance(foe, w.2))
    };
    fight.near(me, 3).into_iter().flat_map(ways).collect()
}

/// The `pawn` comes a little before the big beat, tells which way it marches (n), and stabs on it.
fn promotion(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    let Some(at) = stabs_from(fight, foe, dir) else { return };
    let pawn = Pawn {
        at: at as u8,
        dir,
        queen: false,
        until: fight.rounds(2),
    };
    fight.later(-0.6, |fight| {
        let say = say("pawn").at(at).on(foe).n(f64::from(dir.0));
        fight.comes_to_stay(me, Own::Pawn(pawn), Span::Open, say);
    });
    fight.hit(me, foe, 0.5);
}

impl Pawn {
    /// One square on, if there is room: tells of the `step`, or that it `waits`. On the last square, or when its time is up,
    /// it gets its `crown`.
    fn marches(self, fight: &mut Fight, it: It) {
        let (from, dir) = (usize::from(self.at), self.dir);
        let next = fight.step(from, dir).filter(|&q| fight.free(q));
        let at = next.unwrap_or(from);
        let now = Pawn { at: at as u8, ..self };
        fight.becomes(it, Own::Pawn(now));
        fight.does(
            it,
            match next {
                Some(q) => say("step").at(from).at(q),
                None => say("waits").at(from),
            },
        );
        if fight.step(at, dir).is_none() || fight.now.sn >= self.until {
            let until = fight.rounds(1);
            fight.becomes(
                it,
                Own::Pawn(Pawn {
                    queen: true,
                    until,
                    ..now
                }),
            );
            fight.later(0.5, |fight| fight.does(it, say("crown").at(at)));
        }
    }

    /// The line in which a queen finds the most enemies, and them.
    fn line(self, fight: &Fight, me: usize) -> (Row, Heads) {
        let foes = fight.foes(me);
        let lines = Dir::ALL.into_iter().map(|dir| {
            let row = fight.row(self.at.into(), dir, Line::flies(FAR));
            let mut there = Heads::new();
            for v in row.into_iter().filter_map(|q| fight.who(q)) {
                if foes.has(v) && !there.has(v) {
                    there.push(v);
                }
            }
            (row, there)
        });
        best_of(lines, |l| 20.0 * l.1.len() as f64 + l.0.len() as f64).unwrap_or((Row::new(), Heads::new()))
    }

    /// She slides through the line with the most enemies: tells that she `sweeps`, from where, over which squares (n: how many
    /// beats each takes), and through whom. If there is nobody she waits, until her time is up.
    fn sweeps(self, fight: &mut Fight, it: It) {
        let (row, foes) = self.line(fight, it.by);
        if foes.is_empty() && fight.now.sn < self.until {
            return;
        }
        let tick = (0.6 / row.len().max(1) as f64).min(0.12);
        const FROM: f64 = 0.4;
        let say = say("sweeps").at(self.at.into()).all(row).whom(foes).n(tick);
        fight.later(FROM, |fight| fight.does(it, say));
        for foe in foes {
            let on = row.into_iter().position(|q| fight.who(q) == Some(foe)).unwrap_or(0);
            fight.later(FROM + tick * (on + 1) as f64, |fight| {
                fight.bites(it, foe, 1.3);
            });
        }
        fight.later(FROM + tick * row.len() as f64 + 0.1, |fight| fight.end(it));
    }
}

// ---- RHAPSODY

/// How an enemy falls from the highest tower: over which two roofs.
fn roofs(fight: &Fight, mid: At, street: At) -> Option<[At; 2]> {
    let next = |q: At| {
        let all = fight.round_about(q, 1).into_iter();
        all.filter(move |&t| t != q && t != mid && fight.dist(t, mid) == 1)
    };
    // (the last roof is a low one in a corner, if that is on his way, and the first one a high one beside the middle)
    let slant = |q: At| f64::from(u8::from(fight.field.stage.dir_to(mid, q).slant()));
    let last = best_of(next(street), |q| 2.0 * slant(q) - fight.straight(q, street))?;
    let first = best_of(next(last), |q| -2.0 * slant(q) - fight.straight(q, street));
    Some([first.unwrap_or(last), last])
}

/// Where each enemy can come down: on a friend two squares away, and the street there that is nearest to it and the farthest.
fn streets(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut all = Vec::new();
    for foe in fight.foes(me).only(|v| !fight.of(v).dug) {
        let mid = fight.at(foe);
        let there = |q: &At| fight.dist(mid, *q) == 2 && !fight.parted(mid, *q) && roofs(fight, mid, *q).is_some();
        let friends = fight.foes(me).only(|v| v != foe && there(&fight.at(v)));
        let mut down: Vec<At> = friends.into_iter().map(|v| fight.at(v)).take(2).collect();
        let free = || fight.spots(mid, 2).into_iter().filter(there);
        let far = |q: At| f64::from(fight.dist(q, fight.at(me)));
        down.extend(best_of(free(), |q| -far(q)));
        down.extend(best_of(free(), far));
        down.dedup();
        all.extend(down.into_iter().take(3).map(|q| Aim::At(foe, q)));
    }
    all
}

/// Tells of the `city`: the enemy's square and those round it. And how he `falls`: from his roof over two others to the
/// street, and where he comes to lie; with him the friend he falls on.
fn rhapsody(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, street) = aim else { return };
    let mid = fight.at(foe);
    let Some([first, last]) = roofs(fight, mid, street) else {
        return;
    };
    let friend = fight.who(street).filter(|&v| v != foe && fight.foes(me).has(v));
    // (off a friend he rolls onto a square next to him, outside the city if there is one)
    let end = match friend {
        Some(_) => best_of(fight.spots(street, 1), |q| f64::from(fight.dist(mid, q).min(2))),
        None => Some(street),
    };
    let round = fight.round_about(mid, 1).into_iter().filter(|&q| q != mid);
    fight.tell(me, say("city").on(foe).at(mid).all(round));
    let falls = say("falls")
        .at(mid)
        .at(first)
        .at(last)
        .at(street)
        .at(end.unwrap_or(mid))
        .on(foe);
    fight.tell(me, friend.into_iter().fold(falls, |falls, v| falls.on(v)));
    for (at, share) in [(-0.7, 0.6), (-0.35, 0.7)] {
        fight.later(at, |fight| {
            fight.hit(me, foe, share);
        });
    }
    if let Some(q) = end {
        fight.send(foe, q, Way::AT_ONCE);
    }
    fight.hit(me, foe, 1.2);
    if let Some(v) = friend {
        fight.hit(me, v, 0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    #[test]
    fn it_jumps_like_a_knight_and_only_onto_somebody() {
        let mut fight = on_stage(&[("CLARINET", (1, 1)), ("TUBA", (3, 2))]);
        assert_eq!(a_knights_jump_away(&fight, 0).first(), Some(1));
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!(sq(&fight, 0), (3, 2), "it stands where the enemy stood");
        assert_eq!(fight.apart(0, 1), 1);
        assert_eq!(losses(&fight, 1).len(), 1);
        // Two squares away, but straight.
        let fight = on_stage(&[("CLARINET", (1, 1)), ("TUBA", (3, 1))]);
        assert!(a_knights_jump_away(&fight, 0).is_empty());
    }

    #[test]
    fn whoever_is_a_mouse_squeaks_when_it_is_hit_and_the_paw_is_back() {
        let mut fight = on_stage(&[("CLARINET", (1, 1)), ("TUBA", (3, 2))]);
        turn(&mut fight, 0, &[], Some((Slot::Lv2, Aim::Foe(1))));
        assert_eq!(losses(&fight, 1).len(), 1);
        turn(&mut fight, 1, &[], None);
        assert_eq!(losses(&fight, 1).len(), 1, "nobody has hit it");
        assert_eq!(fight.stays_of(0).count(), 1);
        fight.of_mut(0).freeze = true;
        assert_eq!(turn(&mut fight, 0, &[], None), Play::Missed);
        assert_eq!(fight.stays_of(0).count(), 1, "it hasn't played again");
        turn(&mut fight, 0, &[], Some((Slot::Ability, Aim::Foe(1))));
        assert_eq!(losses(&fight, 1).len(), 3, "the hit, and the paw");
        assert_eq!(fight.stays_of(0).count(), 0, "the Clarinet has played again");
    }

    #[test]
    fn its_pawn_marches_to_the_edge_and_the_queen_sweeps_a_line() {
        let mut fight = on_stage(&[("CLARINET", (3, 1)), ("TUBA", (3, 4))]);
        // (it could march to the front too, but then the Tuba would stand before it)
        let aim = Aim::Dance(1, Dir(0));
        let all = pawns(&fight, 0);
        assert!(all.contains(&aim) && !all.contains(&Aim::Dance(1, Dir(2))), "{all:?}");
        turn(&mut fight, 0, &[], Some((Slot::Lv3, aim)));
        assert_eq!(losses(&fight, 1).len(), 1);
        // (it steps into her lines and stands there)
        turn(&mut fight, 1, &[(3, 3), (3, 2), (2, 1)], None);
        for who in [0, 1, 0, 1, 0] {
            turn(&mut fight, who, &[], None);
        }
        assert!(losses(&fight, 1).len() >= 2, "{:?}", log(&fight));
        assert_eq!(fight.stays_of(0).count(), 0, "she is gone after her line");
    }

    #[test]
    fn it_falls_from_roof_to_roof_onto_a_friend() {
        let mut fight = on_stage(&[
            ("CLARINET", (0, 0)),
            ("HARP", (0, 6)),
            ("TUBA", (3, 3)),
            ("FLUTE", (5, 4)),
        ]);
        let aim = Aim::At(2, q(&fight, 5, 4));
        assert!(streets(&fight, 0).contains(&aim));
        turn(&mut fight, 0, &[], Some((Slot::Low, aim)));
        assert_eq!(losses(&fight, 2).len(), 3);
        assert_eq!(losses(&fight, 3).len(), 1);
        assert_eq!(fight.apart(2, 3), 1);
    }
}
