//! Vibraphone, the Sandman: the softest, sleepiest villain: first you go "aww", and then you go "oh no".

use bf_core::dmath;

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "VIBRAPHONE",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Snooze",
            "Sprinkles sand on an enemy up to 4 squares away. Fast asleep it comes walking, its sleep bubble bigger with every step, over gaps, through its own side, right up to the mallet. Bang: the bubble pops.",
        ),
        Move::new(
            "CONTAGIOUS",
            "An enemy up to 4 squares away yawns, and a bag of sand flies into its mouth: its next hit is only half as hard. After every turn the yawn jumps to one of its side nearby who hasn't had it yet. One alone yawns twice.",
        ),
        Move::new(
            "IN YOUR DREAMS",
            "Puts its nightcap on an enemy up to 4 squares away. Its next turn is the best of its life: it smashes the Vibraphone to bits. Then the picture shimmers: it was only a dream, it never moved. The mallet comes down.",
        ),
        Move::new(
            "UNDER THE BED",
            "The stage is a bed, and something lives under it. Two long furry arms reach up, each grabs an enemy, pulls it under and throws it out again. For one round they also grab every enemy who ends its turn at an edge.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(near, snooze),
    Act::Foe(near, contagious),
    Act::Foe(can_dream, in_your_dreams),
    Act::Own(two_at_once, under_the_bed),
])
// (it has to sleep and walk by then)
.lead(|slot, _| if slot == Slot::Ability { 2.25 } else { 0.0 });

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The yawn of CONTAGIOUS on its way.
    Yawn {
        /// Who had it last.
        last: u8,
        /// Who else has had it (one bit for each).
        had: u16,
        /// Who is just stretching for it.
        next: Option<u8>,
        /// Whether one alone has had it for the second time.
        again: bool,
    },
    /// The sand that somebody has in it since its yawn.
    Drowsy {
        /// Who.
        on: u8,
        /// Whether it has struck with it.
        struck: bool,
    },
    /// The nightcap of IN YOUR DREAMS.
    Nightcap {
        /// Whose head it is on.
        on: u8,
    },
    /// What lives under the bed, and the blanket on it.
    Bed,
}

impl Lasts for Own {
    fn on(&self) -> Option<usize> {
        match *self {
            Own::Drowsy { on, .. } | Own::Nightcap { on } => Some(on.into()),
            Own::Yawn { .. } | Own::Bed => None,
        }
    }

    fn turn_ends(&self, fight: &mut Fight, it: It, who: usize) {
        let its = fight.now.sn > it.born && who == it.by;
        match *self {
            Own::Yawn { .. } if fight.now.sn > it.born => {
                self.jumps(fight, it);
                if its {
                    fight.end(it);
                }
            }
            Own::Drowsy { on, struck: true } if who == usize::from(on) => fight.end(it),
            // (that turn was missed, or something else had it)
            Own::Nightcap { on } if who == usize::from(on) => fight.end(it),
            Own::Bed if its => fight.end(it),
            // (a missed turn takes no time: nobody has stood there for long enough)
            Own::Bed if fight.against(it.by, who) && fight.now.beats == 4 => grabs(fight, it, who),
            _ => {}
        }
    }

    fn beat(&self, fight: &mut Fight, it: It, _: usize, beat: u8) {
        if let Own::Yawn {
            next: Some(on), again, ..
        } = *self
            && beat == 2
        {
            self.lands(fight, it, on.into(), again);
        }
    }

    fn takes(&self, _: &Fight, _: It, who: usize) -> Takes {
        match *self {
            Own::Nightcap { on } if usize::from(on) == who => Takes::Turn,
            _ => Takes::Nothing,
        }
    }

