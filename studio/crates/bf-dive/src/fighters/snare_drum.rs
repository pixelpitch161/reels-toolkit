//! Snare Drum, the drill sergeant: It drums an order and everybody, however big, has to obey; you laugh at what they are made to do.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SNARE DRUM",
    size: Size::Medium,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Bounce roll",
            "On its order an enemy next to it hops onto the drum skin and bounces like on a trampoline, faster and faster, until the drum steps aside on the big beat. The enemy lands flat where the drum stood.",
        ),
        Move::new(
            "GIVE ME TWENTY",
            "Orders an enemy up to 5 squares away onto the floor. On its next turn it can't walk: on beats 1, 2 and 3 it does a push-up instead, and each one costs it health. Then it may still hit.",
        ),
        Move::new(
            "FALL IN",
            "It stands still and drums. Up to three enemies within 4 squares have to march up and stand side by side in front of it. On the big beat its stick runs along the line like along a fence.",
        ),
        Move::new(
            "DRUM ROLL",
            "Stands still and rolls. An enemy up to 5 squares away climbs a ladder, beat by beat, and on the big beat must dive into a tiny tub up to 3 squares off. The splash hits enemies next to it.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Foe(next_to_it, bounce_roll),
        Act::Foe(within_five, give_me_twenty),
        Act::All(somebody_hears_it, fall_in),
        Act::Own(dives, drum_roll),
    ])
    .walk(Slot::Lv3, Walk::STILL)
    .walk(Slot::Low, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The white gloves of GIVE ME TWENTY.
    Gloves {
        /// Under whom they are.
        on: u8,
        /// How many push-ups they have done with it.
        done: u8,
    },
    /// The tub of DRUM ROLL.
    Tub {
        /// Who sits in it.
        on: u8,
    },
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        let (Own::Gloves { on, .. } | Own::Tub { on }) = *self;
        Some(on.into())
    }

    /// Who does push-ups doesn't walk, and out of the tub it is one step.
    fn limits(&self, _: &Fight, _: It, who: usize, limits: &mut Limits) {
        match *self {
            Own::Gloves { on, .. } if usize::from(on) == who => limits.steps = 0,
            Own::Tub { on } if usize::from(on) == who => limits.steps = limits.steps.saturating_sub(1),
            _ => {}
        }
    }

    /// One `pushup` (n: which one) on each of the first three beats of its turn.
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        let Own::Gloves { on, .. } = *self else { return };
        if usize::from(on) != who || beat > 3 {
            return;
        }
        fight.becomes(it, Own::Gloves { on, done: beat });
        fight.does(it, say("pushup").on(who).n(beat.into()));
        fight.bites(it, who, 0.3);
    }

    /// It has climbed out, or somebody has pushed it out: the tub is empty.
    fn moved(&self, fight: &mut Fight, it: It, who: usize, _: At, _: At, _: How) {
        if matches!(*self, Own::Tub { on } if usize::from(on) == who) {
            fight.end(it);
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let over = match *self {
            // (a turn that it missed doesn't count: the push-ups are still to come)
            Own::Gloves { on, done } => usize::from(on) == who && (done > 0 || !fight.is_real()),
            Own::Tub { on } => usize::from(on) == who,
        };
        if over {
            fight.end(it);
        }
    }

    fn worth(&self, _: &Fight, _: It) -> f64 {
        match self {
            Own::Gloves { .. } => 1.2,
            Own::Tub { .. } => 0.3,
        }
    }
}

/// Whether `own` is something of the kind that `which` picks.
fn is(own: &All, which: fn(&Own) -> bool) -> bool {
    matches!(own, All::SnareDrum(own) if which(own))
}

/// The enemies within `r` squares that can be made to go anywhere.
fn obey(fight: &Fight, me: usize, r: u8) -> Heads {
    fight.near(me, r).only(|v| !fight.of(v).dug)
}

// ---- Bounce roll

/// When it comes down on the skin, and when the drum isn't there any more.
const BOUNCES: [f64; 3] = [-1.0, -0.72, -0.48];
const ASIDE: f64 = -0.3;

fn next_to_it(fight: &Fight, me: usize) -> Heads {
    obey(fight, me, 1)
}

