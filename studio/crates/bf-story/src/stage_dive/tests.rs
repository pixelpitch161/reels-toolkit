use std::sync::atomic::AtomicBool;

use bf_core::rng::Generator;
use bf_dive::clock::{Clock, hit_beat};
use bf_dive::kit::KITS;
use bf_dive::lineup::Start;
use bf_dive::record::{Event, FighterInfo};
use bf_dive::setup::Pick;
use bf_dive::stage::{Sq, StageMap};

use super::*;
use crate::search::{SearchOpts, search_by};

/// Drawn fighters against each other on the twin islands.
fn drawn(kind: Kind, heads: usize, seed: u64) -> Setup {
    let who = Generator::new(seed).permutation(KITS.len());
    let sides = if kind == Kind::FreeForAll { heads } else { 2 };
    let mut names = vec![Vec::new(); sides];
    for (i, &k) in who[..heads].iter().enumerate() {
        names[i * sides / heads].push(KITS[k].key.to_string());
    }
    let (pick, clock) = (Pick::Ready("twin"), Clock::of_tempo(118.0));
    Setup::new(kind, &names, pick, Start::usual(kind), None, clock, seed).unwrap()
}

/// Some fights of every kind.
fn some_fights() -> impl Iterator<Item = Match> {
    let kinds = [
        (Kind::Duel, 2),
        (Kind::Teams, 4),
        (Kind::Teams, 6),
        (Kind::Teams, 8),
        (Kind::FreeForAll, 3),
        (Kind::FreeForAll, 6),
    ];
    let all = kinds.into_iter().flat_map(|k| (0..40).map(move |seed| (k, seed)));
    all.map(|((kind, heads), seed)| run(&drawn(kind, heads, seed)))
}

/// A fight by hand: how many a side, and on every turn whose it is and whom it hits how hard.
fn made(kind: Kind, sides: &[usize], turns: &[(usize, &[(usize, u16)])]) -> Match {
    let side_of: Vec<u8> = (0u8..).zip(sides).flat_map(|(s, &n)| vec![s; n]).collect();
    let fighter = |(f, &side): (usize, &u8)| FighterInfo {
        side,
        name: KITS[f].key.to_string(),
        size: KITS[f].size,
        start: Sq::new(f as i8, 0),
    };
    let mut m = Match {
        kind,
        stage: StageMap::square(8),
        seed: 7,
        clock: Clock::of_tempo(118.0),
        fighters: side_of.iter().enumerate().map(fighter).collect(),
        order: (0..sides.len() as u8).collect(),
        turns: Vec::new(),
        log: Vec::new(),
        lights: Vec::new(),
        hp: vec![1000; side_of.len()],
        outs: Vec::new(),
        winner: None,
    };
    for (n, &(who, hits)) in (1..).zip(turns) {
        m.turns.push(Turn {
            sn: n,
            n,
            who,
            side: side_of[who],
            play: Play::Move(Slot::Ability),
            steps: 0,
        });
        let beat = hit_beat(n);
        for &(v, dmg) in hits {
            m.hp[v] -= dmg;
            let (hp, from) = (m.hp[v], Cause::Hit);
            let by = Some(who);
            m.log.push(Event {
                beat,
                sn: n,
                what: What::Hurt {
                    who: v,
                    by,
                    dmg,
                    hp,
                    from,
                },
            });
            if hp == 0 {
                m.outs.push(Out {
                    beat,
                    sn: n,
                    who: v,
                    by,
                });
                m.log.push(Event {
                    beat,
                    sn: n,
                    what: What::Out { who: v, by },
                });
            }
        }
    }
    let standing: BTreeSet<u8> = (0..m.hp.len()).filter(|&f| m.hp[f] > 0).map(|f| side_of[f]).collect();
    m.winner = standing.first().copied().filter(|_| standing.len() == 1);
    m
}

