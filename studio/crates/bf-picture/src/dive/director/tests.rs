//! What the director's cue sheets keep to, over hundreds of fights.

use bf_core::dmath;
use bf_dive::record::{Cause, How as Way, Match, Play, Sign, What};

use super::super::camera::{cam_at, cam_plan};
use super::super::crowd::{Crowd, carry_off};
use super::super::cue::{CellStyle, Did, Kind, Place, Plays, Sq, Thing};
use super::super::fixtures::{Staged, all, hits, moves};
use super::super::geo::Geo;
use super::{ONE_AT_A_TIME, near};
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
/// the few that would run into the turn before, and every hit it lands is shown on whom it hits, on its beat or when the wave
/// gets there.
#[test]
fn every_strike_lands_on_its_beat() {
    let (mut struck, mut stepped, mut moved, mut late) = (0, 0, 0, 0);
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
                        how: Way::Step,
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
                let who = match e.what {
                    What::Hurt {
                        who,
                        by: Some(by),
                        from: Cause::Hit | Cause::Flam,
                        ..
                    } if by == turn.who && who != by => who,
                    What::Block { who, by, .. } if by == turn.who && who != by => who,
                    _ => continue,
                };
                let (t, shows) = (m.clock.at(e.beat), s.cues.shows(who, m.clock.at(e.beat)));
                let on = |d: &&super::Deed| match &d.what {
                    Did::Hit { who: w, .. } | Did::Threw { who: w, .. } | Did::Swapped(w) => {
                        *w == who && same(d.t, shows)
                    }
                    _ => false,
                };
                assert!(
                    act.does.iter().any(|d| on(&d)),
                    "{what}: the hit on {who} at beat {} shows at {shows:.3}: {:?}",
                    e.beat,
                    act.does
                );
                assert!(
                    shows >= t - 1e-6 && shows < t + 1.3 * beat,
                    "{what}: on {who} at {t:.3} shows at {shows:.3}"
                );
                late += usize::from(shows > t + 1e-6);
            }
            for d in &act.does {
                assert!(d.struck <= d.t + 1e-6 && d.t < act.t_one + 4.0 * beat, "{what}: {d:?}");
            }
        }
        // one aims at a time
        for w in s.cues.acts.windows(2) {
            assert!(w[0].t_one < w[1].t_one);
            let first = w[1].does.iter().map(|d| d.struck).fold(w[1].t_one, f64::min);
            assert!(
                w[1].t_start >= w[0].t_one + ONE_AT_A_TIME * beat - 1e-6 || w[1].t_start >= first - 0.13 * beat,
                "{}",
                of(s)
            );
        }
    }
    eprintln!("{struck} strikes, {stepped} steps, {moved} on another beat, {late} hits shown later");
    assert!(
        struck > 9000 && moved * 25 < stepped,
        "{struck} strikes, {moved} of {stepped} steps moved"
    );
}

