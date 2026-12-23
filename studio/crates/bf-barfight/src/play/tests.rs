//! The match's tests: the rules on real matches (a sample of every kit at 1 to 4 a side) and on hand-made moments, a
//! rule each.

use std::sync::LazyLock;

use bf_core::fightfile::BarSettings;

use super::*;
use crate::Side::{A, B};
use crate::flight;
use crate::kit::{Attack, Flight, KITS, Kit, Landing, kit};
use crate::testing::head;
use crate::time::{clock_of, ko_turns};
use crate::world::Pending;

/// The set-up of the kits `a` and `b`, `balls` a side, the default cover and mix, on the clock of 30 bars (the K.O. on
/// turn 13, so [`scale`] is `TEAM[balls - 1]`), with no handicap.
fn setup_of(a: &'static Kit, b: &'static Kit, balls: u8, seed: u64) -> Setup {
    Setup {
        names: [a.fighter.to_string(), b.fighter.to_string()],
        kits: [a, b],
        bar: BarSettings {
            balls,
            ..BarSettings::DEFAULT
        },
        clock: clock_of(30),
        handicap: [1.0, 1.0],
        dmg_scale: 1.0,
        seed,
    }
}

/// The set-up of the fighters `a` and `b`, by their roster keys.
fn setup(a: &str, b: &str, balls: u8, seed: u64) -> Setup {
    setup_of(kit(a).expect(a), kit(b).expect(b), balls, seed)
}

/// A kit whose normal attack flies straight and lands `landing` once, at `power`; its specials are Trumpet's.
fn test_kit(landing: Landing, power: f64) -> &'static Kit {
    let attack = Attack {
        name: "TEST",
        flight: Flight::Straight,
        landing,
        beats: &[(0, 1.0)],
        lobs: false,
    };
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    Box::leak(Box::new(Kit {
        fighter: "TEST",
        attack,
        power,
        ..*trumpet
    }))
}

/// Two of [`test_kit`]'s with `landing`, `balls` a side, whose numbers are the table's own: a plain hit takes 130, but for
/// its spread.
fn even(landing: Landing, balls: u8) -> Setup {
    let one = test_kit(landing, 1.0);
    let mut s = setup_of(one, one, balls, 1);
    s.dmg_scale = 1.0 / scale(&s.clock, balls);
    s
}

/// A match of `setup` about to start, side A's turn, with no cover, side A's first ball at (121, 321) and side B's at
/// (500, 321), on the same cell row, the rest where the seed put them, and no LV2 or LV3 left.
fn bare(setup: &Setup) -> Fight<'_> {
    let mut f = Fight::new(setup, true);
    f.next = (A, false);
    f.world.cover = CoverGrid::from_pieces(&[]);
    let first_b = f.sides[1].balls[0];
    (f.world.balls[0].x, f.world.balls[0].y) = (121.0, 321.0);
    (f.world.balls[first_b].x, f.world.balls[first_b].y) = (500.0, 321.0);
    for team in &mut f.sides {
        team.fired = [(None, CHARGES); 2];
    }
    f
}

/// Real matches to meet every rule in: each kit against the kit 17 places on in the table, at 1 to 4 a side in turn,
/// on two seeds each, with the full record.
static SAMPLE: LazyLock<Vec<Match>> = LazyLock::new(|| {
    let mut out = Vec::new();
    for (k, a) in KITS.iter().enumerate() {
        let b = &KITS[(k + 17) % KITS.len()];
        for (j, seed) in [k as u64, 1000 + k as u64].into_iter().enumerate() {
            let balls = ((k + j) % 4) as u8 + 1;
            out.push(run(&setup_of(a, b, balls, seed), true));
        }
    }
    out
});

/// The total HP of `side`'s balls in `hp`, in ball order.
fn total(m: &Match, hp: &[f64], side: Side) -> f64 {
    (m.balls.iter().zip(hp))
        .filter(|(b, _)| b.side == side)
        .map(|(_, &hp)| hp)
        .sum()
}

/// Every ball's HP before the shot of turn `k` (an index in `m.turns`): what an earlier turn left on balls has gone off.
fn hp_before_shot(m: &Match, k: usize) -> Vec<f64> {
    let mut hp: Vec<f64> = match k {
        0 => m.balls.iter().map(|b| b.hp0).collect(),
        _ => m.turns[k - 1].hp.clone(),
    };
    for h in m.turns[k].hits.iter().filter(|h| h.from_turn < m.turns[k].n) {
        hp[h.ball] -= h.damage;
    }
    hp
}

