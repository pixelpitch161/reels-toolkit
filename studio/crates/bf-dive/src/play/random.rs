//! Fights by the dice, and the rules every one of them keeps.

use std::collections::BTreeSet;

use super::*;
use crate::clock::{Clock, hit_beat};
use crate::fighters::testing::play_at;
use crate::kit::KITS;
use crate::lineup::{Kind, Start, dice};
use crate::record::{Cause, How, Light, Plant, Sign, Stop};
use crate::setup::Pick;
use crate::stage::{Sq, Stage, that_fit};
use crate::state::HEALTH;

const FIGHTS: u64 = 400;

/// Any kind of fight on any ready stage or the plain square, at any tempo, by any fighters.
fn drawn(seed: u64) -> Setup {
    drawn_among(seed, &[])
}

/// The same, with one of `keys` on about every second spot, if there are any.
fn drawn_among(seed: u64, keys: &[String]) -> Setup {
    let mut rng = Generator::new(seed);
    let kind = Kind::ALL[rng.choice_index(3)];
    let counts = match kind {
        Kind::Duel => vec![1; 2],
        Kind::Teams => vec![2 + rng.choice_index(3); 2],
        Kind::FreeForAll => vec![1; 3 + rng.choice_index(4)],
    };
    // (some teams are the same fighter on every spot)
    let squads = rng.random() < 0.2;
    let mut any = || match !keys.is_empty() && rng.random() < 0.5 {
        true => keys[rng.choice_index(keys.len())].clone(),
        false => KITS[rng.choice_index(KITS.len())].key.to_string(),
    };
    let side = |&n: &usize| match squads {
        true => vec![any(); n],
        false => (0..n).map(|_| any()).collect(),
    };
    let names: Vec<Vec<String>> = counts.iter().map(side).collect();
    let heads = counts.iter().sum();
    let ready = that_fit(heads);
    let ready = ready.get(rng.choice_index(ready.len() + 1));
    let pick = ready.map_or(Pick::Plain, |r| Pick::Ready(r.key));
    let starts = [Start::Line, Start::Wall, Start::Arrow, Start::Apart, Start::Dice];
    let starts: Vec<Start> = starts.into_iter().filter(|s| s.fits(kind)).collect();
    let start = starts[rng.choice_index(starts.len())];
    let clock = Clock::of_tempo(90.0 + 85.0 * rng.random());
    let squares = dice(&Stage::new(pick.map(heads)), &counts, &mut rng);
    let set_up = |start: Start| {
        let squares = squares.clone().filter(|_| start == Start::Dice);
        Setup::new(kind, &names, pick.clone(), start, squares, clock, seed)
    };
    // (not every line-up has room on every stage)
    set_up(start).or_else(|_| set_up(Start::Dice)).unwrap()
}

#[test]
fn every_fight_keeps_the_rules() {
    let won = (0..FIGHTS).filter(|&seed| keeps_the_rules(&drawn(seed))).count() as u64;
    assert!(won > FIGHTS / 2, "only {won} fights had a winner");
}