/// Everybody gets to every square the record has it on, in that order, and is there when it goes on from it; nobody ever
/// jumps on the way.
#[test]
fn everybody_ends_where_the_record_has_it() {
    let (mut checked, mut quickest) = (0, 0.0f64);
    for s in all() {
        let (m, beat) = (s.m, s.m.clock.beat());
        for f in 0..m.fighters.len() {
            // when it is on which square, by the record
            let mut on: Vec<(f64, Sq)> = vec![(f64::NEG_INFINITY, m.fighters[f].start)];
            let mut log: Vec<_> = m.log.iter().collect();
            log.sort_by_key(|e| e.sn);
            let mut out = f64::INFINITY;
            for e in log {
                match e.what {
                    What::Move { who, to, .. } if who == f => on.push((e.beat, to)),
                    What::Swap { who, with } if who == f || with == f => {
                        let other = if who == f { with } else { who };
                        on.push((e.beat, at_record(m, other, e.sn, e.beat)));
                    }
                    What::Out { who, .. } if who == f => out = e.beat,
                    _ => {}
                }
            }
            let end = 4.0 * (f64::from(m.clock.bars) - 1.0);
            for i in 0..on.len() {
                let next = on.get(i + 1).map_or(end.min(out), |n| n.0.min(out));
                // (a wave's delay and a slide, and the way through the air that ends there)
                if next - on[i].0 < 2.4 {
                    continue;
                }
                let t = m.clock.at(next) - 0.95 * beat;
                let pose = s
                    .fighters
                    .pose(f, t)
                    .unwrap_or_else(|| panic!("{}: {f} at beat {next}", of(s)));
                assert!(
                    (pose.c - f64::from(on[i].1.c)).abs() < 1e-6 && (pose.r - f64::from(on[i].1.r)).abs() < 1e-6,
                    "{}: fighter {f} before beat {next} is at {:?}, not on {:?}",
                    of(s),
                    (pose.c, pose.r),
                    on[i].1
                );
                assert_eq!(s.places.at(f, t), Some(on[i].1));
                checked += 1;
            }
            // never a jump: from one 240th of a second to the next
            let fps = 240.0;
            let mut was = s.fighters.pose(f, 0.0).map(|p| (p.c, p.r, p.lift));
            for i in 1..(m.clock.bar * f64::from(m.clock.bars) * fps) as usize {
                let t = i as f64 / fps;
                let now = s.fighters.pose(f, t).map(|p| (p.c, p.r, p.lift));
                if let (Some(a), Some(b)) = (was, now) {
                    let far = (a.0 - b.0).abs().max((a.1 - b.1).abs());
                    let limit = if in_no_time(m, f, t) { f64::INFINITY } else { 0.62 };
                    quickest = quickest.max(if limit.is_finite() { far } else { 0.0 });
                    assert!(
                        far <= limit,
                        "{}: fighter {f} jumps {far:.2} squares at {t:.3} (beat {:.2})",
                        of(s),
                        t / beat
                    );
                }
                was = now;
            }
        }
    }
    eprintln!("{checked} stands, at most {quickest:.2} squares in a 240th of a second");
    assert!(checked > 5000, "{checked}");
}

/// Whether `f` goes somewhere in no time around `t`: a glitch, or the lights out.
fn in_no_time(m: &Match, f: usize, t: f64) -> bool {
    m.log.iter().any(|e| {
        let its = matches!(e.what, What::Move { who, how: Way::Glitch | Way::Dark, .. } if who == f);
        its && (m.clock.at(e.beat) - t).abs() < 0.2
    })
}

/// Where the record has `f` in turn `sn` before beat `t`.
fn at_record(m: &Match, f: usize, sn: u32, t: f64) -> Sq {
    let mut at: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
    let mut log: Vec<_> = m.log.iter().collect();
    log.sort_by_key(|e| e.sn);
    for e in log.into_iter().take_while(|e| e.sn < sn || e.sn == sn && e.beat < t) {
        match e.what {
            What::Move { who, to, .. } => at[who] = to,
            What::Swap { who, with } => at.swap(who, with),
            _ => {}
        }
    }
    at[f]
}