/// Whether `damage` is within the spread of `planned`.
fn spread_of(damage: f64, planned: f64) -> bool {
    ((1.0 - SPREAD) * planned..=(1.0 + SPREAD) * planned).contains(&damage)
}

/// A match is its set-up's alone: the same seed gives the same record, and over the seeds the coin falls both ways. A side's
/// 1000 HP is shared out evenly, the last ball taking the rest.
#[test]
fn same_seed_same_match() {
    let opener = |seed: u64| {
        let s = setup("TRUMPET", "TUBA", (seed % 4) as u8 + 1, seed);
        let m = run(&s, true);
        assert_eq!(run(&s, true), m, "seed {seed}");
        m.opener
    };
    let openers: Vec<Side> = (0..12).map(opener).collect();
    assert!(openers.contains(&A) && openers.contains(&B));
    assert_eq!(hp_split(1), [1000.0]);
    assert_eq!(hp_split(3), [333.0, 333.0, 334.0]);
}

/// The sides take turns, but the side that iced a ball shoots again at once, and at that turn's end the ice thaws. A
/// side's shooter is its next ball in order, past the popped ones.
#[test]
fn the_order_of_shots() {
    let mut stolen = 0;
    for m in SAMPLE.iter() {
        let (mut next, mut at) = (m.opener, [0, 0]);
        for (k, t) in m.turns.iter().enumerate() {
            assert_eq!(t.side, next, "seed {}, turn {}", m.seed, t.n);
            if let Some(ball) = t.ball {
                let hp = hp_before_shot(m, k);
                let own: Vec<usize> = (0..hp.len()).filter(|&i| m.balls[i].side == t.side).collect();
                let at = &mut at[t.side.index()];
                let place = (0..own.len())
                    .map(|step| (*at + step) % own.len())
                    .find(|&place| hp[own[place]] > 0.0)
                    .expect("a live ball");
                assert_eq!(ball, own[place], "seed {}, turn {}", m.seed, t.n);
                *at = (place + 1) % own.len();
            }
            let iced: Vec<usize> = (t.status.iter())
                .filter(|s| s.what == StatusKind::Frozen)
                .map(|s| s.ball)
                .collect();
            next = if iced.is_empty() { t.side.other() } else { t.side };
            // (a K.O. in the extra turn ends the match before the thaw)
            let Some(extra) = m.turns.get(k + 1).filter(|x| m.ko_turn != Some(x.n)) else {
                continue;
            };
            for ball in iced {
                stolen += 1;
                let thawed = Status {
                    t: extra.t_end,
                    ball,
                    what: StatusKind::Thawed,
                };
                assert!(
                    extra.status.contains(&thawed) || extra.hp[ball] == 0.0,
                    "seed {}",
                    m.seed
                );
            }
        }
    }
    assert!(stolen > 0);
}

/// Every blow of a shot lands on an eighth of its turn's hit bar, and so do its marks and the holes its blows tear; a hole
/// torn on the way opens as the shot flies through, from its turn's aim on. What an earlier turn left goes off at the
/// aim, its ring an eighth later. A match with music under it needs no other times.
#[test]
fn all_on_the_grid() {
    for m in SAMPLE.iter() {
        let c = m.clock;
        for t in &m.turns {
            let on_eighth = |x: f64| (0..8).any(|k| x == c.eighth(t.n, k));
            let ring = t.t_aim + c.bar / 8.0;
            let went_off = |x: f64| x == t.t_aim || x == ring;
            assert_eq!((t.t_aim, t.t_one, t.t_end), (c.t_aim(t.n), c.t_one(t.n), c.t_end(t.n)));
            for h in &t.hits {
                let right = match h.kind {
                    HitKind::GoesOff => h.t == t.t_aim && h.from_turn < t.n,
                    HitKind::Ring if h.from_turn < t.n => h.t == ring,
                    HitKind::ThrownBack => on_eighth(h.t) && Some(h.ball) == t.ball && Some(h.by) != t.ball,
                    _ => on_eighth(h.t) && h.from_turn == t.n && Some(h.by) == t.ball,
                };
                assert!(right, "seed {}, turn {}: {h:?}", m.seed, t.n);
            }
            let mut torn = t.bites.iter();
            assert!(torn.all(|b| if b.on_way {
                t.t_aim <= b.t && b.t < t.t_end
            } else {
                on_eighth(b.t)
            }));
            assert!(t.marks.iter().all(|k| on_eighth(k.t)));
            assert!(t.writes.iter().all(|w| w.t == t.t_one));
            assert!((t.status.iter()).all(|s| on_eighth(s.t) || went_off(s.t) || s.t == t.t_end));
        }
    }
}

