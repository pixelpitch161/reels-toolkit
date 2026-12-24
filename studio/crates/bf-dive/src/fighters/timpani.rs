//! Timpani, the flying saucer: A copper saucer that picks up whatever it likes, you or a piece of the stage, and puts it down again all wrong.

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "TIMPANI",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Abduction",
            "Its light picks up a fighter within 2 squares. Then it flies on, up to 3 squares, also over gaps, with that fighter hanging below, and lets go on the big beat: on another enemy's head if it can.",
        ),
        Move::new(
            "HOLY COW",
            "Sucks in an enemy up to 4 squares away and drops it back as a cow. On its next turn the cow can only trot and butt somebody next to it, for half a hit. Then the costume bursts.",
        ),
        Move::new(
            "CROP CIRCLE",
            "Wheat shoots up on 3 by 3 squares round an enemy up to 4 squares away. The light drags it through like a pen and draws a grin; two mallets stamp the eyes. Enemies under the drawing are hit too.",
        ),
        Move::new(
            "MOTHERSHIP",
            "A giant saucer cuts 3 by 3 squares out of the stage, anywhere, and lifts the piece with everybody on it. On the big beat it drops it, turned half round. Every enemy on it is hit; friends land softly.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(in_its_light, abduction),
        Act::Foe(within_four, holy_cow),
        Act::Foe(within_four, crop_circle),
        Act::Own(pieces, mothership),
    ])
    // (it doesn't walk, it flies: over gaps, and over everybody's head)
    .walk(Slot::Ability, Walk::far(3).through().over())
    .walk(Slot::Lv2, Walk::STILL)
    .walk(Slot::Lv3, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The cow of HOLY COW: a costume, until the turn of the one in it is over.
    Cow {
        /// Who is in it.
        on: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        let Own::Cow { on } = *self;
        Some(on.into())
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        if self.on() == Some(who) {
            Takes::Turn
        } else {
            Takes::Nothing
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        plays_the_cow(fight, it, who);
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        if self.on() == Some(who) {
            // (a turn it misses takes no time)
            let bursts = if fight.now.beats < 4 { 0.0 } else { BURSTS };
            fight.later(bursts, |fight| fight.end(it));
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        // (half of a turn is gone)
        0.5
    }
}

// ---- Abduction

/// Where it took off this turn.
fn took_off(fight: &Fight, me: usize) -> At {
    if fight.now.steps == 0 {
        fight.at(me)
    } else {
        fight.now.start.into()
    }
}

/// Everybody it can pick up before it flies on.
fn in_its_light(fight: &Fight, me: usize) -> Heads {
    let near = fight.near_to(me, took_off(fight, me), 2);
    near.only(|v| !fight.of(v).dug)
}

/// It has flown on with it, and lets go: over another enemy next to it, from whose head it rolls off, or over the floor next
/// to it. Tells of whom it `drops`, and on whom, if there is somebody: the squares are where it picked it up, where that
/// comes down, and where it stays then.
fn abduction(fight: &mut Fight, me: usize, foe: usize) {
    let (start, here, from) = (took_off(fight, me), fight.at(me), fight.at(foe));
    let below = fight.near(me, 1).only(|v| v != foe).first();
    let over = below.map_or(here, |v| fight.at(v));
    let on = if start == here {
        fight.toward(me, foe)
    } else {
        fight.field.stage.dir_to(start, here)
    };
    // (it goes on the way it flew; its old square is free again)
    let old = [from].into_iter().filter(|&q| q != over && fight.dist(q, over) == 1);
    let lands = best_of(fight.spots(over, 1).into_iter().chain(old), |q| {
        -f64::from(fight.field.stage.dir_to(over, q).apart(on))
    });
    let lands = lands.unwrap_or(from);
    let down = if below.is_some() { over } else { lands };
    let whom = [foe].into_iter().chain(below).collect();
    fight.tell(me, say("drops").whom(whom).at(from).at(down).at(lands));
    fight.send(foe, lands, Way::AT_ONCE);
    fight.hit(me, foe, 1.0);
    if let Some(v) = below {
        fight.hit(me, v, 0.7);
    }
}

// ---- HOLY COW

/// How many beats after the big one of its turn the costume bursts.
const BURSTS: f64 = 0.7;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `cow` that falls out: whom, and where. She comes with the same.
fn holy_cow(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && matches!(own, All::Timpani(Own::Cow { on }) if usize::from(*on) == foe));
    let at = fight.at(foe);
    fight.tell(me, say("cow").on(foe).at(at));
    fight.hit(me, foe, 0.9);
    if fight.alive(foe) {
        let own = Own::Cow { on: foe as u8 };
        fight.comes_to_stay(me, own, Span::Open, say("cow").on(foe).at(at));
    }
}

/// `who` trots up to an enemy of its own, of those it can get next to the one with the least health, and butts it. The cow
/// tells that she `trots`, and whom she `butts`.
fn plays_the_cow(fight: &mut Fight, it: It, who: usize) {
    let walks = fight.walks(who, fight.most_steps(who), Walk::USUAL);
    let next_to = |v: usize| walks.ends.into_iter().any(|q| fight.far(q, v) <= 1);
    let near = fight.foes(who).only(next_to).sorted_by(|v| fight.hp(v)).first();
    let end = near.or_else(|| fight.nearest(who)).and_then(|v| {
        best_of(walks.ends, |q| {
            let off = fight.far(q, v).max(1);
            -f64::from(off) - 0.1 * f64::from(walks.steps[q]) - 0.02 * fight.straight(q, fight.at(v))
        })
    });
    fight.does(it, say("trots").on(who));
    fight.walk(who, walks.path(end.unwrap_or(fight.at(who))), 0.0, None);
    fight.beats(who, 3);
    fight.set_time(fight.now.hit);
    // (something may have stopped her on her way)
    let whom = near.filter(|&v| fight.alive(who) && fight.alive(v) && fight.apart(who, v) <= 1);
    if let Some(v) = whom.filter(|_| fight.stays_on(it)) {
        fight.does(it, say("butts").on(v));
        fight.hit(who, v, 0.5);
    }
}

// ---- CROP CIRCLE

/// The middle of the field round `foe`: its own square, unless a field a square further has more floor under it.
fn middle_of_the_field(fight: &Fight, foe: usize) -> At {
    let at = fight.at(foe);
    let some = fight.round_about(at, 1);
    let middle = best_of(some, |q| {
        fight.round_about(q, 1).many() as f64 - 0.1 * fight.straight(q, at)
    });
    middle.unwrap_or(at)
}

/// Whether the face goes over square `q` of the field round `mid`: the eyes are in its corners at the back, and the grin goes
/// down on one side, across at the front, and up again. Only the nose and the forehead are left.
fn is_drawn(fight: &Fight, mid: At, q: At) -> bool {
    let (m, s) = (fight.field.sq(mid), fight.field.sq(q));
    let (c, r) = (s.c - m.c, s.r - m.r);
    c.abs() <= 1 && r.abs() <= 1 && (c != 0 || r > 0)
}

/// Tells of the one who `draws`: the middle of the field, where it is picked up, and where it ends, as the nose; and of the
/// others `under` the face.
fn crop_circle(fight: &mut Fight, me: usize, foe: usize) {
    let (mid, from) = (middle_of_the_field(fight, foe), fight.at(foe));
    let ends = if fight.free(mid) { mid } else { from };
    let on_it = |v: usize| fight.body(v).into_iter().any(|q| is_drawn(fight, mid, q));
    let under = fight.foes(me).only(|v| v != foe && on_it(v));
    fight.tell(me, say("draws").on(foe).at(mid).at(from).at(ends));
    if !under.is_empty() {
        fight.tell(me, say("under").whom(under));
    }
    fight.send(foe, ends, Way::AT_ONCE);
    fight.hit(me, foe, 1.7);
    for v in under {
        fight.hit(me, v, 0.7);
    }
}

// ---- MOTHERSHIP

/// Whether `q` can be a part of the piece it cuts out: what stands there rides along, but not a hole or a wall.
fn is_whole(fight: &Fight, q: At) -> bool {
    !fight.shut(q) || fight.stood.shut.has(q)
}

/// The square that `q` is on when a piece of floor round `mid` is turned half round, if there is floor.
fn across(fight: &Fight, mid: At, q: At) -> Option<At> {
    let (m, s) = (fight.field.sq(mid), fight.field.sq(q));
    let there = fight.field.stage.find(Sq::new(2 * m.c - s.c, 2 * m.r - s.r));
    there.filter(|&t| is_whole(fight, t))
}

/// The squares it cuts out round `mid`: 3 by 3, but only those that fit into their hole again the other way round. What
/// stands there and can't ride along (a ship, say) keeps its squares: somebody might come down on it.
fn piece(fight: &Fight, mid: At) -> Squares {
    let to = |q: At| across(fight, mid, q).unwrap_or(q);
    let mut stuck = Squares::NONE;
    for stay in &fight.stays {
        let stands = stay.own.lasts().stands(fight, stay.it());
        if stands.into_iter().any(|q| to(q) != q) && stay.own.lasts().carried(&to).is_none() {
            stuck.join(stands);
        }
    }
    let fits = |&q: &At| {
        let other = across(fight, mid, q);
        is_whole(fight, q) && !stuck.has(q) && other.is_some_and(|t| !stuck.has(t))
    };
    fight.round_about(mid, 1).into_iter().filter(fits).collect()
}

/// The middles of the pieces with the most enemies on them, the biggest pieces first, then those with the weakest enemies.
/// (Which of them it is makes a difference to where everybody stands after that.)
fn pieces(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.foes(me).only(|v| !fight.of(v).away);
    let near = |&q: &At| foes.into_iter().any(|v| fight.far(q, v) <= 1);
    let mut all = Vec::new();
    for mid in (0..fight.field.stage.n()).filter(near) {
        let piece = piece(fight, mid);
        let on = fight.foes_on(me, piece);
        if !on.is_empty() {
            let health: u16 = on.into_iter().map(|v| fight.hp(v)).sum();
            all.push(((HEADS - on.len(), SQUARES - piece.many(), health), mid));
        }
    }
    all.sort_unstable();
    let fewer = all.iter().position(|a| a.0.0 != all[0].0.0);
    let best = all.iter().take(fewer.unwrap_or(all.len()).min(8));
    best.map(|&(_, mid)| Aim::Square(mid)).collect()
}

/// Tells of the piece it `cuts` out: first the square in its middle, then all of them, and everybody on it. They are where it
/// comes down again.
fn mothership(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Square(mid) = aim else { return };
    let piece = piece(fight, mid);
    let turned = |q: At| Some((q, across(fight, mid, q)?));
    let moved: Vec<(At, At)> = piece.into_iter().filter_map(turned).collect();
    let on = fight.there().only(|v| piece.has(fight.at(v)));
    let foes = fight.foes_on(me, piece);
    fight.tell(me, say("cuts").at(mid).all(piece).whom(on));
    fight.carry(&moved, Way::AT_ONCE);
    for v in foes {
        fight.hit(me, v, 2.5);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// What `v` lost so far, in average hits of `me`.
    fn lost(fight: &Fight, me: usize, v: usize) -> f64 {
        let all: u16 = losses(fight, v).iter().map(|l| l.1).sum();
        f64::from(all) / (fight.field.average * fight.field.strength[me])
    }

    fn is_about(is: f64, share: f64) {
        assert!((is - share).abs() <= 0.09 * share, "{is} is not {share}");
    }

    #[test]
    fn it_flies_off_with_one_and_drops_it_on_its_friend() {
        let who = [
            ("TIMPANI", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (1, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        let aim = Some((Slot::Ability, Aim::Foe(2)));
        // (over the head of the one it takes along)
        assert_eq!(
            turn(&mut fight, 0, &[(1, 3), (2, 3), (3, 3)], aim),
            Play::Move(Slot::Ability)
        );
        assert_eq!((sq(&fight, 0), sq(&fight, 2), sq(&fight, 3)), ((3, 3), (5, 3), (4, 3)));
        is_about(lost(&fight, 0, 2), 1.0);
        is_about(lost(&fight, 0, 3), 0.7);
        // One that was too far away when it took off isn't picked up.
        let mut fight = on_stage(&[("TIMPANI", (0, 3)), ("TUBA", (4, 3))]);
        let aim = Some((Slot::Ability, Aim::Foe(1)));
        assert_eq!(turn(&mut fight, 0, &[(1, 3), (2, 3)], aim), Play::Walk);
        assert_eq!(
            turn(&mut fight, 0, &[(3, 2), (4, 2), (5, 2)], aim),
            Play::Move(Slot::Ability)
        );
        assert_eq!(sq(&fight, 1), (6, 2), "and one alone lands on the floor");
    }

    #[test]
    fn a_cow_can_only_trot_and_butt() {
        let who = [
            ("TIMPANI", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        is_about(lost(&fight, 0, 2), 0.9);
        let play = turn(&mut fight, 2, &[(5, 3)], Some((Slot::Low, Aim::All)));
        assert_eq!(play, Play::Taken, "it isn't asked");
        assert_eq!(fight.apart(2, 0), 1, "she trots up to the one she can get at");
        is_about(lost(&fight, 2, 0), 0.5);
        assert!(fight.stays.is_empty(), "and out of the costume it is");
    }

    #[test]
    fn it_draws_a_face_with_one_and_who_is_under_it_is_hit() {
        // Both eyes and the grin, but not the forehead.
        for (harp, share) in [
            ((2, 2), 0.7),
            ((4, 2), 0.7),
            ((2, 3), 0.7),
            ((3, 4), 0.7),
            ((3, 2), 0.0),
        ] {
            let who = [("TIMPANI", (0, 3)), ("OBOE", (4, 4)), ("TUBA", (3, 3)), ("HARP", harp)];
            let mut fight = on_stage(&who);
            play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
            is_about(lost(&fight, 0, 2), 1.7);
            is_about(lost(&fight, 0, 3), share);
            assert!(losses(&fight, 1).is_empty());
        }
        // In a corner the field is where there is floor, and the pen ends in its middle.
        let mut fight = on_stage(&[("TIMPANI", (0, 3)), ("TUBA", (0, 0))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(sq(&fight, 1), (1, 1));
    }

    #[test]
    fn it_puts_a_piece_of_the_stage_back_the_wrong_way_round() {
        let who = [
            ("TIMPANI", (0, 3)),
            ("OBOE", (4, 4)),
            ("TUBA", (2, 2)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Low).aims(&fight, 0);
        let mids = [q(&fight, 3, 2), q(&fight, 3, 3)].map(Aim::Square);
        assert_eq!(aims, mids, "only the pieces with both of them on");
        play_at(&mut fight, 0, Slot::Low, mids[1]);
        assert_eq!((sq(&fight, 1), sq(&fight, 2), sq(&fight, 3)), ((2, 2), (4, 4), (2, 3)));
        is_about(lost(&fight, 0, 2), 2.5);
        is_about(lost(&fight, 0, 3), 2.5);
        assert!(losses(&fight, 1).is_empty(), "friends land softly");
    }

    #[test]
    fn a_ship_is_too_much_for_the_saucer() {
        let who = [
            ("TIMPANI", (0, 6)),
            ("OBOE", (3, 2)),
            ("CONTRABASS CLARINET", (3, 5)),
            ("TUBA", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 2, Slot::Low, Aim::Far(Dir::ALL[2], 3));
        let [ship] = &fight.stays[..] else {
            panic!("{:?}", fight.stays)
        };
        let ship = ship.own.lasts().stands(&fight, ship.it());
        assert_eq!(ship.many(), 9);
        // Right before its bow it cuts out just the row that comes down where it was.
        assert_eq!(piece(&fight, q(&fight, 3, 3)).many(), 3);
        assert!((0..fight.field.stage.n()).all(|mid| piece(&fight, mid).both(ship).none()));
    }
}