    fn plays(&self, fight: &mut Fight, it: It, who: usize) {
        dreams(fight, it, who);
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        if let Own::Drowsy { on, struck } = *self
            && usize::from(on) == blow.me
            && blow.from == Cause::Hit
        {
            blow.d *= 0.5;
            if !struck {
                fight.becomes(it, Own::Drowsy { on, struck: true });
                fight.does(it, say("puff").on(blow.me).on(blow.foe));
            }
        }
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Yawn { last, had, again, .. } => {
                let last = usize::from(last);
                let mates = fight.mates(last).only(|v| v != last && had & 1 << v == 0);
                let near = mates.only(|v| fight.apart(last, v) <= NEAR).len();
                let alone = fight.mates(last).len() == 1 && !again;
                0.7 * (near.min(2) + usize::from(alone)) as f64
            }
            Own::Drowsy { .. } => 0.5,
            // (its whole turn, and the mallet)
            Own::Nightcap { .. } => 0.75 + BONK,
            Own::Bed => {
                let hurts = |v: usize| if edge(fight, fight.at(v)) { 0.5 * GRAB } else { 0.1 };
                fight.foes(it.by).into_iter().map(hurts).sum()
            }
        }
    }
}

fn near(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

// ---- Snooze

/// The squares that `foe` treads on in its sleep, in their order: the shortest way to the free one beside `me` that is nearest
/// to it, straight over gaps and over whoever stands there. And whom it treads on, before which step. If it is beside `me`
/// already it goes once round it.
fn sleepwalk(fight: &Fight, me: usize, foe: usize) -> (Row, Vec<(usize, usize)>) {
    let (from, home) = (fight.at(foe), fight.field.sq(fight.at(me)));
    let find = |c: i8, r: i8| fight.field.stage.find(Sq::new(c, r));
    let (mut way, mut over) = (Row::new(), Vec::new());
    if fight.dist(from, fight.at(me)) <= 1 {
        // (over the four squares at its sides, and back to its own)
        let on = fight.toward(me, foe);
        for k in 1..=8 {
            let dir = on.turned(k);
            let q = find(home.c + dir.dc(), home.r + dir.dr());
            if (k == 8 || !dir.slant())
                && let Some(q) = q.filter(|&q| q == from || fight.free(q))
            {
                way.push(q);
            }
        }
        return (if way.len() > 1 { way } else { Row::new() }, over);
    }
    let Some(to) = fight.beside(fight.at(me), from) else {
        return (way, over);
    };
    let (a, b) = (fight.field.sq(from), fight.field.sq(to));
    let n = fight.dist(from, to) as i8;
    let part = |a: i8, b: i8, i: i8| a + (f64::from((b - a) * i) / f64::from(n)).round() as i8;
    for q in (1..=n).filter_map(|i| find(part(a.c, b.c, i), part(a.r, b.r, i))) {
        match fight.who(q) {
            Some(v) if v != foe => over.push((v, way.len())),
            _ if q == to || fight.free(q) => way.push(q),
            _ => {}
        }
    }
    (way, over)
}

/// When it takes step `i` of `n`, in beats from the big one: always half a beat before that it stands there.
fn treads(i: usize, n: usize) -> f64 {
    match n {
        0..=3 => -1.0 - 0.5 * (n - 1 - i) as f64,
        4 => -2.0 + 0.375 * i as f64,
        _ => -2.0 + 0.25 * i as f64,
    }
}

/// Tells of the `sand` (from where, to where, whom; n: how many steps it is going to take) and of every `step` in its sleep
/// (where, n: which one, from 1 on), of `treads` (whom it steps on), and of the `bang` (where the mallet comes down).
fn snooze(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    let (way, over) = sleepwalk(fight, me, foe);
    let n = way.len();
    let sand = say("sand").on(foe).at(from).at(at).n(n as f64);
    fight.later(-2.625, |fight| fight.tell(me, sand));
    let mut q = at;
    for (i, to) in way.into_iter().enumerate() {
        let beat = treads(i, n);
        for v in over
            .iter()
            .filter(|o| o.1 == i && fight.against(me, o.0))
            .map(|o| o.0)
            .collect::<Vec<_>>()
        {
            fight.later(beat - 0.125, |fight| {
                fight.tell(me, say("treads").on(v).at(fight.at(v)));
                fight.hit(me, v, 0.3);
            });
        }
        // (something it trod on may have sent it elsewhere, or out)
        if !fight.alive(foe) || fight.at(foe) != q || !(fight.free(to) || to == q) {
            break;
        }
        let hop = Way {
            beats: if n > 3 { 0.2 } else { 0.25 },
            ..Way::HOP
        };
        fight.later(beat, |fight| {
            fight.send(foe, to, hop);
            fight.tell(me, say("step").on(foe).at(to).n((i + 1) as f64));
        });
        q = to;
    }
    if fight.alive(foe) {
        fight.tell(me, say("bang").on(foe).at(fight.at(foe)));
        fight.hit(me, foe, 1.0);
    }
}

// ---- CONTAGIOUS

/// How far a yawn gets.
const NEAR: u8 = 3;

/// Tells of the `yawn` (whose; from the first beat on it stretches, and on the big one the sand flies in, from where).
fn contagious(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    fight.later(-3.0, |fight| fight.tell(me, say("yawn").on(foe).at(from).at(at)));
    fight.end_all(|by, own| by == me && matches!(own, All::Vibraphone(Own::Yawn { .. })));
    fight.hit(me, foe, 0.5);
    if !fight.alive(foe) {
        return;
    }
    drowsy(fight, me, foe);
    let yawn = Own::Yawn {
        last: foe as u8,
        had: 1 << foe,
        next: None,
        again: false,
    };
    fight.comes_to_stay(me, yawn, Span::Open, say("contagious").on(foe));
}

/// `v` has sand in it: its next hit is only half as hard.
fn drowsy(fight: &mut Fight, me: usize, v: usize) {
    fight.end_all(|_, own| matches!(own, All::Vibraphone(Own::Drowsy { on, .. }) if usize::from(*on) == v));
    let own = Own::Drowsy {
        on: v as u8,
        struck: false,
    };
    fight.comes_to_stay(me, own, Span::Open, say("drowsy").on(v));
}

impl Own {
    /// A turn is over: the next one near the last `yawns`, who hasn't had it. It stretches until beat 2 of the next turn (from
    /// whom, to whom).
    fn jumps(&self, fight: &mut Fight, it: It) {
        let Own::Yawn { last, had, next, again } = *self else {
            return;
        };
        // (nobody had time for the one before: that turn was missed)
        if next.is_some() {
            return;
        }
        let from = usize::from(last);
        let side = fight.there().only(|v| !fight.against(v, from));
        let new = side.only(|v| had & 1 << v == 0 && fight.apart(from, v) <= NEAR);
        let new = new.sorted_by(|v| fight.apart(from, v)).first();
        let alone = side.first().filter(|&v| side.len() == 1 && v == from && !again);
        let Some(v) = new.or(alone) else {
            return;
        };
        fight.becomes(
            it,
            Own::Yawn {
                last: v as u8,
                had: had | 1 << v,
                next: Some(v as u8),
                again: v == from,
            },
        );
        fight.later(0.5, |fight| fight.does(it, say("yawns").on(v).on(from)));
    }

    /// The sand flies into the one who yawns: `flump`.
    fn lands(&self, fight: &mut Fight, it: It, v: usize, again: bool) {
        let Own::Yawn { last, had, .. } = *self else { return };
        let next = None;
        fight.becomes(it, Own::Yawn { last, had, next, again });
        if fight.alive(v) && !fight.of(v).away {
            fight.does(it, say("flump").on(v).at(fight.at(v)));
            fight.bites(it, v, 0.2);
            if fight.alive(v) {
                drowsy(fight, it.by, v);
            }
        }
    }
}

// ---- IN YOUR DREAMS

/// How hard the mallet wakes it up, and how long after the big beat.
const BONK: f64 = 0.7;
const WAKES: f64 = 2.0;

/// Who can have a dream: whoever has a next turn that nothing else has taken from it.
fn can_dream(fight: &Fight, me: usize) -> Heads {
    near(fight, me).only(|v| !fight.of(v).freeze && !matches!(fight.taken(v), Some((_, Takes::Turn))))
}

/// The `nightcap` flies over to that one (from where, to where) and is on its head with the big beat.
fn in_your_dreams(fight: &mut Fight, me: usize, foe: usize) {
    let (from, at) = (fight.at(me), fight.at(foe));
    let old =
        |by, own: &All| matches!(own, All::Vibraphone(Own::Nightcap { on }) if by == me || usize::from(*on) == foe);
    fight.end_all(old);
    fight.later(-3.0, |fight| fight.tell(me, say("nightcap").on(foe).at(from).at(at)));
    fight.hit(me, foe, 0.5);
    fight.comes_to_stay(me, Own::Nightcap { on: foe as u8 }, Span::Open, say("cap").on(foe));
}

/// The whole turn of `who` is a `dream`: whose, of whom, from where and over which squares it storms along, one on every beat,
/// and last where that one stands. Nothing of that happens. Then the mallet comes down on it: `bonk`.
fn dreams(fight: &mut Fight, it: It, who: usize) {
    let (from, to) = (fight.at(who), fight.at(it.by));
    let (a, b) = (fight.field.sq(from), fight.field.sq(to));
    let n = fight.dist(from, to) as i8;
    let most = (n - 1).min(3);
    let mut way = Row::new();
    for i in (1..=most).map(|k| f64::from(k * (n - 1)) / f64::from(most * n)) {
        let part = |a: i8, b: i8| a + (f64::from(b - a) * i).round() as i8;
        if let Some(q) = fight.field.stage.find(Sq::new(part(a.c, b.c), part(a.r, b.r))) {
            way.push(q);
        }
    }
    fight.does(it, say("dream").on(who).on(it.by).at(from).all(way).at(to));
    fight.beats(who, 3);
    fight.set_time(fight.now.hit);
    if !fight.alive(who) || !fight.stays_on(it) {
        return;
    }
    fight.later(WAKES, |fight| {
        fight.does(it, say("bonk").on(who).at(fight.at(who)));
        fight.bites(it, who, BONK);
        fight.end(it);
    });
    fight.holds(WAKES + 0.25);
}

// ---- UNDER THE BED

/// How hard the two arms grab and throw, both together, on one or on two enemies; and one later on.
const ARMS: [f64; 2] = [2.0, 1.3];
const GRAB: f64 = 0.6;
/// When they fly out again and how long, in beats after the big one, and after a later grab.
const OUT: f64 = 1.125;
const OUT_LATER: f64 = 0.75;
const FLIES: f64 = 0.5;

/// Any two of them, or both arms on the only one.
fn two_at_once(fight: &Fight, me: usize) -> Vec<Aim> {
    let foes = fight.near(me, FAR);
    let mut aims = Vec::new();
    for (i, a) in foes.into_iter().enumerate() {
        aims.extend(foes.into_iter().skip(i + 1).map(|b| Aim::Pair(a, b)));
    }
    if let (Some(v), true) = (foes.first(), aims.is_empty()) {
        aims.push(Aim::Pair(v, v));
    }
    aims
}

/// Whether `q` is one of the outermost squares: no floor lies further out on one side of it.
fn edge(fight: &Fight, q: At) -> bool {
    let sides = Dir::ALL.into_iter().filter(|dir| !dir.slant());
    let stage = &fight.field.stage;
    sides.into_iter().any(|dir| stage.ray(q, dir).is_empty())
}

/// The free square nearest to the middle, not at the edge if there is one.
fn middle(fight: &Fight) -> Option<At> {
    let map = &fight.field.stage.map;
    let half = |n: u8| 0.5 * (f64::from(n) - 1.0);
    let off = |q: At| {
        let s = fight.field.sq(q);
        dmath::hypot(f64::from(s.c) - half(map.w()), f64::from(s.r) - half(map.h()))
    };
    let free = (0..fight.field.stage.n()).filter(|&q| fight.free(q));
    best_of(free, |q| -off(q) - if edge(fight, q) { 20.0 } else { 0.0 })
}

/// The `bed` is made on the first beat (all the squares that no blanket covers). On the big one the arms `grab` (whom, where; n:
/// which arm, or 2 for both) and pull it under, and `out` it flies (from where, to where; n: for how long).
fn under_the_bed(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Pair(a, b) = aim else { return };
    let mut both = Heads::new();
    both.push(a);
    if b != a {
        both.push(b);
    }
    let share = ARMS[both.len() - 1];
    fight.end_all(|by, own| by == me && matches!(own, All::Vibraphone(Own::Bed)));
    let edges: Vec<At> = (0..fight.field.stage.n()).filter(|&q| edge(fight, q)).collect();
    fight.later(-3.0, |fight| {
        fight.comes_to_stay(me, Own::Bed, Span::Open, say("bed").whom(both).all(edges));
    });
    let mut from = Vec::new();
    for (i, v) in both.into_iter().enumerate() {
        let q = fight.at(v);
        let arm = if both.len() == 1 { 2.0 } else { i as f64 };
        fight.tell(me, say("grab").on(v).at(q).n(arm));
        fight.hit(me, v, 0.6 * share);
        from.push((v, q));
    }
    // (a hit may be the end of the Vibraphone itself: nobody stays under the bed then)
    from.retain(|f| fight.alive(f.0) && fight.alive(me));
    for &(v, _) in &from {
        fight.leave(v);
    }
    fight.later(OUT, |fight| {
        for &(v, q) in &from {
            let to = middle(fight).unwrap_or(q);
            fight.tell(me, say("out").on(v).at(q).at(to).n(FLIES));
            fight.back(v, to, Way::flies(FLIES, 1.6).turning(1.0));
        }
        fight.later(FLIES, |fight| {
            for &(v, _) in &from {
                fight.hit(me, v, 0.4 * share);
            }
        });
    });
    fight.holds(OUT + FLIES);
}

/// `who` has ended its turn: if its feet hang over the edge an arm grabs it, as with the big beat.
fn grabs(fight: &mut Fight, it: It, who: usize) {
    let q = fight.at(who);
    if !fight.alive(who) || fight.of(who).away || !edge(fight, q) {
        return;
    }
    let wait = fight.still_moves(who).max(fight.still_hit(who)) + 0.25;
    fight.later(wait.max(0.5), |fight| {
        fight.does(it, say("grab").on(who).at(q));
        fight.bites(it, who, GRAB);
        if !fight.alive(who) {
            return;
        }
        fight.leave(who);
        fight.later(OUT_LATER, |fight| {
            let to = middle(fight).unwrap_or(q);
            fight.does(it, say("out").on(who).at(q).at(to).n(FLIES));
            fight.back(who, to, Way::flies(FLIES, 1.4).turning(1.0));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn it_walks_right_up_to_the_mallet_through_its_own_side() {
        let who = [
            ("VIBRAPHONE", (1, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (5, 3)),
            ("HARP", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(2));
        assert_eq!(sq(&fight, 2), (2, 3));
        let (asleep, trodden) = (losses(&fight, 2), losses(&fight, 3));
        assert_eq!((asleep.len(), trodden.len()), (1, 1));
        assert!(asleep[0].1 > 2 * trodden[0].1);
    }

    #[test]
    fn beside_it_already_it_walks_once_round() {
        let mut fight = on_stage(&[("VIBRAPHONE", (3, 3)), ("TUBA", (4, 4))]);
        assert_eq!(sleepwalk(&fight, 0, 1).0.len(), 5);
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((4, 4), 1));
        // In a corner, there and back.
        let fight = on_stage(&[("VIBRAPHONE", (0, 0)), ("TUBA", (1, 0))]);
        assert_eq!(sleepwalk(&fight, 0, 1).0.len(), 2);
        // Without any room it only sleeps.
        let who = [
            ("VIBRAPHONE", (0, 0)),
            ("HARP", (0, 1)),
            ("TUBA", (1, 0)),
            ("FLUTE", (1, 1)),
        ];
        assert_eq!(sleepwalk(&on_stage(&who), 0, 2).0.len(), 0);
    }

    #[test]
    fn a_yawn_goes_round_and_whoever_had_it_hits_half_as_hard() {
        let who = [
            ("VIBRAPHONE", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (3, 3)),
            ("HARP", (5, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        fight.end_turn(0);
        let drowsy = |fight: &Fight, v: usize| {
            let on = |own: &All| matches!(own, All::Vibraphone(Own::Drowsy { on, .. }) if usize::from(*on) == v);
            fight.stays.iter().any(|s| on(&s.own))
        };
        assert!(drowsy(&fight, 2) && !drowsy(&fight, 3));
        fight.now.hitting = true;
        assert_eq!(fight.hit_for(2, 0, 40.0), 20);
        assert_eq!(fight.hit_for(3, 0, 40.0), 40);
        fight.now.hitting = false;
        walks(&mut fight, 2, &[]);
        assert!(!drowsy(&fight, 2), "it has struck");
        walks(&mut fight, 1, &[]);
        assert!(drowsy(&fight, 3));
        assert_eq!(losses(&fight, 3).len(), 1);
        // Everybody has had it, and it goes home with the Vibraphone.
        walks(&mut fight, 3, &[]);
        walks(&mut fight, 0, &[]);
        assert_eq!((losses(&fight, 2).len(), fight.stays.len()), (1, 1));
    }

    #[test]
    fn one_alone_yawns_twice() {
        let mut fight = on_stage(&[("VIBRAPHONE", (0, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv2);
        fight.end_turn(0);
        for v in [1, 0, 1, 0, 1] {
            walks(&mut fight, v, &[]);
        }
        assert_eq!(losses(&fight, 1).len(), 2);
    }

    #[test]
    fn its_whole_turn_was_only_a_dream() {
        let mut fight = on_stage(&[("VIBRAPHONE", (0, 3)), ("TUBA", (3, 3))]);
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!(can_dream(&fight, 0).len(), 0, "one dream at a time");
        let there = fight.act(1, Slot::Ability).aims(&fight, 1);
        let aim = there.first().copied().unwrap_or(Aim::All);
        turn(&mut fight, 1, &[(2, 3)], Some((Slot::Ability, aim)));
        assert_eq!((sq(&fight, 1), losses(&fight, 0).len()), ((3, 3), 0));
        assert_eq!((losses(&fight, 1).len(), fight.stays.len()), (2, 0));
    }

    #[test]
    fn two_are_pulled_under_the_bed_and_thrown_into_the_middle() {
        let who = [
            ("VIBRAPHONE", (0, 6)),
            ("FLUTE", (1, 6)),
            ("TUBA", (0, 0)),
            ("HARP", (6, 2)),
        ];
        let mut fight = on_stage(&who);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(sq(&fight, 2), (3, 3));
        assert!(!edge(&fight, fight.at(3)) && !fight.of(3).away);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (2, 2));
    }

    #[test]
    fn nobody_lets_its_feet_hang_over_the_edge() {
        let mut fight = on_stage(&[("VIBRAPHONE", (0, 6)), ("TUBA", (3, 2))]);
        play(&mut fight, 0, Slot::Low);
        walks(&mut fight, 1, &[(3, 2), (3, 1), (3, 0)]);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((3, 3), 3));
        // Not in the middle, and its own side never.
        walks(&mut fight, 0, &[(1, 6)]);
        assert_eq!((losses(&fight, 0).len(), fight.stays.len()), (0, 0));
    }
}