/// The hit that leaves a side with no ball ends the match: it is the last of the last turn and gives the K.O. its time.
/// With no such hit every turn the clock holds is played.
#[test]
fn ko_ends_the_match() {
    let mut kos = 0;
    for m in SAMPLE.iter() {
        let last = m.turns.last().expect("a turn");
        let stands = |t: &Turn, side: Side| total(m, &t.hp, side) > 0.0;
        let played = &m.turns[..m.turns.len() - usize::from(m.winner.is_some())];
        assert!(played.iter().all(|t| stands(t, A) && stands(t, B)), "seed {}", m.seed);
        let Some(winner) = m.winner else {
            assert_eq!((m.ko_turn, m.t_ko), (None, None));
            assert_eq!(m.turns.len() as u32, m.clock.max_turns(), "seed {}", m.seed);
            continue;
        };
        kos += 1;
        assert!(stands(last, winner) && !stands(last, winner.other()), "seed {}", m.seed);
        let ko = last.hits.last().expect("the hit that ended it");
        assert!(ko.popped && m.balls[ko.ball].side != winner, "seed {}", m.seed);
        assert_eq!((m.ko_turn, m.t_ko), (Some(last.n), Some(ko.t)), "seed {}", m.seed);
    }
    assert!(kos > 0);
}

/// Nothing lands after the K.O.: a pierce pops the last enemy ball on the one, and the friend behind it is never hit.
#[test]
fn ko_stops_the_shot() {
    let s = even(Landing::Pierce, 2);
    let mut f = bare(&s);
    (f.world.balls[1].x, f.world.balls[1].y) = (570.0, 321.0);
    (f.world.balls[2].hp, f.world.balls[3].hp) = (60.0, 0.0);
    let plan = crate::shot::fire(&f.world, 0, &s.kits[0].attack, 1.0, 0, [500.0, 321.0]);
    assert!(plan.hits.iter().any(|h| h.ball == 1), "{:?}", plan.hits);
    assert!(f.turn(1));
    let t = &f.m.turns[0];
    let landed: Vec<_> = t.hits.iter().map(|h| (h.ball, h.damage, h.popped, h.t)).collect();
    assert_eq!(landed, [(2, 60.0, true, t.t_one)]);
    assert_eq!((f.m.winner, f.m.ko_turn, f.m.t_ko), (Some(A), Some(1), Some(t.t_one)));
}

/// A dome throws a blow back, and that can end the match for the side that shot: its last ball had 10 HP.
#[test]
fn a_blow_thrown_back_can_lose_the_match() {
    let s = even(Landing::Plain, 1);
    let mut f = bare(&s);
    f.world.balls[0].hp = 10.0;
    f.world.balls[1].shield = true;
    assert!(f.turn(1));
    let t = &f.m.turns[0];
    let back = t.hits.last().expect("the blow back");
    assert_eq!((back.kind, back.ball, back.by), (HitKind::ThrownBack, 0, 1));
    assert!(back.friendly && back.popped);
    assert_eq!((t.side, f.m.winner, f.m.t_ko), (A, Some(B), Some(back.t)));
}

