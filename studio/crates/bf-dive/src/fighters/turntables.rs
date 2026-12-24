//! Turntables, the stage is the record: It does not hit anybody, it plays them: it turns the floor, stops the music and winds the video
//! back.

use bf_core::dmath;

use super::prelude::*;
use crate::stage::Sq;

pub(crate) const KIT: Kit = Kit {
    key: "TURNTABLES",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Scratch",
            "The floor round it, 2 squares far, is a record. It puts the needle down on one side and turns the floor a quarter round, with everybody on it. Every enemy who passes under the needle is scratched.",
        ),
        Move::new(
            "SILENT DISCO",
            "Puts headphones on an enemy up to 4 squares away. Now it feels nothing: every hit on it is piled up on its head. When the Turntables plays next, the pile crashes down, half again as hard.",
        ),
        Move::new(
            "REWIND",
            "The turn an enemy has just played runs backwards: steps, hit, lost health. Then it starts again, but now the Turntables knows it already: before that enemy can hit, a record flies into its face, from any distance.",
        ),
        Move::new(
            "BASS DROP",
            "The music stops. A giant bass, the fish, falls on 3 by 3 squares, up to 5 away. Then it flops on for one more turn, a square on every beat, after the nearest enemy, and slides off the stage.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = Some(
    Moves::new([
        Act::Own(needles, scratch),
        Act::Foe(within_four, silent_disco),
        Act::Foe(who_just_played, rewind),
        Act::Foe(within_five, bass_drop),
    ])
    // (the tape runs back from the first beat)
    .walk(Slot::Lv3, Walk::STILL),
);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {
    /// The headphones of SILENT DISCO: who has them on, and how much health is piled up on its head.
    Phones { on: u8, pile: u16 },
    /// The fish of BASS DROP: where it lies, where it saw the nearest enemy a beat ago, which way it flopped last, and how many
    /// flops it has left.
    Fish { at: u8, seen: u8, way: Dir, left: u8 },
}

impl Lasts for Own {
    fn beat(&self, fight: &mut Fight, it: It, who: usize, beat: u8) {
        if it.born == fight.now.sn {
            return;
        }
        match *self {
            Own::Phones { on, pile } if who == it.by && beat == 4 => crashes(fight, it, on.into(), pile),
            Own::Fish { at, seen, way, left } => flops(fight, it, (at.into(), seen.into()), way, left),
            _ => {}
        }
    }

    fn blow(&self, fight: &mut Fight, it: It, blow: &mut Blow) {
        if let Own::Phones { on, pile } = *self
            && usize::from(on) == blow.foe
            && blow.d > 0.0
        {
            let pile = pile.saturating_add(blow.d.round() as u16);
            fight.becomes(it, Own::Phones { on, pile });
            let average = fight.field.average;
            fight.does(it, say("drop").on(blow.foe).n(blow.d / average));
            blow.d = 0.0;
        }
    }

    fn on(&self) -> Option<usize> {
        match *self {
            Own::Phones { on, .. } => Some(on.into()),
            Own::Fish { .. } => None,
        }
    }

    fn carried(&self, to: &dyn Fn(At) -> At) -> Option<All> {
        let Own::Fish { at, seen, way, left } = *self else {
            return None;
        };
        let new = to(at.into()) as u8;
        let moved = Own::Fish {
            at: new,
            seen,
            way,
            left,
        };
        (new != at).then_some(moved.into())
    }

    fn worth(&self, fight: &Fight, it: It) -> f64 {
        match *self {
            Own::Phones { on, pile } => {
                let (d, hp) = (CRASHES * f64::from(pile), f64::from(fight.hp(on.into())));
                let out = if d >= hp { 0.9 } else { 0.0 };
                d.min(hp) / fight.field.average + out
            }
            Own::Fish { at, left, .. } => {
                let near = |r| !fight.near_to(it.by, at.into(), r).is_empty();
                let each = match () {
                    _ if near(1) => 0.2,
                    _ if near(3) => 0.1,
                    _ => 0.02,
                };
                each * f64::from(left)
            }
        }
    }
}

// ---- Scratch

/// How many degrees before the needle the first one stands that goes under it.
const FIRST: f64 = 26.0;

