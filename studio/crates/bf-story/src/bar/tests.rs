//! Bar Fight's story and verdict, on matches written by hand turn by turn and on the engine's own.

use bf_barfight::flight::Path;
use bf_barfight::kit::{Flight, Form, kit};
use bf_barfight::shot::Trace;
use bf_barfight::time::clock_of;
use bf_barfight::world::StatusKind;
use bf_barfight::{BallInfo, Hit, Status, Turn, run};
use bf_core::fightfile::BarSettings;

use super::*;

/// Bar Fight's clock of exactly `bars` bars.
fn clock(bars: u32) -> Clock {
    clock_of(bars)
}

/// A special of `level` called `name` (its form is no part of the story).
fn special(level: Level, name: &str) -> Play {
    Play::Special {
        level,
        name: name.to_string(),
        form: Form::TwoShots,
    }
}

/// A match written by hand, turn by turn, as the engine records one: TRUMPET (side A, which opens) against TUBA (side
/// B) on a clock of exactly `bars` bars, `balls` a side, each with the same share of its side's 1000 HP. Balls
/// `0..balls` are side A's, the rest side B's.
struct Script {
    m: Match,
    /// Every ball's HP as the turns so far left it.
    hp: Vec<f64>,
}

impl Script {
    fn new(bars: u32, balls: u8) -> Script {
        let hp0 = 1000.0 / f64::from(balls);
        let info: Vec<BallInfo> = [Side::A, Side::B]
            .into_iter()
            .flat_map(|side| {
                (0..balls).map(move |idx| BallInfo {
                    side,
                    idx,
                    x: 0.0,
                    y: 0.0,
                    hp0,
                })
            })
            .collect();
        Script {
            hp: vec![hp0; info.len()],
            m: Match {
                names: ["TRUMPET".to_string(), "TUBA".to_string()],
                seed: 7,
                clock: clock(bars),
                settings: BarSettings {
                    balls,
                    cover: 0.5,
                    mix: 0.5,
                },
                balls: info,
                cover: Vec::new(),
                opener: Side::A,
                turns: Vec::new(),
                unlocks: Vec::new(),
                winner: None,
                ko_turn: None,
                t_ko: None,
            },
        }
    }

    /// The next turn, `ball` shooting `play` and landing `hits`: [`Script::turn_with`] with nothing going off.
    fn turn(&mut self, ball: usize, play: Play, hits: &[(u8, usize, f64)]) -> &mut Turn {
        self.turn_with(&[], Some(ball), play, hits)
    }

    /// The next turn: at its aim the damage left on balls in the turn before goes off (`off`: each the ball, the ball
    /// that left it and the HP), then `ball` shoots `play` (`None` where nobody shoots), landing `hits` (each the
    /// eighth, the ball and the HP) in order, along one way that touches what it hits, or cover where it hits nothing.
    /// A hit takes at most what its ball has; the hit that leaves a side with no ball wins the match, and no hit may
    /// come after it.
    fn turn_with(
        &mut self,
        off: &[(usize, usize, f64)],
        ball: Option<usize>,
        play: Play,
        hits: &[(u8, usize, f64)],
    ) -> &mut Turn {
        let c = self.m.clock;
        let n = u32::try_from(self.m.turns.len()).expect("a few turns") + 1;
        let side = if n % 2 == 1 {
            self.m.opener
        } else {
            self.m.opener.other()
        };
        if let Some(b) = ball {
            assert_eq!(
                self.m.balls[b].side, side,
                "turn {n}: ball {b} is not of the side whose turn it is"
            );
        }
        let mut turn = Turn {
            ball,
            play,
            ..Turn::new(n, side, &c)
        };
        for &(target, by, damage) in off {
            self.land(&mut turn, c.t_aim(n), target, by, n - 1, damage);
        }
        if let Some(shooter) = ball {
            for &(slot, target, damage) in hits {
                self.land(&mut turn, c.eighth(n, slot), target, shooter, n, damage);
            }
            let contacts = if hits.is_empty() {
                vec![(0.5, 0)]
            } else {
                hits.iter().map(|&(slot, ..)| (1.0, slot)).collect()
            };
            turn.traces.push(Trace {
                flight: Flight::Straight,
                path: Path {
                    pts: Vec::new(),
                    back_from: None,
                },
                contacts,
                from: None,
            });
        }
        turn.hp = self.hp.clone();
        self.m.turns.push(turn);
        self.m.turns.last_mut().expect("the turn")
    }

    /// The last turn gave `ball` back `hp` on its one (a rewind).
    fn heal(&mut self, ball: usize, hp: f64) {
        self.hp[ball] += hp;
        let turn = self.m.turns.last_mut().expect("a turn");
        turn.status.push(Status {
            t: turn.t_one,
            ball,
            what: StatusKind::Healed(hp),
        });
        turn.hp[ball] = self.hp[ball];
    }

    /// `full` from the ball `by`'s shot of turn `from_turn` lands on `ball` at `t`, in `turn`: at most what the ball has
    /// comes off it.
    fn land(&mut self, turn: &mut Turn, t: f64, ball: usize, by: usize, from_turn: u32, full: f64) {
        assert!(self.m.winner.is_none(), "turn {}: a hit after the K.O.", turn.n);
        let damage = full.min(self.hp[ball]);
        self.hp[ball] -= damage;
        let side = self.m.balls[ball].side;
        turn.hits.push(Hit {
            t,
            ball,
            by,
            from_turn,
            damage,
            friendly: self.m.balls[by].side == side,
            popped: self.hp[ball] <= 0.0,
            shielded: false,
            full,
            ..Hit::default()
        });
        let left = (self.m.balls.iter().zip(&self.hp)).any(|(b, &hp)| b.side == side && hp > 0.0);
        if !left {
            (self.m.winner, self.m.ko_turn, self.m.t_ko) = (Some(side.other()), Some(turn.n), Some(t));
        }
    }
}

