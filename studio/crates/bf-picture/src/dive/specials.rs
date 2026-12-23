//! Each special form's own picture (design 5.8 and Appendix B; the kit's `powers11` and `over11`), in the fighter's
//! colour: several pushes, the big ring, the line, every enemy and the chain, and what every special gathers first, are
//! in [`super::sweeps`]; the waves, each by its name, in [`super::waves`]; the big fans, five of the thing the name says
//! in a half circle, in [`super::fans`]; a swarm is three comets homing in; a drop falls from the sky onto its marked
//! square; a giant gathers and blasts; a sticky a glowing orb; a guard a bubble bursting on; a freeze an ice beam; a wall
//! its bank of fog; and each trick its own (the leap's trail, the rewind's clock, the lights going out, the tiny
//! push that nothing stops, the feather that makes a fighter light). IDENTITY CRISIS draws the special it copied, after
//! a mirror's shimmer. No words: the name is on the LED wall and the banner.

use bf_stagedive::kit::{Form, Own};
use bf_stagedive::stage::Sq;

use super::fx::{Fx, WHITE, seg};
use super::pen::mix;
use super::powers::{Fired, Look, Play, Scene};
use super::shapes::draw_strike;
use super::sweeps::{self, GATHER};
use super::{fans, feats, waves};

/// Draws the special `sp` fired in the play `p` at `t`. Every lead-in before a strike starts no earlier than the
/// mover came onto the square it strikes from ([`Strike::age`]).
pub fn draw(fx: &mut Fx, scene: &Scene, p: &Play, sp: Fired, t: f64) {
    let big = sweeps::own(scene, p.who);
    // a copy is its own fighter's from its gathering to its end: the copied power's things in the copier's colour
    let copy = sp.copy.then(|| Play {
        look: p.look.map(|l| Look {
            col: big,
            hi: mix(big, WHITE, 0.5),
            ..l
        }),
        ..p.clone()
    });
    let p = copy.as_ref().unwrap_or(p);
    let me = scene.at(p.strikes.first().map_or(Sq::new(0, 0), |s| s.from));
    // the special gathers on the mover until its first strike (from when the mover is on its square), and bursts
    // out as it strikes
    let u = p.strikes.first().map_or(0.0, |s| seg(s.age(t, GATHER), -GATHER, 0.0));
    if u > 0.0 && u < 1.0 {
        sweeps::gather(fx, me, big, GATHER * (u - 1.0));
    }
    // IDENTITY CRISIS: a mirror's shimmer on the mover before the special it copied
    if sp.copy
        && let Some(s) = p.strikes.first()
    {
        feats::mirror(fx, scene, p, s, s.age(t, 0.8));
    }
    match sp.form {
        Form::TwoPushes | Form::ThreePushes | Form::ManyPushes => {
            for (i, s) in p.strikes.iter().enumerate() {
                draw_strike(fx, scene, p, s, t);
                sweeps::burst(fx, scene, p, s, (i, p.strikes.len()), big, s.age(t, 0.0));
            }
        }
        Form::BigRing => {
            // (whoever it puts out is struck a beat before the others: it is one ring, down once)
            for s in p.strikes.iter().take(1) {
                sweeps::big_ring(fx, scene, p, s, big, s.age(t, 0.7));
            }
        }
        Form::Line => {
            for s in p.strikes.iter().take(1) {
                sweeps::line(fx, scene, p, s, big, s.age(t, 0.0), t);
            }
        }
        Form::Wave => {
            // (whom it reaches later the same wave carries off)
            for s in p.strikes.iter().take(1) {
                waves::wave(fx, scene, p, s, sp.name, big, s.age(t, 0.55), t);
            }
        }
        Form::EveryEnemy => {
            for (i, s) in p.strikes.iter().enumerate() {
                sweeps::every(fx, scene, p, s, i == 0, big, s.age(t, 0.35), t);
            }
        }
        Form::Swarm => {
            for s in &p.strikes {
                feats::swarm(fx, scene, p, s, s.age(t, 0.7), t);
            }
        }
        Form::Drop => {
            feats::drops(fx, scene, p, sp.own == Own::Leap, t);
            if sp.own == Own::Leap {
                for s in p.strikes.iter().filter(|s| !s.leapt.is_empty()) {
                    feats::leap(fx, scene, p, s, s.age(t, p.beat / 2.0), t);
                }
            }
        }
        Form::Giant => {
            for s in &p.strikes {
                feats::giant(fx, scene, p, s, s.age(t, 0.6), t);
            }
        }
        Form::BigFan => {
            for s in &p.strikes {
                fans::big_fan(fx, scene, p, s, sp.name, t);
            }
        }
        Form::Chain => {
            for s in &p.strikes {
                sweeps::bolt(fx, scene, p, s, big, s.age(t, 0.08), t);
            }
        }
        Form::Sticky => {
            for s in &p.strikes {
                feats::orb(fx, scene, p, s, s.age(t, 0.45), t);
            }
        }
        Form::Guard => {
            for s in &p.strikes {
                feats::guard(fx, scene, p, s, s.age(t, 0.0), t);
                draw_strike(fx, scene, p, s, t);
            }
        }
        Form::Freeze => {
            for s in &p.strikes {
                draw_strike(fx, scene, p, s, t);
                feats::freeze(fx, scene, p, s, s.age(t, 0.4), t);
            }
        }
        Form::Wall => {
            // (it only raises its bank and shoves who stands by it: its fighter's own power does not go off)
            for s in &p.strikes {
                feats::fog(fx, scene, p, s, s.age(t, 0.55), t);
            }
        }
        Form::Trick => trick(fx, scene, p, sp.own, t),
    }
}

