use super::*;
use bf_stagedive::kit::{Form, Size};
use bf_stagedive::lineup::Formation;
use bf_stagedive::record::{FighterInfo, Floor, TimedEvent, Turn};
use bf_stagedive::stage::Sq;
use bf_stagedive::time::Clock;

/// The clock of a 30-bar video: a bar is 61/30 s, turn `n` lands on `2n` bars (turn 13 at 52.87 s).
fn clock() -> Clock {
    let c = Clock::of_tempo(30.0 * 240.0 / 61.0);
    assert_eq!(c.bars, 30);
    c
}

/// When a scripted dive lands: on its turn's one, or at its start (a sticky's pop).
#[derive(Clone, Copy)]
enum At {
    One,
    Start,
}

/// One scripted turn: the side, the mover, the play, the dives `(who, by, when)` and the fighters moved `(who,
/// squares crossed on the stage, whether it went off, when)` (on the one: the play's events; at the start: a pop).
#[derive(Clone)]
struct T {
    side: u8,
    mover: Option<usize>,
    play: TurnPlay,
    outs: Vec<(usize, Option<usize>, At)>,
    moved: Vec<(usize, usize, bool, At)>,
}

fn mv(side: u8, mover: usize) -> T {
    T {
        side,
        mover: Some(mover),
        play: TurnPlay::Move,
        outs: Vec::new(),
        moved: Vec::new(),
    }
}

fn sp(side: u8, mover: usize, level: Level, name: &str) -> T {
    T {
        play: TurnPlay::Special {
            level,
            name: name.to_string(),
            form: Form::TwoPushes,
        },
        ..mv(side, mover)
    }
}

impl T {
    /// This turn's play sends `who` off on the one.
    fn off(mut self, who: usize, by: usize) -> T {
        self.outs.push((who, Some(by), At::One));
        self
    }

    /// This turn's play moves `who` across `squares` squares on the one, staying on.
    fn push(mut self, who: usize, squares: usize) -> T {
        self.moved.push((who, squares, false, At::One));
        self
    }

    /// This turn's play moves `who` across `squares` squares and off on the one, `by` its mover.
    fn push_off(self, who: usize, by: usize, squares: usize) -> T {
        let mut t = self.off(who, by);
        t.moved.push((who, squares, true, At::One));
        t
    }
}

/// A scripted move as the engine records it: `who`'s path of `squares + 1` squares, ending off the front or stopped.
fn moved_event(t: f64, who: usize, squares: usize, off: bool) -> TimedEvent {
    let path: Vec<Sq> = (0..=squares).map(|r| Sq::new(0, r as i8)).collect();
    let end = if off {
        MoveEnd::Out {
            over: *path.last().unwrap(),
            hole: false,
        }
    } else {
        MoveEnd::Stopped
    };
    TimedEvent {
        t,
        t_strike: t,
        what: What::Moved(Moved { who, path, end }),
    }
}

/// Plays a script into a match on the 30-bar clock: each side's heads, the rounds of a one on one (a side with
/// nobody left loses the round; a round card puts everyone back) and the winner, K.O. turn and K.O. time.
fn script(kind: Kind, fighters: &[(u8, &str)], turns: Vec<T>) -> Match {
    let clock = clock();
    let fighters: Vec<FighterInfo> = fighters
        .iter()
        .map(|&(side, name)| FighterInfo {
            side,
            name: name.to_string(),
            size: Size::Medium,
            start: Sq::new(0, 0),
        })
        .collect();
    let sides = fighters.iter().map(|f| usize::from(f.side) + 1).max().unwrap();
    let mut start = vec![0u8; sides];
    for f in &fighters {
        start[usize::from(f.side)] += 1;
    }
    let mut count = start.clone();
    let (mut round, mut rounds, mut winner, mut ko_turn, mut t_ko) = (1u8, Vec::new(), None, None, None);
    let mut played = Vec::new();
    for (i, t) in turns.into_iter().enumerate() {
        let n = i as u32 + 1;
        if let TurnPlay::RoundCard { round: r, .. } = t.play {
            round = r;
            count = start.clone();
        }
        let mut outs: Vec<Out> = t
            .outs
            .iter()
            .map(|&(who, by, at)| Out {
                t: match at {
                    At::One => clock.t_one(n),
                    At::Start => clock.t_aim(n),
                },
                who,
                by,
                over: Sq::new(0, 0),
                hole: false,
                friendly: by.is_some_and(|b| fighters[b].side == fighters[who].side),
            })
            .collect();
        outs.sort_by(|a, b| a.t.total_cmp(&b.t));
        for o in &outs {
            count[usize::from(fighters[o.who].side)] -= 1;
        }
        let last = outs.iter().map(|o| o.t).max_by(f64::total_cmp);
        let (mut events, mut pops) = (Vec::new(), Vec::new());
        for &(who, squares, off, at) in &t.moved {
            match at {
                At::One => events.push(moved_event(clock.t_one(n), who, squares, off)),
                At::Start => pops.push(moved_event(clock.t_aim(n), who, squares, off)),
            }
        }
        if kind == Kind::Duel {
            if let Some(lost) = count.iter().position(|&c| c == 0) {
                let w = 1 - lost as u8;
                rounds.push(w);
                if rounds.iter().filter(|&&r| r == w).count() == 2 {
                    (winner, ko_turn, t_ko) = (Some(w), Some(n), last);
                }
            }
        } else if count.iter().filter(|&&c| c > 0).count() == 1 && !outs.is_empty() {
            let w = count.iter().position(|&c| c > 0).unwrap() as u8;
            (winner, ko_turn, t_ko) = (Some(w), Some(n), last);
        }
        played.push(Turn {
            n,
            round,
            side: t.side,
            mover: t.mover,
            t_start: clock.t_aim(n),
            t_one: clock.t_one(n),
            t_end: clock.t_end(n),
            play: t.play,
            pops,
            steps: Vec::new(),
            events,
            falls: Vec::new(),
            outs,
            on_stage: count.clone(),
            teetering: Vec::new(),
            floor: Floor::default(),
        });
        if winner.is_some() {
            break;
        }
    }
    Match {
        kind,
        stage: 7,
        seed: 7,
        clock,
        fighters,
        order: (0..sides as u8).collect(),
        turns: played,
        unlocks: Vec::new(),
        rounds,
        winner,
        ko_turn,
        t_ko,
    }
}