/// What [`base`] changes, each to break one of the four rules.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    /// The base match.
    None,
    /// TUBA's hits on turns 4 and 10 are softer, so the lead never changes hands.
    Quiet,
    /// TUBA's first shot is its second ball's, so its first never shoots before it pops.
    Silent,
    /// TRUMPET shoots a plain shot in place of its LV3.
    NoLv3,
}

/// The base match, 2 a side on a clock of `bars` bars, with `change`. At 31 bars it fits: TRUMPET (balls 0 and 1)
/// leads from turn 1; TUBA (balls 2 and 3) takes the lead on turn 4; TRUMPET takes it back on turn 5, popping ball 2
/// and hitting its own ball 1 on the way; TUBA's shot on turn 6 leaves 60 on ball 0 to go off at turn 7's aim; TUBA
/// loses turn 8 (its last ball is frozen); TRUMPET's turn 9, its second FANFARE, only hits cover; TUBA takes the lead
/// on turn 10, popping ball 0; TRUMPET takes it for good on turn 11, through a hole it opened; TUBA's turn 12 is a
/// rewind; and TRUMPET pops ball 3 on the third eighth of turn 13, its K.O. turn. Each side fires its LV2, its LV3 and
/// its low special: seven special turns in all.
fn base(bars: u32, change: Change) -> Match {
    let (a1, a2, b1, b2) = (0, 1, 2, 3);
    let hard = |hard: f64, soft: f64| if change == Change::Quiet { soft } else { hard };
    let mut s = Script::new(bars, 2);
    s.turn(a1, Play::Shot, &[(0, b1, 120.0)]);
    let first = if change == Change::Silent { b2 } else { b1 };
    s.turn(first, Play::Shot, &[(0, a1, 100.0)]);
    s.turn(a2, Play::Shot, &[(0, b2, 30.0)]);
    let both = [(0, a1, hard(150.0, 20.0)), (2, a2, hard(150.0, 20.0))];
    s.turn(b2, special(Level::Lv2, "OOMPAH"), &both);
    s.turn(a1, special(Level::Lv2, "FANFARE"), &[(0, b1, 400.0), (1, a2, 50.0)]);
    s.turn(b2, Play::Shot, &[(0, a1, 50.0)]);
    let lv3 = if change == Change::NoLv3 {
        Play::Shot
    } else {
        special(Level::Lv3, "HIGH C")
    };
    s.turn_with(&[(a1, b2, 60.0)], Some(a2), lv3, &[(0, b2, 200.0)]);
    s.turn_with(&[], None, Play::Lost, &[]);
    s.turn(a1, special(Level::Lv2, "FANFARE"), &[]);
    let pop = [(0, a1, 400.0), (1, a2, hard(100.0, 40.0))];
    s.turn(b2, special(Level::Lv3, "BIG BRASS"), &pop);
    s.turn(a2, special(Level::Low, "LAST CALL"), &[(0, b2, 150.0)]);
    s.turn(b2, special(Level::Low, "UNDERTOW"), &[]).traces.clear();
    s.heal(b2, 150.0);
    s.turn(a2, Play::Shot, &[(0, b2, 100.0), (2, b2, 200.0)]);
    assert_eq!((s.m.winner, s.m.ko_turn), (Some(Side::A), Some(13)));
    s.m
}

