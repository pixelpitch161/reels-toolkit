//! What the director's cue sheets keep to, over hundreds of fights.

use bf_core::dmath;
use bf_dive::record::{Cause, Event, How, Match, Play, What, move_name};

use super::super::camera::{cam_at, cam_plan};
use super::super::crowd::{Crowd, carry_off};
use super::super::cue::{Flare, Sq};
use super::super::fixtures::{Staged, all, moves};
use super::super::geo::Geo;
use super::{Leg, ONE_AT_A_TIME, SHORT, Show, apart, spot};
use crate::config::{H, W};

/// Which fight, for a failure's words.
fn of(s: &Staged) -> String {
    let m = s.m;
    format!(
        "{:?} of {} seed {} at {:.0} bpm",
        m.kind,
        m.fighters.len(),
        m.seed,
        m.clock.bpm
    )
}

/// The fights that are won at least a bar before the line-up comes back: no other is ever made into a video.
fn made() -> impl Iterator<Item = &'static Staged> {
    let in_time = |s: &&Staged| {
        s.m.ko()
            .is_some_and(|o| o.beat <= 4.0 * (f64::from(s.m.clock.bars) - 2.0))
    };
    all().iter().filter(in_time)
}

/// Two times that are the same.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Every move is struck on its big beat, its steps come before that, one after the other and on the record's beats but for
/// the few that would run into the turn before, and every hit it lands is shown on whom it hits, on its beat.
#[test]
fn every_strike_lands_on_its_beat() {
    let (mut struck, mut stepped, mut moved, mut hits) = (0, 0, 0, 0);
    for s in all() {
        let (m, beat) = (s.m, s.m.clock.beat());
        for turn in m.turns.iter().filter(|t| matches!(t.play, Play::Move(_))) {
            let what = format!("{} turn {}", of(s), turn.sn);
            let act = s
                .cues
                .acts
                .iter()
                .find(|a| a.sn == turn.sn)
                .unwrap_or_else(|| panic!("{what}: an act"));
            assert_eq!(act.who, turn.who);
            assert!(
                same(act.t_one, m.clock.at(turn.hit())),
                "{what}: struck at {}",
                act.t_one
            );
            assert!(act.t_start < act.t_one, "{what}: starts at {}", act.t_start);
            struck += 1;
            // the steps
            let log = || m.log.iter().filter(|e| e.sn == turn.sn);
            let steps: Vec<(f64, Sq)> = log()
                .filter_map(|e| match e.what {
                    What::Move {
                        who,
                        to,
                        how: How::Step,
                        ..
                    } if who == turn.who && e.beat < turn.hit() => Some((m.clock.at(e.beat), to)),
                    _ => None,
                })
                .collect();
            assert_eq!(
                steps.iter().map(|s| s.1).collect::<Vec<_>>(),
                act.steps.iter().map(|s| s.to).collect::<Vec<_>>(),
                "{what}"
            );
            let mut free = f64::NEG_INFINITY;
            for (step, (t, _)) in act.steps.iter().zip(&steps) {
                assert!(
                    step.t.0 >= free - 1e-6 && step.t.1 > step.t.0 && step.t.1 < act.t_one,
                    "{what}: {:?}",
                    act.steps
                );
                free = step.t.1;
                stepped += 1;
                moved += usize::from(!same(step.t.1, *t));
            }
            // the hits
            for e in log() {
                let What::Hurt {
                    who,
                    by,
                    from: Cause::Hit,
                    ..
                } = e.what
                else {
                    continue;
                };
                if by != turn.who || who == by {
                    continue;
                }
                let t = m.clock.at(e.beat);
                assert!(
                    act.does.iter().any(|h| h.who == who && same(h.t, t)),
                    "{what}: the hit on {who} at beat {}: {:?}",
                    e.beat,
                    act.does
                );
                hits += 1;
            }
            assert!(
                act.does.iter().all(|h| h.t < act.t_one + 4.0 * beat),
                "{what}: {:?}",
                act.does
            );
        }
        // one aims at a time
        for w in s.cues.acts.windows(2) {
            assert!(w[0].t_one < w[1].t_one);
            let first = w[1].does.iter().map(|h| h.t).fold(w[1].t_one, f64::min);
            assert!(
                w[1].t_start >= w[0].t_one + ONE_AT_A_TIME * beat - 1e-6 || w[1].t_start >= first - 0.13 * beat,
                "{}",
                of(s)
            );
        }
    }
    eprintln!("{struck} strikes, {hits} hits, {stepped} steps, {moved} on another beat");
    assert!(
        struck > 9000 && moved * 25 < stepped,
        "{struck} strikes, {moved} of {stepped} steps moved"
    );
}

