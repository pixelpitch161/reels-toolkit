//! Alto Sax, the light show: It only moves the lights, and the lights do things lights should never do.

use super::prelude::*;
use crate::tape::CARD;

pub(crate) const KIT: Kit = Kit {
    key: "ALTO SAX",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Shadow boxing",
            "Shines a spotlight on an enemy up to 4 squares away, in any direction. Its own shadow falls on the square behind it, stands up and punches it. Another enemy standing in that shadow is punched as well.",
        ),
        Move::new(
            "LASER SHOW",
            "A laser dot jumps about in front of an enemy up to 5 squares away. Like a cat, it must pounce after it, three squares, wherever the Alto wants, and ends flat on its nose or on a friend.",
        ),
        Move::new(
            "LIVE VIA SATELLITE",
            "A satellite films one enemy, anywhere, and shows it live on the floor, 3 x 3 squares large, for two rounds. Whoever steps on the picture steps on the enemy: every step hurts it, its own steps too.",
        ),
        Move::new(
            "SUNNY SIDE UP",
            "The sun that was going down behind the stage comes back up, huge. It shines down the stage from the back wall to the front and fries every enemy, except those who stand in somebody's shadow.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(Moves::new([
    Act::Foe(within_four, shadow_boxing),
    Act::Own(whom_to_lead_and_where_to, laser_show),
    Act::Own(whom_to_film_and_where, live_via_satellite),
    Act::All(anybody_in_the_sun, sunny_side_up),
]));

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The picture of LIVE VIA SATELLITE.
    Film {
        /// Who is on it.
        on: u8,
        /// The squares it is shown on.
        nine: Squares,
    },
}

/// What a step on the picture does to the one it shows.
const STEP: f64 = 0.2;

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        let Own::Film { on, .. } = *self;
        Some(on.into())
    }

    /// (However it got there, and whoever it is. In the middle of a move, which may be its own, nobody goes out over a step.)
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, to: At, _: How) {
        let Own::Film { on, nine } = *self;
        if !nine.has(to) {
            return;
        }
        let on = usize::from(on);
        let last = 2.0 * STEP * fight.field.average * fight.field.strength[it.by];
        let hurts = !fight.now.hitting || f64::from(fight.hp(on)) > last;
        fight.later(lands_in(fight, who), |fight| {
            fight.does(it, say("step").on(on).on(who).at(to));
            if hurts {
                fight.bites(it, on, STEP);
            }
        });
    }

    /// (Its own side and everybody who is against it see that differently.)
    fn floor(&self, fight: &Fight, it: It, who: usize, floor: &mut Floor) {
        let Own::Film { on, nine } = *self;
        let step = STEP * fight.field.average * fight.field.strength[it.by];
        let cost = if fight.against(who, on.into()) { -step } else { step };
        nine.for_each(|q| floor.cost[q] += cost);
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let Own::Film { on, nine } = *self;
        let rounds = f64::from(fight.now.sn - it.born) / fight.living().len().max(1) as f64;
        let steps = |v: usize| {
            let far = nine.map(|q| fight.dist(fight.at(v), q)).min().unwrap_or(FAR);
            match (fight.against(v, on.into()), far) {
                (true, 0..=3) => 1.6,
                (true, _) => 0.5,
                (false, 0..=1) => 0.8,
                (false, _) => 0.2,
            }
        };
        STEP * (2.0 - rounds).max(0.0) * fight.there().into_iter().map(steps).sum::<f64>()
    }
}

/// How many beats from now `who` has both feet on the floor after it has set off, but no later than the next turn starts, a beat
/// after the big one.
fn lands_in(fight: &Fight, who: usize) -> f64 {
    let Some(tape) = &fight.tape else { return 0.0 };
    let its = |what: &What| match *what {
        What::Move { who: v, way, .. } if v == who => Some(way.filter(|w| !w.lands).map_or(0.0, |w| w.beats)),
        _ => None,
    };
    let last = tape.written().iter().rev().find_map(|e| Some((e.beat, its(&e.what)?)));
    let lands = last.map_or(0.0, |(beat, takes)| beat + takes - tape.beat());
    let left = 1.0 - (tape.beat() - CARD - fight.now.hit);
    lands.min(left).max(0.0)
}