/// The base match's whole story. The K.O. landed on turn 13's third eighth and counts on the turn's one. The lead changes four times (a lead within 50 HP stays where it was); the ribbon is the totals'
/// difference over 10 after every hit, the damage going off at turn 7's aim included. TRUMPET ends on 200 of 1000.
/// Each side's specials are listed at their first use, and the low specials by name. Each turn's mark counts what its
/// shot did: turn 6's the 60 that went off on turn 7, turn 5's its friend's 50; turn 8 lost, turn 9 only hit cover.
#[test]
fn story_of_a_scripted_match() {
    let m = base(31, Change::None);
    let c = m.clock;
    let e = |n, k| c.eighth(n, k);
    let mark = |n: u32, side: u8, ball: u8, damage: f64| TurnMark {
        t: c.t_one(n),
        side,
        ball,
        damage,
        friendly: 0.0,
        pops: 0,
        own_pops: 0,
        glasses: 0,
        struck: None,
        special: None,
        ko: false,
        cover_only: false,
        lost: false,
    };
    let sp = |level: u8, name: &str| Some((level, name.to_string()));
    let firsts = vec![
        (c.t_one(4), 1, "OOMPAH".to_string()),
        (c.t_one(5), 0, "FANFARE".to_string()),
        (c.t_one(7), 0, "HIGH C".to_string()),
        (c.t_one(10), 1, "BIG BRASS".to_string()),
        (c.t_one(11), 0, "LAST CALL".to_string()),
        (c.t_one(12), 1, "UNDERTOW".to_string()),
    ];
    #[rustfmt::skip]
    let lead = vec![
        (e(1, 0), 12.0), (e(2, 0), 2.0), (e(3, 0), 5.0), (e(4, 0), -10.0), (e(4, 2), -25.0), (e(5, 0), 13.0),
        (e(5, 1), 8.0), (e(6, 0), 3.0), (c.t_aim(7), -3.0), (e(7, 0), 17.0), (e(10, 0), 3.0), (e(10, 1), -7.0),
        (e(11, 0), 8.0), (e(13, 0), 3.0), (e(13, 2), 20.0),
    ];
    let mut want = Story {
        seed: 7,
        winner: Some(0),
        t_ko: Some(c.t_one(13)),
        lead_changes: 4,
        lc_t: vec![e(4, 0), e(5, 0), e(10, 1), e(11, 0)],
        winner_hp: 20.0,
        firsts: firsts.clone(),
        caps: firsts,
        max_gap: 0.0,
        lows: vec!["LAST CALL".to_string(), "UNDERTOW".to_string()],
        lead,
        turns: vec![
            mark(1, 0, 0, 120.0),
            mark(2, 1, 0, 100.0),
            mark(3, 0, 1, 30.0),
            TurnMark {
                special: sp(2, "OOMPAH"),
                ..mark(4, 1, 1, 300.0)
            },
            TurnMark {
                friendly: 50.0,
                pops: 1,
                special: sp(2, "FANFARE"),
                ..mark(5, 0, 0, 430.0)
            },
            mark(6, 1, 1, 110.0),
            TurnMark {
                special: sp(3, "HIGH C"),
                ..mark(7, 0, 1, 200.0)
            },
            TurnMark {
                lost: true,
                ..mark(8, 1, 0, 0.0)
            },
            TurnMark {
                special: sp(2, "FANFARE"),
                cover_only: true,
                ..mark(9, 0, 0, 0.0)
            },
            TurnMark {
                pops: 1,
                special: sp(3, "BIG BRASS"),
                ..mark(10, 1, 1, 240.0)
            },
            TurnMark {
                special: sp(0, "LAST CALL"),
                ..mark(11, 0, 1, 150.0)
            },
            TurnMark {
                special: sp(0, "UNDERTOW"),
                ..mark(12, 1, 1, 0.0)
            },
            TurnMark {
                pops: 1,
                ko: true,
                ..mark(13, 0, 1, 270.0)
            },
        ],
    };
    // the ball each turn's hardest hit fell on: the first of two as hard (turn 4), and what goes off later counts (turn 6)
    let (a1, a2, b1, b2) = (Some((0, 0)), Some((0, 1)), Some((1, 0)), Some((1, 1)));
    let struck = [b1, a1, b2, a1, b1, a1, b2, None, None, a1, b2, None, b2];
    for (mark, ball) in want.turns.iter_mut().zip(struck) {
        mark.struck = ball;
    }
    assert!(
        !struck.contains(&a2),
        "TRUMPET's second ball takes the softer hit of every turn that hits it"
    );
    assert_eq!(bar_story(&m), want);
    assert_eq!(m.t_ko, Some(e(13, 2)), "it landed later than it counts");
}

/// The base match fits, and each of the four rules alone keeps a match that breaks it out, with its own miss in plain
/// words: the K.O. outside the window (the same match at 29 bars, where turn 13's one is at 54.7 s), fewer lead changes
/// than two, a ball that never shot, a side that never fired its LV3.
#[test]
fn fits_needs_all_four() {
    let sheet = BarSheet::new();
    let want = BarSheet {
        t_ko: (48.5, 53.5),
        min_lead_changes: 2,
        hp_x: 10.0,
    };
    assert_eq!((&sheet, BarSheet::default()), (&want, want.clone()));
    // - 3 x 2 turns that hurt nobody - 3 x 2 specials that did not + 1.5 x 2 turns that hurt two balls + 3 (the HP lead
    // changed at 43.3 s) + 200 / 40 (the last blow) - 0.5 x |51.16 - 51|; the winner was never behind in balls
    let c = judge(&base(31, Change::None), &sheet);
    assert_eq!(c.seed, 7);
    let fit = Verdict {
        fits: true,
        score: -1.08,
        misses: vec![],
    };
    assert_eq!(c.verdict, fit);
    for (m, miss) in [
        (base(29, Change::None), "K.O. at 54.7 s (needs 48.5 to 53.5 s)"),
        (base(31, Change::Quiet), "0 lead changes (needs 2)"),
        (base(31, Change::Silent), "a TUBA ball never shot"),
        (base(31, Change::NoLv3), "TRUMPET never fired its LV3"),
    ] {
        let v = judge(&m, &sheet).verdict;
        assert!(!v.fits, "{miss}");
        assert_eq!(v.misses, [miss]);
    }
}