/// Whoever is thrown until just before its steps takes them as soon as it can, each of them on a note of its turn's bar.
#[test]
fn a_step_right_after_a_throw_is_on_a_note() {
    let s = &all()[0];
    let (at, one) = (Sq::new(0, 0), 40.0);
    // (when it lands, in beats before the big one; the beats of its steps, and when it takes them)
    let cases: [(f64, &[f64], &[f64]); 5] = [
        (3.4, &[3.0], &[3.0]),
        (3.13, &[3.0], &[3.0]),
        (3.1, &[3.0], &[2.875]),
        (1.1, &[2.0, 1.0], &[0.875, 0.75]),
        (0.8, &[3.0, 2.0, 1.0], &[0.625, 0.5, 0.375]),
    ];
    for (lands, steps, taken) in cases {
        let mut show = Show::new(s.m, &s.geo, &[]);
        show.tracks[0].legs.push(Leg {
            t: (one - lands - 0.9, one - lands),
            from: (1.0, 0.0),
            to: (0.0, 0.0),
            sent: true,
            jump: None,
        });
        let steps = steps.iter().map(|b| (one - b, at)).collect();
        let got: Vec<f64> = show.in_time(0, one, steps).iter().map(|s| one - s.0).collect();
        assert!(
            got.len() == taken.len() && got.iter().zip(taken).all(|(a, b)| same(*a, *b)),
            "lands {lands} before: {got:?} instead of {taken:?}"
        );
        // (and the throw is seen to its end)
        show.tracks[0].go((one - got[0] - 0.4, one - got[0]), (0.0, 1.0), false);
        let throw = show.tracks[0].legs[0].t;
        assert!(same(throw.1, one - lands), "lands {lands} before: {throw:?}");
    }
}