// ---- Shadow boxing

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `shadow` that gets up: whose it is (and whom else it hits), the square in the light, and the one it falls on.
fn shadow_boxing(fight: &mut Fight, me: usize, foe: usize) {
    let (at, on) = (fight.at(foe), falls_on(fight, me, foe));
    let other = fight.who(on).filter(|&v| v != foe && fight.against(me, v));
    let mut whom = Heads::new();
    whom.push(foe);
    other.into_iter().for_each(|v| whom.push(v));
    fight.tell(me, say("shadow").whom(whom).at(at).at(on));
    fight.hit(me, foe, 1.0);
    if let Some(v) = other {
        fight.hit(me, v, 0.5);
    }
}

/// The square behind `foe`, seen from `me`, or the one nearest to that where there is floor (where it stands, if there is none).
fn falls_on(fight: &Fight, me: usize, foe: usize) -> At {
    let at = fight.at(foe);
    let (a, b) = (fight.field.sq(fight.at(me)), fight.field.sq(at));
    let (x, y) = (f64::from(b.c - a.c), f64::from(b.r - a.r));
    let there = Dir::ALL.into_iter().filter_map(|dir| Some((dir, fight.step(at, dir)?)));
    let behind = there.map(|(dir, q)| {
        let len = if dir.slant() { std::f64::consts::SQRT_2 } else { 1.0 };
        let ahead = (x * f64::from(dir.dc()) + y * f64::from(dir.dr())) / len / x.hypot(y).max(1.0);
        // (of two that are as good, the one with somebody to hit)
        let hits = fight.who(q).is_some_and(|v| fight.against(me, v));
        (ahead + if hits { 0.01 } else { 0.0 }, q)
    });
    // (never back towards the light)
    let behind: Vec<(f64, At)> = behind.filter(|b| b.0 > -0.5).collect();
    best_of(behind, |b| b.0).map_or(at, |b| b.1)
}

// ---- LASER SHOW

/// How many times an enemy pounces, and when it lands: the last time on the big beat.
const POUNCES: usize = 3;
const LANDS: [f64; POUNCES] = [-1.5, -0.5, 0.0];
const POUNCE: Way = Way::flies(0.35, 0.35).landing();
const LEAP: Way = Way::flies(0.45, 1.1).landing();

/// Whom, and where its last pounce ends: on every friend of it that it gets to, on the way that hurts it most, and out on four
/// sides.
fn whom_to_lead_and_where_to(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for foe in fight.near(me, 5).only(|v| !fight.of(v).dug) {
        let chases = chases(fight, foe);
        let from = fight.field.sq(fight.at(foe));
        let mut ends = Squares::NONE;
        for chase in &chases {
            if friend_on(fight, foe, chase.end()).is_some() {
                ends.add(chase.end());
            }
        }
        if let Some(worst) = best_of(chases.iter().copied(), |c| c.hurts).filter(|c| c.hurts > 1.0) {
            ends.add(worst.end());
        }
        let away = fight.toward(me, foe);
        for dir in [0, 2, 4, 6].map(|k| away.turned(k)) {
            let (c, r) = (from.c + 3 * dir.dc(), from.r + 3 * dir.dr());
            let near = |chase: Chase| {
                let q = fight.field.sq(chase.end());
                let alone = friend_on(fight, foe, chase.end()).is_none();
                -f64::from(q.c - c).hypot(f64::from(q.r - r)) - if alone { 0.0 } else { 9.0 }
            };
            best_of(chases.iter().copied(), near).into_iter().for_each(|c| ends.add(c.end()));
        }
        aims.extend(ends.map(|q| Aim::At(foe, q)));
    }
    aims
}