/// How long the record takes from there to a whole quarter, beats.
const JERK: f64 = 0.4;

/// The squares of the record, columns and rows from its middle, on their two rings, on with the clock.
const RINGS: [&[(i8, i8)]; 2] = [
    &[(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)],
    &[
        (2, 0),
        (2, 1),
        (1, 2),
        (0, 2),
        (-1, 2),
        (-2, 1),
        (-2, 0),
        (-2, -1),
        (-1, -2),
        (0, -2),
        (1, -2),
        (2, -1),
    ],
];

/// One who rides on the record.
#[derive(Clone, Copy)]
struct Rider {
    who: usize,
    from: At,
    to: At,
}

/// What a quarter turn does: the pieces of the floor that change places, and where everybody on it gets. (A square that would come
/// to where there is no floor stays; who stands there rides on as far as there is some.)
fn quarter(fight: &Fight, me: usize, clock: bool) -> (Vec<(At, At)>, Vec<Rider>) {
    let mid = fight.field.sq(fight.at(me));
    let (mut pieces, mut riders) = (Vec::new(), Vec::new());
    for ring in RINGS {
        let (n, on) = (ring.len(), ring.len() / 4);
        let at = |i: usize| {
            let (c, r) = ring[i % n];
            fight.field.stage.find(Sq::new(mid.c + c, mid.r + r))
        };
        let next = |i: usize, by: usize| (if clock { i + by } else { i + n - by }) % n;
        // (nor does one turn with a wall or a hole on it, or out through a fence)
        let slips = |i: usize| {
            let (a, b) = (at(i), at(next(i, on)));
            a.zip(b).is_none_or(|(a, b)| closed(fight, a) || fight.parted(a, b))
        };
        for i in 0..n {
            let Some(from) = at(i) else { continue };
            let whole = !(0..4).any(|k| slips(next(i, k * on)));
            let mut to = from;
            if whole {
                to = at(next(i, on)).unwrap_or(from);
                pieces.push((from, to));
            }
            let Some(who) = fight.who(from).filter(|&v| fight.at(v) == from) else {
                continue;
            };
            if !whole {
                for q in (1..=on).map(|by| at(next(i, by))) {
                    match q.filter(|&q| !fight.shut_to(q, who) && !fight.parted(to, q)) {
                        Some(q) => to = q,
                        None => break,
                    }
                }
            }
            riders.push(Rider { who, from, to });
        }
    }
    (pieces, riders)
}

/// Whether not everybody gets onto `q`, even if nobody stands there.
fn closed(fight: &Fight, q: At) -> bool {
    fight.shut(q) || fight.stood.to.iter().any(|to| to.has(q))
}

/// Where square `q` is, seen from `me`: degrees from the right, on with the clock.
fn bearing(fight: &Fight, me: usize, q: At) -> f64 {
    let (mid, q) = (fight.field.sq(fight.at(me)), fight.field.sq(q));
    dmath::atan2(f64::from(q.r - mid.r), f64::from(q.c - mid.c)).to_degrees()
}

/// How many degrees it is from `a` on to `b`, the way the record turns.
fn on_to(a: f64, b: f64, clock: bool) -> f64 {
    let on = if clock { b - a } else { a - b };
    (on + 0.5).rem_euclid(360.0) - 0.5
}

/// Every enemy that can be the first under the needle, and the way the record turns then: 0 with the clock, 4 against it.
fn needles(fight: &Fight, me: usize) -> Vec<Aim> {
    let mut aims = Vec::new();
    for clock in [true, false] {
        let mut foes = quarter(fight, me, clock).1;
        foes.retain(|r| fight.against(me, r.who));
        let seen = |q: At| bearing(fight, me, q);
        for one in &foes {
            let goes = on_to(seen(one.from), seen(one.to), clock) > FIRST;
            // (nobody else is under it before)
            let before = |r: &Rider| (0.5..FIRST).contains(&on_to(seen(one.from), seen(r.from), clock));
            if goes && !foes.iter().any(before) {
                aims.push(Aim::Dance(one.who, Dir(if clock { 0 } else { 4 })));
            }
        }
    }
    aims
}