/// Tells of the `bounces`: who, on which square the drum stands, and where it steps. n is how often it comes down: three times
/// on the skin and once on the floor, unless one of them already throws it out.
fn bounce_roll(fight: &mut Fight, me: usize, foe: usize) {
    let (drum, aside) = (fight.at(me), fight.at(foe));
    let mut down = 0.0;
    for b in BOUNCES {
        if fight.alive(foe) {
            down += 1.0;
            fight.later(b, |fight| {
                fight.hit(me, foe, 0.1);
            });
        }
    }
    let falls = fight.alive(foe);
    let down = if falls { down + 1.0 } else { down };
    fight.tell(me, say("bounces").on(foe).at(drum).at(aside).n(down));
    if !falls {
        return;
    }
    fight.later(ASIDE, |fight| {
        fight.send_all(&[(me, aside, Way::AT_ONCE), (foe, drum, Way::AT_ONCE)]);
    });
    fight.hit(me, foe, 0.7);
}

// ---- GIVE ME TWENTY

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// The `gloves` come with the square that the order comes from.
fn give_me_twenty(fight: &mut Fight, me: usize, foe: usize) {
    fight.end_all(|by, own| by == me && is(own, |o| matches!(o, Own::Gloves { .. })));
    fight.hit(me, foe, 0.5);
    let own = Own::Gloves { on: foe as u8, done: 0 };
    fight.comes_to_stay(me, own, Span::Open, say("gloves").at(fight.at(me)).on(foe));
}

// ---- FALL IN

/// How far they hear it, and how many it calls at most.
const HEARD: u8 = 4;
const CALLS: usize = 3;
/// When they set a foot down: all of them on the beats, and between those who has far to go.
const MARCH: [f64; 5] = [-3.0, -2.5, -2.0, -1.5, -1.0];

fn somebody_hears_it(fight: &Fight, me: usize) -> bool {
    !line(fight, me).is_empty()
}

/// Who has to stand where: side by side right in front of it, where most of them have room, towards the crowd rather than
/// anywhere else. In the order the stick gets to them.
fn line(fight: &Fight, me: usize) -> Vec<(usize, At)> {
    let called: Vec<usize> = obey(fight, me, HEARD).into_iter().take(CALLS).collect();
    let me_at = fight.at(me);
    let mut best: (f64, Vec<(usize, At)>) = (0.0, Vec::new());
    for (front, less) in [(2, 0.0), (0, 20.0), (4, 20.0), (6, 40.0)] {
        // the one in the middle first, and then those beside it
        let place = |k: i8| {
            let q = fight.step(me_at, Dir::ALL[front].turned(k))?;
            let theirs = fight.who(q).is_some_and(|v| called.contains(&v));
            (theirs || fight.free(q)).then_some(q)
        };
        let Some(mid) = place(0) else { continue };
        let mut places = vec![mid];
        places.extend([1, -1].into_iter().filter_map(place));
        places.truncate(called.len());
        // (the longest way goes first, and takes the place that is nearest to it)
        let mut left: Vec<usize> = called.iter().copied().take(places.len()).collect();
        let mut stand = Vec::new();
        let mut walks = 0.0;
        while !left.is_empty() {
            let far = |v: usize| {
                let ways = places.iter().map(|&q| fight.straight(fight.at(v), q));
                ways.fold(f64::MAX, f64::min)
            };
            left.sort_by(|&a, &b| far(b).total_cmp(&far(a)));
            let v = left.remove(0);
            walks += far(v);
            let near = |&(_, q): &(usize, At)| fight.straight(fight.at(v), q);
            let next = places
                .iter()
                .copied()
                .enumerate()
                .min_by(|a, b| near(a).total_cmp(&near(b)));
            let Some((i, q)) = next else { break };
            places.remove(i);
            stand.push((v, q));
        }
        let worth = 100.0 * stand.len() as f64 - walks - less;
        if worth > best.0 {
            best = (worth, stand);
        }
    }
    best.1
        .sort_by_key(|&(_, q)| (fight.field.stage.sq[q].c, fight.field.stage.sq[q].r));
    best.1
}