/// Where a dot leads an enemy, pounce by pounce, and what that does to it on its way, in health (and a little for the fun of it).
#[derive(Clone, Copy)]
struct Chase {
    way: [At; POUNCES],
    hurts: f64,
}

impl Chase {
    fn end(&self) -> At {
        self.way[POUNCES - 1]
    }
}

fn friend_on(fight: &Fight, foe: usize, q: At) -> Option<usize> {
    fight.who(q).filter(|&v| v != foe && !fight.against(v, foe))
}

/// To every square where the last of its pounces can end, the way there that hurts `foe` most. Each gets it to a free square beside
/// the last one, and only the last one onto a friend.
fn chases(fight: &Fight, foe: usize) -> Vec<Chase> {
    let from = fight.at(foe);
    let floor = fight.floor(foe);
    let hurts = |q: At| floor.cost[q] + fight.trap(foe, q).map_or(0.0, |t| t.0);
    // (the Alto may still be on its way over some of them)
    let mut walked: Squares = fight.now.path.into_iter().collect();
    if !walked.none() {
        walked.add(fight.now.start.into());
    }
    let open = |q: At| q == from || fight.free(q) && !walked.has(q);
    let mut chases = vec![Chase {
        way: [from; POUNCES],
        hurts: 0.0,
    }];
    for i in 0..POUNCES {
        let mut best = [None::<Chase>; SQUARES];
        for chase in chases {
            let at = if i == 0 { from } else { chase.way[i - 1] };
            let mut goes = |q: At, more: f64| {
                let hurts = chase.hurts + more;
                if best[q].is_none_or(|b| b.hurts < hurts) {
                    let mut way = chase.way;
                    way[i..].fill(q);
                    best[q] = Some(Chase { way, hurts });
                }
            };
            let mut shut_in = true;
            for (dir, q) in Dir::ALL.into_iter().filter_map(|dir| Some((dir, fight.step(at, dir)?))) {
                if open(q) {
                    // (it goes nowhere twice, and rather round a corner than straight on)
                    let twice = q == from || chase.way[..i].contains(&q);
                    let before = if i == 1 { from } else { chase.way[i.saturating_sub(2)] };
                    let straight = i > 0 && at != before && fight.field.stage.dir_to(before, at) == dir;
                    goes(q, hurts(q) - if twice { 0.5 } else { 0.0 } - if straight { 0.1 } else { 0.0 });
                    shut_in = false;
                } else if i + 1 == POUNCES && friend_on(fight, foe, q).is_some() {
                    goes(q, 0.0);
                    shut_in = false;
                }
            }
            if shut_in {
                goes(at, 0.0);
            }
        }
        chases = best.into_iter().flatten().collect();
    }
    chases
}

/// Tells of the `dot`: whom it leads, from where, and over which squares. Then of the `splat`: who comes down, from where, on which
/// square, and on which friend.
fn laser_show(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, end) = aim else { return };
    let Some(chase) = chases(fight, foe).into_iter().find(|c| c.end() == end) else {
        return;
    };
    let from = fight.at(foe);
    fight.later(-3.0, |fight| fight.tell(me, say("dot").on(foe).at(from).all(chase.way)));
    let mut led = true;
    for i in 0..POUNCES - 1 {
        fight.later(LANDS[i], |fight| fight.send(foe, chase.way[i], POUNCE));
        // (something on its way may have got hold of it)
        led = led && fight.alive(foe) && fight.at(foe) == chase.way[i];
        if !led {
            break;
        }
    }
    if !fight.alive(foe) {
        return;
    }
    let (here, end) = (fight.at(foe), if led { end } else { fight.at(foe) });
    let friend = friend_on(fight, foe, end);
    if friend.is_none() {
        fight.send(foe, end, LEAP);
    }
    let whom = friend.map_or(say("splat").on(foe), |v| say("splat").on(foe).on(v));
    fight.tell(me, whom.at(here).at(end));
    fight.hit(me, foe, 1.2);
    if let Some(v) = friend {
        fight.hit(me, v, 0.5);
    }
}