/// Three FLUTEs (0, 1, 2) against three EUPHONIUMs (3, 4, 5).
const SQUADS: [(u8, &str); 6] = [
    (0, "FLUTE"),
    (0, "FLUTE"),
    (0, "FLUTE"),
    (1, "EUPHONIUM"),
    (1, "EUPHONIUM"),
    (1, "EUPHONIUM"),
];

/// The squads' turns without dives: everyone moves, each side fires LV2, LV3 and LOW, and turn 13 (52.87 s) is
/// the FLUTEs'.
fn squad_turns() -> Vec<T> {
    vec![
        mv(0, 0),
        mv(1, 3),
        mv(0, 1),
        mv(1, 4),
        mv(0, 2),
        mv(1, 5),
        sp(0, 0, Level::Lv2, "TRILL"),
        sp(1, 4, Level::Lv2, "BIG HUG"),
        sp(0, 2, Level::Lv3, "SHRIEK"),
        sp(1, 4, Level::Lv3, "OOMPAH"),
        sp(0, 2, Level::Low, "WHISTLE"),
        sp(1, 4, Level::Low, "BELLOW"),
        mv(0, 2),
    ]
}

/// The squads with dives at these turns (from 1): `(turn, who, by)`.
fn squads_with(dives: &[(usize, usize, usize)]) -> Match {
    let mut turns = squad_turns();
    for &(n, who, by) in dives {
        turns[n - 1] = turns[n - 1].clone().off(who, by);
    }
    script(Kind::Squads, &SQUADS, turns)
}

/// A close match: the EUPHONIUMs lead after turn 4, the FLUTEs take it on turn 9 and win on turn 13 with one left.
fn close() -> Match {
    squads_with(&[(4, 1, 4), (7, 3, 0), (9, 5, 2), (10, 0, 4), (13, 4, 2)])
}

#[test]
fn story_of_a_scripted_match() {
    let c = clock();
    let m = close();
    let st = dive_story(&m);
    assert_eq!(st.seed, 7);
    assert_eq!(st.winner, Some(0));
    assert_eq!(st.t_ko, Some(c.t_one(13)));
    assert_eq!(
        st.lead,
        [
            (c.t_one(4), -1.0),
            (c.t_one(7), 0.0),
            (c.t_one(9), 1.0),
            (c.t_one(10), 0.0),
            (c.t_one(13), 1.0)
        ]
    );
    // 3-3 has no leader; 2-3 gives the lead without a change; 2-2 keeps it; 2-1 is the change
    assert_eq!(st.lead_changes, 1);
    assert_eq!(st.lc_t, [c.t_one(9)]);
    assert_eq!(st.winner_hp, 1.0);
    let firsts: Vec<(f64, usize, &str)> = st.firsts.iter().map(|(t, s, n)| (*t, *s, n.as_str())).collect();
    assert_eq!(
        firsts,
        [
            (c.t_one(7), 0, "TRILL"),
            (c.t_one(8), 1, "BIG HUG"),
            (c.t_one(9), 0, "SHRIEK"),
            (c.t_one(10), 1, "OOMPAH"),
            (c.t_one(11), 0, "WHISTLE"),
            (c.t_one(12), 1, "BELLOW"),
        ]
    );
    assert_eq!(st.caps, st.firsts);
    assert_eq!(st.lows, ["BELLOW", "WHISTLE"]);
    // the longest stretch without a dive: from turn 1's start to the first dive on turn 4's one
    assert_eq!(st.max_gap, c.t_one(4) - c.t_aim(1));

    let v = judge_dive(&m, &DiveSheet::new());
    assert!(v.verdict.fits, "{:?}", v.verdict.misses);
    assert_eq!(v.seed, 7);
    // 2 * 1 lead change + 1.5 * (6 specials - 4) + 2 * 2 LOWs - 2 * |52.87 - 51|
    assert_eq!(
        v.verdict.score,
        round_nd(2.0 + 3.0 + 4.0 - 2.0 * (c.t_one(13) - 51.0), 2)
    );
    assert_eq!(v.verdict.score, 5.27);

    // one push sending the last two EUPHONIUMs off on turn 13 is a double dive, worth 1; it also turns the lead
    // after 40 s, worth 3: 2 * 1 + 3 + 3 + 4 + 1 - 3.73
    let double = squads_with(&[(4, 1, 4), (7, 3, 0), (10, 0, 4), (13, 4, 2), (13, 5, 2)]);
    assert_eq!(double_dives(&double), 1);
    assert_eq!(dive_story(&double).lc_t, [c.t_one(13)]);
    assert_eq!(judge_dive(&double, &DiveSheet::new()).verdict.score, 9.27);
    // two dives of two pushes are none
    assert_eq!(double_dives(&close()), 0);
}

/// The squads with pushes: the FLUTE 1 moves two EUPHONIUMs a square each on turn 3; the EUPHONIUM 4 shoves the
/// FLUTE 1 a square and off, and its teammate 3 straight off, on turn 4; the FLUTE 2's SHRIEK puts the EUPHONIUM 5
/// off from a square in on turn 9; the FLUTE 2 shoves the last EUPHONIUM off on turn 13, the K.O.
fn pushes() -> Vec<T> {
    let mut turns = squad_turns();
    turns[2] = turns[2].clone().push(3, 1).push(4, 1);
    turns[3] = turns[3].clone().push_off(1, 4, 1).push_off(3, 4, 0);
    turns[8] = turns[8].clone().push_off(5, 2, 1);
    turns[12] = turns[12].clone().push_off(4, 2, 0);
    turns
}

/// A mark's numbers: `(side, ball, damage, friendly, pops, own_pops, ko, lost)`.
fn numbers(t: &TurnMark) -> (u8, u8, f64, f64, u8, u8, bool, bool) {
    (t.side, t.ball, t.damage, t.friendly, t.pops, t.own_pops, t.ko, t.lost)
}