/// Many more of them, to find what rarely happens after a fighter's moves have changed: `DIVE_FIGHTS` says how many, and
/// `DIVE_KEYS` who shall be in most of them (roster keys with commas between them). Says which of them break a rule, and how.
#[test]
#[ignore = "a long look, by hand"]
fn a_long_look() {
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let many: u64 = var("DIVE_FIGHTS").parse().unwrap_or(5000);
    let keys: Vec<String> = var("DIVE_KEYS")
        .split(',')
        .filter(|k| !k.is_empty())
        .map(str::to_string)
        .collect();
    let broken = std::sync::Mutex::new(Vec::new());
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|threads| {
        for part in 0..4 {
            let (keys, broken) = (&keys, &broken);
            threads.spawn(move || {
                for seed in (part..many).step_by(4) {
                    let setup = drawn_among(seed, keys);
                    if let Err(said) = std::panic::catch_unwind(|| keeps_the_rules(&setup)) {
                        let said = said.downcast_ref::<String>().cloned().unwrap_or_default();
                        broken.lock().unwrap().push((seed, said));
                    }
                }
            });
        }
    });
    let _ = std::panic::take_hook();
    let mut broken = broken.into_inner().unwrap();
    broken.sort();
    for (seed, said) in &broken {
        let setup = drawn_among(*seed, &keys);
        let names: Vec<&str> = setup.sides.iter().flatten().map(|k| k.key).collect();
        let words: Vec<&str> = said.split_whitespace().collect();
        let turn = words.iter().position(|w| *w == "turn").and_then(|i| words.get(i + 1));
        let turn = turn.and_then(|n| n.trim_matches(|c: char| !c.is_ascii_digit()).parse::<u32>().ok());
        println!("fight {seed}: {names:?}\n    {}", said.replace('\n', " "));
        let mut game = begin(&setup);
        while turn.is_some()
            && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.next_turn())).unwrap_or(false)
        {
            let last = game.turns.last().unwrap();
            if Some(last.sn) == turn {
                let stays: Vec<String> = game.fight.stays.iter().map(|s| format!("{s:?}")).collect();
                println!(
                    "    in the turn of {} ({}), {:?}; {stays:?}",
                    last.who, names[last.who], last.play
                );
                break;
            }
        }
    }
    assert!(broken.is_empty(), "{} of {many} fights break a rule", broken.len());
}

/// Plays a fight and looks at it after every turn, and at the whole of it. Whether somebody won.
fn keeps_the_rules(setup: &Setup) -> bool {
    let seed = setup.seed;
    let mut game = begin(setup);
    let mut hp = vec![HEALTH; game.fight.field.heads];
    let mut seen = 0;
    while game.next_turn() {
        let turn = game.turns.last().unwrap();
        let now = format!("fight {seed}, turn {}", turn.sn);
        let log = game.fight.tape.as_ref().unwrap().written();
        in_the_order_of_play(&log[seen..], turn, &mut hp, &now);
        seen = log.len();
        the_board(&game.fight, &hp, &now);
        the_squares(&game.fight, log, setup, &now);
        the_walk(log, turn, &now);
        the_floor(&game.fight, log, &now);
        the_signs(&game.fight, &now);
        the_things(&game.fight, &now);
        the_stays(&game.fight, log, &now);
    }
    let tape = game.fight.tape.as_ref().unwrap();
    let log = tape.written().to_vec();
    let up: Vec<BTreeSet<Sign>> = (0..hp.len()).map(|v| tape.up(v).iter().copied().collect()).collect();
    let staying: Vec<u32> = game.fight.stays.iter().map(|s| s.id).collect();
    let there: Vec<(usize, Plant)> = tape.still_there().map(|(by, what, _)| (by, what.clone())).collect();
    let times = game.times;
    let m = game.record();
    let now = format!("fight {seed}");
    assert_eq!(m.hp, hp, "{now}");
    the_turns(&m, &now);
    the_last_knock_out(&m, &log, &now);
    in_the_order_of_time(&m, up, there, &now);
    all_that_came(&m, staying, &now);
    the_lights(&m, &log, times, &now);
    m.winner.is_some()
}