// ---- LIVE VIA SATELLITE

/// Any enemy, and the middle of its picture: up to four free squares within a jump of `me`, those with the most floor round them,
/// and the enemies' feet near.
fn whom_to_film_and_where(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.foes(me);
    let good = |q: At| {
        let floor = fight.round_about(q, 1).many() as f64;
        let feet = foes.into_iter().filter(|&v| fight.far(q, v) <= 2).count() as f64;
        // (it would rather not stand on it itself, or it hides a part)
        let beside = if fight.dist(q, fight.at(me)) == 2 { 0.6 } else { 0.0 };
        floor + 0.4 * feet + beside
    };
    let mut mids: Vec<At> = fight.spots(fight.at(me), 2).into_iter().collect();
    mids.sort_by(|&a, &b| good(b).total_cmp(&good(a)));
    mids.truncate(4);
    if mids.is_empty() {
        mids.push(fight.at(me));
    }
    let all = foes.into_iter().flat_map(|v| mids.iter().map(move |&q| Aim::At(v, q)));
    all.collect()
}

/// Tells who is `live` on which squares, and where from and onto which one the Alto jumps. The `film` stays.
fn live_via_satellite(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, mid) = aim else { return };
    let nine = fight.round_about(mid, 1);
    fight.tell(me, say("live").on(foe).at(fight.at(me)).at(mid).all(nine));
    fight.end_all(|by, own| by == me && matches!(*own, All::AltoSax(Own::Film { .. })));
    fight.hit(me, foe, 0.9);
    let own = Own::Film { on: foe as u8, nine };
    fight.comes_to_stay(me, own, Span::Rounds(2), say("film").on(foe).at(mid).all(nine));
}

// ---- SUNNY SIDE UP

fn anybody_in_the_sun(fight: &Fight, me: usize) -> bool {
    in_the_sun(fight, me).len() > 0
}

/// The enemies who stand in nobody's shadow: with nobody in their column between them and the back wall.
fn in_the_sun(fight: &Fight, me: usize) -> Heads {
    let there = fight.there();
    let sq = |v: usize| fight.field.sq(fight.at(v));
    let before = |v: usize, w: usize| sq(w).c == sq(v).c && sq(w).r < sq(v).r && !fight.of(w).dug;
    fight.foes(me).only(|v| !there.into_iter().any(|w| before(v, w)))
}