#[test]
fn turn_marks_of_a_scripted_match() {
    let c = clock();
    let m = script(Kind::Squads, &SQUADS, pushes());
    assert_eq!((m.winner, m.ko_turn), (Some(0), Some(13)));
    let marks = dive_story(&m).turns;
    // one mark a turn, in order, at its one
    assert_eq!(marks.len(), 13);
    for (i, t) in marks.iter().enumerate() {
        assert_eq!(t.t, c.t_one(i as u32 + 1));
        assert!(!t.cover_only && !t.through_hole);
    }
    // a push that moved two EUPHONIUMs a square each: 2 squares, nobody off
    assert_eq!(numbers(&marks[2]), (0, 1, 2.0, 0.0, 0, 0, false, false));
    // the EUPHONIUM 4 (its side's second): the FLUTE a square and off (2), its teammate off (1, friendly)
    assert_eq!(numbers(&marks[3]), (1, 1, 3.0, 1.0, 2, 1, false, false));
    // a special turn has its level and name: LV3 SHRIEK, a LOW as 0
    assert_eq!(marks[8].special, Some((3, "SHRIEK".to_string())));
    assert_eq!(numbers(&marks[8]), (0, 2, 2.0, 0.0, 1, 0, false, false));
    assert_eq!(marks[6].special, Some((2, "TRILL".to_string())));
    assert_eq!(marks[10].special, Some((0, "WHISTLE".to_string())));
    assert_eq!(marks[12].special, None);
    // the K.O. turn
    assert_eq!(numbers(&marks[12]), (0, 2, 1.0, 0.0, 1, 0, true, false));
    // a turn that moved nobody
    assert_eq!(numbers(&marks[0]), (0, 0, 0.0, 0.0, 0, 0, false, false));
    assert_eq!(marks.iter().filter(|t| t.ko).count(), 1);

    // a sticky the FLUTE 2 stuck with its LOW on turn 11 pops at turn 13's start for the K.O.: turn 13 had no play,
    // so no mark, and the pop counts in turn 11
    let mut turns = pushes();
    turns[12] = T {
        side: 0,
        mover: None,
        play: TurnPlay::Over,
        outs: vec![(4, Some(2), At::Start)],
        moved: vec![(4, 1, true, At::Start)],
    };
    let m = script(Kind::Squads, &SQUADS, turns);
    assert_eq!(m.ko_turn, Some(13));
    let marks = dive_story(&m).turns;
    assert_eq!(marks.len(), 12);
    assert_eq!(marks[10].special, Some((0, "WHISTLE".to_string())));
    assert_eq!(numbers(&marks[10]), (0, 2, 2.0, 0.0, 1, 0, true, false));

    // a square giving way counts in the turn that cracked it: the EUPHONIUMs' BELLOW on turn 12 cracks the square
    // under their last one, which falls in on turn 13's one
    let mut m = script(Kind::Squads, &SQUADS, pushes());
    let under = Sq::new(3, 3);
    m.turns[11].events.push(TimedEvent {
        t: c.t_one(12),
        t_strike: c.t_one(12),
        what: What::Cracked(vec![under]),
    });
    let last = &mut m.turns[12];
    last.events.clear();
    last.falls.push((c.t_one(13), under));
    last.outs[0].by = None;
    last.outs[0].over = under;
    let marks = dive_story(&m).turns;
    assert_eq!(numbers(&marks[11]), (1, 1, 0.0, 0.0, 1, 1, true, false));
    assert_eq!(numbers(&marks[12]), (0, 2, 0.0, 0.0, 0, 0, false, false));
}

#[test]
fn a_round_card_is_a_lost_mark() {
    let c = clock();
    let m = script(Kind::Duel, &DUEL, duel_turns());
    let marks = dive_story(&m).turns;
    assert_eq!(marks.len(), 13);
    // turn 2 is round 2's card, side B opening it: lost, nothing else
    assert_eq!(marks[1].t, c.t_one(2));
    assert_eq!(numbers(&marks[1]), (1, 0, 0.0, 0.0, 0, 0, false, true));
    assert_eq!(marks[1].special, None);
    assert_eq!(marks.iter().filter(|t| t.lost).count(), 2);
    // the dives: the TUBA on turn 1, the FLUTE on turn 9, the TUBA for the K.O. on turn 13
    assert_eq!(numbers(&marks[0]), (0, 0, 0.0, 0.0, 1, 0, false, false));
    assert_eq!(numbers(&marks[8]), (1, 0, 0.0, 0.0, 1, 0, false, false));
    assert_eq!(numbers(&marks[12]), (0, 0, 0.0, 0.0, 1, 0, true, false));
}

#[test]
fn fits_needs_all_four() {
    let sheet = DiveSheet::new();
    assert_eq!(sheet, DiveSheet::default());
    assert_eq!(sheet.t_ko, (49.0, 53.0));
    let misses = |m: &Match| judge_dive(m, &sheet).verdict.misses;
    assert!(misses(&close()).is_empty());

    // the window
    let mut early = close();
    early.t_ko = Some(47.3);
    assert_eq!(misses(&early), ["K.O. at 47.3 s (needs 49 to 53 s)"]);
    early.t_ko = Some(48.96);
    assert_eq!(misses(&early), ["K.O. at 48.96 s (needs 49 to 53 s)"]);
    let mut none = close();
    (none.winner, none.t_ko) = (None, None);
    assert_eq!(misses(&none), ["no K.O."]);

    // FT3: fighter 2 never moves (fighter 0 takes its turns and fighter 2 goes off in its place on turn 10)
    let mut turns = squad_turns();
    for n in [5, 9, 11, 13] {
        turns[n - 1].mover = Some(0);
    }
    for (n, who, by) in [(4, 1, 4), (7, 3, 0), (9, 5, 0), (10, 2, 4), (13, 4, 0)] {
        turns[n - 1] = turns[n - 1].clone().off(who, by);
    }
    let lazy = script(Kind::Squads, &SQUADS, turns);
    assert_eq!(misses(&lazy), ["a FLUTE never pushed"]);

    // FT5: the EUPHONIUMs' LV3 turns into a plain move
    let mut quiet = close();
    quiet.turns[9].play = TurnPlay::Move;
    assert_eq!(misses(&quiet), ["EUPHONIUMS never fired LV3"]);

    // LC4: the FLUTEs lead all along and win with two of three
    let between = squads_with(&[(7, 3, 0), (8, 1, 4), (9, 5, 2), (13, 4, 2)]);
    assert_eq!(
        misses(&between),
        ["neither close nor a stomp (winners kept 2 of 3, no lead change)"]
    );

    // all four at once, in that order
    let mut all = between.clone();
    all.t_ko = Some(53.04);
    all.turns[9].play = TurnPlay::Move;
    // fighter 1's only move comes after its dive on turn 8
    all.turns[2].mover = Some(0);
    all.turns[10].mover = Some(1);
    assert_eq!(
        misses(&all),
        [
            "K.O. at 53.04 s (needs 49 to 53 s)",
            "a FLUTE went out before it pushed",
            "EUPHONIUMS never fired LV3",
            "neither close nor a stomp (winners kept 2 of 3, no lead change)",
        ]
    );
    assert!(!judge_dive(&all, &sheet).verdict.fits);
}