/// The score picks the better story: what it counts of a match ([`Moments`]), one thing at a time on the same story. An
/// empty turn costs, and one spent on a special twice as much; a shot that hurts or pops two balls, a winner who was
/// behind, a lead in balls that changes sides, a big last blow and one by a special all count for a match, up to their
/// limits; a special fired a third time costs.
#[test]
fn the_score_counts_what_a_viewer_remembers() {
    let sheet = BarSheet::new();
    let m = base(31, Change::None);
    let st = bar_story(&m);
    let (names, plain) = (&m.names, Moments::default());
    let shot = bf_barfight::moments::Shot {
        turn: 0,
        side: Side::A,
        special: None,
        dealt: 100.0,
        balls: 1,
        pops: 0,
        standing: 3,
        last_slot: 0,
        stayed: None,
    };
    let nothing = bf_barfight::moments::Shot { dealt: 0.0, ..shot };
    let special = Some(Level::Lv2);
    let of = |moments: Moments| {
        let p = Played {
            names,
            silent: [0, 0],
            fired: [[1, 1, 0]; 2],
            moments,
        };
        verdict(&st, &p, &sheet).score
    };
    let base = of(plain.clone());
    let shots = |shots: Vec<bf_barfight::moments::Shot>| Moments { shots, ..plain.clone() };
    for (what, moments, worth) in [
        ("a shot that hits", shots(vec![shot]), 0.0),
        ("a turn that does nothing", shots(vec![nothing]), -3.0),
        (
            "a wasted special",
            shots(vec![bf_barfight::moments::Shot { special, ..nothing }]),
            -6.0,
        ),
        (
            "two balls hurt",
            shots(vec![bf_barfight::moments::Shot { balls: 2, ..shot }]),
            1.5,
        ),
        (
            "... six times",
            shots(vec![bf_barfight::moments::Shot { balls: 2, ..shot }; 6]),
            6.0,
        ),
        (
            "two pops in one shot",
            shots(vec![bf_barfight::moments::Shot { pops: 2, ..shot }]),
            4.0,
        ),
        (
            "behind by a ball",
            Moments {
                behind: 1,
                ..plain.clone()
            },
            3.0,
        ),
        (
            "behind by three",
            Moments {
                behind: 3,
                ..plain.clone()
            },
            6.0,
        ),
        (
            "the lead in balls, five times",
            Moments {
                ball_leads: 5,
                ..plain.clone()
            },
            6.0,
        ),
        (
            "a last blow of 100",
            Moments {
                ko_number: 100.0,
                ..plain.clone()
            },
            2.5,
        ),
        (
            "... of 400",
            Moments {
                ko_number: 400.0,
                ..plain.clone()
            },
            5.0,
        ),
        (
            "a special ends it",
            Moments {
                ko_by_special: true,
                ..plain.clone()
            },
            2.0,
        ),
        (
            "a special fired twice",
            Moments {
                same_special: 2,
                ..plain.clone()
            },
            0.0,
        ),
        (
            "... four times",
            Moments {
                same_special: 4,
                ..plain.clone()
            },
            -4.0,
        ),
    ] {
        assert!((of(moments) - base - worth).abs() < 1e-9, "{what}");
    }
}

/// Every rule a match breaks says so, in the order K.O., lead changes, balls, specials (side A's first, LV2 before
/// LV3), and a K.O. time never shows a value inside the window; a match with no K.O. says only that.
#[test]
fn misses_come_in_order_in_plain_words() {
    let sheet = BarSheet::new();
    let m = base(31, Change::None);
    let mut st = bar_story(&m);
    st.t_ko = Some(47.3);
    st.lead_changes = 1;
    let p = Played {
        names: &m.names,
        silent: [0, 2],
        fired: [[2, 0, 0], [0, 0, 1]],
        moments: Moments::default(),
    };
    let v = verdict(&st, &p, &sheet);
    assert!(!v.fits);
    assert_eq!(
        v.misses,
        [
            "K.O. at 47.3 s (needs 48.5 to 53.5 s)",
            "1 lead change (needs 2)",
            "2 TUBA balls never shot",
            "TRUMPET never fired its LV3",
            "TUBA never fired its LV2",
            "TUBA never fired its LV3",
        ]
    );
    for (t, shown) in [(48.47, "48.47"), (48.499, "48.499"), (53.54, "53.54"), (60.0, "60.0")] {
        st.t_ko = Some(t);
        let v = verdict(&st, &p, &sheet);
        assert_eq!(v.misses[0], format!("K.O. at {shown} s (needs 48.5 to 53.5 s)"));
    }
    (st.winner, st.t_ko) = (None, None);
    assert_eq!(verdict(&st, &p, &sheet).misses, ["no K.O."]);
}

/// A duel at 28 bars, whose K.O. turn is 12 (TUBA's): TRUMPET leads from turn 1, TUBA takes the lead on turn 6 and
/// wins on turn 12 with a blow of 100, with 600 of its 1000 HP left in the `stomp`, 50 in the close one. Both fire their
/// LV2 and LV3, and neither its low special. Either way the lead changes hands once, on turn 6: after it TRUMPET never
/// gets more than 50 HP ahead.
fn comeback(stomp: bool) -> Match {
    let (a_hits, b_hits) = if stomp {
        (
            [150.0, 100.0, 50.0, 50.0, 25.0, 25.0],
            [100.0, 200.0, 250.0, 100.0, 250.0, 100.0],
        )
    } else {
        (
            [150.0, 100.0, 100.0, 250.0, 200.0, 150.0],
            [100.0, 200.0, 250.0, 200.0, 150.0, 100.0],
        )
    };
    let plays = [
        Play::Shot,
        Play::Shot,
        special(Level::Lv2, "FANFARE"),
        special(Level::Lv2, "OOMPAH"),
        Play::Shot,
        special(Level::Lv3, "BIG BRASS"),
        special(Level::Lv3, "HIGH C"),
        Play::Shot,
        Play::Shot,
        Play::Shot,
        Play::Shot,
        Play::Shot,
    ];
    let mut s = Script::new(28, 1);
    for (k, play) in plays.into_iter().enumerate() {
        let (ball, target, damage) = if k % 2 == 0 {
            (0, 1, a_hits[k / 2])
        } else {
            (1, 0, b_hits[k / 2])
        };
        s.turn(ball, play, &[(0, target, damage)]);
    }
    assert_eq!((s.m.winner, s.m.ko_turn), (Some(Side::B), Some(12)));
    s.m
}