/// Whom something happens to, and who does it, if that takes somebody who is still in the fight.
fn who(what: &What) -> (Vec<usize>, Option<usize>) {
    use What::*;
    let its_own = |how: &How| {
        use How::*;
        matches!(how, Step | Jump | Fly | Dive | Dash | Run | Ram | Strut | Dark)
    };
    match *what {
        Move { who, ref how, .. } if its_own(how) => (vec![], Some(who)),
        Move { who, .. } | Hurt { who, .. } | Heal { who, .. } | On { who, .. } | Off { who, .. } => (vec![who], None),
        Block { who, .. } => (vec![who], None),
        Swap { who, with } => (vec![with], Some(who)),
        Link { a, b, by } => ([a, b].into_iter().filter(|&v| v != by).collect(), Some(by)),
        Turn { who, .. } | Skip { who } | Strike { who, .. } | Copy { who, .. } | Ghost { who, .. } => {
            (vec![], Some(who))
        }
        Row { who, .. } | Land { who, .. } | Chain { who, .. } | Taps { who, .. } | Tilt { who, .. } => {
            (vec![], Some(who))
        }
        Wall { by, .. } | Hole { by, .. } | Lay { by, .. } | Plant { by, .. } | Spout { by, .. } => (vec![], Some(by)),
        Comes { by, .. } | Does { id: None, by, .. } => (vec![], Some(by)),
        // (what somebody left behind, and a crash comes after its hit)
        Out { .. } | Boom { .. } | Gone { .. } | Clear { .. } | Crash { .. } => (vec![], None),
        Does { .. } | Goes { .. } => (vec![], None),
    }
}

/// Health only changes with a word, and who is out does nothing more, and nothing more happens to it.
fn in_the_order_of_play(events: &[Event], turn: &Turn, hp: &mut [u16], now: &str) {
    let mut out = hp.iter().map(|&hp| hp == 0).collect::<Vec<_>>();
    for e in events {
        assert_eq!(e.sn, turn.sn, "{now}: {e:?}");
        match e.what {
            What::Hurt { who, dmg, hp: left, .. } => {
                assert!(dmg > 0 && hp[who].checked_sub(dmg) == Some(left), "{now}: {e:?}");
                hp[who] = left;
            }
            What::Heal {
                who, amount, hp: more, ..
            } => {
                assert!(amount > 0 && hp[who] + amount == more && more <= HEALTH, "{now}: {e:?}");
                hp[who] = more;
            }
            What::Out { who, .. } => {
                assert!(hp[who] == 0 && !out[who], "{now}: {e:?}");
                out[who] = true;
            }
            _ => {}
        }
        let (to, by) = who(&e.what);
        assert!(!to.iter().any(|&v| out[v]), "{now}: {e:?} after its knock-out");
        assert!(!by.is_some_and(|v| out[v]), "{now}: {e:?} by who is out");
    }
    // (an echo of somebody's, say, never comes in the middle of a move's hits: whoever it knocks out has had them all)
    for (i, e) in events.iter().enumerate() {
        if let What::Out { who, .. } = e.what {
            let hits = |e: &&Event| matches!(e.what, What::Hurt { who: v, .. } if v == who);
            let last = events[..i].iter().filter(hits).map(|e| e.beat).fold(0.0, f64::max);
            assert!(
                e.beat >= last,
                "{now}: {who} is out at {} and hit again at {last}",
                e.beat
            );
        }
    }
    let without_a_word = (0..hp.len()).find(|&v| (hp[v] == 0) != out[v]);
    assert_eq!(without_a_word, None, "{now}: out without a word");
}

/// Everybody has the health the log says, and a square of its own that isn't shut.
fn the_board(fight: &Fight, hp: &[u16], now: &str) {
    for (v, &hp) in hp.iter().enumerate() {
        assert_eq!(fight.hp(v), hp, "{now}: the health of {v}");
    }
    for v in fight.there() {
        let q = fight.at(v);
        for q in fight.body(v) {
            assert_eq!(fight.who(q), Some(v), "{now}: {v} isn't alone on {q}");
        }
        assert!(!fight.shut(q), "{now}: {v} stands in a wall, a hole or a bumper");
    }
    let bodies: usize = fight.there().into_iter().map(|v| fight.body(v).many()).sum();
    let taken = (0..fight.field.stage.n()).filter(|&q| fight.who(q).is_some()).count();
    assert_eq!(taken, bodies, "{now}: somebody is left on a square");
}