#[test]
fn stomp_kept_and_ranked_like_close() {
    let sheet = DiveSheet::new();
    // the same turns, the same dives of EUPHONIUMs: the stomp's FLUTEs keep all three, the close one's end with one
    let stomp = squads_with(&[(7, 3, 0), (9, 5, 2), (13, 4, 2)]);
    let one_left = squads_with(&[(7, 3, 0), (8, 1, 4), (9, 5, 2), (10, 0, 4), (13, 4, 2)]);
    let (a, b) = (judge_dive(&stomp, &sheet), judge_dive(&one_left, &sheet));
    assert_eq!((a.story.winner_hp, b.story.winner_hp), (3.0, 1.0));
    assert_eq!((a.story.lead_changes, b.story.lead_changes), (0, 0));
    assert!(a.verdict.fits, "{:?}", a.verdict.misses);
    assert!(b.verdict.fits, "{:?}", b.verdict.misses);
    // no close-finish term: the margin does not move the score
    assert_eq!(a.verdict.score, b.verdict.score);
}

#[test]
fn in_between_thrown_out() {
    let between = squads_with(&[(7, 3, 0), (8, 1, 4), (9, 5, 2), (13, 4, 2)]);
    let v = judge_dive(&between, &DiveSheet::new()).verdict;
    assert!(!v.fits);
    assert_eq!(
        v.misses,
        ["neither close nor a stomp (winners kept 2 of 3, no lead change)"]
    );
    // without the lead rule it fits
    let off = DiveSheet {
        lead_rule: false,
        ..DiveSheet::new()
    };
    assert!(judge_dive(&between, &off).verdict.fits);
    // two a side always passes: the winners end with one or two
    let pairs = script(
        Kind::Pairs,
        &[(0, "FLUTE"), (0, "CLARINET"), (1, "TUBA"), (1, "TRUMPET")],
        vec![
            mv(0, 0),
            mv(1, 2),
            mv(0, 1),
            mv(1, 3),
            mv(0, 0),
            mv(1, 2),
            sp(0, 0, Level::Lv2, "A"),
            sp(1, 2, Level::Lv2, "B"),
            sp(0, 1, Level::Lv3, "C"),
            sp(1, 3, Level::Lv3, "D").off(1, 3),
            mv(0, 0).off(2, 0),
            mv(1, 3),
            mv(0, 0).off(3, 0),
        ],
    );
    let v = judge_dive(&pairs, &DiveSheet::new()).verdict;
    assert_eq!(pairs.winner, Some(0));
    assert!(v.fits, "{:?}", v.misses);
    // a mixed pair's side is named by both instruments: joined by AND in the misses, by + in the facts (ruling 78)
    assert_eq!(dive_facts(&pairs).sides, ["FLUTE + CLARINET", "TUBA + TRUMPET"]);
    let mut quiet = pairs.clone();
    quiet.turns[8].play = TurnPlay::Move;
    assert_eq!(
        judge_dive(&quiet, &DiveSheet::new()).verdict.misses,
        ["FLUTE AND CLARINET never fired LV3"]
    );
}

/// A Free For All of three: FLUTE (0), TUBA (1) and CELLO (2), each its own side; the FLUTE fires LV2, the TUBA LV3.
fn ffa_turns() -> Vec<T> {
    vec![
        mv(0, 0),
        mv(1, 1),
        mv(2, 2),
        mv(0, 0),
        mv(1, 1),
        mv(2, 2),
        sp(0, 0, Level::Lv2, "TRILL"),
        sp(1, 1, Level::Lv3, "OOMPAH"),
        mv(2, 2),
        mv(0, 0).off(2, 0),
        mv(1, 1),
        mv(0, 0),
        mv(1, 1).off(0, 1),
    ]
}

const FFA: [(u8, &str); 3] = [(0, "FLUTE"), (1, "TUBA"), (2, "CELLO")];

#[test]
fn ffa_has_no_lead_rule() {
    let m = script(Kind::FreeForAll, &FFA, ffa_turns());
    assert_eq!(m.winner, Some(1));
    let c = judge_dive(&m, &DiveSheet::new());
    assert!(c.story.lead.is_empty());
    assert_eq!(c.story.lead_changes, 0);
    assert!(c.story.lc_t.is_empty());
    assert_eq!(c.story.winner, Some(1));
    assert_eq!(c.story.winner_hp, 1.0);
    // each level once by anyone is enough, and there is no lead rule to meet
    assert!(c.verdict.fits, "{:?}", c.verdict.misses);
    let mut turns = ffa_turns();
    turns[7].play = TurnPlay::Move;
    let m = script(Kind::FreeForAll, &FFA, turns);
    assert_eq!(judge_dive(&m, &DiveSheet::new()).verdict.misses, ["nobody fired LV3"]);
}

/// A one on one, FLUTE (0) against TUBA (1). The TUBA goes off on turn 1 before it has moved; the round card is turn
/// 2; the FLUTE goes off on turn 9; the TUBA again on turn 13 (52.87 s), the FLUTE winning 2-1.
fn duel_turns() -> Vec<T> {
    let card = |round: u8, score: [u8; 2], side: u8| T {
        side,
        mover: None,
        play: TurnPlay::RoundCard { round, score },
        outs: Vec::new(),
        moved: Vec::new(),
    };
    vec![
        mv(0, 0).off(1, 0),
        card(2, [1, 0], 1),
        mv(1, 1),
        sp(0, 0, Level::Lv2, "TRILL"),
        sp(1, 1, Level::Lv2, "OOMPAH"),
        mv(0, 0),
        sp(1, 1, Level::Lv3, "TUBA TIME"),
        sp(0, 0, Level::Lv3, "SHRIEK"),
        mv(1, 1).off(0, 1),
        card(3, [1, 1], 0),
        mv(0, 0),
        mv(1, 1),
        mv(0, 0).off(1, 0),
    ]
}

const DUEL: [(u8, &str); 2] = [(0, "FLUTE"), (1, "TUBA")];

