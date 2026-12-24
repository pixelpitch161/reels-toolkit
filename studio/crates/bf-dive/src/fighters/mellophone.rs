//! Mellophone, the halftime show: A whole halftime show by itself, with its own echo for a partner; sooner or later every enemy is part of the show.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "MELLOPHONE",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Slapback",
            "Blasts a fighter up to 3 squares away. A see-through echo of itself stays where it stood: on its next turn, when the real one has walked on, the echo blasts the nearest enemy within 3 squares as well.",
        ),
        Move::new(
            "HALFTIME",
            "Both teams change ends: everybody runs straight through the middle to the opposite square, all at the same time. In passing, the Mellophone and its friends give every enemy they meet a high five, far too hard.",
        ),
        Move::new(
            "KISS CAM",
            "The big screen picks two enemies anywhere on the stage. They have to rush together, over gaps too, and kiss with a crash. One enemy alone has to kiss the Mellophone's echo: that is only air, and it falls flat.",
        ),
        Move::new(
            "GRAND FINALE",
            "Straps a rocket to an enemy up to 4 squares away. It shoots up and bursts into a giant picture of itself, 3 by 3 squares large. The sparks rain on every enemy under it; then it drops down itself.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(within_three, slapback),
        Act::All(anybody, halftime),
        Act::Own(couples, kiss_cam),
        Act::Foe(within_four, grand_finale),
    ])
    // (everybody is on the run from the first beat)
    .walk(Slot::Lv2, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The echo of Slapback, where it stood.
    Echo { at: u8 },
}