/// Tells who `falls` in (in the order of the line), with the square of the drum and those they stand on.
fn fall_in(fight: &mut Fight, me: usize) {
    let line = line(fight, me);
    let falls = say("falls").at(fight.at(me)).all(line.iter().map(|l| l.1));
    let falls = line.iter().fold(falls, |say, &(v, _)| say.on(v));
    fight.tell(me, falls);
    for (i, b) in MARCH.into_iter().enumerate() {
        fight.later(b, |fight| march(fight, &line, MARCH.len() - 1 - i));
    }
    let share = [1.8, 1.1, 0.9][line.len().clamp(1, CALLS) - 1];
    for (i, &(v, _)) in line.iter().enumerate() {
        fight.later(RATTLES * i as f64, |fight| {
            fight.hit(me, v, share);
        });
    }
}

/// How long the stick needs from one to the next.
const RATTLES: f64 = 0.2;

/// All of them one square on towards their places in the line, round the gaps, with `left` more times to come. The last time
/// they are there, however far it is.
fn march(fight: &mut Fight, line: &[(usize, At)], left: usize) {
    if left > 0 && !fight.is_real() {
        return;
    }
    let mut taken = Squares::NONE;
    let mut steps = Vec::new();
    for &(v, place) in line {
        let at = fight.at(v);
        // (in step on the beats; between them only who would be late)
        if at == place || (left % 2 == 1 && usize::from(fight.dist(at, place)) <= left / 2 + 1) {
            taken.add(at);
            continue;
        }
        let next = if left == 0 {
            Some(place)
        } else {
            let marching = |q: At| fight.who(q).is_some_and(|w| line.iter().any(|l| l.0 == w));
            let way = fight.next_on_way(at, Squares::just(place), taken);
            way.filter(|&q| !taken.has(q) && (fight.free(q) || marching(q)))
        };
        let q = next.unwrap_or(at);
        taken.add(q);
        if q != at {
            steps.push((v, q, Way::HOP));
        }
    }
    fight.send_all(&steps);
}

// ---- DRUM ROLL

/// How far off the tub stands at most.
const LEAP: u8 = 3;

/// Whom it sends up the ladder, and where the tub is: where it splashes most of the others, then where it is a good long way
/// down, and then towards the crowd, not too far from the drum.
fn dives(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut all = Vec::new();
    for v in obey(fight, me, 5) {
        let (from, here) = (fight.at(v), fight.at(me));
        let wet = |q: At| fight.near_to(me, q, 1).only(|w| w != v).len() as f64;
        let good = |q: At| {
            let (deep, room) = (fight.dist(from, q).min(2), fight.dist(here, q).min(2));
            let front = 0.5 * f64::from(fight.field.stage.sq[q].r);
            10.0 * wet(q) + f64::from(deep + room) + front - 0.1 * fight.straight(q, here)
        };
        let mut spots: Vec<(f64, At)> = fight.spots(from, LEAP).map(|q| (good(q), q)).collect();
        spots.sort_by(|a, b| b.0.total_cmp(&a.0));
        if spots.is_empty() {
            // (no room anywhere: right under it)
            spots.push((0.0, from));
        }
        all.extend(spots.into_iter().take(4).map(|(_, q)| Aim::At(v, q)));
    }
    all
}