#[test]
fn duel_counts_each_fighter_over_the_match() {
    let c = clock();
    let m = script(Kind::Duel, &DUEL, duel_turns());
    assert_eq!((m.rounds.as_slice(), m.winner), ([0, 1, 0].as_slice(), Some(0)));
    let v = judge_dive(&m, &DiveSheet::new());
    // FT3 over the whole match: the TUBA pushed in round 2, after its round 1 dive
    assert!(v.verdict.fits, "{:?}", v.verdict.misses);
    // the lead by round score: 1-0, 1-1 (the FLUTE keeps it), 2-1
    assert_eq!(v.story.lead, [(c.t_one(1), 1.0), (c.t_one(9), 0.0), (c.t_one(13), 1.0)]);
    assert_eq!(v.story.lead_changes, 0);
    assert_eq!(v.story.winner_hp, 1.0);

    // each fighter must fire both levels
    let mut turns = duel_turns();
    turns[6].play = TurnPlay::Move;
    let m = script(Kind::Duel, &DUEL, turns);
    assert_eq!(
        judge_dive(&m, &DiveSheet::new()).verdict.misses,
        ["TUBA never fired LV3"]
    );

    // a fighter that never moves fails FT3, whatever the rounds
    let mut turns = duel_turns();
    for t in turns.iter_mut().filter(|t| t.mover == Some(1)) {
        t.play = TurnPlay::Nobody;
        t.mover = Some(0);
    }
    let m = script(Kind::Duel, &DUEL, turns);
    let misses = judge_dive(&m, &DiveSheet::new()).verdict.misses;
    assert_eq!(misses[0], "a TUBA never pushed");

    // a comeback by rounds is a lead change: the TUBA wins rounds 2 and 3
    let mut turns = duel_turns();
    turns[12] = mv(0, 0).off(0, 1);
    let m = script(Kind::Duel, &DUEL, turns);
    assert_eq!(m.winner, Some(1));
    let st = dive_story(&m);
    assert_eq!(st.lead_changes, 1);
    assert_eq!(st.lc_t, [c.t_one(13)]);
}

#[test]
fn sticky_ko_counts_at_its_pop() {
    let c = clock();
    // the last EUPHONIUM's sticky pops at turn 13's start (50.83 s), before anybody plays: that is the K.O.
    let mut turns = squad_turns();
    for (n, who, by) in [(7, 3, 0), (9, 5, 2)] {
        turns[n - 1] = turns[n - 1].clone().off(who, by);
    }
    turns[12] = T {
        side: 0,
        mover: None,
        play: TurnPlay::Over,
        outs: vec![(4, Some(2), At::Start)],
        moved: Vec::new(),
    };
    let m = script(Kind::Squads, &SQUADS, turns);
    assert_eq!(m.t_ko, Some(c.t_aim(13)));
    assert!(c.t_one(13) > c.t_aim(13));
    let v = judge_dive(&m, &DiveSheet::new());
    assert_eq!(v.story.t_ko, Some(c.t_aim(13)));
    assert_eq!(v.story.lead.last(), Some(&(c.t_aim(13), 3.0)));
    assert!(v.verdict.fits, "{:?}", v.verdict.misses);
    // scored at the pop, not at the turn's one
    assert_eq!(
        v.verdict.score,
        round_nd(3.0 + 4.0 - 2.0 * (c.t_aim(13) - 51.0).abs(), 2)
    );

    // a pop that lands too early is out of the window by its own time
    let mut early = m.clone();
    let t = c.t_aim(12);
    early.turns.last_mut().unwrap().outs[0].t = t;
    early.t_ko = Some(t);
    let words = judge_dive(&early, &DiveSheet::new()).verdict.misses;
    assert_eq!(
        words,
        [format!("K.O. at {} s (needs 49 to 53 s)", past_from(t, 49.0, false, 1))]
    );
}

#[test]
fn shares_fair_band() {
    // two sides: 30 to 70 percent each, both ends in
    assert!(fair_shares(&[0.5, 0.5]));
    assert!(fair_shares(&[0.3, 0.7]));
    assert!(fair_shares(&[3.0 / 10.0, 7.0 / 10.0]));
    assert!(!fair_shares(&[0.29, 0.71]));
    assert!(!fair_shares(&[0.71, 0.29]));
    // a Free For All: nobody under six tenths of an even share (15 percent of four, 20 of three, 10 of six)
    assert!(fair_shares(&[0.15, 0.35, 0.25, 0.25]));
    assert!(fair_shares(&[0.15, 0.55, 0.15, 0.15]));
    assert!(!fair_shares(&[0.14, 0.36, 0.25, 0.25]));
    assert!(fair_shares(&[0.2, 0.4, 0.4]));
    assert!(!fair_shares(&[0.19, 0.41, 0.4]));
    assert!(fair_shares(&[0.1, 0.18, 0.18, 0.18, 0.18, 0.18]));
    // no K.O. in any match
    assert!(!fair_shares(&[0.0, 0.0]));

    let names = |sides: &[&[&str]]| -> Vec<Vec<String>> {
        sides
            .iter()
            .map(|s| s.iter().map(|n| n.to_string()).collect())
            .collect()
    };
    let squads = Setup::new(
        Kind::Squads,
        &names(&[&["FLUTE", "FLUTE", "FLUTE"], &["EUPHONIUM", "EUPHONIUM", "EUPHONIUM"]]),
        None,
        None,
        Formation::Line,
        clock(),
        0,
    )
    .unwrap();
    let go = AtomicBool::new(false);
    let one = dive_shares(&squads, 1..41, 1, &go).unwrap();
    // the shares do not depend on the workers
    assert_eq!(dive_shares(&squads, 1..41, 4, &go).unwrap(), one);
    assert_eq!(one.per_side.len(), 2);
    let decided: f64 = one.per_side.iter().sum();
    assert!((decided - 1.0).abs() < 1e-12 || one.no_ko == 1.0, "{one:?}");
    assert!((0.0..=1.0).contains(&one.no_ko));
    assert_eq!(one.fair, fair_shares(&one.per_side));
    // the shares count the matches as the search's fight sees them
    let won = (1..41)
        .filter(|&s| {
            fight_dive(&squads.with_seed(s), &DiveSheet::new())
                .unwrap()
                .story
                .winner
                == Some(0)
        })
        .count();
    let ko = (1..41)
        .filter(|&s| run(&squads.with_seed(s), false).winner.is_some())
        .count();
    assert_eq!(one.per_side[0], won as f64 / ko as f64);
    let fits = (1..41)
        .filter(|&s| {
            fight_dive(&squads.with_seed(s), &DiveSheet::new())
                .unwrap()
                .verdict
                .fits
        })
        .count();
    assert_eq!(one.fits, fits as u64);

    let ffa = Setup::new(
        Kind::FreeForAll,
        &names(&[&["FLUTE"], &["TUBA"], &["TRUMPET"], &["CELLO"]]),
        None,
        None,
        Formation::Ring,
        clock(),
        0,
    )
    .unwrap();
    let four = dive_shares(&ffa, 1..21, 2, &go).unwrap();
    assert_eq!(four.per_side.len(), 4);
    assert_eq!(four.fair, fair_shares(&four.per_side));

    assert!(matches!(dive_shares(&squads, 5..5, 1, &go), Err(Halt::Failed(_))));
    assert_eq!(
        dive_shares(&squads, 1..41, 1, &AtomicBool::new(true)),
        Err(Halt::Cancelled)
    );
}

