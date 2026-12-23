use super::*;
use crate::kit::{KITS, Level};
use crate::lineup::dice;
use crate::power::What;
use crate::record::{Turn, TurnPlay};
use bf_core::rng::Generator;
use std::collections::BTreeSet;

/// The clock of a video with `bars` bars, through the real tempo snap.
fn clock(bars: u32) -> Clock {
    let c = Clock::of_tempo(f64::from(bars) * 240.0 / 61.0);
    assert_eq!(c.bars, bars);
    c
}

fn names(sides: &[&[&str]]) -> Vec<Vec<String>> {
    sides
        .iter()
        .map(|s| s.iter().map(|n| n.to_string()).collect())
        .collect()
}

/// A set-up at 30 bars on the default stage, in Line (Ring for a Free For All).
fn setup(kind: Kind, sides: &[&[&str]], seed: u64) -> Setup {
    Setup::new(kind, &names(sides), None, None, Formation::Line, clock(30), seed).unwrap()
}

fn duel() -> Setup {
    setup(Kind::Duel, &[&["BASS TRUMPET"], &["TRUMPET"]], 0)
}

fn squads(a: &str, b: &str) -> Setup {
    setup(Kind::Squads, &[&[a, a, a], &[b, b, b]], 0)
}

fn pairs() -> Setup {
    setup(Kind::Pairs, &[&["FLUTE", "CLARINET"], &["TUBA", "TRUMPET"]], 0)
}

fn ffa(k: usize) -> Setup {
    let all = ["FLUTE", "TUBA", "TRUMPET", "CELLO", "HARP", "VIOLA"];
    let sides: Vec<&[&str]> = all[..k].iter().map(std::slice::from_ref).collect();
    setup(Kind::FreeForAll, &sides, 0)
}

/// One set-up of each kind.
fn every_kind() -> Vec<Setup> {
    vec![duel(), squads("FLUTE", "EUPHONIUM"), pairs(), ffa(4)]
}

/// The specials fired in a match: turn index, side, mover and level.
fn fired(m: &Match) -> Vec<(usize, u8, usize, Level)> {
    m.turns
        .iter()
        .enumerate()
        .filter_map(|(i, t)| match &t.play {
            TurnPlay::Special { level, .. } => Some((i, t.side, t.mover.unwrap(), *level)),
            _ => None,
        })
        .collect()
}

/// Whether the turn is one of its side's own turns (not a round card).
fn own(t: &Turn) -> bool {
    !matches!(t.play, TurnPlay::RoundCard { .. })
}

#[test]
fn same_seed_same_match() {
    for s in every_kind() {
        for seed in [1, 7, 99] {
            let s = s.with_seed(seed);
            let a = serde_json::to_string(&run(&s, true)).unwrap();
            let b = serde_json::to_string(&run(&s, true)).unwrap();
            assert_eq!(a, b, "{:?} seed {seed}", s.kind);
        }
        let a = serde_json::to_string(&run(&s.with_seed(1), true)).unwrap();
        let b = serde_json::to_string(&run(&s.with_seed(2), true)).unwrap();
        assert_ne!(a, b, "{:?}", s.kind);
    }
}

#[test]
fn coin_toss_both_ways() {
    for s in [duel(), squads("FLUTE", "EUPHONIUM")] {
        let mut zero = 0;
        for seed in 1..=400 {
            let m = run(&s.with_seed(seed), false);
            assert_eq!(m.order.len(), 2);
            assert_eq!(m.order[0] + m.order[1], 1);
            assert_eq!(m.turns[0].side, m.order[0]);
            zero += usize::from(m.order[0] == 0);
        }
        assert!((160..=240).contains(&zero), "{:?}: side 0 opened {zero} of 400", s.kind);
    }
}

#[test]
fn free_for_all_order_drawn() {
    let s = ffa(4);
    let mut first = [0usize; 4];
    for seed in 1..=400 {
        let m = run(&s.with_seed(seed), false);
        let sorted: BTreeSet<u8> = m.order.iter().copied().collect();
        assert_eq!(sorted, BTreeSet::from([0, 1, 2, 3]));
        assert_eq!(m.turns[0].side, m.order[0]);
        first[m.order[0] as usize] += 1;
    }
    for (i, n) in first.iter().enumerate() {
        assert!((60..=140).contains(n), "fighter {i} first in {n} of 400");
    }
}

#[test]
fn ffa_order_skips_outs() {
    let mut skipped = 0;
    for k in [3, 6] {
        let s = ffa(k);
        for seed in 0..60 {
            let m = run(&s.with_seed(seed), false);
            let mut out = vec![false; k];
            let mut pos = 0;
            for t in &m.turns {
                let mut want = None;
                for j in 0..k {
                    let i = (pos + j) % k;
                    if !out[m.order[i] as usize] {
                        skipped += usize::from(j > 0);
                        want = Some(m.order[i]);
                        pos = i + 1;
                        break;
                    }
                }
                assert_eq!(Some(t.side), want, "seed {seed} turn {}", t.n);
                assert!(t.mover.is_none_or(|f| f == t.side as usize));
                for o in &t.outs {
                    out[o.who] = true;
                }
            }
        }
    }
    assert!(skipped > 0, "no match skipped a fallen fighter");
}