/// The score has no close-finish term (design 8.3): a stomp ranks as a close finish does. TUBA wins the two duels on
/// 600 and on 50 of its 1000 HP, otherwise alike (the same turns, lead change, last blow and K.O.): the same verdict. So
/// do two stories alike but for the winner's HP.
#[test]
fn stomp_scores_like_a_close_one() {
    let sheet = BarSheet::new();
    let (stomp, close) = (judge(&comeback(true), &sheet), judge(&comeback(false), &sheet));
    assert_eq!((stomp.story.winner_hp, close.story.winner_hp), (60.0, 5.0));
    assert_eq!(
        (stomp.story.lead_changes, &stomp.story.lc_t, stomp.story.t_ko),
        (close.story.lead_changes, &close.story.lc_t, close.story.t_ko)
    );
    assert_eq!(stomp.verdict, close.verdict);
    // 100 / 40 (the last blow) - 0.5 x |52.29 - 51|
    assert_eq!(stomp.verdict.score, 1.86);
    let m = comeback(true);
    let (mut st, p) = (bar_story(&m), played(&m));
    for hp in [60.0, 5.0, 0.1, 100.0] {
        st.winner_hp = hp;
        assert_eq!(verdict(&st, &p, &sheet), stomp.verdict, "{hp}");
    }
}

/// The desk's "Also accept 1 lead change" (a sheet asking for 1) lets a match with one lead change fit, which the
/// design's sheet keeps out for that alone; the score is the same either way.
#[test]
fn one_lead_change_fallback() {
    let m = comeback(true);
    assert_eq!(bar_story(&m).lead_changes, 1);
    let two = judge(&m, &BarSheet::new()).verdict;
    assert!(!two.fits);
    assert_eq!(two.misses, ["1 lead change (needs 2)"]);
    let sheet = BarSheet {
        min_lead_changes: 1,
        ..BarSheet::new()
    };
    let one = judge(&m, &sheet).verdict;
    assert!(one.fits && one.misses.is_empty(), "{one:?}");
    assert_eq!(one.score, two.score);
}

/// A duel on a clock of `bars` bars, side A opening, each ball hitting the other for 10 on the one of turns 1 to
/// `turns`.
fn sparring(bars: u32, turns: u32) -> Script {
    let mut s = Script::new(bars, 1);
    for n in 1..=turns {
        let (ball, target) = if n % 2 == 1 { (0, 1) } else { (1, 0) };
        s.turn(ball, Play::Shot, &[(0, target, 10.0)]);
    }
    s
}

/// A late K.O. counts in its turn: one on a late eighth of the hit bar by the turn's one; one made by damage left to go
/// off at the next turn's aim by when it lands there, a bar before that turn's one, and in the mark of the turn that
/// left it. At 31 bars, whose K.O. turn is 13, damage left on turn 13 that pops TUBA's last ball at turn 14's aim, 53.13
/// s, counts, though turn 14's one (55.1 s) is past the window; at 32 bars, damage left on turn 12 that pops TRUMPET's at
/// turn 13's aim, 47.66 s, does not, though turn 13's one is in the window.
#[test]
fn late_pending_ko_counts_in_its_turn() {
    let sheet = BarSheet::new();
    let window = |t: f64| (48.5..=53.5).contains(&t);
    let ko_miss = |m: &Match| {
        let misses = judge(m, &sheet).verdict.misses;
        misses.into_iter().find(|w| w.starts_with("K.O.") || w == "no K.O.")
    };

    // the sixth eighth of turn 13 at 30 bars, at 54.1 s, on the turn's one at 52.87 s
    let mut s = sparring(30, 12);
    s.turn(0, Play::Shot, &[(0, 1, 10.0), (5, 1, 1000.0)]);
    let c = s.m.clock;
    assert!(!window(s.m.t_ko.expect("a K.O.")));
    assert_eq!(bar_story(&s.m).t_ko, Some(c.t_one(13)));
    assert_eq!(ko_miss(&s.m), None);

    // damage left on turn 13 at 31 bars goes off at turn 14's aim and pops TUBA's ball: the K.O. counts when it lands
    let mut s = sparring(31, 12);
    s.turn(0, Play::Shot, &[(0, 1, 10.0)]);
    s.turn_with(&[(1, 0, 2000.0)], None, Play::Over, &[]);
    let (m, c) = (&s.m, s.m.clock);
    assert_eq!(
        (m.winner, m.ko_turn, m.t_ko),
        (Some(Side::A), Some(14), Some(c.t_aim(14)))
    );
    assert!(window(c.t_aim(14)) && !window(c.t_one(14)));
    let st = bar_story(m);
    assert_eq!((st.winner, st.t_ko), (Some(0), Some(c.t_aim(14))));
    assert_eq!(ko_miss(m), None);
    // in the mark of turn 13, which left it: its 10 and the 930 that went off; turn 14, the K.O.'s, has none
    assert_eq!(st.turns.len(), 13);
    let left = &st.turns[12];
    assert_eq!((left.t, left.damage, left.pops, left.ko), (c.t_one(13), 940.0, 1, true));
    assert!(st.turns[..12].iter().all(|k| !k.ko && k.pops == 0));

    // damage left on turn 12 at 32 bars goes off at turn 13's aim, 47.66 s, and pops TRUMPET's ball: too early
    let mut s = sparring(32, 12);
    s.turn_with(&[(0, 1, 2000.0)], None, Play::Over, &[]);
    let (m, c) = (&s.m, s.m.clock);
    assert!(window(c.t_one(13)) && !window(c.t_aim(13)));
    let st = bar_story(m);
    assert_eq!((st.winner, st.t_ko), (Some(1), Some(c.t_aim(13))));
    assert_eq!(ko_miss(m).as_deref(), Some("K.O. at 47.7 s (needs 48.5 to 53.5 s)"));
    assert_eq!(st.turns.len(), 12);
    assert_eq!((st.turns[11].damage, st.turns[11].ko), (950.0, true));
}