#[test]
fn misses_name_instruments_plainly() {
    assert_eq!(shown("HORN"), "FRENCH HORN");
    assert_eq!(a_or_an("FLUTE"), "a FLUTE");
    assert_eq!(a_or_an("OBOE"), "an OBOE");
    assert_eq!(a_or_an("EUPHONIUM"), "a EUPHONIUM");
    assert_eq!(a_or_an("UKULELE"), "a UKULELE");
    assert_eq!(plural("EUPHONIUM"), "EUPHONIUMS");
    assert_eq!(plural("BASS SAX"), "BASS SAXES");
    assert_eq!(plural("OCTOBASS"), "OCTOBASSES");
    assert_eq!(plural("BAGPIPES"), "BAGPIPES");
    assert_eq!(plural("TIMPANI"), "TIMPANI");
}

/// A set-up of `kind` with these sides on Auto, from `start` (or these squares), on the 30-bar clock.
fn setup_of(kind: Kind, sides: &[&[&str]], start: Formation, squares: Option<Vec<Sq>>) -> Setup {
    let names: Vec<Vec<String>> = sides
        .iter()
        .map(|s| s.iter().map(|n| n.to_string()).collect())
        .collect();
    Setup::new(kind, &names, None, squares, start, clock(), 7).unwrap()
}

/// Shares that say `per_side` won, the rest of the matches decided.
fn shares(per_side: &[f64]) -> Shares {
    Shares {
        fits: 0,
        per_side: per_side.to_vec(),
        no_ko: 0.0,
        fair: fair_shares(per_side),
    }
}

/// The roster keys of each side of a set-up.
fn side_names(s: &Setup) -> Vec<Vec<&'static str>> {
    s.sides
        .iter()
        .map(|side| side.iter().map(|k| k.fighter).collect())
        .collect()
}

#[test]
fn bl2_adds_one_to_the_weaker_squad() {
    use bf_stagedive::lineup::formation;
    let base = setup_of(Kind::Squads, &[&["PICCOLO"; 3], &["TUBA"; 3]], Formation::Line, None);
    assert_eq!(base.stage, 7);
    let more = balance_squads(&base, &shares(&[0.26, 0.74])).expect("one more piccolo");
    assert_eq!(side_names(&more), [vec!["PICCOLO"; 4], vec!["TUBA"; 3]]);
    // the stage follows the head count (7 on 7 by 7), the preset places the new line-up
    assert_eq!(more.stage, 7);
    assert_eq!(more.squares, formation(7, &[4, 3], Formation::Line));
    assert_eq!((more.seed, more.clock, more.kind), (base.seed, base.clock, base.kind));
    // the other way round: the tubas get one more
    let more = balance_squads(&base, &shares(&[0.65, 0.35])).expect("one more tuba");
    assert_eq!(side_names(&more), [vec!["PICCOLO"; 3], vec!["TUBA"; 4]]);
    assert_eq!(more.squares, formation(7, &[3, 4], Formation::Line));
    // a Wall start stays a Wall
    let wall = setup_of(Kind::Squads, &[&["PICCOLO"; 3], &["TUBA"; 3]], Formation::Wall, None);
    let more = balance_squads(&wall, &shares(&[0.2, 0.8])).unwrap();
    assert_eq!(more.squares, formation(7, &[4, 3], Formation::Wall));
    // 2 v 2 on 6 by 6 grows to 3 v 2 on 7 by 7
    let two = setup_of(Kind::Squads, &[&["PICCOLO"; 2], &["TUBA"; 2]], Formation::Arrow, None);
    assert_eq!(two.stage, 6);
    let more = balance_squads(&two, &shares(&[0.1, 0.9])).unwrap();
    assert_eq!(more.stage, 7);
    assert_eq!(more.squares, formation(7, &[3, 2], Formation::Arrow));
}

#[test]
fn bl2_removes_one_when_at_four() {
    use bf_stagedive::lineup::formation;
    let base = setup_of(Kind::Squads, &[&["PICCOLO"; 4], &["TUBA"; 4]], Formation::Line, None);
    let fewer = balance_squads(&base, &shares(&[0.3, 0.7])).expect("one tuba fewer");
    assert_eq!(side_names(&fewer), [vec!["PICCOLO"; 4], vec!["TUBA"; 3]]);
    assert_eq!(fewer.stage, 7);
    assert_eq!(fewer.squares, formation(7, &[4, 3], Formation::Line));
    let fewer = balance_squads(&base, &shares(&[0.61, 0.39])).expect("one piccolo fewer");
    assert_eq!(side_names(&fewer), [vec!["PICCOLO"; 3], vec!["TUBA"; 4]]);
}