/// Damage left on a ball goes off at the next turn's aim, whoever's turn it is, and an eighth later its ring reaches the team
/// mates near it, for half. Where it pops the last ball, the match ends there, before any shot.
#[test]
fn what_was_left_goes_off() {
    let left = |damage: f64| {
        vec![Pending {
            damage,
            by: 0,
            from_turn: 1,
        }]
    };
    let s = even(Landing::Plain, 3);
    let mut f = bare(&s);
    // one team mate 90 from the ball and one far from it
    (f.world.balls[4].x, f.world.balls[4].y) = (500.0, 231.0);
    (f.world.balls[5].x, f.world.balls[5].y) = (620.0, 60.0);
    f.world.balls[3].pending = left(100.0);
    f.next = (B, false);
    assert!(!f.turn(2));
    let t = &f.m.turns[0];
    let went_off: Vec<_> = (t.hits.iter())
        .filter(|h| h.from_turn == 1)
        .map(|h| (h.t, h.ball, h.by, h.damage, h.kind, h.friendly))
        .collect();
    let ring = t.t_aim + s.clock.bar / 8.0;
    let want = [
        (t.t_aim, 3, 0, 100.0, HitKind::GoesOff, false),
        (ring, 4, 0, 50.0, HitKind::Ring, false),
    ];
    assert_eq!(went_off, want);
    assert!(f.world.balls.iter().all(|b| b.pending.is_empty()));

    let s = even(Landing::Plain, 1);
    let mut f = bare(&s);
    f.world.balls[1].hp = 300.0;
    f.world.balls[1].pending = left(400.0);
    assert!(f.turn(2));
    let t = &f.m.turns[0];
    assert_eq!((&t.play, t.ball, &t.aim, t.hits.len()), (&Play::Over, None, &None, 1));
    assert_eq!((t.hits[0].damage, t.hits[0].full), (300.0, 400.0));
    assert_eq!((f.m.winner, f.m.ko_turn, f.m.t_ko), (Some(A), Some(2), Some(t.t_aim)));
    // the match ended before 0:08, and B's low special never came: it had no ball left
    assert!(f.finish().unlocks.is_empty());
}

/// A side's domes stand through its own turn and fold up at the end of the enemy's, but for one that took the shot and
/// broke.
#[test]
fn domes_fold_after_the_enemys_turn() {
    let s = even(Landing::Plain, 2);
    let mut f = bare(&s);
    (f.world.balls[0].shield, f.world.balls[1].shield) = (true, true);
    assert!(!f.turn(1));
    assert!(f.world.balls[0].shield && f.world.balls[1].shield && f.m.turns[0].status.is_empty());
    assert!(!f.turn(2));
    assert!(!f.world.balls[0].shield && !f.world.balls[1].shield);
    let t = &f.m.turns[1];
    let what: Vec<_> = t.status.iter().map(|s| (s.t, s.what)).collect();
    assert_eq!(
        what,
        [(t.t_one, StatusKind::ShieldBroken), (t.t_end, StatusKind::ShieldGone)]
    );
}

/// An LV2 is ready from the aim at 0:08 on and an LV3 from 0:24 on, each back on the side's second own turn after it was
/// fired, and neither a third time; the low special while the side has under 250 HP, once.
#[test]
fn when_specials_are_ready() {
    let s = setup("TRUMPET", "TUBA", 1, 1);
    let mut f = Fight::new(&s, true);
    let late = 30.0;
    assert_eq!(f.avail(A, 7.9), []);
    assert_eq!(f.avail(A, 8.0), [Level::Lv2]);
    assert_eq!(f.avail(A, 24.0), [Level::Lv2, Level::Lv3]);
    f.sides[0].turns = 6;
    f.sides[0].fired = [(Some(5), 1), (Some(4), 1)];
    assert_eq!(f.avail(A, late), [Level::Lv3]);
    f.sides[0].turns = 7;
    assert_eq!(f.avail(A, late), [Level::Lv2, Level::Lv3]);
    f.sides[0].fired = [(Some(1), CHARGES), (Some(1), CHARGES)];
    assert_eq!(f.avail(A, late), []);
    f.world.balls[0].hp = 250.0;
    assert_eq!(f.avail(A, 1.0), []);
    f.world.balls[0].hp = 249.0;
    assert_eq!(f.avail(A, 1.0), [Level::Low]);
    f.sides[0].low_fired = true;
    assert_eq!(f.avail(A, 1.0), []);

    // in play
    for m in SAMPLE.iter() {
        let levels = [Level::Lv2, Level::Lv3, Level::Low];
        for (side, level) in [A, B].into_iter().flat_map(|s| levels.map(|l| (s, l))) {
            let fired: Vec<(usize, &Turn)> = (m.turns.iter().filter(|t| t.side == side && t.ball.is_some()))
                .enumerate()
                .filter(|(_, t)| matches!(t.play, Play::Special { level: l, .. } if l == level))
                .collect();
            let most = if level == Level::Low { 1 } else { usize::from(CHARGES) };
            assert!(fired.len() <= most, "seed {}: {side:?} {level:?}", m.seed);
            assert!(fired.windows(2).all(|w| w[1].0 - w[0].0 >= 2), "seed {}", m.seed);
            let unlocked = |t: &Turn| (m.unlocks.iter()).any(|u| (u.side, u.level) == (side, level) && u.t <= t.t_one);
            assert!(
                fired.iter().all(|(_, t)| unlocked(t)),
                "seed {}: {side:?} {level:?}",
                m.seed
            );
        }
    }
}

