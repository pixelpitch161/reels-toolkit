//! The match's tests: the rules on real matches (a sample of every kit at 1 to 4 a side) and on hand-made moments, a
//! rule each.

use std::sync::LazyLock;

use bf_core::fightfile::BarSettings;

use super::*;
use crate::Side::{A, B};
use crate::flight;
use crate::kit::{Attack, Flight, Form, KITS, Kit, Landing, Trick, kit};
use crate::page::{BALL_R, CoverPiece, Owner, PieceKind, cover_pieces, spots};
use crate::record::{Hit, Play, Status, Turn};
use crate::world::{Pending, StatusKind};

/// The set-up of the kits `a` and `b`, `balls` a side, the default cover and mix, at 118 bpm (30 bars: the K.O. on
/// turn 13, so `scale` is `TEAM[balls - 1]`, 1 at 3 a side), with no handicap.
fn setup_of(a: &'static Kit, b: &'static Kit, balls: u8, seed: u64) -> Setup {
    Setup {
        names: [a.fighter.to_string(), b.fighter.to_string()],
        kits: [a, b],
        bar: BarSettings {
            balls,
            ..BarSettings::DEFAULT
        },
        clock: Clock::of_tempo(118.0),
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
        hits: 1,
    };
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    Box::leak(Box::new(Kit {
        fighter: "TEST",
        attack,
        power,
        ..*trumpet
    }))
}

/// A match of `setup` about to start, side A opening, with no cover and side A's first ball at (121, 321) and side
/// B's at (500, 321), on the same cell row, the rest where the seed put them.
fn bare(setup: &Setup) -> Fight<'_> {
    let mut f = Fight::new(setup, true);
    f.m.opener = A;
    f.world.cover = CoverGrid::from_pieces(&[]);
    let first_b = f.sides[1].balls[0];
    (f.world.balls[0].x, f.world.balls[0].y) = (121.0, 321.0);
    (f.world.balls[first_b].x, f.world.balls[first_b].y) = (500.0, 321.0);
    f
}

/// A turn that did nothing yet, for a record made by hand.
fn blank(n: u32, side: Side) -> Turn {
    Turn {
        n,
        side,
        ball: None,
        t_aim: 0.0,
        t_one: 0.0,
        t_end: 0.0,
        play: Play::Lost,
        aim: None,
        traces: Vec::new(),
        hits: Vec::new(),
        bites: Vec::new(),
        writes: Vec::new(),
        marks: Vec::new(),
        status: Vec::new(),
        hp: Vec::new(),
        opened: false,
        through_hole: false,
    }
}

/// A note head of size `s` on (`x`, `y`).
fn head(x: f64, y: f64, s: f64) -> CoverPiece {
    CoverPiece {
        kind: PieceKind::NoteHead,
        x,
        y,
        s,
        rot: 0.0,
    }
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

/// The kits of a match's two sides.
fn kits_of(m: &Match) -> [&'static Kit; 2] {
    [&m.names[0], &m.names[1]].map(|n| kit(n).expect("a kit"))
}

/// The total HP of `side`'s balls in `hp`, in ball order.
fn total(m: &Match, hp: &[f64], side: Side) -> f64 {
    (m.balls.iter().zip(hp))
        .filter(|(b, _)| b.side == side)
        .map(|(_, &hp)| hp)
        .sum()
}

/// Every ball's HP before turn `k` (an index in `m.turns`): its starting HP before the first.
fn hp_before(m: &Match, k: usize) -> Vec<f64> {
    if k == 0 {
        m.balls.iter().map(|b| b.hp0).collect()
    } else {
        m.turns[k - 1].hp.clone()
    }
}

/// The special the side of turn `k` fired as in it: for a copy, the enemy's last special before it.
fn fired_in(m: &Match, k: usize) -> Option<&'static crate::kit::Special> {
    let t = &m.turns[k];
    let Play::Special { level, .. } = t.play else {
        return None;
    };
    let kits = kits_of(m);
    let sp = kits[t.side.index()].specials.iter().find(|s| s.level == level)?;
    if sp.trick != Some(Trick::Copy) {
        return Some(sp);
    }
    let enemy = t.side.other();
    m.turns[..k].iter().rev().find_map(|e| match e.play {
        Play::Special { level, .. } if e.side == enemy => {
            kits[enemy.index()].specials.iter().find(|s| s.level == level)
        }
        _ => None,
    })
}

/// Same set-up, same seed: the same match, to the bit (the same JSON, which reads back as the same match), its page
/// drawn first from the seed (the balls' spots, then the cover); another seed plays another match.
#[test]
fn same_seed_same_match() {
    for balls in 1..=4 {
        for seed in [1, 2, 1 << 40] {
            let s = setup("TRUMPET", "TUBA", balls, seed);
            let m = run(&s, true);
            let json = serde_json::to_string(&m).expect("a match is JSON");
            let again = serde_json::to_string(&run(&s, true)).expect("a match is JSON");
            assert_eq!(again, json, "{balls} a side, seed {seed}");
            let back: Match = serde_json::from_str(&json).expect("the match reads back");
            assert_eq!(back, m, "{balls} a side, seed {seed}");
            let mut rng = Generator::new(seed);
            let placed = spots(balls, &mut rng);
            let want: Vec<_> = (placed.iter()).map(|p| (p.side, p.idx, p.x, p.y)).collect();
            let got: Vec<_> = m.balls.iter().map(|b| (b.side, b.idx, b.x, b.y)).collect();
            assert_eq!(got, want, "{balls} a side, seed {seed}");
            assert_eq!(
                m.cover,
                cover_pieces(0.5, 0.5, &placed, &mut rng),
                "{balls} a side, seed {seed}"
            );
            assert_eq!(
                (m.seed, &m.names, m.clock, m.settings),
                (seed, &s.names, s.clock, s.bar)
            );
        }
    }
    let one = run(&setup("TRUMPET", "TUBA", 3, 1), true);
    let two = run(&setup("TRUMPET", "TUBA", 3, 2), true);
    assert_ne!(one.turns, two.turns);
}

/// The coin toss is the seed's draw after the page's: side A opens where it is below 0.5. Over seeds 1 to 400 each
/// side opens 40 to 60 percent of the matches, and turn 1 is the opener's.
#[test]
fn coin_toss_both_ways() {
    let mut a_opens = 0;
    for seed in 1..=400 {
        let m = run(&setup("TRUMPET", "TUBA", 3, seed), false);
        let mut rng = Generator::new(seed);
        let placed = spots(3, &mut rng);
        cover_pieces(0.5, 0.5, &placed, &mut rng);
        let want = if rng.random() < 0.5 { A } else { B };
        assert_eq!(m.opener, want, "seed {seed}");
        assert_eq!(m.turns[0].side, m.opener, "seed {seed}");
        a_opens += usize::from(m.opener == A);
    }
    assert!((160..=240).contains(&a_opens), "A opens {a_opens} of 400");
}