#[test]
fn bl2_keeps_hand_squares_only_on_the_same_stage() {
    use bf_stagedive::lineup::{formation, place_extra};
    // 3 v 4 by hand on 7 by 7: the extra keeps the stage, so every square is kept and the extra is placed beside
    let hand = vec![
        Sq::new(2, 0),
        Sq::new(2, 2),
        Sq::new(2, 3),
        Sq::new(4, 0),
        Sq::new(4, 1),
        Sq::new(4, 2),
        Sq::new(5, 3),
    ];
    let base = setup_of(
        Kind::Squads,
        &[&["PICCOLO"; 3], &["TUBA"; 4]],
        Formation::Line,
        Some(hand.clone()),
    );
    let more = balance_squads(&base, &shares(&[0.2, 0.8])).unwrap();
    assert_eq!(more.stage, 7);
    assert_eq!(more.squares, place_extra(7, &hand, &[3, 4], 0, None));
    // one fewer on the same stage: the others keep their squares
    let fewer = balance_squads(
        &setup_of(
            Kind::Squads,
            &[&["PICCOLO"; 4], &["TUBA"; 4]],
            Formation::Line,
            Some({
                let mut eight = hand.clone();
                eight.insert(3, Sq::new(1, 1));
                eight
            }),
        ),
        &shares(&[0.2, 0.8]),
    )
    .unwrap();
    let mut kept = hand.clone();
    kept.insert(3, Sq::new(1, 1));
    kept.pop();
    assert_eq!(fewer.squares, kept);
    // 2 v 2 by hand on 6 by 6 grows to 5 on 7 by 7: the hand squares belong to the old stage, so the Line places all
    let small = setup_of(
        Kind::Squads,
        &[&["PICCOLO"; 2], &["TUBA"; 2]],
        Formation::Line,
        Some(vec![Sq::new(0, 0), Sq::new(1, 2), Sq::new(5, 0), Sq::new(4, 2)]),
    );
    let more = balance_squads(&small, &shares(&[0.1, 0.9])).unwrap();
    assert_eq!(more.stage, 7);
    assert_eq!(more.squares, formation(7, &[3, 2], Formation::Line));
}

#[test]
fn bl2_only_for_an_unfair_squad() {
    let squads = setup_of(Kind::Squads, &[&["PICCOLO"; 3], &["TUBA"; 3]], Formation::Line, None);
    // fair: nothing to do
    assert!(balance_squads(&squads, &shares(&[0.45, 0.55])).is_none());
    assert!(balance_squads(&squads, &shares(&[0.4, 0.6])).is_none());
    // no match ended by K.O.: no weaker side to help
    assert!(balance_squads(&squads, &shares(&[0.0, 0.0])).is_none());
    // the other kinds can't grow
    let duel = setup_of(Kind::Duel, &[&["PICCOLO"], &["TUBA"]], Formation::Line, None);
    assert!(balance_squads(&duel, &shares(&[0.2, 0.8])).is_none());
    let pairs = setup_of(
        Kind::Pairs,
        &[&["PICCOLO", "FLUTE"], &["TUBA", "HORN"]],
        Formation::Line,
        None,
    );
    assert!(balance_squads(&pairs, &shares(&[0.2, 0.8])).is_none());
    // squads stay at most one apart: a weaker side already one up can't grow, nor take the other below two
    let uneven = setup_of(Kind::Squads, &[&["PICCOLO"; 3], &["TUBA"; 2]], Formation::Line, None);
    assert!(balance_squads(&uneven, &shares(&[0.2, 0.8])).is_none());
    let uneven = setup_of(Kind::Squads, &[&["PICCOLO"; 4], &["TUBA"; 3]], Formation::Line, None);
    assert!(balance_squads(&uneven, &shares(&[0.2, 0.8])).is_none());
    // the stronger side one up: the weaker gets one more and they are even
    let even = balance_squads(&uneven, &shares(&[0.8, 0.2])).unwrap();
    assert_eq!(side_names(&even), [vec!["PICCOLO"; 4], vec!["TUBA"; 4]]);
}

#[test]
fn bl2_rolls_the_dice_again_on_a_new_stage() {
    use bf_core::rng::Generator;
    use bf_stagedive::lineup::{dice, formation, place_extra};
    // 2 v 2 by the dice on 6 by 6 grows to 3 v 2 on 7 by 7: the dice roll again from the file's seed
    let rolled = dice(6, &[2, 2], &mut Generator::new(5));
    let small = setup_of(
        Kind::Squads,
        &[&["PICCOLO"; 2], &["TUBA"; 2]],
        Formation::Line,
        Some(rolled.clone()),
    );
    assert_eq!(small.stage, 6);
    let more = balance_squads_from(&small, &shares(&[0.1, 0.9]), "dice", 39).unwrap();
    assert_eq!(more.stage, 7);
    let want = dice(7, &[3, 2], &mut Generator::from_seq(&[39, DICE_REROLL]));
    assert_eq!(more.squares, want);
    assert_ne!(more.squares, formation(7, &[3, 2], Formation::Line));
    // the same roll every time, another for another seed
    assert_eq!(
        balance_squads_from(&small, &shares(&[0.1, 0.9]), "dice", 39)
            .unwrap()
            .squares,
        want
    );
    assert_ne!(
        balance_squads_from(&small, &shares(&[0.1, 0.9]), "dice", 40)
            .unwrap()
            .squares,
        want
    );
    // by hand on a new stage: the Line, as before
    let hand = balance_squads_from(&small, &shares(&[0.1, 0.9]), "hand", 39).unwrap();
    assert_eq!(hand.squares, formation(7, &[3, 2], Formation::Line));
    // the dice on a stage that keeps its size keep their squares, the extra beside them
    let rolled = dice(7, &[3, 3], &mut Generator::new(5));
    let squads = setup_of(
        Kind::Squads,
        &[&["PICCOLO"; 3], &["TUBA"; 3]],
        Formation::Line,
        Some(rolled.clone()),
    );
    let more = balance_squads_from(&squads, &shares(&[0.2, 0.8]), "dice", 39).unwrap();
    assert_eq!(more.stage, 7);
    assert_eq!(more.squares, place_extra(7, &rolled, &[3, 3], 0, None));
    assert_eq!(
        more.squares,
        balance_squads(&squads, &shares(&[0.2, 0.8])).unwrap().squares
    );
}