/// Tells of the `record`: its middle, and where the needle comes down (n: degrees from the right on with the clock, and 1000 more when
/// the record turns against it); and that everybody on it `rides`, from where and to where.
fn scratch(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, way) = aim else { return };
    let clock = way == Dir(0);
    let (pieces, riders) = quarter(fight, me, clock);
    let start = bearing(fight, me, fight.at(foe));
    fight.later(-0.2, |fight| {
        fight.carry(&pieces, Way::AT_ONCE);
        let slide = |r: &Rider| (r.who, r.to, Way::AT_ONCE);
        let rest = riders.iter().filter(|r| pieces.iter().all(|p| p.0 != r.from));
        fight.send_all(&rest.map(slide).collect::<Vec<_>>());
    });
    let needle = (if clock { start + FIRST } else { start - FIRST }).rem_euclid(360.0);
    let record = say("record").at(fight.at(me)).n(needle + if clock { 0.0 } else { 1000.0 });
    let rides: Vec<Say> = riders
        .iter()
        .map(|r| say("rides").on(r.who).at(r.from).at(fight.at(r.who)))
        .collect();
    fight.later(-1.0, |fight| {
        fight.tell(me, record);
        rides.into_iter().for_each(|r| fight.tell(me, r));
    });
    // Everybody else who starts before the needle and ends behind it.
    let mut more: Vec<(f64, usize)> = Vec::new();
    for r in riders.iter().filter(|r| r.who != foe && fight.against(me, r.who)) {
        let (from, to) = (bearing(fight, me, r.from), bearing(fight, me, fight.at(r.who)));
        let far = on_to(from, needle, clock);
        if (0.0..=on_to(from, to, clock)).contains(&far) {
            more.push((far, r.who));
        }
    }
    more.sort_by(|a, b| a.0.total_cmp(&b.0));
    fight.hit(me, foe, 1.0);
    for (far, v) in more {
        fight.later(under_the_needle(far), |fight| {
            fight.hit(me, v, 0.6);
        });
    }
}

/// When somebody who started `far` degrees before the needle gets there: the first one does on the big beat.
fn under_the_needle(far: f64) -> f64 {
    let u = ((far - FIRST) / (90.0 - FIRST + 2.0)).clamp(0.0, 1.0);
    JERK * (1.0 - (1.0 - u).sqrt())
}

// ---- SILENT DISCO

/// How much harder the pile comes down than it went up.
const CRASHES: f64 = 1.5;

/// How many beats after the big one that is: first come the music, and the last record on top.
const SILENCE: f64 = 0.5;

fn within_four(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

/// The `phones` are on. The hit that comes with them is the first record on its head, and like all of them it says so: `drop`, in
/// average hits.
fn silent_disco(fight: &mut Fight, me: usize, foe: usize) {
    let own = Own::Phones {
        on: foe as u8,
        pile: 0,
    };
    fight.comes_to_stay(me, own, Span::Open, say("phones").on(foe));
    fight.hit(me, foe, 0.6);
}

/// Off with them, and everything comes down at once: `crash`, in average hits.
fn crashes(fight: &mut Fight, it: It, on: usize, pile: u16) {
    let d = CRASHES * f64::from(pile);
    fight.later(SILENCE, |fight| {
        fight.does(it, say("crash").on(on).n(d / fight.field.average));
        // (when its fighter has hit somebody on this turn as well, it can finish somebody off)
        fight.now.hitting = fight.of(it.by).hit;
        fight.hurt(on, d, Some(it.by), Cause::Own);
        fight.now.hitting = false;
        fight.take_back();
        fight.end(it);
    });
}

// ---- REWIND

/// When the tape is back where that turn's move began, beats before the big one.
const BACK: f64 = 1.0;

/// The enemy who had the turn before this one. (Nobody comes back who went out on it: then there is no way back.)
fn who_just_played(fight: &Fight, me: usize) -> Heads {
    let Some(last) = &fight.last else {
        return Heads::new();
    };
    let all_there = (0..fight.field.heads).all(|v| last.before.hp[v] == 0 || fight.alive(v));
    let foe = usize::from(last.who);
    fight.foes(me).only(|v| v == foe && all_there)
}

/// Everybody is back where it was after the walk of that turn, with the health it had, and what that turn's move brought is gone.
/// Then the `record` is faster than the enemy.
fn rewind(fight: &mut Fight, me: usize, foe: usize) {
    let Some(last) = fight.last.clone() else { return };
    fight.later(-BACK, |fight| {
        let came = |s: &&crate::lasting::Stay| s.born == last.sn && usize::from(s.by) == foe;
        let its: Vec<It> = fight.stays.iter().filter(came).map(|s| s.it()).collect();
        if !its.is_empty() {
            its.into_iter().for_each(|it| fight.end(it));
            // (and it isn't as big as nine squares any more)
            fight.spread(foe, Squares::NONE);
        }
        let back = |v: usize| (v, At::from(last.walked.at[v]), Way::AT_ONCE);
        let all: Vec<(usize, At, Way)> = fight.there().into_iter().map(back).collect();
        fight.send_all(&all);
        for v in fight.living() {
            let lost = last.before.hp[v].saturating_sub(last.after.hp[v]);
            fight.heal(v, f64::from(lost) / fight.field.average, me);
        }
    });
    fight.tell(me, say("record").on(foe));
    fight.hit(me, foe, 1.0);
}

// ---- BASS DROP

fn within_five(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 5)
}