/// One a side: the sides take turns from the opener, each with its one ball, A1 B1 A1 or B1 A1 B1; both openers come
/// up over the seeds.
#[test]
fn duel_order() {
    let mut openers = [0; 2];
    for seed in 1..=20 {
        let m = run(&setup("TRUMPET", "TUBA", 1, seed), false);
        for (k, t) in m.turns.iter().enumerate() {
            let side = if k % 2 == 0 { m.opener } else { m.opener.other() };
            assert_eq!((t.n as usize, t.side), (k + 1, side), "seed {seed}");
            let want = match t.play {
                Play::Lost | Play::Over => None,
                _ => Some(side.index()),
            };
            assert_eq!(t.ball, want, "seed {seed}, turn {}", t.n);
        }
        openers[m.opener.index()] += 1;
    }
    assert!(openers[0] > 0 && openers[1] > 0, "{openers:?}");
}

/// Checks the turn order of `m` against the rule, replayed from the record: each side looks for its shooter from
/// where its order stands, in index order, skipping popped balls and frozen ones, which thaw at the turn's aim; where
/// all its live balls are frozen it loses the turn. Returns how many popped balls were skipped.
fn check_order(m: &Match) -> usize {
    let n = m.balls.len() / 2;
    let (mut at, mut popped, mut frozen) = ([0; 2], vec![false; 2 * n], vec![false; 2 * n]);
    let mut skipped = 0;
    for t in &m.turns {
        // the damage left on balls goes off first
        for h in t.hits.iter().filter(|h| h.t == t.t_aim) {
            popped[h.ball] |= h.popped;
        }
        let s = t.side.index();
        let (mut shooter, mut thawed) = (None, Vec::new());
        for step in 0..n {
            let place = (at[s] + step) % n;
            let ball = s * n + place;
            if popped[ball] {
                skipped += 1;
                continue;
            }
            if frozen[ball] {
                frozen[ball] = false;
                thawed.push(ball);
                continue;
            }
            shooter = Some(ball);
            at[s] = (place + 1) % n;
            break;
        }
        if t.play == Play::Over {
            assert_eq!(t.ball, None, "seed {}, turn {}", m.seed, t.n);
            break;
        }
        assert_eq!(t.ball, shooter, "seed {}, turn {}", m.seed, t.n);
        let thaws: Vec<usize> = (t.status.iter())
            .filter(|st| st.what == StatusKind::Thawed)
            .inspect(|st| assert_eq!(st.t, t.t_aim))
            .map(|st| st.ball)
            .collect();
        assert_eq!(thaws, thawed, "seed {}, turn {}", m.seed, t.n);
        assert_eq!(t.play == Play::Lost, shooter.is_none(), "seed {}, turn {}", m.seed, t.n);
        for h in &t.hits {
            popped[h.ball] |= h.popped;
        }
        for st in &t.status {
            if st.what == StatusKind::Frozen {
                frozen[st.ball] = true;
            }
        }
    }
    skipped
}

/// Four a side: each side goes round its balls in order (A1 B1 A2 B2 A3 B3 A4 B4 from the opener, then A1 again where
/// nothing pops or freezes), skipping popped balls and, once, frozen ones, which thaw. By hand: a side whose second
/// ball has popped and whose third is frozen shoots its first, then its fourth (the third thaws), then its first
/// again, then its third; its next shooter, as the world stands, passes over frozen and popped balls. In real matches
/// of two sides that freeze, the order holds every turn, popped balls skipped.
#[test]
fn four_a_side_order() {
    let s = setup("CLARINET", "OCTOBASS", 4, 1);
    let mut f = Fight::new(&s, true);
    assert_eq!(f.sides[1].balls, [4, 5, 6, 7]);
    let team = &mut f.sides[0];
    assert_eq!(team.balls, [0, 1, 2, 3]);
    f.world.balls[1].hp = 0.0;
    f.world.balls[2].frozen = true;
    let order: Vec<_> = (0..4).map(|_| team.take(&mut f.world)).collect();
    assert_eq!(
        order,
        [
            (Some(0), vec![]),
            (Some(3), vec![2]),
            (Some(0), vec![]),
            (Some(2), vec![])
        ]
    );
    // the next shooter by the same rule, as the world stands: frozen and popped balls are passed over
    f.world.balls[3].frozen = true;
    assert_eq!(f.sides[0].peek(&f.world), Some(0));
    f.world.balls[0].frozen = true;
    assert_eq!(f.sides[0].peek(&f.world), Some(2));

    // shots that hardly hurt, so that nothing pops or freezes: each side round its four, then its first again
    let soft = test_kit(Landing::Plain, 0.01);
    for seed in 1..=4 {
        let m = run(&setup_of(soft, soft, 4, seed), false);
        let order: Vec<_> = m.turns.iter().take(9).map(|t| t.ball).collect();
        let first = |side: Side| if side == A { 0 } else { 4 };
        let (o, e) = (first(m.opener), first(m.opener.other()));
        let want = [o, e, o + 1, e + 1, o + 2, e + 2, o + 3, e + 3, o].map(Some);
        assert_eq!(order, want, "seed {seed}");
    }
    let mut skipped = 0;
    for seed in 1..=30 {
        skipped += check_order(&run(&setup("CLARINET", "OCTOBASS", 4, seed), false));
    }
    assert!(skipped > 0);
}

/// Each side's 1000 HP is split over its balls: 1000; 500 and 500; 333, 333 and 334 (the last takes the rest); 250
/// each. Side A's balls come first, each side's in order.
#[test]
fn hp_split() {
    let want: [&[f64]; 4] = [&[1000.0], &[500.0, 500.0], &[333.0, 333.0, 334.0], &[250.0; 4]];
    for (balls, want) in (1..=4).zip(want) {
        let m = run(&setup("TRUMPET", "TUBA", balls, 3), false);
        assert_eq!(m.balls.len(), 2 * usize::from(balls));
        for (k, side) in [A, B].into_iter().enumerate() {
            let own = &m.balls[k * usize::from(balls)..(k + 1) * usize::from(balls)];
            assert!(own.iter().all(|b| b.side == side), "{balls} a side");
            let idx: Vec<u8> = own.iter().map(|b| b.idx).collect();
            assert_eq!(idx, (0..balls).collect::<Vec<_>>(), "{balls} a side");
            let hp: Vec<f64> = own.iter().map(|b| b.hp0).collect();
            assert_eq!(hp, want, "{balls} a side");
        }
    }
}

/// Every hit lands on an eighth of its turn's hit bar, or at its turn's aim where damage left in an earlier turn goes
/// off; so do the shot's bites, marks, writes and what happens to balls. A shot's hits are its turn's and its
/// shooter's.
#[test]
fn hits_on_the_grid() {
    for m in SAMPLE.iter() {
        let c = m.clock;
        for t in &m.turns {
            let eighth = |x: f64| (0..8).any(|k| x == c.eighth(t.n, k));
            assert_eq!((t.t_aim, t.t_one, t.t_end), (c.t_aim(t.n), c.t_one(t.n), c.t_end(t.n)));
            for h in &t.hits {
                if h.t == t.t_aim {
                    assert!(h.from_turn < t.n, "seed {}, turn {}", m.seed, t.n);
                } else {
                    assert!(eighth(h.t), "seed {}, turn {}: {}", m.seed, t.n, h.t);
                    assert_eq!((h.from_turn, Some(h.by)), (t.n, t.ball), "seed {}", m.seed);
                }
            }
            assert!(t.bites.iter().all(|b| eighth(b.t)), "seed {}, turn {}", m.seed, t.n);
            assert!(t.marks.iter().all(|k| eighth(k.t)), "seed {}, turn {}", m.seed, t.n);
            assert!(t.writes.iter().all(|w| w.t == t.t_one), "seed {}, turn {}", m.seed, t.n);
            assert!(
                t.status.iter().all(|st| st.t == t.t_aim || eighth(st.t)),
                "seed {}, turn {}",
                m.seed,
                t.n
            );
        }
    }
}