/// Tells who is `fried` and who is in the `shade`.
fn sunny_side_up(fight: &mut Fight, me: usize) {
    let fried = in_the_sun(fight, me);
    let share = if fried.len() > 1 { 1.5 } else { 2.5 };
    fight.tell(me, say("fried").whom(fried));
    fight.tell(me, say("shade").whom(fight.foes(me).only(|v| !fried.has(v))));
    for v in fried {
        fight.hit(me, v, share);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What hurt `v` so far, in average hits of the Alto (up to 8 % of luck either way).
    fn hits(fight: &Fight, v: usize) -> Vec<f64> {
        let hit = fight.field.average * fight.field.strength[0];
        losses(fight, v).into_iter().map(|(_, took)| f64::from(took) / hit).collect()
    }

    fn about(had: &[f64], want: &[f64]) -> bool {
        had.len() == want.len() && had.iter().zip(want).all(|(a, b)| (a / b - 1.0).abs() < 0.12)
    }

    #[test]
    fn a_shadow_punches_its_owner_and_who_stands_in_it() {
        let who = [
            ("ALTO SAX", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert!(about(&hits(&fight, 2), &[1.0]) && about(&hits(&fight, 3), &[0.5]));
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((4, 3), (5, 3)));
        // Nobody is behind the Harp, but with its back to the edge its shadow falls to the side, where somebody is.
        fight.put(3, q(&fight, 6, 3), How::Push);
        fight.put(2, q(&fight, 6, 4), How::Push);
        fight.put(0, q(&fight, 3, 3), How::Push);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(3));
        assert_eq!((hits(&fight, 2).len(), hits(&fight, 3).len()), (2, 2));
    }

    #[test]
    fn a_dot_leads_the_enemy_over_three_squares_and_onto_its_friend() {
        let who = [
            ("ALTO SAX", (1, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        let to = q(&fight, 6, 3);
        play_at(&mut fight, 0, Slot::Lv2, Aim::At(2, to));
        assert_eq!(sq(&fight, 2), (6, 3));
        assert!(about(&hits(&fight, 2), &[1.2]));
        // On its friend it doesn't come to a stop, but beside it.
        let to = q(&fight, 6, 6);
        fight.put(0, q(&fight, 4, 3), How::Push);
        assert!(whom_to_lead_and_where_to(&fight, 0).iter().any(|a| matches!(*a, Aim::At(2, q) if q == to)));
        play_at(&mut fight, 0, Slot::Lv2, Aim::At(2, to));
        assert_eq!(fight.dist(fight.at(2), to), 1);
        assert!(about(&hits(&fight, 2), &[1.2, 1.2]) && about(&hits(&fight, 3), &[0.5]));
    }

    #[test]
    fn every_step_on_its_picture_hurts_an_enemy() {
        let mut fight = on_stage(&[("ALTO SAX", (0, 3)), ("TUBA", (5, 3))]);
        let mid = q(&fight, 2, 3);
        play_at(&mut fight, 0, Slot::Lv3, Aim::At(1, mid));
        assert_eq!(sq(&fight, 0), (0, 3));
        assert!(about(&hits(&fight, 1), &[0.9]));
        // Its own first step isn't on it yet, its second one is, and so are both of the Alto's.
        walks(&mut fight, 1, &[(4, 3), (3, 3)]);
        assert!(about(&hits(&fight, 1), &[0.9, 0.2]));
        walks(&mut fight, 0, &[(1, 3), (2, 2)]);
        assert!(about(&hits(&fight, 1), &[0.9, 0.2, 0.2, 0.2]));
        // A dot that leads it over that hurts it with every pounce, and takes the way where it does.
        let over = whom_to_lead_and_where_to(&fight, 0).into_iter().filter(|aim| {
            let mut then = fight.imagined();
            then.play(0, Slot::Lv2, *aim);
            let took = f64::from(fight.hp(1) - then.hp(1));
            took > 1.7 * fight.field.average * fight.field.strength[0]
        });
        assert!(over.count() > 0);
        walks(&mut fight, 1, &[]);
        assert_eq!(fight.stays.len(), 1);
        walks(&mut fight, 0, &[]);
        assert!(fight.stays.is_empty());
    }

    #[test]
    fn the_sun_fries_everybody_without_shade() {
        let who = [
            ("ALTO SAX", (1, 5)),
            ("OBOE", (0, 0)),
            ("TUBA", (3, 1)),
            ("HARP", (3, 6)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert!(about(&hits(&fight, 2), &[2.5]) && hits(&fight, 3).is_empty());
        // Beside its friend's shadow it is fried as well, but not in that of an enemy.
        fight.put(3, q(&fight, 4, 6), How::Push);
        play(&mut fight, 0, Slot::Low);
        assert!(about(&hits(&fight, 2), &[2.5, 1.5]) && about(&hits(&fight, 3), &[1.5]));
        fight.put(3, q(&fight, 1, 6), How::Push);
        fight.put(2, q(&fight, 0, 3), How::Push);
        assert!(!anybody_in_the_sun(&fight, 0));
    }
}