/// Six turns in which nobody is hit, so that the lead counts from the next one on.
const QUIET: [(usize, &[(usize, u16)]); 6] = [(0, &[]), (1, &[]), (0, &[]), (1, &[]), (0, &[]), (1, &[])];

fn after_a_while(kind: Kind, sides: &[usize], turns: &[(usize, &[(usize, u16)])]) -> Vec<Tag> {
    tags(&made(kind, sides, &[&QUIET[..], turns].concat()))
}

#[test]
fn tags_of_a_one_on_one() {
    let tags = |turns: &[(usize, &[(usize, u16)])]| after_a_while(Kind::Duel, &[1, 1], turns);
    // 160 behind, ahead with the next hit and to the end: the lead changes once, long before it.
    let comeback = [
        (1, &[(0, 160)][..]),
        (0, &[(1, 400)]),
        (1, &[(0, 160)]),
        (0, &[(1, 300)]),
        (1, &[(0, 300)]),
        (0, &[(1, 200)]),
        (1, &[(0, 240)]),
        (0, &[(1, 100)]),
    ];
    assert_eq!(tags(&comeback), [Tag::Comeback]);
    // Hit for hit the same, never far behind, and 10 left. The winner is ahead for the first time with the knock-out.
    let round = [(0, &[(1, 145)][..]), (1, &[(0, 145)])];
    let photo = [&round.repeat(6)[..], &[(0, &[(1, 120)]), (1, &[(0, 130)])]].concat();
    assert_eq!(tags(&photo), [Tag::PhotoFinish, Tag::LastSecondSwing]);
    // The lead goes to and fro, the last time long before the end.
    let swings = [
        (0, &[(1, 70)][..]),
        (1, &[(0, 140)]),
        (0, &[(1, 140)]),
        (1, &[(0, 140)]),
        (0, &[(1, 140)]),
        (1, &[(0, 60)]),
        (0, &[(1, 300)]),
        (1, &[(0, 320)]),
        (0, &[(1, 220)]),
        (1, &[(0, 200)]),
        (0, &[(1, 130)]),
    ];
    assert_eq!(tags(&swings), [Tag::BackAndForth]);
    assert_eq!(tags(&[(0, &[(1, 1000)])]), [Tag::Stomp]);
    // Nobody won.
    assert_eq!(tags(&comeback[..4]), []);
}

#[test]
fn tags_of_teams() {
    let tags = |turns: &[(usize, &[(usize, u16)])]| after_a_while(Kind::Teams, &[2, 2], turns);
    // Fighter 1 is alone against two with 2000 health, and gets both.
    let alone = [
        (2, &[(0, 1000)][..]),
        (1, &[(2, 1000)]),
        (3, &[(1, 900)]),
        (1, &[(3, 1000)]),
    ];
    assert_eq!(tags(&alone), [Tag::Comeback, Tag::LastSecondSwing, Tag::OneAgainstMany]);
    // The same against two that are nearly out is nothing special.
    let even = [
        (0, &[(2, 700), (3, 700)][..]),
        (2, &[(0, 1000)]),
        (1, &[(2, 300)]),
        (3, &[(1, 800)]),
        (1, &[(3, 300)]),
    ];
    assert_eq!(tags(&even), []);
    // Both at once, with the last attack.
    let double = [
        (2, &[(0, 1000)][..]),
        (1, &[(2, 700), (3, 700)]),
        (3, &[(1, 800)]),
        (1, &[(2, 300), (3, 300)]),
    ];
    assert!(tags(&double).contains(&Tag::DoubleKnockOut), "{:?}", tags(&double));
    // Nobody of the winners went out, however little they have left.
    let whole = [
        (0, &[(2, 1000)][..]),
        (3, &[(0, 800)]),
        (1, &[(3, 600)]),
        (3, &[(1, 900)]),
        (0, &[(3, 400)]),
    ];
    assert_eq!(tags(&whole), [Tag::Stomp]);
}