/// A K.O. ends the match: the K.O.'s turn is the last, its loser has no ball left after it and its winner has, and
/// the K.O. is the time of the hit in it that popped the loser's last ball, after which nothing of that turn hits. A
/// match with no K.O. plays every turn the clock holds and ends with balls on both sides; no turn before the last
/// leaves a side with none.
#[test]
fn ko_ends_match() {
    let mut kos = 0;
    for m in SAMPLE.iter() {
        let last = m.turns.last().expect("a turn");
        let live = |hp: &[f64], side: Side| m.balls.iter().zip(hp).any(|(b, &hp)| b.side == side && hp > 0.0);
        for t in &m.turns[..m.turns.len() - 1] {
            assert!(live(&t.hp, A) && live(&t.hp, B), "seed {}, turn {}", m.seed, t.n);
        }
        let Some(winner) = m.winner else {
            assert_eq!((m.ko_turn, m.t_ko), (None, None));
            assert_eq!(m.turns.len() as u32, m.clock.max_turns(), "seed {}", m.seed);
            assert!(live(&last.hp, A) && live(&last.hp, B));
            continue;
        };
        kos += 1;
        assert_eq!(
            (m.ko_turn, m.turns.len()),
            (Some(last.n), last.n as usize),
            "seed {}",
            m.seed
        );
        assert!(
            live(&last.hp, winner) && !live(&last.hp, winner.other()),
            "seed {}",
            m.seed
        );
        let t_ko = m.t_ko.expect("the K.O.'s time");
        let pop = (last.hits.iter())
            .rfind(|h| h.popped && m.balls[h.ball].side != winner)
            .expect("the hit that popped the last ball");
        assert_eq!(pop.t, t_ko, "seed {}", m.seed);
        assert!(last.hits.iter().all(|h| h.t <= t_ko), "seed {}", m.seed);
    }
    assert!(kos > 0);
}

/// A K.O. stops the shot: its hits after the K.O.'s eighth do not land. A pierce pops the last enemy ball (100 HP) on
/// the one and would go on into a friend behind it (worth it to the brain: the enemy loses more than the friend); the
/// friend is never hit, and side A wins on turn 1 at its one.
#[test]
fn ko_stops_the_shot() {
    let s = setup_of(test_kit(Landing::Pierce, 1.0), test_kit(Landing::Plain, 1.0), 2, 1);
    let mut f = bare(&s);
    (f.world.balls[1].x, f.world.balls[1].y) = (570.0, 321.0);
    f.world.balls[2].hp = 100.0;
    f.world.balls[3].hp = 0.0;
    // the shot as the brain plans it hits the friend on a later eighth
    let plan = crate::shot::fire(&f.world, 0, &s.kits[0].attack, 1.0, 0, [500.0, 321.0]);
    let hit: Vec<_> = plan.hits.iter().map(|h| (h.ball, h.slot)).collect();
    assert!(
        hit.len() == 2 && hit[0] == (2, 0) && hit[1].0 == 1 && hit[1].1 > 0,
        "{hit:?}"
    );
    assert!(f.turn(1));
    let t = &f.m.turns[0];
    let landed: Vec<_> = t.hits.iter().map(|h| (h.ball, h.damage, h.popped, h.t)).collect();
    assert_eq!(landed, [(2, 100.0, true, t.t_one)]);
    assert_eq!(t.hp, [500.0, 500.0, 0.0, 0.0]);
    assert_eq!((f.m.winner, f.m.ko_turn, f.m.t_ko), (Some(A), Some(1), Some(t.t_one)));
}

/// The hits of a shot say what they did: a blast on two enemy balls side by side breaks the dome over one (no damage,
/// and its dome's break at the hit's time) and pops the other, which had 20 HP.
#[test]
fn shot_hits_say_what_they_did() {
    let s = setup_of(
        test_kit(Landing::Area { r: 64.0 }, 1.0),
        test_kit(Landing::Plain, 1.0),
        2,
        1,
    );
    let mut f = bare(&s);
    f.world.balls[2].shield = true;
    (f.world.balls[3].x, f.world.balls[3].y) = (500.0, 371.0);
    f.world.balls[3].hp = 20.0;
    assert!(!f.turn(1));
    let t = &f.m.turns[0];
    let landed: Vec<_> = (t.hits.iter())
        .map(|h| (h.ball, h.damage, h.shielded, h.popped, h.friendly))
        .collect();
    assert!(landed.contains(&(2, 0.0, true, false, false)), "{landed:?}");
    assert!(landed.contains(&(3, 20.0, false, true, false)), "{landed:?}");
    assert_eq!(landed.len(), 2, "{landed:?}");
    let broke = t.hits.iter().find(|h| h.ball == 2).map(|h| h.t);
    assert_eq!(
        t.status,
        [Status {
            t: broke.expect("the dome's hit"),
            ball: 2,
            what: StatusKind::ShieldBroken
        }]
    );
    assert!(!f.world.balls[2].shield && !f.world.balls[3].alive());
}

/// A frozen ball is skipped once and thaws. Where it is its side's last live ball, the side loses the turn: no ball
/// shoots and nothing is aimed at, and it thaws at the turn's aim; the side's next turn it shoots. Where a teammate is
/// live, the teammate shoots instead, and the frozen ball thaws.
#[test]
fn frozen_last_ball_loses_turn() {
    let s = setup("TRUMPET", "TUBA", 1, 1);
    let mut f = bare(&s);
    f.world.balls[0].frozen = true;
    assert!(!f.turn(1));
    let t = &f.m.turns[0];
    assert_eq!((t.side, t.ball, &t.play, &t.aim), (A, None, &Play::Lost, &None));
    let thawed = Status {
        t: t.t_aim,
        ball: 0,
        what: StatusKind::Thawed,
    };
    assert_eq!(t.status, [thawed]);
    assert!(t.hits.is_empty() && t.traces.is_empty() && !f.world.balls[0].frozen);
    assert_eq!(t.hp, [1000.0, 1000.0]);
    f.turn(2);
    f.turn(3);
    assert_eq!(f.m.turns[2].ball, Some(0));

    // two a side: B's first ball frozen and its second popped, then its second live
    let s = setup("TRUMPET", "TUBA", 2, 1);
    let mut f = bare(&s);
    f.world.balls[2].frozen = true;
    f.world.balls[3].hp = 0.0;
    f.m.opener = B;
    f.turn(1);
    assert_eq!((f.m.turns[0].ball, &f.m.turns[0].play), (None, &Play::Lost));
    let mut f = bare(&s);
    f.world.balls[2].frozen = true;
    f.m.opener = B;
    f.turn(1);
    let t = &f.m.turns[0];
    assert_eq!(
        (t.ball, t.status.first().map(|st| (st.ball, st.what))),
        (Some(3), Some((2, StatusKind::Thawed)))
    );
    // B's order goes on from its second ball: its first shoots next
    assert_eq!(f.sides[1].peek(&f.world), Some(2));
}