/// What stays on the stage is there for a reason, does to the squares what it says, and is written down.
fn the_stays(fight: &Fight, log: &[Event], now: &str) {
    for stay in &fight.stays {
        assert!(!fight.is_lost(stay), "{now}: {stay:?} belongs to who is out");
        let said = |e: &Event| matches!(&e.what, What::Comes { id, .. } if *id == stay.id);
        assert!(log.iter().any(said), "{now}: {stay:?} came without a word");
    }
    let mut again = fight.imagined();
    again.stand_again();
    assert_eq!(again.stood, fight.stood, "{now}");
    for v in fight.living() {
        let x = fight.of(v);
        let odd = x.away || !x.also.none();
        assert!(
            !odd || !fight.stays.is_empty(),
            "{now}: {v} is off its square for nothing"
        );
    }
}

/// Everything that came to stay goes once, after it came, or is still there at the end.
fn all_that_came(m: &Match, staying: Vec<u32>, now: &str) {
    let mut there = Vec::new();
    for e in &m.log {
        match &e.what {
            What::Comes { id, .. } => there.push(*id),
            What::Does { id: Some(id), .. } => assert!(there.contains(id), "{now}: {e:?} isn't there"),
            What::Goes { id, .. } => {
                let i = there.iter().position(|t| t == id);
                there.remove(i.unwrap_or_else(|| panic!("{now}: {e:?} wasn't there")));
            }
            _ => {}
        }
    }
    there.sort_unstable();
    assert_eq!(there, staying, "{now}");
}

/// Who goes through the log in time order finds everybody on its square after every turn.
fn the_squares(fight: &Fight, log: &[Event], setup: &Setup, now: &str) {
    let mut at = setup.squares.clone();
    let mut log: Vec<&Event> = log.iter().collect();
    log.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    for e in log {
        match e.what {
            What::Move { who, to, .. } => at[who] = to,
            What::Swap { who, with } => at.swap(who, with),
            _ => {}
        }
    }
    for v in fight.there() {
        assert_eq!(at[v], fight.field.sq(fight.at(v)), "{now}: the square of {v} by time");
    }
}

/// So does who goes through it for what stands and lies on every square.
fn the_floor(fight: &Fight, log: &[Event], now: &str) {
    let n = fight.field.stage.n();
    let (mut walls, mut holes, mut lies) = (vec![0; n], vec![0; n], vec![None; n]);
    let at = |sq: &Sq| fight.field.stage.find(*sq).unwrap();
    let mut log: Vec<&Event> = log.iter().collect();
    log.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    for e in log {
        match &e.what {
            What::Wall { sq, until, .. } => sq.iter().for_each(|s| walls[at(s)] = *until),
            What::Hole { sq, until, .. } => (holes[at(sq)], lies[at(sq)]) = (*until, None),
            What::Lay { by, what, sq, until } => sq.iter().for_each(|s| lies[at(s)] = Some((*by, *what, *until))),
            What::Clear { sq } => sq.iter().for_each(|s| lies[at(s)] = None),
            _ => {}
        }
    }
    let sn = u32::from(fight.now.sn);
    for q in 0..n {
        assert_eq!(
            (walls[q] > sn, holes[q] > sn),
            (fight.walled(q), fight.broken(q)),
            "{now}: {q}"
        );
        let there = fight.lies(q).map(|l| (usize::from(l.by), l.what, u32::from(l.until)));
        assert_eq!(lies[q].filter(|l| l.2 > sn), there, "{now}: {q}");
    }
}

/// A fighter has arrived before its move takes it along, and its steps come one after the other.
fn the_walk(log: &[Event], turn: &Turn, now: &str) {
    let mine = || log.iter().filter(|e| e.sn == turn.sn);
    let step = |e: &&Event| matches!(e.what, What::Move { who, how: How::Step, .. } if who == turn.who);
    let strike = mine().position(|e| matches!(e.what, What::Strike { .. }));
    let (Some(strike), true) = (strike, turn.steps > 0) else {
        return;
    };
    let steps: Vec<f64> = mine().take(strike).filter(step).map(|e| e.beat).collect();
    assert_eq!(steps.len(), usize::from(turn.steps), "{now}");
    let takes_it = |e: &&Event| matches!(e.what, What::Move { who, .. } | What::Swap { who, .. } if who == turn.who);
    let first = mine()
        .skip(strike)
        .filter(takes_it)
        .map(|e| e.beat)
        .fold(turn.hit(), f64::min);
    let space = first - steps[steps.len() - 1];
    assert!(
        steps[0] >= turn.start() && space > 0.0,
        "{now}: {steps:?}, and it begins at {first}"
    );
    assert!(steps.is_sorted_by(|a, b| b - a > 0.12), "{now}: {steps:?}");
}