/// Everybody gets to every square the record has it on, in that order, and is there when it goes on from it; nobody ever
/// jumps on the way.
#[test]
fn everybody_ends_where_the_record_has_it() {
    let (mut checked, mut quickest) = (0, 0.0f64);
    for s in all() {
        let (m, beat) = (s.m, s.m.clock.beat());
        for f in 0..m.fighters.len() {
            // when it sets off for which square and when it is there, by the record
            let mut ways: Vec<(f64, f64, Sq)> = vec![(f64::NEG_INFINITY, f64::NEG_INFINITY, m.fighters[f].start)];
            let mut log: Vec<_> = m.log.iter().collect();
            log.sort_by_key(|e| e.sn);
            let mut out = f64::INFINITY;
            for e in log {
                match e.what {
                    What::Move { who, to, way, .. } if who == f => {
                        let (from, until) = match way {
                            Some(way) if way.lands => (e.beat - way.beats, e.beat),
                            Some(way) => (e.beat, e.beat + way.beats),
                            None => (e.beat, e.beat),
                        };
                        ways.push((from, until, to));
                    }
                    What::Out { who, .. } if who == f => out = e.beat,
                    _ => {}
                }
            }
            let end = 4.0 * (f64::from(m.clock.bars) - 1.0);
            for i in 0..ways.len() {
                let (_, there, on) = ways[i];
                let next = ways.get(i + 1).map_or(end.min(out), |n| n.0.min(out));
                // (a step sets off up to a beat before it lands, and one that makes room takes a moment)
                if next - there < 2.4 {
                    continue;
                }
                let t = m.clock.at(next) - 0.95 * beat;
                let pose = s
                    .fighters
                    .pose(f, t)
                    .unwrap_or_else(|| panic!("{}: {f} at beat {next}", of(s)));
                assert!(
                    (pose.c - f64::from(on.c)).abs() < 1e-6 && (pose.r - f64::from(on.r)).abs() < 1e-6,
                    "{}: fighter {f} before beat {next} is at {:?}, not on {on:?}",
                    of(s),
                    (pose.c, pose.r),
                );
                assert_eq!(s.places.at(f, t), Some(on));
                checked += 1;
            }
            // never a jump: in a 240th of a second it goes no further than a way as long as its own does that is cut as
            // short as can be (in its middle it is half as fast again, as it sets off and stops gently)
            let dt = 1.0 / 240.0;
            let jumps = s.cues.extras.jumps.iter().filter(|j| j.who == f);
            let steps = s.cues.acts.iter().filter(|a| a.who == f).flat_map(|a| &a.steps);
            let from = |t: f64| s.fighters.pose(f, t - 1e-6).map_or((0.0, 0.0), |p| (p.c, p.r));
            let goes: Vec<((f64, f64), f64)> = jumps
                .map(|j| (j.t, apart(j.from, j.to)))
                .chain(steps.map(|p| (p.t, apart(from(p.t.0), spot(p.to)))))
                .collect();
            let limit = |t: f64| {
                let on = goes.iter().filter(|w| t > w.0.0 && t < w.0.1 + dt);
                1.5 * on.map(|w| w.1).fold(1.0, f64::max) * dt / (SHORT * beat)
            };
            let mut was = s.fighters.pose(f, 0.0).map(|p| (p.c, p.r));
            for i in 1..(m.clock.bar * f64::from(m.clock.bars) / dt) as usize {
                let t = i as f64 * dt;
                let now = s.fighters.pose(f, t).map(|p| (p.c, p.r));
                if let (Some(a), Some(b)) = (was, now)
                    && !in_no_time(m, f, t)
                {
                    let (far, most) = (apart(a, b), limit(t));
                    quickest = quickest.max(far / most);
                    assert!(
                        far <= most,
                        "{}: fighter {f} jumps {far:.2} squares at {t:.3} (beat {:.2})",
                        of(s),
                        t / beat
                    );
                }
                was = now;
            }
        }
    }
    eprintln!("{checked} stands, the quickest way at {quickest:.2} of what is allowed");
    assert!(checked > 5000, "{checked}");
}

/// Whether `f` goes somewhere in no time around `t`.
fn in_no_time(m: &Match, f: usize, t: f64) -> bool {
    m.log.iter().any(|e| {
        let its = matches!(e.what, What::Move { who, way: Some(way), .. } if who == f && way.beats <= 0.0);
        its && (m.clock.at(e.beat) - t).abs() < 0.2
    })
}