#[test]
fn tags_of_a_free_for_all() {
    // Everybody for themselves: nobody is alone against many there.
    let turns = [
        (0, &[(1, 1000)][..]),
        (2, &[(0, 320)]),
        (0, &[(2, 990)]),
        (2, &[(0, 680)]),
    ];
    let tags = after_a_while(Kind::FreeForAll, &[1, 1, 1], &turns);
    assert_eq!(tags, [Tag::Comeback, Tag::PhotoFinish, Tag::LastSecondSwing]);
}

#[test]
fn the_facts_add_up_to_the_record() {
    let (mut hits, mut alone) = (0, 0);
    for m in some_fights() {
        let f = facts(&m);
        let count = |what: fn(&Sums) -> u32, list: &[Sums]| list.iter().map(what).sum::<u32>();
        for (v, s) in f.fighters.iter().enumerate() {
            assert_eq!(1000 + s.healed - s.lost, s.left, "{} of seed {}", s.name, m.seed);
            assert_eq!((s.left, s.left == 0), (m.hp[v].into(), s.out.is_some()));
            if let Some(best) = &s.best {
                assert!(best.by == v && m.side(best.who) != m.side(v) && best.dmg <= s.dealt);
                hits += 1;
            }
        }
        for what in [
            |s: &Sums| s.left,
            |s: &Sums| s.dealt,
            |s: &Sums| s.lost,
            |s: &Sums| s.healed,
            |s: &Sums| s.specials,
        ] {
            assert_eq!(count(what, &f.sides), count(what, &f.fighters));
        }
        assert!(count(|s| s.dealt, &f.sides) <= count(|s| s.lost, &f.sides));
        assert!(count(|s| s.knock_outs, &f.sides) <= m.outs.len() as u32);
        assert_eq!((f.winner, f.t_ko), (m.winner, m.t_ko()));
        assert!(
            f.led.windows(2).all(|w| w[0].0 <= w[1].0 && w[0].1 != w[1].1),
            "{:?}",
            f.led
        );
        if let Some(winner) = m.winner {
            // (whoever still stands at the end leads, unless it was all within a hair)
            let out = |s: usize| f.sides[s].out;
            assert!((0..m.sides()).all(|s| (s == usize::from(winner)) == out(s).is_none()));
            alone += u32::from(m.outs.len() == m.fighters.len() - 1);
        }
    }
    assert!(hits > 500 && alone > 0, "{hits} {alone}");
}

#[test]
fn the_marks_say_what_every_turn_did() {
    for m in some_fights() {
        let (marks, f) = (marks(&m), facts(&m));
        assert_eq!(marks.len(), m.turns.len());
        assert!((1..).zip(&marks).all(|(sn, mark)| mark.sn == sn && mark.from < mark.t));
        let hurt: u32 = marks.iter().flat_map(|k| &k.hurt).map(|h| h.1).sum();
        let healed: u32 = marks.iter().flat_map(|k| &k.healed).map(|h| h.1).sum();
        assert_eq!(hurt, f.fighters.iter().map(|s| s.lost).sum::<u32>());
        assert_eq!(healed, f.fighters.iter().map(|s| s.healed).sum::<u32>());
        let outs: Vec<usize> = marks.iter().flat_map(|k| k.outs.clone()).collect();
        assert_eq!(outs, m.outs.iter().map(|o| o.who).collect::<Vec<_>>());
        assert_eq!(marks.iter().filter(|k| k.ko).count(), usize::from(m.winner.is_some()));
        assert_eq!(marks.iter().map(|k| k.lights.len()).sum::<usize>(), m.lights.len());
        // A special goes dark on its fighter's own turn.
        for mark in &marks {
            if let Play::Move(slot) = mark.play
                && slot.special()
            {
                let dark = |l: &&Light| !l.on && l.who == mark.who && l.slot == slot;
                assert_eq!(
                    mark.lights.iter().filter(dark).count(),
                    1,
                    "turn {} of {}",
                    mark.sn,
                    m.seed
                );
                assert_eq!(mark.name, Some(move_name(&m, mark.who, slot)));
            }
        }
    }
}