/// The low special is announced at each fall under 250 HP while it is still to come: a side that a rewind healed hears it
/// again (ruling R57).
#[test]
fn the_low_special_is_announced_again() {
    let s = setup("TURNTABLES", "TUBA", 1, 1);
    let mut f = Fight::new(&s, true);
    f.low_unlock(A, 260.0, 240.0, 1.0);
    f.low_unlock(A, 240.0, 200.0, 2.0);
    f.low_unlock(A, 300.0, 100.0, 3.0);
    f.low_unlock(A, 300.0, 0.0, 4.0);
    f.sides[0].low_fired = true;
    f.low_unlock(A, 300.0, 100.0, 5.0);
    assert_eq!(f.m.unlocks.iter().map(|u| u.t).collect::<Vec<_>>(), [1.0, 3.0]);
}

/// A blow is the table's number times the kit's power, the side's handicap, the fight's damage scale, the clock's and team
/// size's [`scale`], how loud the match is, and 0.6 where its shooter was weakened, which spends the weakness.
#[test]
fn what_a_blow_is_made_of() {
    // the first blow of turn `n` on a clock of `bars`: the seed's draws are the same each time
    let blow = |[power, handicap, dmg_scale]: [f64; 3], bars: u32, n: u32, weakened: bool| {
        let plain = test_kit(Landing::Plain, power);
        let s = Setup {
            handicap: [handicap, 1.0],
            dmg_scale,
            clock: clock_of(bars),
            ..setup_of(plain, plain, 1, 1)
        };
        let mut f = bare(&s);
        f.world.balls[0].weakened = weakened;
        f.turn(n);
        assert!(!f.world.balls[0].weakened);
        let recovered = |s: &Status| s.what == StatusKind::Recovered;
        assert_eq!(f.m.turns[0].status.iter().any(recovered), weakened);
        f.m.turns[0].hits[0].damage
    };
    let ones = [1.0; 3];
    let one = blow(ones, 30, 1, false);
    assert!(spread_of(one, 130.0 * TEAM[0]), "{one}");
    for (got, want) in [
        (blow([1.2, 1.0, 1.0], 30, 1, false), 1.2),
        (blow([1.0, 1.5, 1.0], 30, 1, false), 1.5),
        (blow([1.0, 1.0, 0.8], 30, 1, false), 0.8),
        (blow(ones, 44, 1, false), 13.0 / 18.5),
        (blow(ones, 30, 1, true), WEAK),
        // at 0:36 and at 0:44
        (blow(ones, 30, 10, false), LOUD[1]),
        (blow(ones, 30, 12, false), LOUD[2]),
    ] {
        assert!((got / one - want).abs() < 1e-9, "{got} is not {want} of {one}");
    }
    assert_eq!(ko_turns(&clock_of(44)), [18, 19]);
    assert_eq!((scale(&clock_of(30), 0), scale(&clock_of(30), 9)), (TEAM[0], TEAM[3]));
}

/// Each blow draws its spread, within 15 % either way: 30 seeds' first blows are 30 numbers, some far to each side.
#[test]
fn blows_are_spread() {
    let first = |seed: u64| {
        let s = Setup {
            seed,
            ..even(Landing::Plain, 1)
        };
        let mut f = bare(&s);
        f.turn(1);
        f.m.turns[0].hits[0].damage / 130.0
    };
    let mut firsts: Vec<f64> = (1..=30).map(first).collect();
    firsts.sort_by(f64::total_cmp);
    firsts.dedup();
    assert_eq!(firsts.len(), 30);
    assert!(firsts[0] >= 1.0 - SPREAD && firsts[0] < 0.92, "{firsts:?}");
    assert!(firsts[29] <= 1.0 + SPREAD && firsts[29] > 1.08, "{firsts:?}");
}