/// The signs that are written down as up are the ones everybody is under.
fn the_signs(fight: &Fight, now: &str) {
    for v in 0..fight.field.heads {
        let tape = fight.tape.as_ref().unwrap();
        let mut up: BTreeSet<Sign> = tape.up(v).iter().chain(tape.unseen(v)).copied().collect();
        // (once its stronger turn has come, a fighter doesn't know any more which of the two signs that came with)
        if up.remove(&Sign::Next) {
            up.insert(Sign::Strong);
        }
        assert_eq!(up, under(fight, v), "{now}: the signs of {v}");
    }
}

/// What `v` is under, as its state says.
fn under(fight: &Fight, v: usize) -> BTreeSet<Sign> {
    if !fight.alive(v) {
        return BTreeSet::new();
    }
    let x = fight.of(v);
    let living = fight.living();
    let stung = living.into_iter().any(|w| fight.of(w).queen == Some(v as u8));
    let plugged = living.into_iter().any(|w| {
        let to = fight
            .of(w)
            .cable
            .map(|c| usize::from(c.to))
            .filter(|&to| fight.alive(to));
        to.is_some_and(|to| w == v || to == v)
    });
    let signs = [
        (Sign::Burn, x.burn > 0),
        (Sign::Poison, x.poison > 0.0),
        (Sign::Freeze, x.freeze),
        (Sign::Stuck, x.stuck > 0),
        (Sign::Slow, x.slow),
        (Sign::Dug, x.dug),
        (Sign::Arch, x.arch.is_some()),
        (Sign::Fog, x.fog.is_some()),
        (Sign::Shut, x.shut),
        (Sign::Strong, x.strong > 1.0 || x.next > 1.0),
        (Sign::Weak, x.weak < 1.0),
        (Sign::Mute, x.mute > 1),
        (Sign::Scared, x.scared.is_some()),
        (Sign::Shiver, x.shiver > 0.0),
        (Sign::Hat, x.hat),
        (Sign::Small, x.small > 0),
        (Sign::Hot, x.hot > 0),
        (Sign::Record, x.record > 0),
        (Sign::Mark, x.mark.is_some()),
        (Sign::Sat, x.sat > 0),
        (Sign::Queen, stung),
        (Sign::Skank, x.skank),
        (Sign::Hug, x.hug.is_some_and(|w| fight.alive(w.into()))),
        (Sign::Link, plugged),
        (Sign::Flam, x.flam.is_some()),
        (Sign::Sustain, x.rings.is_some()),
    ];
    let up = signs.into_iter().filter(|&(_, up)| up).map(|(sign, _)| sign);
    up.chain(x.shield.map(Sign::Shield)).collect()
}

/// Everything set up is written down as such, and nobody who is out has anything left.
fn the_things(fight: &Fight, now: &str) {
    let written: BTreeSet<u16> = fight.tape.as_ref().unwrap().still_there().map(|(.., id)| id).collect();
    let there: BTreeSet<u16> = fight.things.iter().map(|t| t.id).collect();
    assert_eq!(written, there, "{now}");
    for thing in &fight.things {
        assert!(!fight.lost(thing), "{now}: {thing:?} belongs to who is out");
    }
}