/// The low special is ready once its side's total is under 250 at the turn's aim, and fires once a match. By hand:
/// ready at 249, not at 250, and not once fired. In the sample, a side fires it at most once, under 250 and after
/// its unlock, and some sides fire it.
#[test]
fn low_fires_once() {
    let s = setup("TRUMPET", "TUBA", 2, 1);
    let mut f = Fight::new(&s, true);
    f.world.balls[0].hp = 149.0;
    f.world.balls[1].hp = 100.0;
    assert_eq!(f.avail(A, 1.0), [Level::Low]);
    f.world.balls[0].hp = 150.0;
    assert_eq!(f.avail(A, 1.0), []);
    f.world.balls[0].hp = 0.0;
    assert_eq!(f.avail(A, 1.0), [Level::Low]);
    f.sides[0].low_fired = true;
    assert_eq!(f.avail(A, 1.0), []);
    assert_eq!(f.avail(B, 1.0), []);

    let mut fired = 0;
    for m in SAMPLE.iter() {
        for side in [A, B] {
            let lows: Vec<usize> = (0..m.turns.len())
                .filter(|&k| m.turns[k].side == side)
                .filter(|&k| matches!(m.turns[k].play, Play::Special { level: Level::Low, .. }))
                .collect();
            assert!(lows.len() <= 1, "seed {}: {lows:?}", m.seed);
            for k in lows {
                fired += 1;
                let t = &m.turns[k];
                // the side's total at the aim: after the turn before, less what went off at the aim
                let mut hp = hp_before(m, k);
                for h in t.hits.iter().filter(|h| h.t == t.t_aim) {
                    hp[h.ball] -= h.damage;
                }
                assert!(total(m, &hp, side) < 250.0, "seed {}, turn {}", m.seed, t.n);
                let unlocked = |u: &crate::record::Unlock| u.side == side && u.level == Level::Low && u.t <= t.t_aim;
                assert!(m.unlocks.iter().any(unlocked), "seed {}, turn {}", m.seed, t.n);
            }
        }
    }
    assert!(fired > 0);
}

/// After a side fires its LV2 or LV3 on its own turn j, that special is back on its own turn j + 2, a lost turn
/// counting as one of its own. By hand, through what is available; in the sample, no side fires the same LV2 or LV3
/// on two own turns running, and some fire one again two own turns on.
#[test]
fn recharge_two_own_turns() {
    let s = setup("TRUMPET", "TUBA", 1, 1);
    let mut f = Fight::new(&s, true);
    let late = 30.0;
    f.sides[0].turns = 5;
    assert_eq!(f.avail(A, late), [Level::Lv2, Level::Lv3]);
    f.sides[0].fired = [Some(5), Some(4)];
    assert_eq!(f.avail(A, late), []);
    f.sides[0].turns = 6;
    assert_eq!(f.avail(A, late), [Level::Lv3]);
    f.sides[0].turns = 7;
    assert_eq!(f.avail(A, late), [Level::Lv2, Level::Lv3]);
    assert_eq!(f.avail(B, late), [Level::Lv2, Level::Lv3]);
    // a lost turn is one of the side's own turns
    let mut f = bare(&s);
    f.world.balls[0].frozen = true;
    f.turn(1);
    assert_eq!((&f.m.turns[0].play, f.sides[0].turns), (&Play::Lost, 1));

    let mut again = 0;
    for m in SAMPLE.iter() {
        for side in [A, B] {
            let own: Vec<&Turn> = m.turns.iter().filter(|t| t.side == side).collect();
            for (j, t) in own.iter().enumerate() {
                let Play::Special { level, .. } = t.play else {
                    continue;
                };
                if level == Level::Low {
                    continue;
                }
                let fires = |t: &&Turn| matches!(t.play, Play::Special { level: l, .. } if l == level);
                assert!(!own.get(j + 1).is_some_and(fires), "seed {}, turn {}", m.seed, t.n);
                again += usize::from(own.get(j + 2).is_some_and(fires));
            }
        }
    }
    assert!(again > 0);
}

/// Specials are ready on the clock: LV2 at 0:12 and LV3 at 0:24 for both sides while the match is on; the low special
/// at each hit that took its side's total under 250, while it has not fired it and has a ball left. No turn aiming
/// before 0:12 fires an LV2, nor before 0:24 an LV3. By hand, LV2 and LV3 are available from those aims on.
///
/// The low special re-arms (ruling R57): TURNTABLES' REWIND heals its side back over 250 before it fires BASS DROP,
/// and the side's next fall under 250 unlocks it again. The replay starts each turn from the HP the record has before
/// it, what a rewind gave back included, so it agrees.
#[test]
fn unlock_times() {
    let s = setup("TRUMPET", "TUBA", 1, 1);
    let f = Fight::new(&s, true);
    let clock = s.clock;
    for n in 1..=clock.max_turns() {
        let t_aim = clock.t_aim(n);
        let avail = f.avail(A, t_aim);
        assert_eq!(avail.contains(&Level::Lv2), t_aim >= 12.0, "turn {n}");
        assert_eq!(avail.contains(&Level::Lv3), t_aim >= 24.0, "turn {n}");
    }

    // TURNTABLES' side unlocks its low special twice, a REWIND taking it back over 250 between the two
    let rewinds = [("TUBA", 16), ("TRUMPET", 15)].map(|(b, seed)| run(&setup("TURNTABLES", b, 3, seed), true));
    for m in &rewinds {
        let lows: Vec<f64> = (m.unlocks.iter())
            .filter(|u| u.side == A && u.level == Level::Low)
            .map(|u| u.t)
            .collect();
        assert_eq!(lows.len(), 2, "seed {}: {lows:?}", m.seed);
        let rewind = |t: &Turn| matches!(&t.play, Play::Special { name, .. } if name == "REWIND");
        let k = (m.turns.iter())
            .position(|t| t.side == A && rewind(t) && lows[0] < t.t_aim && t.t_aim < lows[1])
            .unwrap_or_else(|| panic!("seed {}: no REWIND between the unlocks", m.seed));
        let healed = |t: &Turn| (t.status.iter()).any(|s| matches!(s.what, StatusKind::Healed(_)));
        assert!(healed(&m.turns[k]), "seed {}", m.seed);
        let (was, now) = (total(m, &hp_before(m, k), A), total(m, &m.turns[k].hp, A));
        assert!(was < 250.0 && now >= 250.0, "seed {}: {was} to {now}", m.seed);
    }

    for m in SAMPLE.iter().chain(&rewinds) {
        let end = m.t_ko.unwrap_or(f64::INFINITY);
        let mut want = Vec::new();
        // the lows, replayed from the hits
        let mut low_fired = [false; 2];
        for (k, t) in m.turns.iter().enumerate() {
            let mut hp = hp_before(m, k);
            let shooting = |h: &&Hit| h.t != t.t_aim;
            for h in t
                .hits
                .iter()
                .filter(|h| h.t == t.t_aim)
                .chain(t.hits.iter().filter(shooting))
            {
                if shooting(&h) && matches!(t.play, Play::Special { level: Level::Low, .. }) {
                    low_fired[t.side.index()] = true;
                }
                let side = m.balls[h.ball].side;
                let was = total(m, &hp, side);
                hp[h.ball] -= h.damage;
                let now = total(m, &hp, side);
                if was >= 250.0 && now < 250.0 && now > 0.0 && !low_fired[side.index()] {
                    want.push((h.t, side, Level::Low));
                }
            }
            if matches!(t.play, Play::Special { level: Level::Low, .. }) {
                low_fired[t.side.index()] = true;
            }
            if let Play::Special { level, .. } = t.play {
                let at = [(Level::Lv2, 12.0), (Level::Lv3, 24.0)]
                    .iter()
                    .find(|u| u.0 == level)
                    .map(|u| u.1);
                assert!(at.is_none_or(|at| t.t_aim >= at), "seed {}, turn {}", m.seed, t.n);
            }
        }
        for (at, level) in [(12.0, Level::Lv2), (24.0, Level::Lv3)] {
            if at < end {
                want.extend([(at, A, level), (at, B, level)]);
            }
        }
        let key = |u: &(f64, Side, Level)| (u.0.to_bits(), u.1.index(), u.2 as u8);
        want.sort_by_key(key);
        let mut got: Vec<_> = m.unlocks.iter().map(|u| (u.t, u.side, u.level)).collect();
        assert!(m.unlocks.windows(2).all(|w| w[0].t <= w[1].t), "seed {}", m.seed);
        got.sort_by_key(key);
        assert_eq!(got, want, "seed {}", m.seed);
    }
}