#[test]
fn dive_facts_of_scripted_matches() {
    let c = clock();
    let f = dive_facts(&close());
    assert_eq!(
        f,
        DiveFacts {
            kind: Kind::Squads,
            sides: vec!["FLUTES".to_string(), "EUPHONIUMS".to_string()],
            keys: vec!["FLUTE".to_string(), "EUPHONIUM".to_string()],
            heads: vec![3, 3],
            left: vec![1, 0],
            rounds: Vec::new(),
            ko_turn: Some(13),
            bar: c.bar,
            dives: [4, 7, 9, 10, 13].map(|n| c.t_one(n)).to_vec(),
            double_dives: 0,
            friendly_outs: 0,
            hanging_on: 0,
        }
    );
    // each side's heads and fighters left, 0 for a side the facts do not have
    assert_eq!(
        (f.heads_of(1), f.left_of(0), f.left_of(1), f.heads_of(2), f.left_of(2)),
        (3, 1, 0, 0, 0)
    );
    assert_eq!(dive_story(&close()).dive, Some(f));

    // a FLUTE pushing a FLUTE off is friendly; one push sending two off is a double dive
    let m = squads_with(&[(4, 1, 4), (5, 0, 2), (7, 3, 0), (13, 4, 2), (13, 5, 2)]);
    let f = dive_facts(&m);
    assert_eq!(
        (f.friendly_outs, f.double_dives, f.left.as_slice()),
        (1, 1, [1, 0].as_slice())
    );

    // Hanging on: the EUPHONIUMs' turn 12 pushes the FLUTE 2 onto an edge square, and on the FLUTEs' next turn it is
    // the mover and puts the EUPHONIUM 4 out
    let hanging = |teetering: &[(usize, Vec<usize>)], pushed: &[(usize, usize, usize)]| {
        let mut m = close();
        for (k, f) in teetering {
            m.turns[*k].teetering = f.clone();
        }
        for &(k, who, squares) in pushed {
            let t = m.turns[k].t_one;
            m.turns[k].events.push(moved_event(t, who, squares, false));
        }
        dive_facts(&m).hanging_on
    };
    assert_eq!(hanging(&[(11, vec![2])], &[(11, 2, 1)]), 1);
    // ... a pull or a throw onto the edge counts as well
    let mut m = close();
    m.turns[11].teetering = vec![2];
    let thrown = moved_event(m.turns[11].t_one, 2, 2, false);
    let What::Moved(mv) = thrown.what.clone() else {
        unreachable!()
    };
    m.turns[11].events.push(TimedEvent {
        what: What::Thrown(mv),
        ..thrown
    });
    assert_eq!(dive_facts(&m).hanging_on, 1);
    // ... not when it already stood on an edge before the enemy turn, even if the turn moved it along the edge
    assert_eq!(hanging(&[(10, vec![2]), (11, vec![2])], &[(11, 2, 1)]), 0);
    // ... nor when the enemy turn left it on an edge without moving it (the engine's teetering only means "on an
    // edge")
    assert_eq!(hanging(&[(11, vec![2])], &[]), 0);
    assert_eq!(hanging(&[(11, vec![2])], &[(11, 2, 0)]), 0);
    // ... nor when its own side's turn put it there
    assert_eq!(hanging(&[(10, vec![2])], &[(10, 2, 1)]), 0);
    // ... nor when a teammate moves next, nor when its turn puts nobody out
    assert_eq!(hanging(&[(11, vec![1])], &[(11, 1, 1)]), 0);
    assert_eq!(hanging(&[(9, vec![0])], &[(9, 0, 1)]), 0);

    // a one on one keeps its rounds; a Free For All names each fighter
    let f = dive_facts(&script(Kind::Duel, &DUEL, duel_turns()));
    assert_eq!((f.rounds.as_slice(), f.ko_turn), ([0, 1, 0].as_slice(), Some(13)));
    assert_eq!(f.sides, ["FLUTE", "TUBA"]);
    let f = dive_facts(&script(Kind::FreeForAll, &FFA, ffa_turns()));
    assert_eq!(f.kind, Kind::FreeForAll);
    assert_eq!(f.sides, ["FLUTE", "TUBA", "CELLO"]);
    assert_eq!(f.keys, ["FLUTE", "TUBA", "CELLO"]);
    assert_eq!(
        (f.heads.as_slice(), f.left.as_slice()),
        ([1, 1, 1].as_slice(), [0, 1, 0].as_slice())
    );
}

/// Which of two matches Balance plays: a fair one before an unfair one, one that fits the beat sheet at all before one
/// that never does, then the more even one.
#[test]
fn balance_takes_the_better_match() {
    let with = |per_side: &[f64], fits: u64| Shares {
        fits,
        ..shares(per_side)
    };
    assert!(better(&with(&[0.31, 0.69], 0), &with(&[0.29, 0.71], 9)));
    assert!(better(&with(&[0.35, 0.65], 1), &with(&[0.45, 0.55], 0)));
    assert!(better(&with(&[0.45, 0.55], 1), &with(&[0.62, 0.38], 5)));
    assert!(!better(&with(&[0.68, 0.32], 5), &with(&[0.35, 0.65], 5)));
    assert!(!better(&with(&[0.4, 0.6], 5), &with(&[0.6, 0.4], 5)));
}

/// Balance on real matches: the match as set is what [`dive_shares`] says of it, and so is the step's; without leave
/// for a step there is none; and a step that is taken is fair and the better of the two.
#[test]
fn balance_dive_tests_the_match_and_its_step() {
    let go = AtomicBool::new(false);
    let seeds = 1..61u64;
    let mut steps = 0;
    for (a, b) in [
        ("PICCOLO", "TUBA"),
        ("FLUTE", "TROMBONE"),
        ("TUBA", "BASS DRUM"),
        ("OBOE", "HARP"),
    ] {
        let base = setup_of(Kind::Squads, &[&[a; 3], &[b; 3]], Formation::Line, None);
        let alone = balance_dive(&base, None, seeds.clone(), 4, &go).unwrap();
        assert!(alone.tried.is_none() && alone.step().is_none());
        assert_eq!(alone.first, dive_shares(&base, seeds.clone(), 4, &go).unwrap());
        let both = balance_dive(&base, Some(("line", 7)), seeds.clone(), 4, &go).unwrap();
        assert_eq!(both.first, alone.first);
        let weak = both.first.per_side.iter().any(|&s| s < 0.4 - BAND_SLACK);
        assert_eq!(
            both.tried.is_some(),
            weak && both.first.per_side.iter().sum::<f64>() > 0.0,
            "{a} v {b}"
        );
        if let Some((setup, second)) = &both.tried {
            steps += 1;
            assert_eq!(second, &dive_shares(setup, seeds.clone(), 4, &go).unwrap());
            assert_eq!(both.taken, second.fair && better(second, &both.first));
        }
        assert_eq!(both.shares(), both.step().map_or(&both.first, |(_, s)| s));
    }
    assert!(steps > 0, "one of these squads is uneven");
}