/// The sides take turns, and so do the fighters of a side; whoever is out is skipped, and nobody waits for a missed one.
fn the_turns(m: &Match, now: &str) {
    assert!(m.hp.iter().any(|&hp| hp > 0), "{now} leaves nobody");
    let mut place = 0;
    let mut last = vec![None; m.sides()];
    let mut rests = vec![false; m.sides()];
    let mut n = 1;
    for (t, sn) in m.turns.iter().zip(1..) {
        let now = format!("{now}, turn {sn}");
        let standing = |v: &usize| !m.outs.iter().any(|o| o.who == *v && o.sn < sn);
        let its = |side: u8| m.of_side(side).filter(standing);
        while its(m.order[place % m.sides()]).next().is_none() {
            place += 1;
        }
        let side = m.order[place % m.sides()];
        place += 1;
        let before = &mut last[usize::from(side)];
        let next = its(side).find(|&v| before.is_some_and(|b| v > b));
        let next = next.or(its(side).next());
        *before = next;
        assert_eq!((t.sn, t.n, t.side, Some(t.who)), (sn, n, side, next), "{now}");

        let mine = || m.log.iter().filter(|e| e.sn == sn);
        let start = mine().find(|e| matches!(e.what, What::Turn { who, .. } if who == t.who));
        n += u32::from(start.is_some());
        assert!(start.is_none_or(|e| e.beat == t.start()), "{now} starts late");
        let strike = mine().find_map(|e| match e.what {
            What::Strike { who, slot } => Some((who, slot, e.beat)),
            _ => None,
        });
        let struck = match t.play {
            Play::Move(slot) | Play::Spoilt(slot) => Some((t.who, slot, t.hit())),
            _ => None,
        };
        assert_eq!(strike, struck, "{now}");
        // After an LV2 or LV3 the side's next one plays neither.
        let big = matches!(t.special(), Some(Slot::Lv2 | Slot::Lv3));
        let rests = &mut rests[usize::from(side)];
        assert!(!(big && *rests), "{now} plays a special right after one");
        *rests = big;
    }
}

/// The fight ends with a hit of the one whose turn it is, or with what that hit brings with it.
fn the_last_knock_out(m: &Match, log: &[Event], now: &str) {
    if m.winner.is_none() {
        return;
    }
    let last = log.iter().rposition(|e| matches!(e.what, What::Out { .. })).unwrap();
    let What::Out { who: out, .. } = log[last].what else {
        unreachable!()
    };
    let how = log[..last].iter().rev().find_map(|e| match e.what {
        What::Hurt { who, from, .. } if who == out => Some(from),
        _ => None,
    });
    use Cause::*;
    // (a push into a bumper or a wire is part of the hit, and so is the poison that a move makes work at once)
    let of_a_hit = [Hit, Flam, Link, Hug, Back, Crash, Sting, Bumper, Wire, Poison, Own];
    assert!(
        how.is_some_and(|from| of_a_hit.contains(&from)),
        "{now} ends by {how:?}"
    );
    let turn = m.turns.last().unwrap();
    // (something of its own may play that turn for it)
    assert!(
        matches!(turn.play, Play::Move(_) | Play::Taken),
        "{now} ends with {turn:?}"
    );
    assert_eq!(log[last].sn, turn.sn, "{now} goes on after its end");
    // (the hits of a move come up to three beats before or after the big one)
    assert!(
        (log[last].beat - turn.hit()).abs() <= 3.0,
        "{now} ends at {}",
        log[last].beat
    );
}