/// Damage left on a ball goes off at the next turn's aim, whichever side's turn it is, each as a hit of the turn it
/// was left in by the ball that left it, landed as any hit: on a friend it is friendly fire, a dome takes it and
/// breaks, it takes at most what the ball has, and a ball at 0 pops. Then the turn's shooter shoots.
#[test]
fn pending_goes_off_at_the_aim() {
    let s = setup("TRUMPET", "TRUMPET", 2, 1);
    let mut f = bare(&s);
    let pending = |damage, by| Pending {
        damage,
        by,
        from_turn: 1,
    };
    f.world.balls[0].pending = vec![pending(30.0, 1)];
    f.world.balls[2].pending = vec![pending(95.0, 1), pending(40.0, 0)];
    f.world.balls[3].shield = true;
    f.world.balls[3].pending = vec![pending(95.0, 1)];
    assert!(!f.turn(2));
    let t = &f.m.turns[0];
    let at = |b: usize| (f.world.balls[b].x, f.world.balls[b].y);
    let hit = |ball: usize, by: usize, damage: f64, friendly: bool, shielded: bool| Hit {
        t: t.t_aim,
        ball,
        by,
        from_turn: 1,
        damage,
        friendly,
        popped: false,
        shielded,
        x: at(ball).0,
        y: at(ball).1,
    };
    let want = [
        hit(0, 1, 30.0, true, false),
        hit(2, 1, 95.0, false, false),
        hit(2, 0, 40.0, false, false),
        hit(3, 1, 0.0, false, true),
    ];
    assert_eq!(t.hits[..4], want);
    assert!(t.hits[4..].iter().all(|h| h.t > t.t_aim && Some(h.by) == t.ball));
    assert_eq!((t.side, t.ball.map(|b| f.world.balls[b].side)), (B, Some(B)));
    let broke = Status {
        t: t.t_aim,
        ball: 3,
        what: StatusKind::ShieldBroken,
    };
    assert_eq!(t.status.first(), Some(&broke));
    assert!(f.world.balls.iter().all(|b| b.pending.is_empty()));
    assert_eq!(f.world.balls[2].hp, 500.0 - 135.0);

    // at most what the ball has, and it pops: here B's last ball, which ends the match at the aim
    let s = setup("TRUMPET", "TRUMPET", 1, 1);
    let mut f = bare(&s);
    f.world.balls[1].hp = 300.0;
    f.world.balls[1].pending = vec![Pending {
        damage: 400.0,
        by: 0,
        from_turn: 1,
    }];
    assert!(f.turn(2));
    let t = &f.m.turns[0];
    assert_eq!((t.side, t.ball, &t.play, &t.aim), (B, None, &Play::Over, &None));
    let ko = Hit {
        t: t.t_aim,
        ball: 1,
        by: 0,
        from_turn: 1,
        damage: 300.0,
        friendly: false,
        popped: true,
        shielded: false,
        x: 500.0,
        y: 321.0,
    };
    assert_eq!(t.hits, [ko]);
    assert_eq!(t.hp, [1000.0, 0.0]);
    assert_eq!((f.m.winner, f.m.ko_turn, f.m.t_ko), (Some(A), Some(2), Some(t.t_aim)));
    // the match ended before 0:12, and B's low special never came: it had no ball left
    assert!(f.finish().unlocks.is_empty());
}

/// What a shot does to a ball besides damage comes with its hit on that ball: a weakening wave (a special that picks
/// its own balls, so nothing is aimed at) hits the enemy ball nearest the page's middle on the one and the other an
/// eighth later, and each is weakened as its hit lands. The waver's power is 1, whatever Trumpet's tuned power: its
/// wave takes 390 x `TEAM[1]` off each 500 HP ball, popping neither.
#[test]
fn statuses_come_with_their_hits() {
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    let wave = crate::kit::Special {
        level: Level::Lv2,
        name: "TEST WAVE",
        form: Form::Wave,
        count: 1,
        power: 3.0,
        ignore_cover: false,
        weaken: true,
        trick: None,
    };
    let waver: &'static Kit = Box::leak(Box::new(Kit {
        fighter: "WAVER",
        specials: [wave, trumpet.specials[1], trumpet.specials[2]],
        power: 1.0,
        ..*trumpet
    }));
    let s = setup_of(waver, test_kit(Landing::Plain, 1.0), 2, 1);
    let mut f = bare(&s);
    // turn 4, at 0:14 with the LV2 ready, is side A's
    f.m.opener = B;
    (f.world.balls[3].x, f.world.balls[3].y) = (560.0, 421.0);
    f.turn(4);
    let t = &f.m.turns[0];
    let fired = Play::Special {
        level: Level::Lv2,
        name: "TEST WAVE".to_string(),
        form: Form::Wave,
    };
    assert_eq!((&t.play, &t.aim), (&fired, &None));
    let c = s.clock;
    let hits: Vec<_> = t.hits.iter().map(|h| (h.t, h.ball)).collect();
    assert_eq!(hits, [(c.eighth(4, 0), 2), (c.eighth(4, 1), 3)]);
    let status: Vec<_> = t.status.iter().map(|st| (st.t, st.ball, st.what)).collect();
    let weakened = StatusKind::Weakened;
    assert_eq!(status, [(c.eighth(4, 0), 2, weakened), (c.eighth(4, 1), 3, weakened)]);
}