/// Tells who `dives`, from which square into the tub on which one, and who gets wet there.
fn drum_roll(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::At(foe, tub) = aim else { return };
    let wet = fight.near_to(me, tub, 1).only(|v| v != foe);
    let dives = say("dives").at(fight.at(foe)).at(tub).on(foe);
    fight.tell(me, wet.into_iter().fold(dives, |say, v| say.on(v)));
    fight.send(foe, tub, Way::AT_ONCE);
    fight.hit(me, foe, 2.4);
    for v in wet {
        fight.hit(me, v, 0.6);
    }
    // (who is thrown out by the splash leaves an empty tub behind, and that is gone at once)
    let it = fight.comes_to_stay(me, Own::Tub { on: foe as u8 }, Span::Open, say("tub").at(tub).on(foe));
    if fight.at(foe) != tub {
        fight.end(it);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::record::Play;

    /// What all hits of the first fighter's side have taken off `v`, in average hits of the first one.
    fn shares(fight: &Fight, v: usize) -> Vec<f64> {
        let average = fight.field.average * fight.field.strength[0];
        losses(fight, v).iter().map(|l| f64::from(l.1) / average).collect()
    }

    #[test]
    fn it_bounces_three_times_and_lands_where_the_drum_was() {
        let mut fight = on_stage(&[("SNARE DRUM", (2, 3)), ("TUBA", (3, 3))]);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((3, 3), (2, 3)));
        let all = shares(&fight, 1);
        assert_eq!(all.len(), 4);
        assert!(all[..3].iter().all(|&s| 4.0 * s < all[3]), "{all:?}");
        // Whom the first bounce throws out doesn't come down any more, and the drum stays where it is.
        let mut fight = on_stage(&[("SNARE DRUM", (2, 3)), ("TUBA", (3, 3))]);
        fight.of_mut(1).hp = 1;
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(1));
        assert!(!fight.alive(1));
        assert_eq!((sq(&fight, 0), losses(&fight, 1).len()), ((2, 3), 1));
    }

    #[test]
    fn it_does_three_push_ups_instead_of_a_walk_and_may_still_hit() {
        let mut fight = on_stage(&[("SNARE DRUM", (0, 3)), ("EUPHONIUM", (3, 3))]);
        assert!(fight.limits(1, 2).steps > 0);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(1));
        assert_eq!((shares(&fight, 1).len(), fight.limits(1, 2).steps), (1, 0));
        let hits = turn(&mut fight, 1, &[], Some((Slot::Ability, Aim::Foe(0))));
        assert_eq!((hits, losses(&fight, 0).len()), (Play::Move(Slot::Ability), 1));
        assert_eq!(shares(&fight, 1).len(), 4, "the order and three push-ups");
        assert_eq!(
            (fight.limits(1, 2).steps, fight.stays.len()),
            (2, 0),
            "and that was that"
        );
    }

    #[test]
    fn they_line_up_in_front_of_it() {
        // One alone gets it worse than two.
        let mut fight = on_stage(&[("SNARE DRUM", (3, 3)), ("TUBA", (6, 1))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((3, 3), (3, 4)));
        let alone = shares(&fight, 1)[0];
        let who = [
            ("SNARE DRUM", (3, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (3, 0)),
            ("HARP", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((fight.apart(0, 2), fight.apart(0, 3), fight.apart(2, 3)), (1, 1, 1));
        assert_eq!(
            (sq(&fight, 2).1, sq(&fight, 3).1),
            (4, 4),
            "side by side towards the crowd"
        );
        assert!(shares(&fight, 2)[0] < 0.8 * alone);
        // At the front edge there is no room there, so they stand at its side.
        let mut fight = on_stage(&[("SNARE DRUM", (3, 6)), ("TUBA", (5, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(sq(&fight, 1), (4, 6));
        // Nobody hears it from further away.
        let fight = on_stage(&[("SNARE DRUM", (0, 3)), ("TUBA", (6, 3))]);
        assert!(!somebody_hears_it(&fight, 0));
    }

    #[test]
    fn it_dives_into_the_tub_and_needs_a_step_to_get_out() {
        let who = [
            ("SNARE DRUM", (0, 3)),
            ("OBOE", (0, 6)),
            ("TUBA", (4, 3)),
            ("HARP", (5, 0)),
        ];
        let mut fight = on_stage(&who);
        let aims = fight.act(0, Slot::Low).aims(&fight, 0);
        let Some(&Aim::At(2, tub)) = aims.iter().find(|a| matches!(a, Aim::At(2, _))) else {
            panic!("{aims:?}");
        };
        play_at(&mut fight, 0, Slot::Low, Aim::At(2, tub));
        assert_eq!((fight.at(2), fight.apart(2, 3)), (tub, 1), "right beside the other one");
        let (diver, wet) = (shares(&fight, 2)[0], shares(&fight, 3)[0]);
        assert!(diver > 3.0 * wet && wet > 0.0, "{diver} {wet}");
        assert_eq!((fight.limits(2, 2).steps, fight.stays.len()), (1, 1));
        let (c, r) = sq(&fight, 2);
        walks(&mut fight, 2, &[(c - 1, r)]);
        assert_eq!((fight.limits(2, 2).steps, fight.stays.len()), (2, 0));
    }
}