#[test]
fn names_of_sides() {
    let named = |sides: &[&[&str]]| {
        let names: Vec<Vec<String>> = sides
            .iter()
            .map(|s| s.iter().map(|n| (*n).to_string()).collect())
            .collect();
        let kind = if names[0].len() > 1 { Kind::Teams } else { Kind::Duel };
        let clock = Clock::of_tempo(118.0);
        let setup = Setup::new(kind, &names, Pick::Plain, Start::Line, None, clock, 3).unwrap();
        facts(&run(&setup))
            .sides
            .into_iter()
            .map(|s| s.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(named(&[&["HORN"], &["OBOE"]]), ["FRENCH HORN", "OBOE"]);
    assert_eq!(
        named(&[&["BASS SAX"; 3], &["FLUTE", "TUBA", "FLUTE"]]),
        ["BASS SAXES", "FLUTE + TUBA + FLUTE"]
    );
}

#[test]
fn a_fight_fits_when_the_checks_say_so() {
    let sheet = Sheet::new();
    for m in some_fights() {
        let c = judge(&m, &sheet);
        assert_eq!(c.verdict.fits, checks::judge(&m).fits(), "{:?}", c.verdict.misses);
        assert_eq!(c.verdict.misses.is_empty(), c.verdict.fits);
        assert_eq!((c.seed, c.story.t_ko), (m.seed, m.t_ko()));
        let line = c.story.lead.last().map_or(0.0, |l| l.1);
        if let (Some(w), true) = (m.winner, m.kind != Kind::FreeForAll) {
            assert!((line.abs() - c.story.winner_hp).abs() < 1e-6 && (line > 0.0) == (w == 0));
        }
    }
}

#[test]
fn why_a_fight_does_not_fit() {
    let words = |m: &Match, sheet: &Sheet| judge(m, sheet).verdict.misses;
    // Side 1 goes out in the seventh turn without a hit or a special of anybody.
    let m = made(Kind::Duel, &[1, 1], &[&QUIET[..], &[(0, &[(1, 1000)][..])]].concat());
    let all = [
        "K.O. at 16.3 s (needs 49 to 53 s)",
        "a CORNET went out before it hit anybody",
        "TRUMPET never played LV2",
        "TRUMPET never played LV3",
        "CORNET never played LV2",
        "CORNET never played LV3",
    ];
    assert_eq!(words(&m, &Sheet::new()), all);
    let asked = |tags: &[Tag]| Sheet {
        on_time: false,
        everyone_hit: false,
        specials: false,
        tags: tags.to_vec(),
    };
    assert_eq!(words(&m, &asked(&[Tag::Stomp])), Vec::<String>::new());
    assert_eq!(words(&m, &asked(&[Tag::Comeback, Tag::Stomp])), ["no Comeback"]);
    let nobody = made(Kind::Duel, &[1, 1], &QUIET);
    assert_eq!(words(&nobody, &Sheet::new()), ["no K.O."]);
}

#[test]
fn the_search_takes_its_fights() {
    let setup = drawn(Kind::Duel, 2, 5);
    let opts = SearchOpts {
        from: 1,
        stop_fits: 3,
        max_seeds: Some(400),
        workers: 2,
    };
    let fight = |seed: u64| candidate(&setup.with_seed(seed), &Sheet::new());
    let found = search_by(&fight, &opts, &|_| {}, &AtomicBool::new(false));
    let fits: Vec<&Candidate> = found.candidates.iter().filter(|c| c.verdict.fits).collect();
    assert_eq!(fits.len(), 3, "in {} seeds", found.checked);
    for c in fits {
        assert_eq!(*c, judge(&run(&setup.with_seed(c.seed)), &Sheet::new()));
    }
}