#[test]
fn duel_best_of_three() {
    let s = duel();
    let mut three = 0;
    let mut won = 0;
    for seed in 0..200 {
        let m = run(&s.with_seed(seed), false);
        let cards: Vec<&Turn> = m
            .turns
            .iter()
            .filter(|t| matches!(t.play, TurnPlay::RoundCard { .. }))
            .collect();
        let Some(w) = m.winner else {
            assert!(m.rounds.iter().filter(|&&r| r == 0).count() < 2);
            assert!(m.rounds.iter().filter(|&&r| r == 1).count() < 2);
            continue;
        };
        won += 1;
        assert_eq!(m.rounds.iter().filter(|&&r| r == w).count(), 2, "seed {seed}");
        assert!(m.rounds.iter().filter(|&&r| r != w).count() <= 1, "seed {seed}");
        assert_eq!(m.rounds.last(), Some(&w));
        assert_eq!(cards.len() + 1, m.rounds.len(), "seed {seed}");
        for (i, c) in cards.iter().enumerate() {
            let TurnPlay::RoundCard { round, score } = c.play else {
                unreachable!()
            };
            assert_eq!(round as usize, i + 2);
            let wins = |side: u8| m.rounds[..=i].iter().filter(|&&r| r == side).count() as u8;
            assert_eq!(score, [wins(0), wins(1)]);
            assert_eq!(c.round, round);
        }
        for pair in m.turns.windows(2) {
            assert!(pair[1].round >= pair[0].round);
        }
        three += usize::from(m.rounds.len() == 3);
    }
    assert!(won > 100, "only {won} of 200 duels finished");
    assert!(three > 0, "no duel went to three rounds");
}

#[test]
fn round_card_is_one_turn() {
    let s = duel();
    let mut seen = 0;
    for seed in 0..60 {
        let s = s.with_seed(seed);
        let mut g = Game::new(&s, true);
        for n in 1..=s.clock.max_turns() {
            if g.winner.is_some() {
                break;
            }
            g.turn(n);
            let t = g.turns.last().unwrap().clone();
            if !matches!(t.play, TurnPlay::RoundCard { .. }) {
                continue;
            }
            seen += 1;
            let loser = 1 - *g.rounds.last().unwrap();
            assert_eq!(t.mover, None);
            assert_eq!(t.side, loser);
            assert!(t.steps.is_empty() && t.events.is_empty() && t.pops.is_empty() && t.outs.is_empty());
            assert!(t.falls.is_empty());
            assert_eq!(t.floor, Floor::default());
            assert_eq!(t.on_stage, vec![1, 1]);
            assert!((t.t_end - t.t_start - 2.0 * s.clock.bar).abs() < 1e-9);
            let w = &g.world;
            assert!(w.holes.is_empty() && w.walls.is_empty() && w.cracks.is_empty());
            assert!(w.wet.is_empty() && w.stickies.is_empty());
            for (f, start) in w.fighters.iter().zip(&s.squares) {
                assert_eq!(f.sq, *start);
                assert!(!f.out && !f.rooted && !f.weakened);
                assert_eq!(f.guard, crate::world::Guard::None);
            }
            if n < s.clock.max_turns() {
                g.turn(n + 1);
                let next = g.turns.last().unwrap();
                assert_eq!(next.side, loser, "seed {seed}: the loser opens");
                assert_eq!(next.mover, Some(loser as usize));
                break;
            }
        }
    }
    assert!(seen > 10, "only {seen} round cards");
}