/// A shot's pops and the damage it left count in its turn: TRUMPET's blast on turn 1 pops a TUBA ball and its own (two
/// in one, and friendly fire); TUBA's shot on turn 2 leaves damage on TRUMPET's last ball that pops it at turn 3's aim:
/// the K.O., in turn 2's mark. The lead TUBA takes there is its first change of hands.
#[test]
fn a_shot_counts_its_pops_and_the_damage_it_left() {
    let mut s = Script::new(30, 2);
    s.turn(0, Play::Shot, &[(0, 2, 500.0), (0, 1, 500.0)]);
    s.turn(3, Play::Shot, &[(0, 0, 50.0)]);
    s.turn_with(&[(0, 3, 450.0)], None, Play::Over, &[]);
    let (m, c) = (&s.m, s.m.clock);
    let st = bar_story(m);
    assert_eq!((st.winner, st.t_ko, st.winner_hp), (Some(1), Some(c.t_aim(3)), 50.0));
    assert_eq!((st.lead_changes, &st.lc_t), (1, &vec![c.t_aim(3)]));
    let marks: Vec<_> = (st.turns.iter())
        .map(|k| (k.side, k.ball, k.damage, k.friendly, k.pops, k.own_pops, k.ko))
        .collect();
    assert_eq!(
        marks,
        [(0, 0, 1000.0, 500.0, 2, 1, false), (1, 1, 500.0, 0.0, 1, 0, true)]
    );
}

/// A match the clock's turns run out on has no winner and no K.O. time, and says only "no K.O."; its winner's HP is
/// the story's full 100. A record with half a K.O. (which the engine never writes) has neither either.
#[test]
fn a_match_with_no_ko() {
    let s = sparring(25, 12);
    assert_eq!(s.m.clock.max_turns(), 12);
    let c = judge(&s.m, &BarSheet::new());
    assert_eq!((c.story.winner, c.story.t_ko, c.story.winner_hp), (None, None, 100.0));
    assert_eq!(c.story.turns.len(), 12);
    // - 0.5 x |99 - 51|
    let none = Verdict {
        fits: false,
        score: -24.0,
        misses: vec!["no K.O.".to_string()],
    };
    assert_eq!(c.verdict, none);
    let mut half = s.m.clone();
    half.winner = Some(Side::A);
    let st = bar_story(&half);
    assert_eq!((st.winner, st.t_ko), (None, None));
    (half.winner, half.ko_turn, half.t_ko) = (None, Some(11), Some(50.0));
    let st = bar_story(&half);
    assert_eq!((st.winner, st.t_ko), (None, None));
}

/// The set-up of a Bar Fight of `a` against `b`, `balls` a side, on a clock of exactly `bars` bars, with `cover`.
fn setup(a: &str, b: &str, balls: u8, bars: u32, cover: f64, seed: u64) -> Setup {
    Setup {
        names: [a.to_string(), b.to_string()],
        kits: [kit(a).expect("a kit"), kit(b).expect("a kit")],
        bar: BarSettings { balls, cover, mix: 0.5 },
        clock: clock(bars),
        handicap: [1.0, 1.0],
        dmg_scale: 1.0,
        seed,
    }
}

/// The engine's matches: the search's record (without what only the picture draws) tells the same story as the whole
/// one, [`fight_bar`] is that match judged, and every story holds together: a winner exactly with a K.O. time, on the
/// K.O. turn's one or, for damage going off, at the aim; a mark for every turn but one the match ended at the aim of;
/// the marks adding up every hit and pop; the K.O. in the last mark; a ribbon point for every hit; the winner's HP its
/// side's total over 10.
#[test]
fn the_engines_matches_tell_their_story_either_way() {
    let sheet = BarSheet::new();
    let (mut fits, mut broken) = (0, 0);
    for (a, b, balls, bars, cover) in [
        ("TRUMPET", "TUBA", 3, 30, 0.5),
        ("FLUTE", "CLARINET", 1, 24, 0.0),
        ("TUBA", "FLUTE", 4, 44, 1.0),
    ] {
        for seed in 1..=20 {
            let what = format!("{a} v {b}, {balls} a side, {bars} bars, seed {seed}");
            let setup = setup(a, b, balls, bars, cover, seed);
            let m = run(&setup, true);
            let st = bar_story(&m);
            assert_eq!(bar_story(&run(&setup, false)), st, "{what}");
            let c = fight_bar(&setup, &sheet).expect("a Bar Fight");
            assert_eq!((c.seed, &c), (seed, &judge(&m, &sheet)), "{what}");
            fits += usize::from(c.verdict.fits);

            assert_eq!(st.winner, m.winner.map(Side::index), "{what}");
            assert_eq!(st.winner.is_some(), st.t_ko.is_some(), "{what}");
            let over = m.turns.last().is_some_and(|t| t.play == Play::Over);
            if let (Some(n), Some(t)) = (m.ko_turn, st.t_ko) {
                let counts = if over {
                    m.t_ko.expect("a K.O.")
                } else {
                    m.clock.t_one(n)
                };
                assert_eq!(t, counts, "{what}");
            }
            assert_eq!(st.turns.len(), m.turns.len() - usize::from(over), "{what}");
            let hits: Vec<&Hit> = m.turns.iter().flat_map(|t| &t.hits).collect();
            let (all, marked): (f64, f64) = (
                hits.iter().map(|h| h.damage).sum(),
                st.turns.iter().map(|k| k.damage).sum(),
            );
            assert!((all - marked).abs() < 1e-6, "{what}: {all} against {marked}");
            let pops = st.turns.iter().map(|k| usize::from(k.pops)).sum::<usize>();
            assert_eq!(pops, hits.iter().filter(|h| h.popped).count(), "{what}");
            // the glasses that broke with the ball still in: with one or two a side only, and each once
            let broke = (m.turns.iter().flat_map(|t| &t.status)).filter(|s| s.what == StatusKind::Shell);
            let glasses = st.turns.iter().map(|k| usize::from(k.glasses)).sum::<usize>();
            assert_eq!(glasses, broke.count(), "{what}");
            assert!(balls <= 2 || glasses == 0, "{what}: {glasses} glasses");
            broken += glasses;
            let kos: Vec<usize> = (0..st.turns.len()).filter(|&i| st.turns[i].ko).collect();
            let last = st.turns.len().checked_sub(1);
            assert_eq!(kos, st.winner.and(last).into_iter().collect::<Vec<_>>(), "{what}");
            let times: Vec<f64> = hits.iter().map(|h| h.t).collect();
            assert_eq!(st.lead.iter().map(|l| l.0).collect::<Vec<_>>(), times, "{what}");
            if let (Some(w), Some(end)) = (m.winner, m.turns.last()) {
                let total: f64 = (m.balls.iter().zip(&end.hp))
                    .filter(|(b, _)| b.side == w)
                    .map(|(_, hp)| hp)
                    .sum();
                assert_eq!(st.winner_hp, total / 10.0, "{what}");
            }
            assert_eq!(st.caps, st.firsts, "{what}");
        }
    }
    assert!(broken > 0, "a duel breaks glasses");
    println!("{fits} of 60 matches fit");
}