/// Its `shadow` is on the floor from the first beat on, and the `fish` where it fell.
fn bass_drop(fight: &mut Fight, me: usize, foe: usize) {
    let at = fight.at(foe);
    let under = fight.near_to(me, at, 1).only(|v| v != foe);
    fight.later(-3.0, |fight| fight.tell(me, say("shadow").at(at).on(foe)));
    let way = fight.toward(me, foe);
    fight.hit(me, foe, 1.8);
    for v in under {
        fight.hit(me, v, 0.9);
    }
    if fight.alive(me) {
        let own = Own::Fish {
            at: at as u8,
            seen: at as u8,
            way,
            left: 4,
        };
        fight.comes_to_stay(me, own, Span::Open, say("fish").at(at));
    }
}

/// It flops one square on, to where it saw the nearest enemy a beat ago; it can't stop there, and flops on over it. Tells of the
/// `flop`: from where, to where, and on whom if it lands on somebody.
fn flops(fight: &mut Fight, it: It, (at, seen): (At, At), way: Dir, left: u8) {
    let there = |dir: Dir| fight.step(at, dir).filter(|&q| !fight.shut(q));
    let to = best_of(Dir::ALL.into_iter().filter_map(there), |q| match seen == at {
        true => -f64::from(fight.field.stage.dir_to(at, q).apart(way)),
        false => -fight.straight(q, seen),
    });
    let to = to.unwrap_or(at);
    let foe = fight.who(to).filter(|&v| fight.against(it.by, v));
    let flop = say("flop").at(at).at(to);
    fight.does(it, foe.map_or(flop, |v| flop.on(v)));
    if let Some(foe) = foe {
        fight.bites(it, foe, 0.4);
    }
    if left <= 1 {
        fight.later(1.0, |fight| fight.end(it));
        return;
    }
    let seen = fight.near_to(it.by, to, FAR).first().map_or(to, |v| fight.at(v));
    let way = if to == at { way } else { fight.field.stage.dir_to(at, to) };
    let own = Own::Fish {
        at: to as u8,
        seen: seen as u8,
        way,
        left: left - 1,
    };
    fight.becomes(it, own);
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// What it lost so far, in average hits of `by`.
    fn shares(fight: &Fight, v: usize, by: usize) -> Vec<f64> {
        let one = fight.field.average * fight.field.strength[by];
        losses(fight, v).iter().map(|l| f64::from(l.1) / one).collect()
    }

    fn about(a: f64, b: f64) -> bool {
        (0.91 * b..1.09 * b).contains(&a)
    }

    #[test]
    fn the_floor_turns_with_everybody_on_it() {
        let who = [
            ("TURNTABLES", (3, 3)),
            ("FLUTE", (3, 1)),
            ("TUBA", (5, 3)),
            ("HARP", (4, 4)),
        ];
        let mut fight = on_stage(&who);
        // With the clock: the harp goes under the needle first, and then the tuba.
        play_at(&mut fight, 0, Slot::Ability, Aim::Dance(3, Dir(0)));
        let at: Vec<_> = (0..4).map(|v| sq(&fight, v)).collect();
        assert_eq!(at, [(3, 3), (5, 3), (3, 5), (2, 4)]);
        let (harp, tuba) = (shares(&fight, 3, 0), shares(&fight, 2, 0));
        assert!(harp.len() == 1 && about(harp[0], 1.0), "{harp:?}");
        assert!(tuba.len() == 1 && about(tuba[0], 0.6), "{tuba:?}");
        assert!(losses(&fight, 1).is_empty(), "a friend only rides");
    }

    #[test]
    fn the_record_ends_where_the_floor_does() {
        let mut fight = on_stage(&[("TURNTABLES", (0, 3)), ("TUBA", (0, 1))]);
        let aims = fight.act(0, Slot::Ability).aims(&fight, 0);
        assert_eq!(aims, [Aim::Dance(1, Dir(0))], "against the clock there is no floor");
        play(&mut fight, 0, Slot::Ability);
        assert_eq!((sq(&fight, 1), losses(&fight, 1).len()), ((2, 3), 1));
    }

    #[test]
    fn the_hits_wait_on_its_head() {
        let who = [
            ("TURNTABLES", (0, 3)),
            ("FLUTE", (0, 4)),
            ("TUBA", (3, 3)),
            ("HARP", (6, 6)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Foe(2));
        fight.hit(1, 2, 1.0);
        assert!(losses(&fight, 2).is_empty(), "it notices nothing");
        walks(&mut fight, 2, &[]);
        assert!(losses(&fight, 2).is_empty());
        walks(&mut fight, 0, &[]);
        let its = losses(&fight, 2);
        assert_eq!((its.len(), its[0].0, fight.stays.len()), (1, Cause::Own, 0));
        let strength = |v: usize| fight.field.strength[v];
        let all = 1.5 * (0.6 * strength(0) + strength(1)) * fight.field.average;
        assert!(about(f64::from(its[0].1), all), "{its:?} of {all}");
    }

    #[test]
    fn that_turn_never_was() {
        let mut fight = on_stage(&[("TURNTABLES", (0, 3)), ("MELLOPHONE", (6, 3))]);
        assert!(fight.act(0, Slot::Lv3).aims(&fight, 0).is_empty());
        let hit = Some((Slot::Ability, Aim::Foe(0)));
        turn(&mut fight, 1, &[(5, 3), (4, 3), (3, 3)], hit);
        assert_eq!((losses(&fight, 0).len(), fight.stays.len()), (1, 1));
        fight.put(0, q(&fight, 0, 0), How::Push);
        turn(&mut fight, 0, &[], Some((Slot::Lv3, Aim::Foe(1))));
        assert_eq!(fight.hp(0), 1000, "it was never hit");
        assert!(fight.stays.is_empty(), "nor was there an echo");
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((0, 3), (3, 3)));
        let its = shares(&fight, 1, 0);
        assert!(its.len() == 1 && about(its[0], 1.0), "{its:?}");
    }

    #[test]
    fn a_bass_falls_and_flops_on() {
        let who = [
            ("TURNTABLES", (0, 3)),
            ("FLUTE", (0, 0)),
            ("TUBA", (4, 3)),
            ("HARP", (5, 4)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Low, Aim::Foe(2));
        let (tuba, harp) = (shares(&fight, 2, 0), shares(&fight, 3, 0));
        assert!(tuba.len() == 1 && about(tuba[0], 1.8), "{tuba:?}");
        assert!(harp.len() == 1 && about(harp[0], 0.9), "{harp:?}");
        assert_eq!(fight.stays.len(), 1);
        // Who stays under it is flopped on again and again.
        walks(&mut fight, 2, &[]);
        let flops = |e: &&crate::record::Event| matches!(&e.what, What::Does { name, .. } if name == "flop");
        assert_eq!(log(&fight).iter().filter(flops).count(), 4);
        assert!(fight.stays.is_empty(), "then it is off");
        assert!(losses(&fight, 2).iter().skip(1).all(|l| l.0 == Cause::Own));
        assert_eq!(losses(&fight, 2).len() + losses(&fight, 3).len(), 4);
    }
}