/// A side's shots in a row on one ball make a chord: the second rings a beat after its blow by a quarter of it, the third by
/// half, which closes the chord, and the next shot begins a new one.
#[test]
fn three_in_a_row_close_the_chord() {
    let s = even(Landing::Plain, 1);
    let mut f = bare(&s);
    f.world.balls[1].hp = 5000.0;
    let mut heard = Vec::new();
    for n in [1, 3, 5, 7] {
        f.next = (A, false);
        assert!(!f.turn(n));
        let t = f.m.turns.last().expect("the turn");
        let rung = t
            .hits
            .get(1)
            .map(|h| (h.kind, h.t == s.clock.eighth(n, 2), h.damage / t.hits[0].damage));
        heard.push((rung, t.chord.map(|c| (c.ball, c.notes))));
    }
    let want = [
        (None, Some((1, 1))),
        (Some((HitKind::Chord(2), true, 0.25)), Some((1, 2))),
        (Some((HitKind::Chord(3), true, 0.5)), None),
        (None, Some((1, 1))),
    ];
    assert_eq!(heard, want);
}

/// What a special works on: the enemy's last special (a copy fires it back), its last shooter (ice stops it), and what each of
/// the side's balls lost in the enemy's turn just before.
#[test]
fn specials_see_the_enemys_last_turn() {
    let s = setup("EUPHONIUM", "TRUMPET", 2, 1);
    let mut f = Fight::new(&s, true);
    assert_eq!(f.ctx(A), SpecialCtx::default());
    let cannon = &kit("TRUMPET").expect("Trumpet's kit").specials[1];
    f.sides[1].last = Some(cannon);
    let hit = |ball: usize, damage: f64| Hit {
        ball,
        damage,
        ..Hit::default()
    };
    f.m.turns.push(Turn {
        ball: Some(3),
        hits: vec![hit(0, 95.0), hit(0, 30.0), hit(1, 12.5), hit(3, 20.0), hit(1, 0.0)],
        ..Turn::new(4, B, &s.clock)
    });
    let want = SpecialCtx {
        enemy_last: Some(cannon),
        lost_last_enemy_turn: vec![(0, 95.0), (0, 30.0), (1, 12.5)],
        enemy_shooter: Some(3),
    };
    assert_eq!(f.ctx(A), want);
    assert_eq!(f.ctx(B), SpecialCtx::default());
}

/// A shot flies through a hole of its side where a point of its way, up to its last contact, lies on a cell the side opened
/// on purpose.
#[test]
fn through_the_hole() {
    let trace = |contacts: &[(f64, u8)]| Trace {
        flight: Flight::Straight,
        path: flight::path(Flight::Straight, 0, [121.0, 321.0], [500.0, 321.0]),
        contacts: contacts.to_vec(),
        from: None,
    };
    let through = |on_purpose: bool, contacts: &[(f64, u8)], side: Side| {
        let mut cover = CoverGrid::from_pieces(&[head(300.0, 321.0, 0.15)]);
        let owner = Owner {
            side: A,
            turn: 1,
            on_purpose,
        };
        cover.bite(300.0, 321.0, 12.0, owner);
        through_hole(&cover, &[trace(contacts)], side)
    };
    assert!(through(true, &[(1.0, 0)], A));
    assert!(through(true, &[(0.3, 0), (0.9, 2)], A));
    // the enemy's, short of it, touching nothing, torn in passing
    assert!(!through(true, &[(1.0, 0)], B));
    assert!(!through(true, &[(0.3, 0)], A));
    assert!(!through(true, &[], A));
    assert!(!through(false, &[(1.0, 0)], A));
}

/// The search's record (`run(.., false)`) is the full record without what only the picture draws: its traces keep
/// their contacts but no path, and it has no bites, writes or marks; all a story reads is the same.
#[test]
fn search_record_tells_the_same_story() {
    for (k, a) in KITS.iter().enumerate().step_by(4) {
        let b = &KITS[(k + 5) % KITS.len()];
        let s = setup_of(a, b, (k % 4) as u8 + 1, k as u64);
        let mut full = run(&s, true);
        for t in &mut full.turns {
            for tr in &mut t.traces {
                tr.path.pts.clear();
                tr.path.back_from = None;
            }
            t.bites.clear();
            t.writes.clear();
            t.marks.clear();
        }
        assert_eq!(run(&s, false), full, "{} vs {}", a.fighter, b.fighter);
    }
}