/// The search is one match after another, whatever the workers and their blocks: the shortlist, the seeds checked and
/// why it ended are those of a plain loop over the seeds, for 1, 2, 4 and 23 workers, whether it ends on a fit in the
/// middle of a block, at the last of its seeds, or on its way over several blocks.
#[test]
fn a_bar_fights_search_is_one_match_after_another() {
    use std::sync::atomic::AtomicBool;

    use crate::{SearchEnd, SearchOpts, SearchResult, search_by, shortlist};

    let sheet = BarSheet::new();
    let base = setup("TRUMPET", "TUBA", 3, 33, 0.5, 0);
    let fight = |seed: u64| fight_bar(&Setup { seed, ..base.clone() }, &sheet);
    let plain = |from: u64, stop_fits: usize, max_seeds: u64| {
        let (mut candidates, mut fits, mut checked) = (Vec::new(), 0, 0);
        while fits < stop_fits && checked < max_seeds {
            let c = fight(from + checked).expect("a Bar Fight");
            fits += usize::from(c.verdict.fits);
            checked += 1;
            candidates.push(c);
        }
        shortlist(&mut candidates);
        let end = if fits == stop_fits {
            SearchEnd::Full
        } else {
            SearchEnd::OutOfSeeds
        };
        SearchResult {
            candidates,
            checked,
            end,
        }
    };
    for (from, stop_fits, max_seeds) in [(1, 1, 5000), (1, 12, 5000), (70, 200, 333), (513, 200, 512)] {
        let want = plain(from, stop_fits, max_seeds);
        for workers in [1, 2, 4, 23] {
            let what = format!("from {from}, {stop_fits} fits, {max_seeds} seeds, {workers} workers");
            let opts = SearchOpts {
                from,
                stop_fits,
                max_seeds: Some(max_seeds),
                workers,
            };
            let got = search_by(&fight, &opts, &|_| {}, &AtomicBool::new(false));
            assert_eq!((got.checked, &got.end), (want.checked, &want.end), "{what}");
            assert_eq!(got, want, "{what}");
        }
    }
}

/// A set-up whose handicap or damage scale is no finite number is refused in words, before any match.
#[test]
fn fight_bar_refuses_what_is_no_number() {
    let sheet = BarSheet::new();
    let ok = setup("TRUMPET", "TUBA", 3, 30, 0.5, 1);
    for (handicap, dmg_scale, words) in [
        ([f64::NAN, 1.0], 1.0, "TRUMPET's handicap NaN is not a finite number"),
        ([1.0, f64::INFINITY], 1.0, "TUBA's handicap inf is not a finite number"),
        ([1.0, 1.0], f64::NAN, "the damage scale NaN is not a finite number"),
    ] {
        let bad = Setup {
            handicap,
            dmg_scale,
            ..ok.clone()
        };
        assert_eq!(fight_bar(&bad, &sheet).expect_err(words), words);
    }
}