/// Whoever is out has flown into the crowd two beats after its last hit, off the stage, and stays there: it has no
/// pose, no turn, no step and no hit any more, nothing flares up on it, and it lies in the crowd's hands once. At the
/// end the winners alone stand on the stage.
#[test]
fn who_is_out_is_in_the_crowds_hands() {
    let mut outs = 0;
    for s in made() {
        let (m, beat) = (s.m, s.m.clock.beat());
        let crowd = Crowd::new(&s.cues, &s.geo);
        assert_eq!(s.cues.outs.len(), m.outs.len(), "{}", of(s));
        for o in &m.outs {
            outs += 1;
            let (x, what) = (
                s.cues.out(o.who).expect("its exit"),
                format!("{}: {} out at {}", of(s), o.who, o.beat),
            );
            assert_eq!(x.by, o.by, "{what}");
            let t = m.clock.at(o.beat);
            assert!(
                x.t >= t - 1e-6 && x.t <= t + 1.3 * beat && x.lands > x.t && x.lands < x.t + 2.0 * beat,
                "{what}: {x:?}"
            );
            assert!(
                s.fighters.pose(o.who, x.lands - 0.01).is_some_and(|p| !p.grounded),
                "{what} still flies"
            );
            let to = s.fighters.pose(o.who, x.lands - 1e-6).expect("a pose");
            assert!(
                !s.geo.holds(s.geo.tc(to.c, to.r)),
                "{what}: lands on the stage at {:?}",
                (to.c, to.r)
            );
            // (nor in a pit, where nobody could catch it)
            assert!(
                !s.geo.enclosed(to.c.round() as i32, to.r.round() as i32),
                "{what}: lands in a pit"
            );
            // (and the end shows who wins alone)
            for w in (0..m.fighters.len()).filter(|&w| m.outs.iter().all(|o| o.who != w)) {
                let stands = s.fighters.pose(w, m.clock.at(m.outs[m.outs.len() - 1].beat) + 2.0);
                let far = stands.map_or(9.0, |p| dmath::hypot(p.c - to.c, p.r - to.r));
                assert!(far > 1.3, "{what}: lies {far:.2} squares from {w}, who wins");
            }
            for t in [x.lands + 1e-6, x.lands + 1.0, 60.9] {
                assert!(s.fighters.pose(o.who, t).is_none(), "{what}: stands at {t}");
            }
            let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
            // (over the last bar's first beat they sink into the crowd)
            let times = [x.lands + 0.05, x.lands + 1.0, last - 0.1].into_iter();
            for t in times.filter(|t| !(last..last + 1.0).contains(t)) {
                let held = crowd.balls(t).iter().filter(|b| b.0 == o.who).count();
                assert_eq!(held, usize::from(t > x.lands && t < last), "{what}: held at {t}");
            }
            assert!(
                crowd.balls(x.lands - 0.05).iter().all(|b| b.0 != o.who),
                "{what}: held before it lands"
            );
            // nothing of it but that
            for flares in s.cues.extras.moments.iter().filter(|m| m.who == o.who) {
                let from = flares.k.0[0].0;
                assert!(from <= x.t + 1e-6, "{what} at {:.3}: {flares:?}", x.t);
            }
            for a in &s.cues.acts {
                // (one that something fells on its walk still has its strike in the record, but that hits nobody)
                let last = a.steps.iter().map(|s| s.t.1).fold(a.t_start, f64::max);
                assert!(a.who != o.who || last <= x.t + 1e-6, "{what}: plays until {last}");
                let fells = a.who == o.who && a.t_one > x.t + 1e-6;
                assert!(!fells || a.does.iter().all(|h| h.t < a.t_one), "{what}: {:?}", a.does);
                let mut its = a.does.iter().filter(|h| h.who == o.who);
                assert!(its.all(|h| h.t <= x.t + 1e-6), "{what}: hit again");
            }
        }
        if let Some(side) = m.winner {
            let left = s.places.on_stage(60.0);
            assert!(
                !left.is_empty() && left.iter().all(|&(f, _)| m.fighters[f].side == side),
                "{}: {left:?}",
                of(s)
            );
        }
    }
    assert!(outs > 900, "{outs} outs");
}

/// As the last bar comes the winners are alone in their close-up: the crowd has carried off whoever landed by them, but
/// for the odd one the stage leaves no way out.
#[test]
fn the_winners_are_alone_in_their_close_up() {
    let (mut seen, mut all) = (Vec::new(), 0);
    for s in made() {
        let t = (f64::from(s.m.clock.bars) - 1.0) * s.m.clock.bar - 0.1;
        let (mut cues, cam) = (s.cues.clone(), cam_plan(&s.cues, &s.geo));
        carry_off(&mut cues, &s.geo, &cam);
        let view = s.geo.view(cam_at(&cam, t), (0.0, 0.0));
        for (who, ball) in Crowd::new(&cues, &s.geo).balls(t) {
            all += 1;
            let (x, y, h) = ball.at;
            let (at, r) = (view.to_screen(x, y, h), Geo::BALL_R * view.px_per_unit(x, y, h));
            let inside = |v: f64, to: usize| v + r > 0.0 && v - r < to as f64;
            if inside(at.0, W) && inside(at.1, H) {
                seen.push(format!("{}: {who} at {at:.0?}", of(s)));
            }
        }
    }
    assert!(all > 50 && 20 * seen.len() <= all, "{} of {all}: {seen:#?}", seen.len());
}