/// Everything is in time order, and every sign and everything set up ends once, or is still there at the end.
fn in_the_order_of_time(m: &Match, still_up: Vec<BTreeSet<Sign>>, still_there: Vec<(usize, Plant)>, now: &str) {
    assert!(m.log.is_sorted_by(|a, b| a.beat <= b.beat), "{now}");
    assert!(m.lights.is_sorted_by(|a, b| a.beat <= b.beat), "{now}");
    assert!(
        m.log.iter().all(|e| (5.0..=hit_beat(m.clock.bars)).contains(&e.beat)),
        "{now}"
    );
    let knock_out = |e: &Event| match e.what {
        What::Out { who, by } => Some((e.beat, e.sn, who, by)),
        _ => None,
    };
    let outs: Vec<_> = m.outs.iter().map(|o| (o.beat, o.sn, o.who, o.by)).collect();
    assert_eq!(m.log.iter().filter_map(knock_out).collect::<Vec<_>>(), outs, "{now}");

    let mut up = vec![BTreeSet::new(); m.fighters.len()];
    let mut there: Vec<(usize, Plant)> = Vec::new();
    let once = |p: &Plant| {
        use Plant::*;
        !matches!(p, Coil { .. } | Beam { .. } | Buzz | Hive { .. } | Spout { .. })
    };
    // (the hits of a move aren't played in the order of their time, so a sign can still come or go on who is out)
    let mut out = BTreeSet::new();
    for e in &m.log {
        let at_once = |what: What| m.log.iter().any(|o| o.beat == e.beat && o.what == what);
        match &e.what {
            What::On { who, sign, .. } if !out.contains(who) => {
                up[*who].insert(*sign);
            }
            What::Link { a, b, .. } => {
                for &v in [a, b].into_iter().filter(|v| !out.contains(*v)) {
                    up[v].insert(Sign::Link);
                }
            }
            What::Off { who, sign } if !out.contains(who) => assert!(up[*who].remove(sign), "{now}: {e:?} wasn't up"),
            What::Out { who, .. } => {
                up[*who].clear();
                out.insert(*who);
            }
            // What a sign is there for ends it. (Who is off the stage misses its turn, too, or whom a move keeps from it
            // that shows that in its own way.)
            What::Skip { who } if up[*who].contains(&Sign::Freeze) => {
                let off = What::Off {
                    who: *who,
                    sign: Sign::Freeze,
                };
                assert!(at_once(off), "{now}: {e:?} stays frozen");
            }
            What::Block {
                who,
                how: Stop::Shield(guard),
                first: true,
                ..
            } => {
                let sign = Sign::Shield(*guard);
                assert!(at_once(What::Off { who: *who, sign }), "{now}: {e:?} stays up");
            }
            What::Plant { by, what } => there.push((*by, what.clone())),
            What::Boom { by, what } | What::Gone { by, what } => {
                let its = |t: &(usize, Plant)| t.0 == *by && t.1 == *what;
                let i = there.iter().position(its);
                there.remove(i.unwrap_or_else(|| panic!("{now}: {e:?} wasn't there")));
                let goes_off = matches!(e.what, What::Boom { .. });
                assert!(once(what) || !goes_off, "{now}: {e:?}");
            }
            _ => {}
        }
    }
    assert_eq!(up, still_up, "{now}");
    let sorted = |mut things: Vec<(usize, Plant)>| {
        things.sort_by_key(|t| format!("{t:?}"));
        things
    };
    assert_eq!(sorted(there), sorted(still_there), "{now}");
}

/// A light is up exactly while its special can be played (but for the turn a side rests, and for a mute one).
fn the_lights(m: &Match, log: &[Event], times: Times, now: &str) {
    for who in 0..m.fighters.len() {
        for slot in [Slot::Lv2, Slot::Lv3, Slot::Low] {
            let its = |l: &&Light| l.who == who && l.slot == slot;
            let lights: Vec<(f64, bool)> = m.lights.iter().filter(its).map(|l| (l.beat, l.on)).collect();
            let expected = match slot {
                Slot::Lv2 => by_the_clock(m, who, slot, times.lv2),
                Slot::Lv3 => by_the_clock(m, who, slot, times.lv3),
                _ => by_health(log, who),
            };
            let Some(out) = m.outs.iter().find(|o| o.who == who) else {
                assert_eq!(lights, expected, "{now}: {slot:?} of {who}");
                continue;
            };
            assert!(lights.last().is_none_or(|l| !l.1), "{now}: {slot:?} of {who} stays on");
            // (who goes out in its own turn may get a light back before that, or not)
            if slot == Slot::Low || !m.turns.iter().any(|t| t.sn == out.sn && t.who == who) {
                assert_eq!(lights, until(expected, out.beat), "{now}: {slot:?} of {who}");
            }
        }
    }
}