/// Bar Fight's balance aims at half the wins and at a mean K.O. on the K.O. turns' ones (a match with no K.O. at the
/// video's end), in the band at 40 to 60 % and a bar either way: at 28 bars turn 12's two bars round its one at
/// 52.29 s; at 32 bars, which has two K.O. turns, from turn 13's one to turn 14's. Its search runs six rounds and
/// reports the measured handicap nearest the band's middle (ruling R44).
#[test]
fn the_balance_aims_at_the_ko_turns() {
    let c = clock(28);
    assert_eq!(ko_turns(&c), [12]);
    let one = c.t_one(12);
    let want = BalanceTarget {
        win_share: 0.5,
        ko: one,
        ko_by: KoBy::Mean,
        band_win: (0.40, 0.60),
        band_ko: (one - c.bar, one + c.bar),
        no_ko: Some(61.0),
        rounds: 6,
        pick: Pick::BestMeasured,
    };
    let t = bar_balance_target(&c);
    assert_eq!(t, want);
    assert!((t.ko - 52.29).abs() < 0.005, "{}", t.ko);
    assert!((t.band_ko.0 - c.t_aim(12)).abs() < 1e-9 && (t.band_ko.1 - c.t_end(12)).abs() < 1e-9);

    let c = clock(32);
    assert_eq!(ko_turns(&c), [13, 14]);
    let t = bar_balance_target(&c);
    assert_eq!(t.ko, (c.t_one(13) + c.t_one(14)) / 2.0);
    assert!((t.ko - 51.47).abs() < 0.005, "{}", t.ko);
    assert!((t.band_ko.0 - c.t_one(13)).abs() < 1e-9 && (t.band_ko.1 - c.t_one(14)).abs() < 1e-9);
    assert_eq!(
        (t.win_share, t.ko_by, t.band_win, t.no_ko, t.rounds, t.pick),
        (0.5, KoBy::Mean, (0.40, 0.60), Some(61.0), 6, Pick::BestMeasured)
    );

    // no Bar Fight is played at 18 bars, which has no K.O. turn: the aim is turn 10.5's one, between 10's and 11's
    let c = clock(18);
    assert!(ko_turns(&c).is_empty());
    assert!((bar_balance_target(&c).ko - 21.0 * c.bar).abs() < 1e-9);
}

/// The sample's pairing balances (ruling R44): three TRUMPETs against three TUBAs with the sample's cover, mix and
/// tempo (`studio/fights/bar/trumpet_vs_tuba.toml`), balanced from no handicap (as `ballfight balance --write` gave the
/// sample its handicap), lands in Bar Fight's band. The search runs six rounds of seven steps; its answer is the measured handicap nearest
/// the band's middle, rounded to 2 decimals and fought again on the steps' matches before the 3,000 matches of its
/// confirmation; the progress counts every measurement, the roundings it did not need to try included. Release only:
/// about 22,000 matches.
#[test]
#[cfg_attr(debug_assertions, ignore = "about 22,000 matches: run with --release")]
fn bar_balance_lands_in_band() {
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    use crate::balance::{BALANCE_SEED0, BalancePlan, BalanceProgress, auto_balance_by, in_band_for};

    let ff = bf_core::fightfile::FightFile::parse(include_str!("../../../../fights/bar/trumpet_vs_tuba.toml"))
        .expect("the sample");
    let base = Setup::from_fight_file(&ff, 0).expect("the sample is a Bar Fight");
    assert_eq!(
        (
            &base.names,
            base.bar.balls,
            base.bar.cover,
            base.bar.mix,
            base.clock.bars
        ),
        (&["TRUMPET".to_string(), "TUBA".to_string()], 3, 0.5, 0.5, 30)
    );
    let (target, sheet) = (bar_balance_target(&base.clock), BarSheet::new());
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    // the handicap of each measurement on the steps' matches, in order, and the progress heard
    let (asked, heard) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
    let started = std::time::Instant::now();
    let r = auto_balance_by(
        &BalancePlan::default(),
        &target,
        &|h, seed| {
            if seed == BALANCE_SEED0 {
                asked.lock().unwrap().push(h);
            }
            fight_bar(
                &Setup {
                    handicap: h,
                    seed,
                    ..base.clone()
                },
                &sheet,
            )
        },
        [1.0, 1.0],
        workers,
        &|p| heard.lock().unwrap().push(p),
        &AtomicBool::new(false),
    )
    .expect("a balance");
    let c = &r.confirm;
    println!(
        "TRUMPET v TUBA, 3 a side: {:?}, TRUMPET wins {:.1} % of {} decided, mean K.O. {:.2} s (band {:.2} to {:.2}), \
         no K.O. {:.1} %, fit {:.2} %; {} measurements in {:.1} s on {workers} workers",
        r.handicap,
        100.0 * c.win_share,
        c.decided,
        target.ko_of(c),
        target.band_ko.0,
        target.band_ko.1,
        100.0 * c.no_ko_share,
        100.0 * c.fit_rate,
        heard.lock().unwrap().len(),
        started.elapsed().as_secs_f64(),
    );
    assert!(r.in_band && in_band_for(c, &target), "{:?}: {c:?}", r.handicap);
    assert_eq!(c.n, 3_000);
    for h in r.handicap {
        assert_eq!(h, round_nd(h, 2));
    }
    // six rounds, A B A B A B, of seven steps
    assert_eq!(r.steps.len(), 6 * 7);
    for (i, step) in r.steps.iter().enumerate() {
        assert_eq!(step.round, i / 7);
    }
    // the steps, then the last bracket's middle, the rounding of the best, any other rounding: the answer among them
    let asked = asked.into_inner().unwrap();
    assert!((44..=48).contains(&asked.len()), "{} measurements", asked.len());
    assert!(
        asked[..42].iter().zip(&r.steps).all(|(h, s)| *h == s.handicap),
        "{asked:?}"
    );
    assert!(asked[43..].contains(&r.handicap), "{:?} in {asked:?}", r.handicap);
    // 42 steps, the middle, the roundings (1 to 5) and the confirmation: done by 1 up to 49, the roundings not tried
    // counted with the confirmation
    let heard = heard.into_inner().unwrap();
    let total = 6 * 7 + 6 + 1;
    assert!(heard.iter().all(|p| p.total == total), "{heard:?}");
    assert!(heard.windows(2).all(|w| w[0].done < w[1].done), "{heard:?}");
    let tried: Vec<BalanceProgress> = (1..=asked.len()).map(|done| BalanceProgress { done, total }).collect();
    assert_eq!(heard[..asked.len()], tried[..]);
    assert_eq!(heard[asked.len()..], [BalanceProgress { done: total, total }]);
}