/// A trick, by its rule of its own.
fn trick(fx: &mut Fx, scene: &Scene, p: &Play, own: Own, t: f64) {
    for s in &p.strikes {
        match own {
            Own::Rewind => feats::rewind(fx, scene, p, s, s.age(t, 0.45), t),
            Own::LightsOut => feats::lights_out(fx, scene, p, s, s.age(t, 0.75)),
            Own::MakeLight => {
                draw_strike(fx, scene, p, s, t);
                feats::feathers(fx, scene, p, s, s.age(t, 0.0), t);
            }
            Own::Unstoppable => feats::dart(fx, scene, p, s, s.age(t, 0.6)),
            _ => {
                // a trick without a picture of its own: its own push
                draw_strike(fx, scene, p, s, t);
                sweeps::burst(fx, scene, p, s, (0, 1), sweeps::own(scene, p.who), s.age(t, 0.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxlook::Frame;
    use crate::camera::V3;
    use crate::dive::air::{Air, What};
    use crate::dive::fighters::Fighters;
    use crate::dive::fx::along;
    use crate::dive::geo::Geo;
    use crate::dive::powers::look_of;
    use crate::dive::powers::{Play, Powers, Strike};
    use crate::dive::sheet::Sheet;
    use crate::dive::tests::{cracking, every_kit, flat_ball, flat_floor, flat_powers, flat_sheet, lit, matches};
    use crate::img::Rgb8;
    use bf_core::dmath;
    use bf_stagedive::lineup::{Formation, Kind};
    use bf_stagedive::play::{Setup, run};
    use bf_stagedive::record::{Match, TurnPlay};
    use bf_stagedive::time::{Clock, VIDEO};
    use std::sync::OnceLock;

    #[test]
    fn every_special_that_fires_shows() {
        let mut forms = Vec::new();
        let all = every_kit().iter().chain(matches()).chain([cracking(), leaps()]);
        for (i, m) in all.enumerate() {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            for p in pw.plays() {
                let Some(sp) = p.special else { continue };
                let cols = vec![[200.0; 3]; m.fighters.len()];
                // (looked at until it has shown in all three: most have by their first strike)
                let shows = |most: &[usize; 3]| most[0] > 30 && most[1] > 0 && most[2] > 0;
                let mut most = [0; 3];
                for t in p
                    .strikes
                    .iter()
                    .flat_map(|s| [0.1, 0.02, -0.1, 0.3, -0.3].map(|dt| s.t + dt))
                {
                    // (the special's own drawing alone: the wind of what it pushes would show without it)
                    let mut sheet = Sheet::black(&geo);
                    let scene = Scene {
                        geo: &geo,
                        fighters: &fs,
                        colors: &cols,
                        rings: &cols,
                    };
                    let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
                    draw(&mut fx, &scene, p, sp, t);
                    let struck = fx.done();
                    let img = flat_sheet(&sheet, &geo);
                    let now = [lit(&img), struck.air.len(), struck.lights.len()];
                    most = std::array::from_fn(|i| most[i].max(now[i]));
                    if shows(&most) {
                        break;
                    }
                }
                assert!(
                    shows(&most),
                    "match {i}: {sp:?} at {:.2} shows on the boards, in the air and as light: {most:?}",
                    p.t_one
                );
                if !forms.contains(&sp.form) {
                    forms.push(sp.form);
                }
            }
        }
        forms.sort();
        assert_eq!(forms.len(), 17, "every form fires in the fixtures: {forms:?}");
    }

    /// Squads of two EUPHONIUMs against two TURNTABLES (30 bars, seed 29), where IDENTITY CRISIS copies the
    /// TURNTABLES' BASS DROP.
    fn copies_a_drop() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names = vec![vec!["EUPHONIUM".to_string(); 2], vec!["TURNTABLES".to_string(); 2]];
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            run(
                &Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, 29).unwrap(),
                true,
            )
        })
    }

    /// Squads of three TENOR SAXes against three TUBAs (30 bars, seed 2), where STAGE DIVE leaps onto its square.
    fn leaps() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names = vec![vec!["TENOR SAX".to_string(); 3], vec!["TUBA".to_string(); 3]];
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            run(
                &Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, 2).unwrap(),
                true,
            )
        })
    }

    #[test]
    fn identity_crisis_draws_the_special_it_copied() {
        let m = copies_a_drop();
        // the other side's last special before a turn
        let last_other = |i: usize| {
            m.turns[..i].iter().rev().find_map(|x| match &x.play {
                TurnPlay::Special { name, .. } if x.side != m.turns[i].side => Some(name.as_str()),
                _ => None,
            })
        };
        let turn = (0..m.turns.len())
            .find(|&i| {
                matches!(&m.turns[i].play, TurnPlay::Special { name, .. } if name == "IDENTITY CRISIS")
                    && last_other(i) == Some("BASS DROP")
            })
            .map(|i| &m.turns[i])
            .expect("an IDENTITY CRISIS copying BASS DROP");
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
        let p = pw.plays().iter().find(|p| p.t_one == turn.t_one).expect("its play");
        let sp = p.special.expect("a special");
        assert_eq!(
            (sp.form, sp.own),
            (Form::Drop, Own::None),
            "it fires as the drop it copied"
        );
        assert_eq!(p.look, look_of("TURNTABLES"), "with the TURNTABLES' power");
        assert_eq!(sp.name, "BASS DROP", "by its name");
        assert!(!p.marked.is_empty(), "its marked square");
        // the speaker falls onto the marked square before its push lands
        let land = p.strikes.first().map_or(p.t_one, |s| s.t);
        let cols = vec![[200.0; 3]; m.fighters.len()];
        let (_, struck) = flat_powers(m, (&pw, &fs), land - 0.1, &cols, &cols);
        let mark = geo.ball_at(f64::from(p.marked[0].c), f64::from(p.marked[0].r));
        let falling = (struck.air.iter()).any(|a| {
            matches!(&a.what, What::Body(parts) if parts.len() > 5) && (a.at.0 - mark.0).abs() < 1.0 && a.at.2 > 150.0
        });
        assert!(falling, "the speaker is on its way down onto its square");
    }

    /// Every play of a special of `form` in the fixtures, with its match.
    fn plays_of(form: Form) -> Vec<(&'static Match, Play)> {
        let all = every_kit().iter().chain(matches()).chain([cracking(), leaps()]);
        all.flat_map(|m| {
            let pw = Powers::new(m, &Geo::new(m.stage));
            pw.plays()
                .iter()
                .filter(|p| p.special.is_some_and(|sp| sp.form == form))
                .map(|p| (m, p.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
    }

    /// What the special of `p` alone draws off the boards at `t`, the fighters in `cols`, and that in words to compare (an
    /// open pane's colour is no number, equal to none).
    fn special_at(m: &Match, p: &Play, t: f64, cols: &[V3]) -> (Vec<Air>, String) {
        let geo = Geo::new(m.stage);
        let fs = Fighters::new(m, &geo);
        let scene = Scene {
            geo: &geo,
            fighters: &fs,
            colors: cols,
            rings: cols,
        };
        let mut sheet = Sheet::black(&geo);
        let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
        draw(&mut fx, &scene, p, p.special.expect("a special"), t);
        let air = fx.done().air;
        let words = format!("{air:?}");
        (air, words)
    }

    /// `p` with its power's look in colours nobody has.
    fn odd_look(p: &Play) -> Play {
        let look = p.look.map(|l| Look {
            col: [3.0, 250.0, 7.0],
            hi: [9.0, 200.0, 1.0],
            ..l
        });
        Play { look, ..p.clone() }
    }

    /// A freeze that roots nobody (whom it hits goes over the edge, or it hits nobody) still shoots its beam and bursts
    /// (review R5, I1).
    #[test]
    fn a_freeze_that_roots_nobody_shows() {
        let plays = plays_of(Form::Freeze);
        assert!(!plays.is_empty(), "a freeze fires in the fixtures");
        for (m, p) in plays {
            for gone in [false, true] {
                let mut p = p.clone();
                p.look = None;
                for s in &mut p.strikes {
                    s.marked_fighters.clear();
                    if gone {
                        s.hits.clear();
                    }
                }
                let cols = vec![[200.0; 3]; m.fighters.len()];
                let (air, _) = special_at(m, &p, p.strikes[0].t, &cols);
                let beam = (air.iter()).any(|a| matches!(&a.what, What::Band(b, ..) if b.ink && b.core > 0.4));
                assert!(beam && air.len() > 20, "{} shapes, nobody hit: {gone}", air.len());
            }
        }
    }

    /// A special's own drawing keeps the one colour of who fires it, whatever its power's look is, and a copy's
    /// all of it does (review R5, I4); a raised bank of fog blows no horn (I2).
    #[test]
    fn a_special_keeps_its_fighters_colour() {
        let mut seen = 0;
        let its_push = [
            Form::TwoPushes,
            Form::ThreePushes,
            Form::ManyPushes,
            Form::Guard,
            Form::Freeze,
        ];
        let own_picture = [Own::Rewind, Own::LightsOut, Own::Unstoppable];
        let forms = [
            Form::TwoPushes,
            Form::BigRing,
            Form::Line,
            Form::Wave,
            Form::EveryEnemy,
            Form::Swarm,
            Form::Drop,
            Form::Giant,
            Form::BigFan,
            Form::Chain,
            Form::Sticky,
            Form::Wall,
            Form::Trick,
        ];
        for form in forms {
            for (m, p) in plays_of(form).into_iter().take(6) {
                let mut p = p;
                let sp = p.special.as_mut().expect("a special");
                // (the pushes its own power makes are in that power's colours, but for a copy's)
                sp.copy |= its_push.contains(&form) || form == Form::Trick && !own_picture.contains(&sp.own);
                let cols = vec![[210.0, 80.0, 30.0]; m.fighters.len()];
                for age in [-0.2, 0.0, 0.15] {
                    let t = p.strikes[0].t + age;
                    let (own, odd) = (special_at(m, &p, t, &cols).1, special_at(m, &odd_look(&p), t, &cols).1);
                    assert!(own == odd, "{:?} {age:+}: its power's colour shows", p.special);
                }
                if form == Form::Wall {
                    let t = p.strikes[0].t;
                    let none = Play {
                        look: None,
                        ..p.clone()
                    };
                    assert!(
                        special_at(m, &p, t, &cols).1 == special_at(m, &none, t, &cols).1,
                        "{:?}: its own power goes off",
                        p.special
                    );
                }
                seen += 1;
            }
        }
        assert!(seen > 30, "{seen} specials");
    }

    /// Whoever a big ring or a line puts out is struck a beat before the others: it is drawn once, in one place (review
    /// R5, I3).
    #[test]
    fn one_blow_struck_twice_is_drawn_once() {
        let mut seen = [0; 2];
        for (k, form) in [Form::BigRing, Form::Line].into_iter().enumerate() {
            for (m, p) in plays_of(form) {
                // all it hits in one strike, then the first of them a beat before the others
                let mut hits: Vec<_> = p.strikes.iter().flat_map(|s| s.hits.iter().cloned()).collect();
                if hits.len() < 2 {
                    continue;
                }
                let first = p.strikes[0].clone();
                let whole = Play {
                    strikes: vec![Strike {
                        hits: hits.clone(),
                        ..first.clone()
                    }],
                    ..p.clone()
                };
                let rest = hits.split_off(1);
                let split = Play {
                    strikes: vec![
                        Strike { hits, ..first.clone() },
                        Strike {
                            t: first.t + p.beat,
                            hits: rest,
                            ..first
                        },
                    ],
                    ..p.clone()
                };
                let cols = vec![[200.0; 3]; m.fighters.len()];
                for age in [-0.2, 0.0, p.beat - 0.2, p.beat + 0.1] {
                    let t = whole.strikes[0].t + age;
                    assert!(
                        special_at(m, &whole, t, &cols).1 == special_at(m, &split, t, &cols).1,
                        "{:?} {age:+.2}: not as one blow",
                        p.special
                    );
                }
                seen[k] += 1;
            }
        }
        assert!(seen[0] > 0 && seen[1] > 0, "{seen:?} rings and lines that hit two");
    }

    /// The powers alone at `t` on a black frame of the whole stage, the fighters in `cols` and their rings in
    /// `rings`.
    fn drawn(m: &Match, t: f64, cols: &[V3], rings: &[V3]) -> Rgb8 {
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
        flat_powers(m, (&pw, &fs), t, cols, rings).0
    }

    /// The pixels drawn in fighter `f`'s ring colour at `t`: those that change when only its ring colour changes,
    /// all of them and those inside the ball `ball`.
    fn in_ring_colour(m: &Match, f: usize, t: f64, ball: Option<((f64, f64), f64)>) -> (usize, usize) {
        let cols = vec![[250.0, 20.0, 200.0]; m.fighters.len()];
        let rings = |mine: V3| -> Vec<V3> {
            (0..m.fighters.len())
                .map(|g| if g == f { mine } else { [40.0, 230.0, 60.0] })
                .collect()
        };
        let (a, b) = (
            drawn(m, t, &cols, &rings([30.0, 90.0, 250.0])),
            drawn(m, t, &cols, &rings([250.0, 150.0, 30.0])),
        );
        let (mut all, mut on) = (0, 0);
        for y in 0..a.h {
            for x in 0..a.w {
                if a.px(x, y) != b.px(x, y) {
                    all += 1;
                    on += usize::from(ball.is_some_and(|((bx, by), r)| {
                        let (dx, dy) = (x as f64 + 0.5 - bx, y as f64 + 0.5 - by);
                        dx * dx + dy * dy <= r * r
                    }));
                }
            }
        }
        (all, on)
    }

    /// Stills #18, round 3: the shocks that go out round the mover (the pushes specials' burst, a trick drawn as
    /// its own push, EVERY ENEMY's shock, the leap's landing) are in the mover's ring colour, not the fighter's own,
    /// and whole round it as they set off from its foot (its ring colour shows over its own ball); a drop's landing
    /// shock is in its target's ring colour.
    #[test]
    fn rings_round_a_fighter_take_its_ring_colour() {
        let own_picture = [Own::Rewind, Own::LightsOut, Own::MakeLight, Own::Unstoppable];
        let mut seen = std::collections::BTreeMap::new();
        let rounds_the_mover = [
            Form::TwoPushes,
            Form::ThreePushes,
            Form::ManyPushes,
            Form::EveryEnemy,
            Form::Trick,
        ]
        .into_iter()
        .flat_map(plays_of)
        .filter(|(_, p)| {
            p.special
                .is_some_and(|sp| sp.form != Form::Trick || !own_picture.contains(&sp.own))
        })
        .chain(
            plays_of(Form::Drop)
                .into_iter()
                .filter(|(_, p)| p.special.is_some_and(|sp| sp.own == Own::Leap)),
        );
        for (m, p) in rounds_the_mover {
            let sp = p.special.expect("a special");
            // (three of each kind of special are enough)
            let kind = format!("{:?}/{:?}", sp.form, sp.own);
            if seen.get(&kind).is_some_and(|&n| n >= 3) {
                continue;
            }
            let fs = Fighters::new(m, &Geo::new(m.stage));
            for s in p
                .strikes
                .iter()
                .filter(|s| sp.own != Own::Leap || !s.leapt.is_empty())
                .take(1)
            {
                // as its shock sets off (the leap's on landing, as its strike does; EVERY ENEMY's first ring 0.3 s
                // before it, when there is room), and just after
                let start = match (sp.form, sp.own) {
                    (Form::EveryEnemy, _) => (s.t - s.ready >= 0.35).then_some(s.t - 0.30),
                    _ => Some(s.t),
                };
                let late = s.t + 0.15;
                let (all, _) = in_ring_colour(m, p.who, late, None);
                assert!(all > 40, "{sp:?} at {:.2}: {all} px in the mover's ring colour", s.t);
                // (EVERY ENEMY's ring is far bigger and passes the mover's ball sooner)
                let early = start.map(|t| t + if sp.form == Form::EveryEnemy { 0.015 } else { 0.06 });
                let me = early.and_then(|t| fs.ball(p.who, t).filter(|_| !fs.diving(p.who, t)).map(flat_ball));
                let early = early.unwrap_or(late);
                let (_, on) = in_ring_colour(m, p.who, early, me);
                assert!(
                    me.is_none() || on > 0,
                    "{} {sp:?} at {:.2}: its ring broken round the mover",
                    m.fighters[p.who].name,
                    s.t
                );
                *seen.entry(kind.clone()).or_insert(0) += 1;
            }
        }
        // a drop's landing shock round who it lands on
        for (m, p) in plays_of(Form::Drop) {
            let sp = p.special.expect("a special");
            if sp.own == Own::Leap || seen.get("Drop").is_some_and(|&n| n >= 8) {
                continue;
            }
            for &q in &p.marked {
                let Some((s, h)) = p
                    .strikes
                    .iter()
                    .find_map(|s| s.hits.iter().find(|h| h.at == q).map(|h| (s, h)))
                else {
                    continue;
                };
                let (all, _) = in_ring_colour(m, h.who, s.t + 0.15, None);
                assert!(all > 40, "{sp:?} at {:.2}: {all} px in its target's ring colour", s.t);
                *seen.entry("Drop".to_string()).or_insert(0) += 1;
            }
        }
        eprintln!("seen: {seen:?}");
        for want in ["TwoPushes", "ThreePushes", "EveryEnemy", "Drop/Leap", "Drop"] {
            assert!(seen.keys().any(|k| k.starts_with(want)), "no {want} seen: {seen:?}");
        }
    }

    /// Stills #12 (PEDAL TONE, squads 21.2): as a drop lands and the moment after, the fighters it hits stay readable:
    /// what it draws in the air covers at most a third of each hit fighter's ball (its middle, inside the ring), but for
    /// the impact star's two or three frames.
    #[test]
    fn a_drop_leaves_who_it_hits_readable() {
        let mut seen = 0;
        let mut worst = 0.0f64;
        for (m, p) in plays_of(Form::Drop) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            let fs = Fighters::new(m, &geo);
            for s in &p.strikes {
                for age in [-0.06, -0.02, 0.11, 0.2, 0.3] {
                    let t = s.t + age;
                    // on a mid grey, so the speaker's dark body shows as well as the white bursts
                    let mut fr = Frame::new([128.0; 3]);
                    let struck = Powers::new(m, &geo).draw(&mut Sheet::black(&geo), t, &fs, &cols, &cols);
                    let whole = geo.whole();
                    let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
                    for a in &struck.air {
                        a.draw(&mut fr, &view, &[]);
                    }
                    let img = &fr.pil;
                    for h in &s.hits {
                        let Some((at, r)) = fs.ball3(h.who, t).filter(|_| !fs.diving(h.who, t)) else {
                            continue;
                        };
                        let ((x, y), r) = (view.to_screen(at.0, at.1, at.2), r * view.px_per_unit(at.0, at.1, at.2));
                        let inner = 0.85 * r;
                        let (mut all, mut covered) = (0, 0);
                        for py in (y - inner) as usize..=(y + inner) as usize {
                            for px in (x - inner) as usize..=(x + inner) as usize {
                                let (dx, dy) = (px as f64 + 0.5 - x, py as f64 + 0.5 - y);
                                if dx * dx + dy * dy > inner * inner || px >= 360 || py >= 640 {
                                    continue;
                                }
                                all += 1;
                                covered += usize::from(img.px(px, py).iter().any(|&c| c.abs_diff(128) > 60));
                            }
                        }
                        let share = covered as f64 / all.max(1) as f64;
                        worst = worst.max(share);
                        assert!(
                            share <= 1.0 / 3.0,
                            "{:?} at {:.2} {age:+}: fighter {} {:.0} % covered",
                            p.special,
                            s.t,
                            h.who,
                            share * 100.0
                        );
                        seen += 1;
                    }
                }
            }
        }
        eprintln!("a drop's hit fighters: at worst {:.0} % covered", worst * 100.0);
        assert!(seen >= 10, "{seen} hit fighters seen");
    }

    /// Stills #18: a guard's bubble bursts on each guarded fighter in that fighter's ring colour, never in the
    /// mover's own colour.
    #[test]
    fn a_guard_takes_its_fighters_ring_colour() {
        let (own, ring) = ([250.0, 200.0, 20.0], [30.0, 90.0, 250.0]);
        let near = |p: &[u8], c: V3| (0..3).all(|k| (f64::from(p[k]) - c[k]).abs() < 24.0);
        let mut seen = 0;
        for (m, p) in plays_of(Form::Guard) {
            let cols = vec![own; m.fighters.len()];
            let rings = vec![ring; m.fighters.len()];
            let fs = Fighters::new(m, &Geo::new(m.stage));
            for s in &p.strikes {
                // (once the bubble is out from under it)
                let t = s.t + 0.05;
                // a guarded fighter still on the stage
                if !s.guarded.iter().any(|&f| fs.ball(f, t).is_some()) {
                    continue;
                }
                let img = drawn(m, t, &cols, &rings);
                let mut got = (0, 0);
                for &f in &s.guarded {
                    let Some(((x, y), _)) = fs.ball(f, t).map(flat_ball) else {
                        continue;
                    };
                    for py in (y - 36.0).max(0.0) as usize..(y + 36.0).min(639.0) as usize {
                        for px in (x - 40.0).max(0.0) as usize..(x + 40.0).min(359.0) as usize {
                            let q = img.px(px, py);
                            // (its light and paint in the ring's hue, however bright)
                            got.0 += usize::from(q[2] > 90 && q[2] > q[0].saturating_add(40) && q[2] > q[1]);
                            got.1 += usize::from(near(q, own));
                        }
                    }
                }
                assert!(
                    got.0 > 40 && got.1 == 0,
                    "{:?} at {:.2}: {} px of the ring colour, {} of the mover's own",
                    p.special,
                    s.t,
                    got.0,
                    got.1
                );
                seen += 1;
            }
        }
        assert!(seen > 0, "a guard fires in the fixtures");
    }

    /// Stills #16: a big ring's reach shows as a ring wave going out from where it lands, never as square outlines
    /// out to the corners of its reach: nothing it draws as it lands is farther from its middle than the wave.
    #[test]
    fn a_big_ring_lands_as_a_ring_wave() {
        let mut seen = 0;
        for (m, p) in plays_of(Form::BigRing) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            // the mover's own wave goes out round it in its ring colour, not the ring's grey
            let rings = vec![[30.0, 90.0, 250.0]; m.fighters.len()];
            for s in &p.strikes {
                let at = sweeps::ring_spot(&geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // the wave's reach, and a little for its spikes and outline
                let (rx, ry) = (2.6 * geo.cw + 22.0 * geo.k(), 2.6 * geo.ch + 22.0 * geo.k());
                for age in [0.05, 0.15, 0.3, 0.5] {
                    let img = drawn(m, s.t + age, &cols, &rings);
                    // what the ring draws in its grey and white (not the light of the pushes, red and blue, however dim)
                    let ring = |p: &[u8]| {
                        let (lo, hi) = (
                            p.iter().min().copied().unwrap_or(0),
                            p.iter().max().copied().unwrap_or(0),
                        );
                        hi > 40 && hi - lo < 40 && lo > hi / 2
                    };
                    let far = (0..640usize)
                        .flat_map(|y| (0..360usize).map(move |x| (x, y)))
                        .filter(|&(x, y)| ring(img.px(x, y)))
                        .filter(|&(x, y)| {
                            let (px, py) = flat_floor(x, y);
                            let (dx, dy) = ((px - sx) / rx, (py - sy) / ry);
                            dx * dx + dy * dy > 1.0
                        })
                        .count();
                    assert_eq!(
                        far, 0,
                        "{:?} at {:.2} + {age}: {far} px beyond its wave",
                        p.special, s.t
                    );
                }
                seen += 1;
            }
        }
        assert!(seen > 0, "a big ring fires in the fixtures");
    }

    /// IA4 (re-review): the big ring's wave round the mover goes out as it strikes, not while it winds up: nothing
    /// round the mover while the ring flies to where it lands but the ring itself, then the wave.
    #[test]
    fn the_big_rings_mover_wave_waits_for_the_strike() {
        let mut seen = 0;
        for (m, p) in plays_of(Form::BigRing) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            let rings = vec![[30.0, 90.0, 250.0]; m.fighters.len()];
            let (k, flat) = (geo.k(), geo.ch / geo.cw);
            for s in p.strikes.iter().take(1) {
                let me = geo.ball_at(f64::from(s.from.c), f64::from(s.from.r));
                let at = sweeps::ring_spot(&geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // what is drawn round the mover, where its wave would go, away from the flying ring
                let round = |age: f64| {
                    let u = seg(age, -0.7, 0.0);
                    let mut q = along(me, (sx, sy - 4.0 * k), u);
                    q.1 -= 70.0 * dmath::sin(dmath::PI * u) * k;
                    // the ring alone (not the special's gathering on the mover, nor the other plays)
                    let fs = Fighters::new(m, &geo);
                    let scene = Scene {
                        geo: &geo,
                        fighters: &fs,
                        colors: &cols,
                        rings: &rings,
                    };
                    let mut sheet = Sheet::black(&geo);
                    let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
                    sweeps::big_ring(&mut fx, &scene, &p, s, cols[0], age);
                    fx.done();
                    let img = flat_sheet(&sheet, &geo);
                    (0..640usize)
                        .flat_map(|y| (0..360usize).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            let (px, py) = flat_floor(x, y);
                            let (dx, dy) = ((px - me.0) / geo.cw, (py - me.1) / (geo.cw * flat));
                            let d = dmath::hypot(dx, dy);
                            (0.6..1.3).contains(&d) && dmath::hypot(px - q.0, py - q.1) > 30.0 * k
                        })
                        .filter(|&(x, y)| img.px(x, y).iter().any(|&c| c > 40))
                        .count()
                };
                for age in [-0.6, -0.45, -0.3] {
                    let n = round(age);
                    assert_eq!(n, 0, "{:?} at {:.2} {age:+}: {n} px round the mover", p.special, s.t);
                }
                let n = round(0.15);
                assert!(n > 40, "{:?} at {:.2}: its wave at the strike, {n} px", p.special, s.t);
                seen += 1;
            }
        }
        assert!(seen > 0, "a big ring fires in the fixtures");
    }
}