/// Whoever is out has flown into the crowd two beats after its last hit, off the stage, and stays there: it has no pose, no
/// sign, no turn and no hit any more, and lies in the crowd's hands once. At the end the winners alone stand on the stage.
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
            for thing in s.cues.extras.things.iter().filter(|t| on(t, o.who)) {
                let until = thing.k.over();
                let flares = matches!(
                    thing.what,
                    Kind::Burst | Kind::Sparks | Kind::Ring | Kind::Glow | Kind::Stars
                );
                assert!(
                    until <= x.t + if flares { 1.4 } else { 0.5 } * beat,
                    "{what} at {:.3}: {thing:?}",
                    x.t
                );
            }
            for a in &s.cues.acts {
                let last = a
                    .steps
                    .iter()
                    .map(|s| s.t.1)
                    .fold(if a.plays == Plays::Nothing { 0.0 } else { a.t_one }, f64::max);
                assert!(a.who != o.who || last <= x.t + 1e-6, "{what}: plays until {last}");
                let its = |d: &&super::Deed| matches!(&d.what, Did::Hit { who, .. } | Did::Threw { who, .. } | Did::Swapped(who) if *who == o.who);
                assert!(
                    a.does.iter().filter(its).all(|d| d.t <= x.t + 1e-6),
                    "{what}: hit again"
                );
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

fn on(thing: &Thing, f: usize) -> bool {
    matches!(thing.at, Place::On(who) if who == f) || matches!(thing.what, Kind::Cable { to } if to == f)
}

/// How strongly what says `sign` shows on `f` at `t`.
fn says(s: &Staged, f: usize, sign: Sign, t: f64) -> f64 {
    let e = &s.cues.extras;
    let thing = |is: fn(&Kind) -> bool| {
        let its = e.things.iter().filter(|x| on(x, f) && is(&x.what));
        its.map(|x| x.k.at(t)).fold(0.0, f64::max)
    };
    match sign {
        Sign::Burn => thing(|k| matches!(k, Kind::Burn)),
        Sign::Poison => thing(|k| matches!(k, Kind::Poison)),
        Sign::Freeze => thing(|k| matches!(k, Kind::Ice)),
        Sign::Stuck | Sign::Dug => thing(|k| matches!(k, Kind::Clamp)),
        Sign::Slow => thing(|k| matches!(k, Kind::Hobble)),
        Sign::Shield(_) | Sign::Shut => thing(|k| matches!(k, Kind::Shield)),
        Sign::Arch => thing(|k| matches!(k, Kind::Arch)),
        Sign::Fog => thing(|k| matches!(k, Kind::Fog)),
        Sign::Strong | Sign::Next | Sign::Hot | Sign::Record => thing(|k| matches!(k, Kind::Up)),
        Sign::Weak => thing(|k| matches!(k, Kind::Down)),
        Sign::Mute => thing(|k| matches!(k, Kind::Mute)),
        Sign::Scared => thing(|k| matches!(k, Kind::Sweat)),
        Sign::Shiver | Sign::Flam | Sign::Sustain => thing(|k| matches!(k, Kind::Note)),
        Sign::Hat => thing(|k| matches!(k, Kind::Hat)),
        Sign::Sat => thing(|k| matches!(k, Kind::Satellite)),
        Sign::Queen => thing(|k| matches!(k, Kind::Crown)),
        Sign::Link => thing(|k| matches!(k, Kind::Cable { .. })),
        Sign::Hug => thing(|k| matches!(k, Kind::Glow)),
        Sign::Small => {
            let sizes = e.sizes.iter().filter(|z| z.0 == f);
            sizes
                .map(|z| if z.1.at(t) < 0.95 { 1.0 } else { 0.0 })
                .fold(0.0, f64::max)
        }
        Sign::Mark => e
            .spots
            .iter()
            .map(|x| x.k.at(t) * f64::from(at(s, f, t, (x.x.at(t), x.y.at(t)))))
            .fold(0.0, f64::max),
        Sign::Skank => {
            let Some(pose) = s.fighters.pose(f, t) else { return 0.0 };
            let beside = |q: Sq| (f64::from(q.c) - pose.c).abs().max((f64::from(q.r) - pose.r).abs()) < 1.6;
            let cells = e.cells.iter().filter(|c| c.style == CellStyle::Edge && beside(c.sq));
            cells.map(|c| c.k.at(t)).fold(0.0, f64::max)
        }
    }
}

/// 1 when fighter `f` is at `(c, r)` at `t`.
fn at(s: &Staged, f: usize, t: f64, (c, r): (f64, f64)) -> u8 {
    u8::from(
        s.fighters
            .pose(f, t)
            .is_some_and(|p| (p.c - c).abs() < 0.2 && (p.r - r).abs() < 0.2),
    )
}

/// Every sign the record puts on somebody is seen on it all the while, and is gone when the record ends it.
#[test]
fn every_sign_shows_until_it_goes() {
    let mut seen: Vec<(Sign, u32)> = Vec::new();
    for s in all() {
        let (m, beat) = (s.m, s.m.clock.beat());
        let end = 4.0 * (f64::from(m.clock.bars) - 1.0);
        let over = m.ko().map_or(end, |o| o.beat).min(end);
        let mut log: Vec<_> = m.log.iter().collect();
        log.sort_by_key(|e| e.sn);
        for (i, e) in log.iter().enumerate() {
            let What::On { who, sign, .. } = e.what else { continue };
            // until the record ends it, or its fighter goes out
            let ends = log[i + 1..].iter().find(|x| match x.what {
                What::Off { who: w, sign: g } => w == who && g == sign,
                What::Out { who: w, .. } => w == who,
                _ => false,
            });
            let until = ends.map_or(over, |x| x.beat);
            match seen.iter_mut().find(|x| x.0 == sign) {
                Some(x) => x.1 += 1,
                None => seen.push((sign, 1)),
            }
            let what = format!("{}: {sign:?} on {who} from beat {} to {until}", of(s), e.beat);
            // (some take a moment to come up)
            for b in [0.6, 1.5, 4.0, 9.0]
                .map(|d| e.beat + d)
                .into_iter()
                .filter(|&b| b < until - 0.05)
            {
                assert!(
                    says(s, who, sign, b * beat) > 0.3,
                    "{what}: at beat {b} it shows {}",
                    says(s, who, sign, b * beat)
                );
            }
            // gone soon after, unless it has come up again
            // (other things light the edges of squares too)
            let gone = ends.is_some_and(|x| matches!(x.what, What::Off { .. })) && sign != Sign::Skank;
            if gone && until < end - 2.0 {
                let t = until + 0.75;
                let again = |x: &&&bf_dive::record::Event| matches!(x.what, What::On { who: w, sign: g, .. } if w == who && alike(g, sign));
                let still = |x: &&&bf_dive::record::Event| again(x) && x.beat <= t + 0.5;
                let others = log.iter().filter(still).count() > log[..=i].iter().filter(again).count();
                let before = log[..i].iter().any(|x| again(&x));
                if !others && !before {
                    assert_eq!(says(s, who, sign, t * beat), 0.0, "{what}: still there at beat {t}");
                }
            }
        }
    }
    seen.sort_by_key(|s| s.1);
    eprintln!("{seen:?}");
    assert!(seen.len() >= 28, "{} signs seen: {seen:?}", seen.len());
}

/// Whether the two show the same on a ball.
fn alike(a: Sign, b: Sign) -> bool {
    let of = |s: Sign| match s {
        Sign::Stuck | Sign::Dug => 1,
        Sign::Shield(_) | Sign::Shut => 2,
        Sign::Strong | Sign::Next | Sign::Hot | Sign::Record => 3,
        Sign::Shiver | Sign::Flam | Sign::Sustain => 4,
        _ => 0,
    };
    a == b || of(a) > 0 && of(a) == of(b)
}

/// Whatever is set up shows until it goes off or is gone, and nothing at all is left once the line-up comes back.
#[test]
fn everything_set_up_ends() {
    use bf_dive::record::Plant;
    let mut kinds: Vec<(&str, u32)> = Vec::new();
    for s in made() {
        let (m, beat) = (s.m, s.m.clock.beat());
        let e = &s.cues.extras;
        let end = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
        let over = m.ko().map_or(f64::INFINITY, |o| o.beat);
        for t in &e.things {
            assert!(t.k.over() <= end + 0.6 * beat, "{}: {t:?}", of(s));
            assert!(t.k.0.windows(2).all(|w| w[0].0 <= w[1].0), "{}: {t:?}", of(s));
        }
        let cells = e.cells.iter().map(|c| (&c.k, c.sq));
        for (k, sq) in cells {
            assert!(
                k.over() <= end + 0.6 * beat && k.0.windows(2).all(|w| w[0].0 <= w[1].0),
                "{}: {sq:?} {k:?}",
                of(s)
            );
            assert!(
                s.geo.on(i32::from(sq.c), i32::from(sq.r)),
                "{}: {sq:?} is lit off the stage",
                of(s)
            );
        }
        for (a, b, q) in e
            .walls
            .iter()
            .map(|w| (w.t.0, w.t.1, w.sq))
            .chain(e.wet.iter().copied())
            .chain(e.holes.iter().copied())
        {
            assert!(a < b && b <= end + 1e-6, "{}: {q:?} from {a} to {b}", of(s));
        }
        let mut log: Vec<_> = m.log.iter().collect();
        log.sort_by_key(|e| e.sn);
        for (i, x) in log.iter().enumerate() {
            let What::Plant { by, what } = &x.what else { continue };
            let ends = log[i + 1..].iter().find(|y| match &y.what {
                What::Boom { by: b, what: w } | What::Gone { by: b, what: w } => b == by && w == what,
                _ => false,
            });
            let until = ends.map_or(over, |y| y.beat);
            let thing = |is: fn(&Kind) -> bool, on: Option<usize>, at: Option<Sq>| {
                let its = e.things.iter().filter(move |t| {
                    is(&t.what)
                        && match &t.at {
                            Place::On(f) => Some(*f) == on,
                            Place::At(c, r) => {
                                at.is_some_and(|q| near((c.at(x.beat * beat), r.at(x.beat * beat))) == q)
                            }
                        }
                });
                its.map(|t| t.k.clone()).collect::<Vec<_>>()
            };
            let cells = |of: &dyn Fn(Sq) -> bool| {
                e.cells
                    .iter()
                    .filter(|c| of(c.sq))
                    .map(|c| c.k.clone())
                    .collect::<Vec<_>>()
            };
            let (name, keys) = match what {
                Plant::Pop { on } => ("pop", thing(|k| matches!(k, Kind::Plunger), Some(*on), None)),
                Plant::Chord { on } => ("chord", thing(|k| matches!(k, Kind::Chord), Some(*on), None)),
                Plant::Coil { on } => ("coil", thing(|k| matches!(k, Kind::Coil), Some(*on), None)),
                Plant::Kettle { at, .. } => ("kettle", thing(|k| matches!(k, Kind::Kettle { .. }), None, Some(*at))),
                Plant::Hive { at, .. } => ("hive", thing(|k| matches!(k, Kind::Hive), None, Some(*at))),
                Plant::Spout { at, .. } => ("spout", thing(|k| matches!(k, Kind::Spout), None, Some(*at))),
                Plant::Pool { at } => ("pool", cells(&|q| q == *at)),
                Plant::Years { sq } => ("years", cells(&|q| q == sq[0])),
                Plant::Beam { sq } => ("beam", cells(&|q| q == sq[0])),
                Plant::Echo { sq: Some(sq) } => ("echo", cells(&|q| q == sq[0])),
                Plant::Echo { sq: None } => ("echo all", cells(&|_| true)),
                Plant::Buzz => ("buzz", cells(&|_| true)),
                // (folded shut: its sign says it)
                Plant::Spring => continue,
            };
            match kinds.iter_mut().find(|k| k.0 == name) {
                Some(k) => k.1 += 1,
                None => kinds.push((name, 1)),
            }
            let shows = |b: f64| keys.iter().map(|k| k.at(b * beat)).fold(0.0, f64::max);
            let what = format!("{}: the {name} of {by} from beat {} to {until}", of(s), x.beat);
            for b in [0.8, 2.0, 6.0]
                .map(|d| x.beat + d)
                .into_iter()
                .filter(|&b| b < until - 0.1)
            {
                assert!(shows(b) > 0.3, "{what} shows {} at {b}", shows(b));
            }
            // (its own things: of a cell more may be lit by something else)
            if matches!(name, "pop" | "chord" | "coil" | "kettle" | "hive" | "spout") {
                let its: Vec<_> = keys
                    .iter()
                    .filter(|k| k.0[0].0 <= (x.beat + 1.0) * beat && k.over() > x.beat * beat)
                    .collect();
                // (what is left at the K.O. goes once that one is in the crowd)
                let late = if ends.is_some() { 1.0 } else { 3.0 };
                assert!(its.iter().any(|k| k.over() <= (until + late) * beat), "{what}: {its:?}");
            }
        }
    }
    kinds.sort_by_key(|k| k.1);
    eprintln!("{kinds:?}");
    assert!(kinds.len() == 12, "{kinds:?}");
}

/// Every fighter's ability and three specials: the act plays that move with its own art, and shows something of what it does
/// beside its strike's own picture: somebody hit or sent somewhere, a sign, a thing, a lit square or a way of its own.
#[test]
fn every_move_is_staged() {
    let mut empty = Vec::new();
    for &(name, slot, s, sn) in moves() {
        let (m, beat) = (s.m, s.m.clock.beat());
        let act = s.cues.acts.iter().find(|a| a.sn == sn).expect("its act");
        assert_eq!(act.plays == Plays::Ability, !slot.special(), "{name} {slot:?}");
        let (a, b) = (act.t_start - 1e-6, act.t_one + 2.0 * beat);
        let e = &s.cues.extras;
        let starts = |t: f64| (a..b).contains(&t);
        let does = act
            .does
            .iter()
            .any(|d| hits(&d.what) || !matches!(d.what, Did::Marked(_)));
        let more = e.things.iter().any(|t| starts(t.k.0[0].0)) || e.cells.iter().any(|c| starts(c.k.0[0].0));
        let ways = e.jumps.iter().any(|j| j.who == act.who && starts(j.t.0));
        if !(does || more || ways) {
            empty.push(format!(
                "{name} {slot:?} ({})",
                bf_dive::record::move_name(m, act.who, slot)
            ));
        }
    }
    assert!(empty.is_empty(), "nothing shows of {empty:?}");
}