/// In real matches, damage left on a ball in a turn goes off at the next turn's aim: every pending a turn leaves is a
/// hit at the next aim, from that turn, unless its ball popped first.
#[test]
fn pendings_go_off_in_the_next_turn() {
    let mut left = 0;
    for m in SAMPLE.iter() {
        for (k, t) in m.turns.iter().enumerate() {
            // (a K.O. at the next aim stops what is left on balls from going off)
            let Some(next) = m.turns.get(k + 1).filter(|next| next.play != Play::Over) else {
                continue;
            };
            for st in t.status.iter().filter(|st| st.what == StatusKind::Pending) {
                left += 1;
                let went_off = (next.hits.iter()).any(|h| h.t == next.t_aim && h.ball == st.ball && h.from_turn == t.n);
                // a ball popped at the aim by an earlier pending takes no more
                let popped = next
                    .hits
                    .iter()
                    .any(|h| h.t == next.t_aim && h.ball == st.ball && h.popped);
                assert!(went_off || popped, "seed {}, turn {}", m.seed, t.n);
            }
        }
    }
    assert!(left > 0);
}

/// Whether `damage` is within the spread of `planned`: between `1 - SPREAD` and `1 + SPREAD` times it.
fn spread_of(damage: f64, planned: f64) -> bool {
    ((1.0 - SPREAD) * planned..=(1.0 + SPREAD) * planned).contains(&damage)
}

/// A weakened shooter's shot does 0.6 of its damage, once: its weakness is spent by the shot, at its turn's one. One a
/// side at 30 bars a plain hit is 130 x `TEAM[0]` times its spread. The same match with the shooter not weakened draws
/// the same spreads (the same seed, and the brain draws for the one shot each turn has either way): the weakened hit
/// is 0.6 of that match's, to the last bits but a few, and the shooter's next shot is that match's own.
#[test]
fn weakened_shooter_shoots_weaker_once() {
    let plain = test_kit(Landing::Plain, 1.0);
    let s = setup_of(plain, plain, 1, 1);
    let full = 130.0 * TEAM[0];
    // the first three turns, the first shooter weakened or not
    let play = |weakened: bool| {
        let mut f = bare(&s);
        f.world.balls[0].weakened = weakened;
        for n in 1..=3 {
            assert!(!f.turn(n));
        }
        f
    };
    let (weak, whole) = (play(true), play(false));
    let hit = |f: &Fight, k: usize| {
        let t = &f.m.turns[k];
        assert_eq!(t.hits.len(), 1, "turn {}", t.n);
        t.hits[0].damage
    };
    let (first, weakened) = (hit(&whole, 0), hit(&weak, 0));
    assert!(spread_of(first, full), "{first}");
    assert!((weakened - 0.6 * first).abs() < 1e-9, "{weakened} against {first}");
    let t = &weak.m.turns[0];
    let recovered = Status {
        t: t.t_one,
        ball: 0,
        what: StatusKind::Recovered,
    };
    assert_eq!(t.status, [recovered]);
    assert!(!weak.world.balls[0].weakened);
    let again = hit(&weak, 2);
    assert!(spread_of(again, full) && again == hit(&whole, 2), "{again}");
    assert!(weak.m.turns[2].status.is_empty());
}

/// Every shot's numbers are times its kit's power, its side's handicap, the fight's damage scale and `scale`, then its
/// spread: a plain hit one a side at 24 bars (the K.O. on turn 10, `scale` 1.3 x `TEAM[0]`) of a kit at power 1.25 with
/// handicap 1.5 and damage scale 0.8 takes 130 x 1.25 x 1.5 x 0.8 x 1.3 = 253.5 times `TEAM[0]`, side B's, with no
/// handicap, 169 times `TEAM[0]`, each times its spread. The same match at power, handicaps and damage scale 1 draws the
/// same spreads: its hits times 1.25 x 1.5 x 0.8 = 1.5 and 1.25 x 0.8 = 1 are the first match's.
#[test]
fn damage_is_power_handicap_and_scale() {
    let first_two = |power: f64, handicap: [f64; 2], dmg_scale: f64| -> Vec<f64> {
        let plain = test_kit(Landing::Plain, power);
        let mut s = setup_of(plain, plain, 1, 1);
        s.handicap = handicap;
        s.dmg_scale = dmg_scale;
        s.clock = Clock::of_tempo(94.0);
        assert_eq!((s.clock.bars, s.clock.ko_turns()), (24, vec![10]));
        let mut f = bare(&s);
        f.turn(1);
        f.turn(2);
        f.m.turns.iter().map(|t| t.hits[0].damage).collect()
    };
    let (damage, unit) = (first_two(1.25, [1.5, 1.0], 0.8), first_two(1.0, [1.0, 1.0], 1.0));
    assert!(spread_of(damage[0], 253.5 * TEAM[0]), "{damage:?}");
    assert!(spread_of(damage[1], 169.0 * TEAM[0]), "{damage:?}");
    assert!((damage[0] - 1.5 * unit[0]).abs() < 1e-9, "{damage:?} {unit:?}");
    assert!((damage[1] - unit[1]).abs() < 1e-9, "{damage:?} {unit:?}");
}

/// Each hit's damage, and each damage a shot leaves to go off later, is its shot's planned number times a draw of the
/// match's generator between `1 - SPREAD` and `1 + SPREAD` (ruling R44). Over the turns before 0:12 (only the normal
/// attack is ready then) of 40 seeds, a sticky shot's hit and the damage it leaves, which goes off at the next turn's
/// aim, and a plain shot's hit each lie within 15 % of the shot as `fire` plans it on the world before the turn, and
/// they spread over that range: the 40 first hits, planned alike, are 40 numbers. The same set-up and seed give the same
/// match to the bit.
#[test]
fn spread_is_seeded_and_bounded() {
    let (sticky, plain) = (test_kit(Landing::Sticky, 1.0), test_kit(Landing::Plain, 1.0));
    // each landed number over its planned one, and each seed's first hit
    let (mut shares, mut firsts) = (Vec::new(), Vec::new());
    for seed in 1..=40 {
        let s = setup_of(sticky, plain, 1, seed);
        let mut f = bare(&s);
        // the damage the turn before left on balls, as planned
        let mut left: Vec<(usize, f64)> = Vec::new();
        for n in 1..=3 {
            let world = f.world.clone();
            assert!(!f.turn(n), "seed {seed}, turn {n}");
            let t = f.m.turns.last().expect("the turn");
            assert_eq!(t.play, Play::Shot, "seed {seed}, turn {n}");
            let (shooter, aim) = (t.ball.expect("a shooter"), t.aim.as_ref().expect("an aim"));
            let k = t.side.index();
            let dmg = s.kits[k].power * s.handicap[k] * s.dmg_scale * scale(&s.clock, s.bar.balls);
            let plan = crate::shot::fire(&world, shooter, &s.kits[k].attack, dmg, 0, [aim.x, aim.y]);
            let (gone_off, shot): (Vec<&Hit>, Vec<&Hit>) = t.hits.iter().partition(|h| h.t == t.t_aim);
            let planned: Vec<(usize, f64)> = (left.iter().copied())
                .chain(plan.hits.iter().map(|h| (h.ball, h.damage)))
                .collect();
            let landed: Vec<(usize, f64)> = gone_off.iter().chain(&shot).map(|h| (h.ball, h.damage)).collect();
            assert_eq!(
                landed.len(),
                planned.len(),
                "seed {seed}, turn {n}: {landed:?} {planned:?}"
            );
            for ((ball, got), (want_ball, want)) in landed.into_iter().zip(planned) {
                assert_eq!(ball, want_ball, "seed {seed}, turn {n}");
                assert!(spread_of(got, want), "seed {seed}, turn {n}: {got} planned {want}");
                shares.push(got / want);
            }
            if n == 1 {
                firsts.push(shot[0].damage);
            }
            left = plan.pending.iter().map(|(b, p)| (*b, p.damage)).collect();
        }
    }
    // a seed's three shots, and what the first left
    assert_eq!(shares.len(), 40 * 4);
    assert!(
        shares.iter().any(|&x| x < 0.9) && shares.iter().any(|&x| x > 1.1),
        "{shares:?}"
    );
    firsts.sort_by(f64::total_cmp);
    firsts.dedup();
    assert_eq!(firsts.len(), 40, "{firsts:?}");

    for seed in [1, 2] {
        let s = setup_of(sticky, plain, 2, seed);
        let json = serde_json::to_string(&run(&s, true)).expect("a match is JSON");
        let again = serde_json::to_string(&run(&s, true)).expect("a match is JSON");
        assert_eq!(again, json, "seed {seed}");
    }
}