#[test]
fn times_on_the_grid() {
    for s in every_kind()
        .into_iter()
        .chain([squads("HARP", "TIMPANI"), squads("CORNET", "DRUMS")])
    {
        for seed in 0..40 {
            let m = run(&s.with_seed(seed), true);
            let c = m.clock;
            let six = c.beat() / 4.0;
            let on_grid = |t: f64| ((t / six) - (t / six).round()).abs() < 1e-6;
            for t in &m.turns {
                let n = t.n;
                assert_eq!((t.t_start, t.t_one, t.t_end), (c.t_aim(n), c.t_one(n), c.t_end(n)));
                let times: Vec<f64> = t.steps.iter().map(|s| s.0).collect();
                assert_eq!(times, c.step_times(n, t.steps.len() as u8), "steps on beats 2 and 3");
                for (time, _) in &t.steps {
                    assert!(on_grid(*time));
                }
                for e in t.events.iter().chain(&t.pops) {
                    assert!(on_grid(e.t) && on_grid(e.t_strike), "{e:?}");
                    assert!(e.t_strike <= e.t);
                }
                for p in &t.pops {
                    assert_eq!(p.t, t.t_start);
                }
                for e in &t.events {
                    if matches!(e.what, What::Marked(_)) {
                        assert_eq!(e.t, t.t_start);
                    } else {
                        assert!(e.t >= t.t_one && e.t < t.t_end, "{e:?}");
                    }
                }
                for (time, _) in &t.falls {
                    assert_eq!(*time, t.t_one);
                }
                for o in &t.outs {
                    assert!(on_grid(o.t));
                    assert!(o.t == t.t_start || (o.t >= t.t_one && o.t < t.t_end), "{o:?}");
                    let landing = t.events.iter().find(|e| e.t == o.t && e.t_strike < e.t);
                    if let Some(e) = landing {
                        assert!((e.t - e.t_strike - c.beat()).abs() < 1e-9, "{e:?}");
                        if e.t == t.t_one {
                            assert_eq!(e.t_strike, c.t_strike_off(n), "struck on beat 4");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ko_ends_match() {
    let mut kos = 0;
    for s in every_kind() {
        for seed in 0..80 {
            let m = run(&s.with_seed(seed), false);
            let last = m.turns.last().unwrap();
            let Some(w) = m.winner else {
                assert_eq!(m.turns.len() as u32, s.clock.max_turns());
                assert_eq!((m.ko_turn, m.t_ko), (None, None));
                continue;
            };
            kos += 1;
            assert_eq!(m.ko_turn, Some(last.n), "{:?} seed {seed}", s.kind);
            let t_ko = m.t_ko.unwrap();
            let latest = last.outs.iter().map(|o| o.t).fold(f64::MIN, f64::max);
            assert_eq!(t_ko, latest);
            assert!(t_ko >= last.t_start && t_ko < last.t_end);
            let on = &last.on_stage;
            match s.kind {
                Kind::FreeForAll => {
                    assert!(on.iter().map(|&x| u32::from(x)).sum::<u32>() <= 1);
                    assert!(on[w as usize] == 1 || on.iter().all(|&x| x == 0));
                }
                _ => {
                    let l = 1 - w as usize;
                    assert_eq!(on[l], 0, "{:?} seed {seed}", s.kind);
                    assert!(on[w as usize] > 0 || last.side == w);
                }
            }
        }
    }
    assert!(kos > 100, "only {kos} K.O.s");
}

#[test]
fn walls_last_two_turns() {
    let s = squads("HARP", "TUBA");
    let mut checked = 0;
    for seed in 0..60 {
        let m = run(&s.with_seed(seed), true);
        for (i, t) in m.turns.iter().enumerate() {
            for e in &t.events {
                let What::WallUp(sqs) = &e.what else { continue };
                if i + 2 >= m.turns.len() {
                    continue;
                }
                for sq in sqs {
                    assert!(m.turns[i].floor.walls.contains(sq), "seed {seed}");
                    assert!(m.turns[i + 1].floor.walls.contains(sq), "seed {seed}");
                    let raised_again = m.turns[i + 1..=i + 2]
                        .iter()
                        .flat_map(|t| &t.events)
                        .any(|e| matches!(&e.what, What::WallUp(again) if again.contains(sq)));
                    if !raised_again {
                        assert!(!m.turns[i + 2].floor.walls.contains(sq), "seed {seed} turn {}", t.n);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 10, "only {checked} wall squares seen down");
}

#[test]
fn crack_falls_next_turn() {
    let s = squads("TIMPANI", "TUBA");
    let mut checked = 0;
    for seed in 0..60 {
        let m = run(&s.with_seed(seed), true);
        for (i, t) in m.turns.iter().enumerate() {
            for e in &t.events {
                let What::Cracked(sqs) = &e.what else { continue };
                for sq in sqs {
                    assert!(t.floor.cracks.contains(sq), "seed {seed}");
                    assert!(!t.falls.iter().any(|f| f.1 == *sq));
                    let Some(next) = m.turns.get(i + 1) else { continue };
                    assert!(next.falls.contains(&(next.t_one, *sq)), "seed {seed} turn {}", t.n);
                    assert!(next.floor.holes.contains(sq) && !next.floor.cracks.contains(sq));
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 10, "only {checked} cracks seen fall");
}

#[test]
fn sticky_pops_at_owners_next_turn() {
    let s = squads("CORNET", "TUBA");
    let mut checked = 0;
    for seed in 0..60 {
        let m = run(&s.with_seed(seed), true);
        for (i, t) in m.turns.iter().enumerate() {
            for e in &t.events {
                let What::Stuck { on, .. } = e.what else { continue };
                let Some(own_next) = m.turns.get(i + 2) else { continue };
                assert_eq!(own_next.side, t.side);
                let between = &m.turns[i + 1];
                let popped = |t: &Turn| {
                    t.pops
                        .iter()
                        .any(|p| matches!(&p.what, What::Moved(mv) if mv.who == on))
                };
                assert!(!popped(between), "seed {seed}: popped a turn early");
                let gone = t.outs.iter().chain(&between.outs).any(|o| o.who == on);
                assert_eq!(popped(own_next), !gone, "seed {seed} turn {}", t.n);
                checked += usize::from(!gone);
            }
        }
    }
    assert!(checked > 10, "only {checked} stickies seen pop");
}

#[test]
fn low_lights_and_fires_once() {
    // Squads: the side's set lights when the side is first down a fighter, and fires once.
    let s = squads("FLUTE", "EUPHONIUM");
    let mut fired_low = 0;
    for seed in 0..100 {
        let m = run(&s.with_seed(seed), false);
        for side in 0..2u8 {
            let lows: Vec<f64> = m
                .unlocks
                .iter()
                .filter(|u| u.level == Level::Low && u.side == side)
                .map(|u| u.t)
                .collect();
            assert!(lows.len() <= 1, "seed {seed}");
            assert!(
                m.unlocks
                    .iter()
                    .filter(|u| u.level == Level::Low)
                    .all(|u| u.holder == 3 * u.side as usize)
            );
            // Its first loss, unless that turn left it nobody (the fight is over).
            let first_out = m
                .turns
                .iter()
                .find_map(|t| t.outs.iter().find(|o| m.fighters[o.who].side == side).map(|o| (t, o.t)))
                .filter(|(t, _)| t.on_stage[side as usize] > 0)
                .map(|(_, t)| t);
            assert_eq!(lows.first().copied(), first_out, "seed {seed} side {side}");
            let fires: Vec<usize> = fired(&m)
                .into_iter()
                .filter(|f| f.1 == side && f.3 == Level::Low)
                .map(|f| f.0)
                .collect();
            assert!(fires.len() <= 1, "seed {seed}");
            if let Some(&i) = fires.first() {
                assert!(m.turns[i].t_start >= lows[0] || m.turns[i].t_one >= lows[0]);
                fired_low += 1;
            }
        }
    }
    assert!(fired_low > 0, "no squad fired its LOW");

    // A duel: the loser of the last round, lit until it fires.
    let s = duel();
    let mut fired_low = 0;
    for seed in 0..100 {
        let m = run(&s.with_seed(seed), false);
        let ends: Vec<(u8, f64)> = m
            .turns
            .iter()
            .filter(|t| !t.outs.is_empty())
            .map(|t| t.outs.iter().map(|o| o.t).fold(f64::MIN, f64::max))
            .zip(&m.rounds)
            .map(|(t, &w)| (1 - w, t))
            .collect();
        // The match's last round lights nothing: the fight is over.
        let lost = if m.winner.is_some() {
            &ends[..ends.len() - 1]
        } else {
            &ends[..]
        };
        for side in 0..2u8 {
            let lows: Vec<f64> = m
                .unlocks
                .iter()
                .filter(|u| u.level == Level::Low && u.side == side)
                .map(|u| u.t)
                .collect();
            let first_loss = lost.iter().find(|e| e.0 == side).map(|e| e.1);
            let fires: Vec<usize> = fired(&m)
                .into_iter()
                .filter(|f| f.1 == side && f.3 == Level::Low)
                .map(|f| f.0)
                .collect();
            assert!(fires.len() <= 1, "seed {seed}");
            if fires.is_empty() {
                // Lit once and still lit; never lit again.
                assert!(lows.len() <= 1);
            }
            assert_eq!(lows.first().copied(), first_loss, "seed {seed} side {side}");
            if let Some(&i) = fires.first() {
                assert!(m.turns[i].t_start > lows[0]);
                fired_low += 1;
            }
        }
    }
    assert!(fired_low > 0, "no duel fired a LOW");

    // A Free For All: the last two.
    let s = ffa(4);
    let mut lit = 0;
    for seed in 0..100 {
        let m = run(&s.with_seed(seed), false);
        let mut left = 4;
        let mut two_at = None;
        for t in &m.turns {
            for o in &t.outs {
                left -= 1;
                if left == 2 && two_at.is_none() {
                    two_at = Some(o.t);
                }
            }
        }
        for u in m.unlocks.iter().filter(|u| u.level == Level::Low) {
            assert_eq!(Some(u.t), two_at, "seed {seed}");
            lit += 1;
        }
        let holders: Vec<usize> = m
            .unlocks
            .iter()
            .filter(|u| u.level == Level::Low)
            .map(|u| u.holder)
            .collect();
        assert!(holders.len() <= 2);
        for f in fired(&m).into_iter().filter(|f| f.3 == Level::Low) {
            assert!(holders.contains(&f.2), "seed {seed}");
        }
        for h in 0..4 {
            assert!(fired(&m).iter().filter(|f| f.2 == h && f.3 == Level::Low).count() <= 1);
        }
    }
    assert!(lit > 0, "no Free For All lit a LOW");
}

#[test]
fn recharge_two_own_turns() {
    let mut checked = 0;
    for s in [squads("FLUTE", "EUPHONIUM"), squads("BASS CLARINET", "TUBA"), pairs()] {
        for seed in 0..60 {
            let m = run(&s.with_seed(seed), false);
            for (i, side, mover, level) in fired(&m) {
                if level == Level::Low {
                    continue;
                }
                // The side's own turns after this one.
                let later: Vec<usize> = (i + 1..m.turns.len())
                    .filter(|&j| m.turns[j].side == side && own(&m.turns[j]))
                    .collect();
                let holder_of = |mv: usize| if s.kind == Kind::Squads { 3 * side as usize } else { mv };
                let holder = holder_of(mover);
                if let Some(&j) = later.first() {
                    let again = matches!(&m.turns[j].play, TurnPlay::Special { level: l, .. }
                        if *l == level && holder_of(m.turns[j].mover.unwrap()) == holder);
                    assert!(!again, "seed {seed}: fired again on the next own turn");
                    assert!(!m.unlocks.iter().any(|u| u.holder == holder
                        && u.level == level
                        && u.t > m.turns[i].t_start
                        && u.t <= m.turns[j].t_start));
                }
                // A mixed pair's set comes back only while its holder is in (a squad's while the side is).
                let fell = |j: usize| {
                    s.kind == Kind::Pairs && m.turns[..j].iter().any(|t| t.outs.iter().any(|o| o.who == holder))
                };
                if let Some(&j) = later.get(1).filter(|&&j| !fell(j)) {
                    let back = m
                        .unlocks
                        .iter()
                        .any(|u| u.holder == holder && u.level == level && u.t == m.turns[j].t_start);
                    assert!(back, "seed {seed}: not back on own turn j + 2");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 10, "only {checked} recharges seen");
}

#[test]
fn match_charges_the_brains_holder() {
    // Squads (one shared set, fired by any of the squad), mixed pairs (each its own, two often lit at one level) and
    // Free For Alls (each its own, never shared): the match charges the holder `holder_of` names.
    for kind in [Kind::Squads, Kind::Pairs, Kind::FreeForAll] {
        let (mut checked, mut shared, mut contested) = (0, 0, 0);
        for seed in 0..100 {
            let s = random_setup(kind, seed);
            let mut g = Game::new(&s, false);
            for n in 1..=s.clock.max_turns() {
                if g.winner.is_some() {
                    break;
                }
                let before = g.holders.clone();
                g.turn(n);
                let t = g.turns.last().unwrap();
                let TurnPlay::Special { level, .. } = t.play else {
                    continue;
                };
                let mover = t.mover.unwrap();
                let charged: Vec<usize> = before
                    .iter()
                    .zip(&g.holders)
                    .filter(|(a, b)| a.ready_at != b.ready_at || a.low_used != b.low_used)
                    .map(|(a, _)| a.fighter)
                    .collect();
                let rule = holder_of(g.walked_from.as_ref().unwrap(), mover, level, &g.offered, g.ffa);
                assert_eq!(charged, vec![rule.unwrap()], "{kind:?} seed {seed} turn {n}");
                checked += 1;
                shared += usize::from(charged[0] != mover);
                contested += usize::from(g.offered.iter().filter(|o| o.1 == level).count() > 1);
            }
        }
        assert!(checked > 50, "{kind:?}: only {checked} specials seen");
        match kind {
            Kind::Squads => assert!(shared > 0, "no squad special fired by a fighter other than its holder"),
            Kind::Pairs => assert!(contested > 0, "no pair special fired with both sets lit at its level"),
            _ => assert_eq!(shared, 0, "a Free For All fighter fired another's set"),
        }
    }
}

#[test]
fn unlock_times() {
    for s in [squads("FLUTE", "EUPHONIUM"), duel()] {
        for seed in 0..40 {
            let m = run(&s.with_seed(seed), false);
            let first_at = |at: f64| m.turns.iter().map(|t| t.t_start).find(|&t| t >= at);
            for (level, at) in [(Level::Lv2, crate::time::LV2_AT), (Level::Lv3, crate::time::LV3_AT)] {
                let holders: Vec<usize> = if s.kind == Kind::Squads { vec![0, 3] } else { vec![0, 1] };
                for h in holders {
                    let first = m
                        .unlocks
                        .iter()
                        .find(|u| u.holder == h && u.level == level)
                        .map(|u| u.t);
                    assert_eq!(first, first_at(at), "seed {seed} {level:?} holder {h}");
                }
                for (i, ..) in fired(&m).into_iter().filter(|f| f.3 == level) {
                    assert!(m.turns[i].t_start >= at);
                }
            }
            for w in m.unlocks.windows(2) {
                assert!(w[0].t <= w[1].t, "unlocks in time order");
            }
        }
    }
}

#[test]
fn setup_refuses_a_fighter_without_row() {
    let c = clock(30);
    let err = Setup::new(
        Kind::Duel,
        &names(&[&["TARGET DUMMY"], &["FLUTE"]]),
        None,
        None,
        Formation::Line,
        c,
        1,
    )
    .unwrap_err();
    assert_eq!(err, DiveError("TARGET DUMMY has no Stage Dive moves yet".into()));
    let refused = |kind: Kind, sides: &[&[&str]]| {
        Setup::new(kind, &names(sides), None, None, Formation::Line, c, 1)
            .unwrap_err()
            .0
    };
    assert_eq!(
        refused(Kind::Squads, &[&["FLUTE"], &["TUBA", "TUBA"]]),
        "a squad side has 2 to 4 fighters"
    );
    assert_eq!(
        refused(Kind::Squads, &[&["FLUTE", "TUBA"], &["TUBA", "TUBA"]]),
        "a squad side is one instrument"
    );
    assert_eq!(
        refused(Kind::Duel, &[&["FLUTE", "FLUTE"], &["TUBA"]]),
        "a one on one has one fighter a side"
    );
    assert_eq!(
        refused(Kind::Pairs, &[&["FLUTE", "FLUTE"], &["TUBA", "HARP"]]),
        "a mixed pair is two different instruments"
    );
    assert_eq!(
        refused(Kind::Pairs, &[&["FLUTE"], &["TUBA", "HARP"]]),
        "mixed pairs have 2 fighters a side"
    );
    assert_eq!(
        refused(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"]]),
        "a Free For All has 3 to 6 fighters, one each"
    );
    let s = setup(
        Kind::Squads,
        &[&["FLUTE", "FLUTE", "FLUTE", "FLUTE"], &["TUBA", "TUBA", "TUBA"]],
        3,
    );
    assert_eq!((s.stage, s.squares.len(), s.caution), (7, 7, CAUTION));
    assert_eq!(s.warm_up, 1);
    assert_eq!(s.with_seed(9).seed, 9);
    let bad = Setup::new(
        Kind::Duel,
        &names(&[&["FLUTE"], &["TUBA"]]),
        Some(9),
        None,
        Formation::Line,
        c,
        1,
    );
    assert_eq!(bad.unwrap_err().0, "the stage is 5 by 5 to 8 by 8");
    let bad = Setup::new(
        Kind::Duel,
        &names(&[&["FLUTE"], &["TUBA"]]),
        None,
        Some(vec![Sq::new(1, 1), Sq::new(1, 1)]),
        Formation::Line,
        c,
        1,
    );
    assert_eq!(bad.unwrap_err().0, "start squares must be on the stage, one a fighter");
}

/// A random set-up of `kind` for the fuzz: random fighters, counts, bars, formation or dice.
fn random_setup(kind: Kind, seed: u64) -> Setup {
    let mut rng = Generator::new(seed ^ 0x5d1e);
    let mut pick = || KITS[rng.choice_index(KITS.len())].fighter;
    let sides: Vec<Vec<&str>> = match kind {
        Kind::Duel => vec![vec![pick()], vec![pick()]],
        Kind::Squads => {
            let (a, b) = (pick(), pick());
            let mut rng = Generator::new(seed);
            let (ka, kb) = (2 + rng.choice_index(3), 2 + rng.choice_index(3));
            vec![vec![a; ka], vec![b; kb]]
        }
        Kind::Pairs => (0..2)
            .map(|_| {
                let a = pick();
                let mut b = pick();
                while b == a {
                    b = pick();
                }
                vec![a, b]
            })
            .collect(),
        Kind::FreeForAll => {
            let k = 3 + (seed % 4) as usize;
            (0..k).map(|_| vec![pick()]).collect()
        }
    };
    let names: Vec<Vec<String>> = sides
        .iter()
        .map(|s| s.iter().map(|n| n.to_string()).collect())
        .collect();
    let mut rng = Generator::new(seed ^ 0xbeef);
    let bars = [24, 26, 30, 33, 37, 42, 44][rng.choice_index(7)];
    let formation = [Formation::Line, Formation::Wall, Formation::Arrow][rng.choice_index(3)];
    let heads: usize = sides.iter().map(Vec::len).sum();
    let stage = crate::stage::size_for(heads);
    let squares = (rng.random() < 0.4).then(|| {
        let counts: Vec<u8> = sides.iter().map(|s| s.len() as u8).collect();
        dice(stage, &counts, &mut rng)
    });
    Setup::new(kind, &names, None, squares, formation, clock(bars), seed).unwrap()
}

#[test]
fn fuzz_matches_keep_invariants() {
    for kind in [Kind::Duel, Kind::Squads, Kind::Pairs, Kind::FreeForAll] {
        for seed in 0..500 {
            let s = random_setup(kind, seed);
            let mut g = Game::new(&s, true);
            for n in 1..=s.clock.max_turns() {
                if g.winner.is_some() {
                    break;
                }
                let before = g.world.clone();
                g.turn(n);
                let t = g.turns.last().unwrap();
                let w = &g.world;
                let ctx = format!("{kind:?} seed {seed} turn {n}");
                // Every walk legal: king steps onto free squares, from the stage as it stood before the walk.
                if let Some(from) = &g.walked_from {
                    let mover = t.mover.unwrap();
                    let mut stage = from.clone();
                    for &(_, sq) in &t.steps {
                        let at = stage.fighters[mover].sq;
                        assert!(
                            (sq.c - at.c).abs() <= 1 && (sq.r - at.r).abs() <= 1 && sq != at,
                            "{ctx}"
                        );
                        assert!(stage.free(sq), "{ctx}: stepped onto {sq:?}");
                        stage.fighters[mover].sq = sq;
                    }
                    assert!(t.steps.len() <= 3);
                } else {
                    assert!(t.steps.is_empty(), "{ctx}");
                }
                // Never two on a square; nobody on a hole or a wall.
                let mut seen = BTreeSet::new();
                for f in w.fighters.iter().filter(|f| !f.out) {
                    assert!(w.stage.on(f.sq), "{ctx}");
                    assert!(seen.insert(f.sq), "{ctx}: two on {:?}", f.sq);
                    assert!(!w.holes.contains(&f.sq), "{ctx}: on a hole");
                    assert!(!w.wall_at(f.sq), "{ctx}: on a wall");
                }
                // The fallen never return but by REWIND (or a duel's round card).
                let rewound = t.events.iter().any(|e| matches!(e.what, What::Rewound(_)));
                let card = matches!(t.play, TurnPlay::RoundCard { .. });
                for (a, b) in before.fighters.iter().zip(&w.fighters) {
                    if a.out && !b.out {
                        assert!(rewound || card, "{ctx}: a fallen fighter came back");
                    }
                }
                // Every out recorded once, and only fighters now out (or rewound in this very turn).
                for o in &t.outs {
                    assert!(!before.fighters[o.who].out || card, "{ctx}");
                }
                let gone: BTreeSet<usize> = (0..w.fighters.len())
                    .filter(|&i| !before.fighters[i].out && w.fighters[i].out)
                    .collect();
                let recorded: BTreeSet<usize> = t.outs.iter().map(|o| o.who).collect();
                if !card {
                    assert!(gone.is_subset(&recorded), "{ctx}: {gone:?} vs {recorded:?}");
                }
            }
            let m = g.finish();
            if let Some(t_ko) = m.t_ko {
                assert!(t_ko > 0.0);
            }
        }
    }
}

#[test]
fn warm_up_is_one_turn_everywhere() {
    // Ruling 28: a fighter is cold until it has been its side's mover once, whatever the clock or head count (IP1:
    // no clock games).
    for bars in [24, 25, 30, 36, 37, 44] {
        let every = [
            setup(Kind::Duel, &[&["FLUTE"], &["TUBA"]], 0),
            setup(Kind::Squads, &[&["FLUTE", "FLUTE"], &["TUBA", "TUBA"]], 0),
            setup(Kind::Squads, &[&["FLUTE"; 4], &["TUBA"; 4]], 0),
            setup(Kind::Pairs, &[&["FLUTE", "CLARINET"], &["TUBA", "TRUMPET"]], 0),
            ffa(3),
            ffa(6),
        ];
        for s in every {
            let s = Setup::new(
                s.kind,
                &s.sides
                    .iter()
                    .map(|k| k.iter().map(|k| k.fighter.to_string()).collect())
                    .collect::<Vec<_>>(),
                None,
                None,
                Formation::Line,
                clock(bars),
                0,
            )
            .unwrap();
            assert_eq!(s.warm_up, 1, "{bars} bars, {:?} of {}", s.kind, s.squares.len());
        }
    }
}

#[test]
fn bass_clarinet_plants_only_when_it_stood_still() {
    // Ruling 29: every Bass Clarinet move (a push at nobody too) braces it exactly when it took no step that turn.
    let (mut stood, mut walked) = (0, 0);
    for seed in 0..200 {
        for s in [
            setup(Kind::Duel, &[&["BASS CLARINET"], &["TRUMPET"]], seed),
            setup(Kind::Squads, &[&["BASS CLARINET"; 3], &["FLUTE"; 3]], seed),
        ] {
            let m = run(&s, true);
            for t in &m.turns {
                let Some(f) = t.mover else { continue };
                // Bounced off the stage, it is out and nothing braces it.
                let out = t.outs.iter().any(|o| o.who == f);
                let own_move = matches!(t.play, TurnPlay::Move | TurnPlay::Nobody);
                if m.fighters[f].name != "BASS CLARINET" || !own_move || out {
                    continue;
                }
                let braced = t.events.iter().any(|e| e.what == What::Guarded(vec![f]));
                let still = t.steps.is_empty();
                assert_eq!(braced, still, "seed {seed} turn {}", t.n);
                if still {
                    stood += 1;
                } else {
                    walked += 1;
                }
            }
        }
    }
    assert!(stood > 0 && walked > 0, "stood {stood}, walked {walked}");
}

#[test]
fn search_and_render_play_the_same_match() {
    // The search plays with record false, the render with record true: the same match but for steps, paths and
    // the floor.
    for kind in [Kind::Duel, Kind::Squads, Kind::Pairs, Kind::FreeForAll] {
        for seed in 0..40 {
            let s = random_setup(kind, seed);
            let searched = run(&s, false);
            let mut drawn = run(&s, true);
            assert!(
                drawn.turns.iter().any(|t| !t.steps.is_empty()),
                "{kind:?} seed {seed}: nothing recorded"
            );
            for t in &mut drawn.turns {
                t.steps.clear();
                t.floor = Floor::default();
                for e in t.events.iter_mut().chain(t.pops.iter_mut()) {
                    strip_paths(&mut e.what);
                }
            }
            assert_eq!(searched, drawn, "{kind:?} seed {seed}");
        }
    }
}

#[test]
fn speed() {
    if cfg!(debug_assertions) {
        return;
    }
    // Squads of 3 on 7x7 at 30 bars, the two instruments drawn round the whole roster so no one pairing sets the
    // pace (each match is set up before the clock starts).
    let matches = 300;
    let all: Vec<Setup> = (0..matches)
        .map(|seed| {
            let (a, b) = (
                KITS[seed % KITS.len()].fighter,
                KITS[(seed * 7 + 3) % KITS.len()].fighter,
            );
            setup(Kind::Squads, &[&[a; 3], &[b; 3]], seed as u64)
        })
        .collect();
    assert!(all.iter().all(|s| (s.stage, s.clock.bars) == (7, 30)));
    let start = std::time::Instant::now();
    let mut turns = 0;
    for s in &all {
        turns += std::hint::black_box(run(s, false)).turns.len();
    }
    let rate = matches as f64 / start.elapsed().as_secs_f64();
    let mean = turns as f64 / matches as f64;
    eprintln!("speed: {rate:.0} matches a second, {mean:.1} turns a match");
    // Real-length matches: a pass on short ones must not hide a slow brain.
    assert!(mean >= MEAN_TURNS, "{mean:.1} turns a match");
    assert!(rate >= 100.0, "{rate:.0} matches a second");
}

/// The fewest turns a speed-test match must last on average: real length, near the K.O. window (turn 13 at 30
/// bars), not a run of quick early K.O.s.
const MEAN_TURNS: f64 = 10.0;

/// The example fight file as a Stage Dive with these `[stage_dive]` lines, its pair `fighters`.
fn dive_file(fighters: &str, settings: &str) -> FightFile {
    let text = include_str!("../../../../fights/flute_vs_trombone.toml")
        .replace(
            "app_version = \"0.1.0\"\nfighters = [\"FLUTE\", \"TROMBONE\"]\n",
            &format!("app_version = \"0.1.0\"\ngame = \"stage_dive\"\nfighters = {fighters}\n"),
        )
        .replace(
            "\n[pair_rules]\n",
            &format!("\n[stage_dive]\n{settings}\n[pair_rules]\n"),
        );
    FightFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

#[test]
fn from_fight_file_builds_the_setup() {
    let pair = r#"["FLUTE", "TROMBONE"]"#;
    let squads = r#"sides = [["FLUTE", "FLUTE", "FLUTE"], ["TROMBONE", "TROMBONE", "TROMBONE"]]"#;
    // squads from Arrow on Auto: the set-up Setup::new makes, on the clock of the file's tempo, and the same match
    let ff = dive_file(pair, &format!("kind = \"squads\"\n{squads}\nstart = \"arrow\"\n"));
    let s = Setup::from_fight_file(&ff, 7).expect("squads");
    let want = Setup::new(
        Kind::Squads,
        &ff.dive.sides,
        None,
        None,
        Formation::Arrow,
        Clock::of_tempo(132.0),
        7,
    )
    .expect("the same squads");
    assert_eq!((s.kind, s.stage, s.seed, s.clock), (Kind::Squads, 7, 7, want.clock));
    assert_eq!(s.stage, ff.dive.stage_side(), "Auto is the fight file's Auto");
    assert_eq!(s.squares, want.squares);
    let fighters =
        |s: &Setup| -> Vec<Vec<&str>> { s.sides.iter().map(|k| k.iter().map(|k| k.fighter).collect()).collect() };
    assert_eq!(fighters(&s), fighters(&want));
    assert_eq!(run(&s, true), run(&want, true));
    // squares in the file are the start, on the stage set
    let moved = dive_file(
        pair,
        &format!(
            "kind = \"squads\"\n{squads}\nstage = 8\nstart = \"hand\"\nsquares = [[1, 1], [1, 3], [2, 5], [6, 1], [6, 3], [5, 5]]\n"
        ),
    );
    let s = Setup::from_fight_file(&moved, 1).expect("by hand");
    assert_eq!(s.stage, 8);
    assert_eq!(s.squares[2], Sq::new(2, 5));
    assert_eq!(s.squares.len(), 6);
    // a Free For All from Ring, and a one on one
    let ffa = dive_file(
        pair,
        "kind = \"free_for_all\"\nsides = [[\"FLUTE\"], [\"TROMBONE\"], [\"TUBA\"], [\"OBOE\"]]\nstart = \"ring\"\n",
    );
    let s = Setup::from_fight_file(&ffa, 3).expect("a Free For All");
    assert_eq!((s.kind, s.stage, s.sides.len()), (Kind::FreeForAll, 6, 4));
    let duel = dive_file(pair, "kind = \"duel\"\nsides = [[\"FLUTE\"], [\"TROMBONE\"]]\n");
    assert_eq!(Setup::from_fight_file(&duel, 3).expect("a duel").stage, 5);
    // refused in plain words: another game, a fighter without a row, settings validate refuses
    let boxing = FightFile::parse(include_str!("../../../../fights/flute_vs_trombone.toml")).expect("boxing");
    assert_eq!(
        Setup::from_fight_file(&boxing, 1).unwrap_err(),
        DiveError("not a Stage Dive file".into())
    );
    // the duel with the TARGET DUMMY, who has no row, for the Flute everywhere in the file
    let text = duel
        .to_toml()
        .replace("\"FLUTE\"", "\"TARGET DUMMY\"")
        .replace("\nFLUTE = ", "\n\"TARGET DUMMY\" = ");
    let dummy = FightFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(
        Setup::from_fight_file(&dummy, 1).unwrap_err(),
        DiveError("TARGET DUMMY has no Stage Dive moves yet".into())
    );
    let mut ring = ff.clone();
    ring.dive.start = "ring".into();
    let err = Setup::from_fight_file(&ring, 1).unwrap_err();
    assert!(
        err.0.starts_with("stage_dive.start: ring is a Free For All's start"),
        "{err}"
    );
}