/// The LV2 or LV3 of `who`: up from the start of turn `first`, dark when it is played, and up again with the big beat of
/// the third of its turns from then on.
fn by_the_clock(m: &Match, who: usize, slot: Slot, first: u32) -> Vec<(f64, bool)> {
    let Some(opens) = m.turns.iter().find(|t| t.n == first) else {
        return Vec::new();
    };
    if m.outs.iter().any(|o| o.who == who && o.sn < opens.sn) {
        return Vec::new();
    }
    // (a missed turn counts, too, and is over when it starts)
    let its: Vec<&Turn> = m.turns.iter().filter(|t| t.who == who).collect();
    let over = |t: &Turn| if t.play == Play::Missed { t.start() } else { t.hit() };
    let mut lights = vec![(opens.start(), true)];
    for (i, t) in its.iter().enumerate() {
        if t.special() == Some(slot) {
            assert!(lights.last().unwrap().1, "played in the dark");
            lights.push((t.hit(), false));
            lights.extend(its.get(i + 2).map(|t| (over(t), true)));
        }
    }
    lights
}

/// The LOW of `who`: up while it has 300 health or less, until it is played.
fn by_health(log: &[Event], who: usize) -> Vec<(f64, bool)> {
    let mut lights: Vec<(f64, bool)> = Vec::new();
    let mut lit = false;
    for e in log {
        let on = match e.what {
            What::Hurt { who: v, hp, .. } | What::Heal { who: v, hp, .. } if v == who => (1..=300).contains(&hp),
            What::Strike {
                who: v,
                slot: Slot::Low,
            } if v == who => {
                lights.push((e.beat, false));
                return lights;
            }
            _ => continue,
        };
        if on != lit {
            let beat = lights.last().map_or(e.beat, |l| l.0.max(e.beat));
            lights.push((beat, on));
            lit = on;
        }
    }
    lights
}

/// All of them are dark when their fighter goes `out`.
fn until(mut lights: Vec<(f64, bool)>, out: f64) -> Vec<(f64, bool)> {
    lights.retain(|l| l.0 < out);
    if lights.last().is_some_and(|l| l.1) {
        lights.push((out, false));
    }
    lights
}

#[test]
fn a_seed_is_a_fight() {
    for seed in [3, 14, 15] {
        let mut setup = drawn(seed);
        let m = run(&setup);
        assert_eq!(run(&setup), m);
        setup.seed += 1000;
        assert_ne!(run(&setup).log, m.log);
    }
}

/// Whoever something else has made walk is not taken along by its own move before it has got there.
#[test]
fn a_forced_walk_comes_to_its_end() {
    let names = ["CELLO", "BASS SAX"].map(|key| vec![key.to_string()]);
    let clock = Clock::of_tempo(118.0);
    let setup = Setup::new(Kind::Duel, &names, Pick::Plain, Start::Line, None, clock, 1).unwrap();
    let mut game = begin(&setup);
    game.order = vec![1, 0];
    // It loves a cactus that it isn't standing at any more, and it is told to tip the stage.
    let fight = &mut game.fight;
    let at = fight.at(1);
    let aim = fight.act(0, Slot::Lv2).aims(fight, 0)[0];
    play_at(fight, 0, Slot::Lv2, aim);
    fight.put(1, at, How::Push);
    game.parts[1].push_back(Given::Move(Slot::Lv3, None));
    game.parts[0].push_back(Given::Nothing);
    assert!(game.next_turn());
    let turn = game.turns.last().unwrap();
    assert!(turn.who == 1 && turn.steps > 0, "it runs back to the cactus");
    assert_eq!(turn.play, Play::Walk);
    // There is time for it on its next turn.
    assert!(game.next_turn() && game.next_turn());
    let turn = game.turns.last().unwrap();
    assert_eq!((turn.who, turn.play), (1, Play::Move(Slot::Lv3)));
}