/// `scale`: the kits' numbers are made for a K.O. on turn 13, so a clock whose K.O. turn comes sooner hits harder: 1
/// at 30 bars, 1.3 at 24 (turn 10), 13 / 18.5 at 44 (turn 18 or 19); times the team size's own share, a team size out
/// of range counting as the nearer end.
#[test]
fn scale_follows_the_ko_turn() {
    let at = |bars: u32| Clock::of_tempo(f64::from(bars) * 240.0 / 61.0);
    assert_eq!(scale(&at(30), 3), 1.0);
    assert!((scale(&at(24), 3) - 1.3).abs() < 1e-12);
    assert!((scale(&at(44), 3) - 13.0 / 18.5).abs() < 1e-12);
    for balls in 1..=4 {
        assert_eq!(scale(&at(30), balls), TEAM[usize::from(balls) - 1]);
    }
    assert_eq!(scale(&at(30), 0), TEAM[0]);
    assert_eq!(scale(&at(30), 9), TEAM[3]);
}

/// What a special works on: the enemy's last special (a copy fires it back), and what each of the side's balls lost in
/// the enemy's turn just before, damage going off at its aim included; nothing before the enemy has had a turn.
#[test]
fn specials_see_the_enemys_last_turn() {
    let s = setup("EUPHONIUM", "TRUMPET", 2, 1);
    let mut f = Fight::new(&s, true);
    assert_eq!(f.ctx(A), SpecialCtx::default());
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    f.sides[1].last = Some(&trumpet.specials[1]);
    let hit = |t: f64, ball: usize, damage: f64| Hit {
        t,
        ball,
        by: 2,
        from_turn: 4,
        damage,
        friendly: false,
        popped: false,
        shielded: false,
        x: 0.0,
        y: 0.0,
    };
    f.m.turns.push(Turn {
        hits: vec![
            hit(7.1, 0, 95.0),
            hit(8.1, 0, 30.0),
            hit(8.1, 1, 12.5),
            hit(8.2, 3, 20.0),
            hit(8.3, 1, 0.0),
        ],
        ..blank(4, B)
    });
    let ctx = f.ctx(A);
    assert_eq!(ctx.enemy_last, Some(&trumpet.specials[1]));
    assert_eq!(ctx.lost_last_enemy_turn, [(0, 95.0), (0, 30.0), (1, 12.5)]);
    // for side B the turn before is its own, and side A has fired no special
    assert_eq!(f.ctx(B), SpecialCtx::default());
}

/// Through the hole: an opening bites the note between the two balls on purpose (the shooter is alone, so it opens
/// the way for itself), and the side's next shot flies through that hole and hits; a shot through it that hits no
/// enemy ball is not through the hole. A hole bitten on the way to a ball, or opened by the enemy, is no such hole.
#[test]
fn through_the_hole() {
    let plain = test_kit(Landing::Plain, 1.0);
    let s = setup_of(plain, plain, 1, 1);
    // side A's opening, and side B's shot back
    let opened = || {
        let mut f = bare(&s);
        f.world.cover = CoverGrid::from_pieces(&[head(300.0, 321.0, 0.15)]);
        assert!(!f.turn(1) && !f.turn(2));
        f
    };
    let mut f = opened();
    let opening = &f.m.turns[0];
    assert_eq!(
        (&opening.play, opening.opened, opening.through_hole),
        (&Play::Open, true, false)
    );
    assert!(opening.hits.is_empty() && !opening.bites.is_empty());
    let owner = Owner {
        side: A,
        turn: 1,
        on_purpose: true,
    };
    assert_eq!(f.world.cover.opener_at(301.0, 321.0), Some(owner));
    f.turn(3);
    let (theirs, ours) = (&f.m.turns[1], &f.m.turns[2]);
    assert_eq!((&theirs.play, theirs.through_hole), (&Play::Shot, false));
    assert_eq!((&ours.play, ours.opened, ours.through_hole), (&Play::Shot, false, true));
    assert_eq!(ours.hits.iter().map(|h| h.ball).collect::<Vec<_>>(), [1]);

    // through the hole, but a note written behind it since stops the shot: it hits no enemy ball
    let mut f = opened();
    f.world.cover.write(&head(400.0, 321.0, 0.15));
    let before = f.world.cover.clone();
    f.turn(3);
    let t = &f.m.turns[2];
    assert!(through_hole(&before, &t.traces, A));
    assert!(t.hits.is_empty() && !t.through_hole, "{t:?}");

    // the hole as the trace meets it: up to the trace's last contact, on a cell the side opened on purpose
    let path = flight::path(Flight::Straight, 0, [121.0, 321.0], [500.0, 321.0]);
    let trace = |contacts: Vec<(f64, u8)>| Trace {
        flight: Flight::Straight,
        path: path.clone(),
        contacts,
    };
    let holed = |owner: Owner| {
        let mut cover = CoverGrid::from_pieces(&[head(300.0, 321.0, 0.15)]);
        cover.bite(300.0, 321.0, 12.0, owner);
        cover
    };
    let mine = holed(owner);
    assert!(through_hole(&mine, &[trace(vec![(1.0, 0)])], A));
    assert!(!through_hole(&mine, &[trace(vec![(1.0, 0)])], B));
    assert!(!through_hole(&mine, &[trace(vec![(0.3, 0)])], A));
    assert!(through_hole(&mine, &[trace(vec![(0.3, 0), (0.9, 2)])], A));
    assert!(!through_hole(&mine, &[trace(vec![])], A));
    let by_the_way = holed(Owner {
        on_purpose: false,
        ..owner
    });
    assert!(!through_hole(&by_the_way, &[trace(vec![(1.0, 0)])], A));
}