impl Lasts for Own {
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        let Own::Echo { at } = *self;
        if who == it.by && beat == 4 && it.born != fight.now.sn {
            plays_again(fight, it, at.into());
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Echo { at } = *self;
        let new = to(at.into()) as u8;
        (new != at).then_some(Own::Echo { at: new }.into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        let Own::Echo { at } = *self;
        let near = |r| !fight.near_to(it.by, at.into(), r).is_empty();
        match () {
            _ if near(3) => 0.3,
            _ if near(5) => 0.2,
            _ => 0.1,
        }
    }
}

// ---- Slapback

/// How far a blast gets, its own and the echo's.
const FAR_AWAY: u8 = 3;
/// How many beats after the big one the echo plays: it is an echo.
const LATER: f64 = 0.5;

fn within_three(fight: &Fight, me: usize) -> Heads {
    fight.near(me, FAR_AWAY)
}

/// Tells of the `blast`, from where and at whom. The `echo` stays where it stands now.
fn slapback(fight: &mut Fight, me: usize, foe: usize) {
    let at = fight.at(me);
    fight.tell(me, say("blast").at(at).on(foe));
    fight.hit(me, foe, 0.7);
    if fight.alive(me) {
        fight.comes_to_stay(me, Own::Echo { at: at as u8 }, Span::Open, say("echo").at(at));
    }
}

/// The echo blasts the nearest enemy it reaches, tells of it (`again`: from where, and at whom if there is somebody), and is
/// gone.
fn plays_again(fight: &mut Fight, it: It, at: At) {
    let foe = fight.near_to(it.by, at, FAR_AWAY).first();
    fight.later(LATER, |fight| {
        let again = say("again").at(at);
        fight.does(it, foe.map_or(again, |v| again.on(v)));
        if let Some(foe) = foe {
            // (when its fighter has hit somebody on this turn as well, it can finish somebody off)
            fight.now.hitting = fight.of(it.by).hit;
            fight.bites(it, foe, 0.4);
            fight.now.hitting = false;
            fight.take_back();
        }
        fight.end(it);
    });
}

// ---- HALFTIME

fn anybody(fight: &Fight, me: usize) -> bool {
    !fight.foes(me).is_empty()
}

/// Everybody `runs`: who, from where and to where, from the first beat of the turn on. They meet in the middle on the big
/// beat, and there the enemies get their `five`: n is how many hands hit it.
fn halftime(fight: &mut Fight, me: usize) {
    let from: Vec<(usize, At)> = fight.there().into_iter().map(|v| (v, fight.at(v))).collect();
    let ends: Vec<(usize, At, Way)> = from
        .iter()
        .map(|&(v, q)| (v, opposite(fight, q), Way::AT_ONCE))
        .collect();
    let (us, them) = (fight.mates(me).len(), fight.foes(me));
    // (they are drawn on their way all the time: here they are at the other end at once)
    fight.send_all(&ends);
    fight.later(-3.0, |fight| {
        for &(v, q) in &from {
            fight.tell(me, say("runs").on(v).at(q).at(fight.at(v)));
        }
    });
    // Everybody has two hands, and every enemy gets at least one, but nobody's twice.
    let hands = (2 * us / them.len().max(1)).clamp(1, us);
    for foe in them {
        fight.tell(me, say("five").on(foe).n(hands as f64));
        fight.hit(me, foe, 1.1 + 0.3 * (hands - 1) as f64);
    }
}

/// The square opposite `q`, straight through the middle of the stage, or the nearest one to it there is.
fn opposite(fight: &Fight, q: At) -> At {
    let stage = &fight.field.stage;
    let (w, h, s) = (stage.map.w() as i8, stage.map.h() as i8, fight.field.sq(q));
    let (c, r) = (w - 1 - s.c, h - 1 - s.r);
    let far = |t: At| {
        let t = fight.field.sq(t);
        f64::from(t.c - c).powi(2) + f64::from(t.r - r).powi(2)
    };
    best_of(0..stage.n(), |t| -far(t)).unwrap_or(q)
}

// ---- KISS CAM

/// How they are dragged together: for two beats, up to the big one.
const RUSH: Way = Way::slides(2.0).landing();

/// Every two of them, or the only one there is.
fn couples(fight: &Fight, me: usize) -> Vec<Aim> {
    let loose = fight.foes(me).only(|v| !fight.of(v).dug);
    let mut aims = Vec::new();
    for (i, a) in loose.into_iter().enumerate() {
        for b in loose.into_iter().skip(i + 1) {
            if !fight.parted(fight.at(a), fight.at(b)) {
                aims.push(Aim::Pair(a, b));
            }
        }
    }
    if aims.is_empty() {
        aims.extend(loose.first().map(Aim::Foe));
    }
    aims
}

/// Tells of the `couple` on the screen as the turn begins: who, where they stand, and where they are going to kiss. One alone
/// goes to where the `echo` waits for it, and kisses nothing but air.
fn kiss_cam(fight: &mut Fight, me: usize, aim: Aim) {
    match aim {
        Aim::Pair(a, b) => {
            let (p, q) = half_way(fight, a, b);
            let couple = say("couple").on(a).on(b).at(fight.at(a)).at(fight.at(b)).at(p).at(q);
            fight.later(-3.0, |fight| fight.tell(me, couple));
            fight.send_all(&[(a, p, RUSH), (b, q, RUSH)]);
            fight.hit(me, a, 1.0);
            fight.hit(me, b, 1.0);
        }
        Aim::Foe(foe) => {
            let (from, to) = (fight.at(foe), where_the_echo_waits(fight, foe));
            fight.later(-3.0, |fight| fight.tell(me, say("echo").on(foe).at(from).at(to)));
            fight.send(foe, to, RUSH);
            fight.hit(me, foe, 1.7);
        }
        _ => {}
    }
}

/// Two squares next to each other, about as far for `a` as for `b`, best side by side as we see them.
fn half_way(fight: &Fight, a: usize, b: usize) -> (At, At) {
    let (from, to) = (fight.at(a), fight.at(b));
    if fight.dist(from, to) <= 1 {
        return (from, to);
    }
    let stage = &fight.field.stage;
    let room = |q: At, its: At| (q == its || fight.free(q)) && !fight.parted(q, its);
    let mut best = ((from, to), f64::INFINITY);
    for p in (0..stage.n()).filter(|&p| room(p, from)) {
        let one = fight.straight(from, p);
        for dir in Dir::ALL {
            let Some(q) = stage.step(p, dir).filter(|&q| room(q, to)) else {
                continue;
            };
            let other = fight.straight(to, q);
            let seen = match dir.0 {
                0 | 4 => 0.0,
                2 | 6 => 0.9,
                _ => 0.6,
            };
            let far = one + other + (one - other).abs() + seen;
            if far < best.1 {
                best = ((p, q), far);
            }
        }
    }
    best.0
}

/// A free square two or three away from `foe`, best in its own row and with room round it; its own one if there is none.
fn where_the_echo_waits(fight: &Fight, foe: usize) -> At {
    let on = fight.at(foe);
    let row = |q: At| fight.field.sq(q).r.abs_diff(fight.field.sq(on).r);
    let waits = best_of(fight.spots(on, 3), |q| {
        let far = [0.0, 0.8, 2.6, 3.0][usize::from(fight.dist(q, on))];
        far - 0.8 * f64::from(row(q)) + 0.05 * fight.spots(q, 1).many() as f64
    });
    waits.unwrap_or(on)
}

// ---- GRAND FINALE

/// When the sparks come down on who stands under them, beats after the bang.
const RAINS: f64 = 0.75;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// Tells of the `rocket` as the turn begins, on whom it is tied and over which square that one is going to burst, and of the
/// `sparks` on everybody under them.
fn grand_finale(fight: &mut Fight, me: usize, foe: usize) {
    let on = fight.at(foe);
    let under = fight.near_to(me, on, 1).only(|v| v != foe);
    fight.later(-3.0, |fight| fight.tell(me, say("rocket").on(foe).at(on)));
    fight.hit(me, foe, 1.9);
    fight.later(RAINS, |fight| {
        for v in under {
            fight.tell(me, say("sparks").on(v));
            fight.hit(me, v, 0.7);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn all(fight: &Fight) -> Vec<(usize, u16)> {
        (0..fight.field.heads)
            .map(|v| losses(fight, v))
            .map(|l| (l.len(), l.iter().map(|x| x.1).sum()))
            .collect()
    }

    #[test]
    fn where_it_stood_its_echo_plays_again() {
        let mut fight = on_stage(&[("MELLOPHONE", (0, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (1, 1));
        walks(&mut fight, 1, &[(3, 2)]);
        assert_eq!(losses(&fight, 1).len(), 1, "it waits for its fighter's turn");
        // The real one has walked on and plays as well: once from here, once from there.
        turn(&mut fight, 0, &[(1, 4), (2, 5)], Some((Slot::Ability, Aim::Foe(1))));
        let its = losses(&fight, 1);
        assert_eq!(its.len(), 3);
        assert_eq!(its[2].0, Cause::Own);
        assert!(its[2].1 < its[1].1);
        assert_eq!(fight.stays.len(), 1, "a new one, and the old one is gone");
        // Too far away it plays to nobody.
        fight.put(1, q(&fight, 6, 0), How::Push);
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (3, 0));
    }

    #[test]
    fn teams_change_ends() {
        let who = [
            ("MELLOPHONE", (0, 1)),
            ("FLUTE", (1, 5)),
            ("TUBA", (6, 3)),
            ("HARP", (5, 0)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv2);
        let at: Vec<_> = (0..4).map(|v| sq(&fight, v)).collect();
        assert_eq!(at, [(6, 5), (5, 1), (0, 3), (1, 6)]);
        let two = all(&fight);
        assert_eq!((two[0].0, two[1].0, two[2].0, two[3].0), (0, 0, 1, 1));
        let mut alone = on_stage(&[("MELLOPHONE", (0, 1)), ("TUBA", (6, 3))]);
        play(&mut alone, 0, Slot::Lv2);
        let share = |fight: &Fight, v: usize| {
            f64::from(losses(fight, v)[0].1) / (fight.field.average * fight.field.strength[0])
        };
        assert!(
            (1.28..1.52).contains(&share(&fight, 2)),
            "two hands hit harder than one"
        );
        assert!((1.01..1.19).contains(&share(&alone, 1)));
    }

    #[test]
    fn two_enemies_have_to_kiss() {
        let who = [
            ("MELLOPHONE", (0, 6)),
            ("FLUTE", (0, 5)),
            ("TUBA", (1, 1)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        let (a, b) = (sq(&fight, 2), sq(&fight, 3));
        assert_eq!(a.1, b.1, "side by side");
        assert_eq!(a.0 + 1, b.0);
        assert!((2..=5).contains(&a.0));
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
    }

    #[test]
    fn one_alone_kisses_nothing_but_air() {
        let mut fight = on_stage(&[("MELLOPHONE", (0, 0)), ("TUBA", (5, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        let (c, r) = sq(&fight, 1);
        assert_eq!(r, 3);
        assert!(
            (2..=3).contains(&(5 - c)),
            "in its own row, and well away from the edge"
        );
        assert_eq!(losses(&fight, 1).len(), 1);
    }

    #[test]
    fn its_sparks_rain_on_its_friends() {
        let who = [
            ("MELLOPHONE", (0, 3)),
            ("FLUTE", (2, 2)),
            ("TUBA", (3, 3)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let (on, under) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((on.len(), under.len(), losses(&fight, 1).len()), (1, 1, 0));
        assert!(on[0].1 > 2 * under[0].1);
        assert_eq!(sq(&fight, 2), (3, 3), "it comes down where it stood");
    }
}