/// Who misses its turn has stars over its head, who is healed a light, and who is hurt by something on the stage a
/// bang, each on its beat; and nothing else flares up.
#[test]
fn every_moment_is_the_records() {
    let mut seen = [0; 4];
    for s in all() {
        let mut want: Vec<(Flare, usize, f64)> = Vec::new();
        for e in &s.m.log {
            let t = s.m.clock.at(e.beat);
            match e.what {
                What::Skip { who } => want.push((Flare::Stars, who, t)),
                What::Heal { who, .. } => want.extend([(Flare::Glow, who, t), (Flare::Ring, who, t)]),
                What::Hurt {
                    who, from: Cause::Own, ..
                } => want.push((Flare::Burst, who, t)),
                _ => {}
            }
        }
        let got = &s.cues.extras.moments;
        assert_eq!(got.len(), want.len(), "{}", of(s));
        for (flare, who, t) in want {
            let its = |m: &&super::Moment| m.what == flare && m.who == who && (m.k.0[0].0 - t).abs() < 0.01;
            let m = got.iter().find(its);
            let m = m.unwrap_or_else(|| panic!("{}: {flare:?} on {who} at {t:.2}", of(s)));
            assert!(m.k.at(t + 0.05) > 0.3 && m.k.at(t + 1.5) == 0.0, "{m:?}");
            seen[flare as usize] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n > 20), "{seen:?}");
}

/// Whoever loses health is seen to be struck, by the act or beside it: also in a turn that something on the stage plays
/// for a fighter.
#[test]
fn every_hurt_is_seen() {
    let mut seen = [0; 3];
    for s in all() {
        for e in &s.m.log {
            let What::Hurt { who, .. } = e.what else {
                continue;
            };
            let t = s.m.clock.at(e.beat);
            let does = s.cues.acts.iter().filter(|a| a.sn == e.sn).flat_map(|a| &a.does);
            // (a hit waits until the one before it is over)
            let act = does
                .filter(|h| h.who == who)
                .any(|h| (t - 1e-6..t + 0.3).contains(&h.t));
            let beside = s.cues.extras.hurts.iter().any(|h| h.0 == who && same(h.1, t));
            assert!(act || beside, "{}: {who} at {t:.2}", of(s));
            let taken = s.m.turns.iter().any(|t| t.sn == e.sn && t.play == Play::Taken);
            seen[if act { 0 } else { 1 + usize::from(taken) }] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n > 20), "{seen:?}");
}

/// Every fighter's ability and three specials: the act plays that move, and the cue sheet has what it does: a hit, a
/// way somebody goes, a square it tells of, or somebody healed. What it only puts on somebody is all its drawings'.
#[test]
fn every_move_is_staged() {
    let (mut empty, mut on) = (Vec::new(), 0);
    for &(name, slot, s, sn) in moves() {
        let (m, e) = (s.m, &s.cues.extras);
        let act = s.cues.acts.iter().find(|a| a.sn == sn).expect("its act");
        assert_eq!(act.plays, Some(slot), "{name}");
        let turn = &m.turns[sn as usize - 1];
        let (from, until) = (m.clock.at(turn.start()), m.clock.at(turn.hit() + 2.0));
        let now = |t: f64| (from - 1e-6..until).contains(&t);
        let goes = e.jumps.iter().any(|j| now(j.t.0));
        let tells = e.told.iter().any(|q| now(q.1)) || e.moments.iter().any(|m| now(m.k.0[0].0));
        if act.does.is_empty() && !goes && !tells {
            let puts = |e: &Event| matches!(&e.what, What::Comes { by, who, .. } if *by == act.who && !who.is_empty());
            on += usize::from(m.log.iter().any(|e| e.sn == sn && puts(e)));
            empty.push(format!("{name} {slot:?} ({})", move_name(m, act.who, slot)));
        }
    }
    assert_eq!(empty.len(), on, "nothing is known of {empty:?}");
}