/// The search's record (`run(.., false)`) is the full record without what only the picture draws: its traces keep
/// their contacts but no path, and it has no bites, writes or marks; all a story reads is the same.
#[test]
fn search_record_tells_the_same_story() {
    for (k, a) in KITS.iter().enumerate().step_by(4) {
        let b = &KITS[(k + 5) % KITS.len()];
        let s = setup_of(a, b, (k % 4) as u8 + 1, k as u64);
        let mut full = run(&s, true);
        let lean = run(&s, false);
        for t in &mut full.turns {
            for tr in &mut t.traces {
                tr.path.pts.clear();
                tr.path.back_from = None;
            }
            t.bites.clear();
            t.writes.clear();
            t.marks.clear();
        }
        assert_eq!(lean, full, "{} vs {}", a.fighter, b.fighter);
    }
    // the full record has what the picture draws
    let turns = || SAMPLE.iter().flat_map(|m| &m.turns);
    assert!(turns().any(|t| !t.bites.is_empty()));
    assert!(turns().any(|t| !t.marks.is_empty()));
    assert!(turns().any(|t| !t.writes.is_empty()));
    assert!(turns().all(|t| t.traces.iter().all(|tr| !tr.path.pts.is_empty())));
}

/// What each turn says it did holds together, in every match of the sample: a shot or an opening aims at an enemy
/// ball's middle, its ring a radius and 12 wide; a special names its kit's special of its level and the form it fired
/// as (a copy's, the enemy's last special's), and aims at a ball unless it picks its own balls (a wave, every ball, a
/// swarm, a rewind); a lost or ended turn shoots nothing; only an opening opens a way. Hits, bites, marks and statuses
/// come in time order; a hit reaches a ball still in, and is friendly where the ball that shot and the ball hit are of
/// one side; a freeze, a weakening or damage left on a ball comes with the shot's first hit on it, and a dome breaks
/// with the hit it took; and each ball's HP after the turn is its HP before less its hits, plus what it was given
/// back.
#[test]
fn turns_hold_together() {
    for m in SAMPLE.iter() {
        for (k, t) in m.turns.iter().enumerate() {
            let at = |b: usize| (m.balls[b].x, m.balls[b].y);
            match &t.play {
                Play::Shot | Play::Open => {
                    let aim = t.aim.as_ref().expect("a shot aims");
                    assert_ne!(m.balls[aim.ball].side, t.side, "seed {}, turn {}", m.seed, t.n);
                    assert_eq!(((aim.x, aim.y), aim.ring), (at(aim.ball), BALL_R + 12.0));
                }
                Play::Special { level, name, form } => {
                    let sp = (kits_of(m)[t.side.index()].specials.iter())
                        .find(|s| s.level == *level)
                        .expect("its level");
                    assert_eq!(name, sp.name);
                    let fired = fired_in(m, k).expect("what it fired as");
                    assert_eq!(*form, fired.form, "seed {}, turn {}", m.seed, t.n);
                    let free = matches!(fired.form, Form::Wave | Form::EveryBall | Form::Swarm)
                        || fired.trick == Some(Trick::Rewind);
                    assert_eq!(t.aim.is_none(), free, "seed {}, turn {}: {name}", m.seed, t.n);
                    if let Some(aim) = &t.aim {
                        assert_eq!(((aim.x, aim.y), aim.ring), (at(aim.ball), BALL_R + 12.0));
                    }
                }
                Play::Lost | Play::Over => {
                    assert_eq!((t.ball, &t.aim), (None, &None));
                    assert!(t.traces.is_empty() && t.bites.is_empty() && t.marks.is_empty());
                }
            }
            assert!(!t.opened || t.play == Play::Open, "seed {}, turn {}", m.seed, t.n);
            assert!(!t.through_hole || t.hits.iter().any(|h| m.balls[h.ball].side != t.side));
            let ordered = |ts: Vec<f64>| ts.windows(2).all(|w| w[0] <= w[1]);
            assert!(ordered(t.hits.iter().map(|h| h.t).collect()));
            assert!(ordered(t.bites.iter().map(|b| b.t).collect()));
            assert!(ordered(t.marks.iter().map(|k| k.t).collect()));
            assert!(ordered(t.status.iter().map(|st| st.t).collect()));
            let mut hp = hp_before(m, k);
            for h in &t.hits {
                assert!(
                    hp[h.ball] > 0.0,
                    "seed {}, turn {}: a hit on a popped ball",
                    m.seed,
                    t.n
                );
                assert_eq!(h.friendly, m.balls[h.by].side == m.balls[h.ball].side);
                assert!(
                    h.damage <= hp[h.ball] && h.damage >= 0.0,
                    "seed {}, turn {}",
                    m.seed,
                    t.n
                );
                hp[h.ball] -= h.damage;
                assert_eq!(h.popped, hp[h.ball] <= 0.0 && !h.shielded);
            }
            for st in &t.status {
                if let StatusKind::Healed(given) = st.what {
                    hp[st.ball] += given;
                }
                // what a shot's hit brings on comes with the ball's first hit; a dome breaks with the hit it took
                let shot = t.hits.iter().filter(|h| h.t != t.t_aim && h.ball == st.ball);
                let first = match st.what {
                    StatusKind::Frozen | StatusKind::Weakened | StatusKind::Pending => shot.map(|h| h.t).next(),
                    StatusKind::ShieldBroken if st.t != t.t_aim => shot.filter(|h| h.shielded).map(|h| h.t).next(),
                    _ => None,
                };
                assert!(
                    first.is_none_or(|first| st.t == first),
                    "seed {}, turn {}: {st:?}",
                    m.seed,
                    t.n
                );
            }
            let same = hp.iter().zip(&t.hp).all(|(a, b)| (a - b).abs() < 1e-9);
            assert!(same, "seed {}, turn {}: {hp:?} {:?}", m.seed, t.n, t.hp);
        }
    }
}

/// The cover replayed from the record, turn by turn (each turn's bites, by its side, on purpose where it opened a way;
/// then its writes), tells which turns opened a way (an opening whose bites opened a cell) and which flew through a
/// hole their side had opened on purpose before the turn, and hit an enemy ball.
#[test]
fn record_replays_the_cover() {
    let mut holes = 0;
    for m in SAMPLE.iter() {
        let mut cover = CoverGrid::from_pieces(&m.cover);
        for t in &m.turns {
            let hits_enemy = (t.hits.iter()).any(|h| h.t != t.t_aim && m.balls[h.ball].side != t.side);
            let through = hits_enemy && through_hole(&cover, &t.traces, t.side);
            assert_eq!(t.through_hole, through, "seed {}, turn {}", m.seed, t.n);
            holes += usize::from(through);
            let owner = Owner {
                side: t.side,
                turn: t.n,
                on_purpose: t.play == Play::Open,
            };
            let opened: u32 = t.bites.iter().map(|b| cover.bite(b.x, b.y, b.r, owner)).sum();
            assert_eq!(
                t.opened,
                t.play == Play::Open && opened > 0,
                "seed {}, turn {}",
                m.seed,
                t.n
            );
            for w in &t.writes {
                cover.write(&w.piece);
            }
        }
    }
    assert!(holes > 0);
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