/// What a turn says it did holds together, in every match of the sample: hits come in time order, each on a ball still in,
/// friendly where the ball is the shooting side's own; a ball's HP after the turn is what it had less its hits, plus what it
/// was given back; what the shot took from the ball it was aimed at is as the turn forecast it, unless the ball popped, a
/// dome took it or a pop's rest flew on to it; and no special is spent on nothing.
#[test]
fn turns_hold_together() {
    for m in SAMPLE.iter() {
        for (k, t) in m.turns.iter().enumerate() {
            let at = format!("{} vs {}, seed {}, turn {}", m.names[0], m.names[1], m.seed, t.n);
            assert!(t.hits.windows(2).all(|w| w[0].t <= w[1].t), "{at}");
            assert!(t.status.windows(2).all(|w| w[0].t <= w[1].t), "{at}");
            let mut hp = hp_before_shot(m, k);
            for h in t.hits.iter().filter(|h| h.from_turn == t.n) {
                assert!(
                    hp[h.ball] > 0.0 && (0.0..=hp[h.ball]).contains(&h.damage),
                    "{at}: {h:?}"
                );
                assert_eq!(h.friendly, m.balls[h.ball].side == t.side, "{at}: {h:?}");
                hp[h.ball] -= h.damage;
                assert_eq!(h.popped, hp[h.ball] <= 0.0 && !h.shielded, "{at}: {h:?}");
            }
            for s in &t.status {
                if let StatusKind::Healed(given) | StatusKind::Returned(given) = s.what {
                    hp[s.ball] += given;
                }
            }
            let same = hp.iter().zip(&t.hp).all(|(a, b)| (a - b).abs() < 1e-9);
            assert!(same, "{at}: {hp:?} {:?}", t.hp);
            if let (Some(aim), Some([least, most])) = (&t.aim, t.forecast) {
                let blows: Vec<&Hit> = (t.hits.iter())
                    .filter(|h| h.ball == aim.ball && h.from_turn == t.n)
                    .collect();
                let odd = |h: &&Hit| h.shielded || matches!(h.kind, HitKind::FlyOn(_) | HitKind::ThrownBack);
                let took: f64 = blows.iter().map(|h| h.damage).sum();
                if t.hp[aim.ball] > 0.0 && !blows.iter().any(|h| odd(&h)) {
                    assert!(
                        (least - 1e-9..=most + 1e-9).contains(&took),
                        "{at}: {took}, {least} to {most}"
                    );
                }
            }
            if let Play::Special { name, .. } = &t.play {
                assert!(!t.hits.is_empty() || !t.status.is_empty(), "{at}: {name} did nothing");
            }
        }
    }
}

/// The cover replayed from the record, turn by turn (each turn's bites, by its side, on purpose where it opened a way; then
/// its writes), tells which turns opened a way and which flew through a hole their side had opened on purpose before the
/// turn, and hit an enemy ball.
#[test]
fn record_replays_the_cover() {
    for m in SAMPLE.iter() {
        let mut cover = CoverGrid::from_pieces(&m.cover);
        for t in &m.turns {
            let at = format!("{} vs {}, seed {}, turn {}", m.names[0], m.names[1], m.seed, t.n);
            let hits_enemy = t.hits.iter().any(|h| h.from_turn == t.n && !h.friendly);
            assert_eq!(
                t.through_hole,
                hits_enemy && through_hole(&cover, &t.traces, t.side),
                "{at}"
            );
            let owner = Owner {
                side: t.side,
                turn: t.n,
                on_purpose: t.play == Play::Open,
            };
            let opened: u32 = t.bites.iter().map(|b| cover.bite(b.x, b.y, b.r, owner)).sum();
            assert_eq!(t.opened, t.play == Play::Open && opened > 0, "{at}");
            for w in &t.writes {
                cover.write(&w.piece, Some(t.side));
            }
        }
    }
}

/// Release builds play at least 300 matches a second on one core at 3 a side with the default cover, every kit in
/// turn. Timing depends on the machine (ruling R8): run on demand, `cargo test --release -p bf-barfight --
/// --ignored speed --nocapture`.
#[test]
#[ignore = "timing: run on demand in a release build on a quiet machine"]
fn speed() {
    let n = 490;
    let start = std::time::Instant::now();
    let mut turns = 0;
    for k in 0..n {
        let (a, b) = (&KITS[k % KITS.len()], &KITS[(k * 17 + 5) % KITS.len()]);
        turns += run(&setup_of(a, b, 3, k as u64), false).turns.len();
    }
    let rate = n as f64 / start.elapsed().as_secs_f64();
    println!("{rate:.0} matches a second, {turns} turns in {n} matches");
    assert!(rate >= 300.0, "{rate:.0} matches a second");
}
