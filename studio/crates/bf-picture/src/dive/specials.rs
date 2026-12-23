//! Each special form's own picture (design 5.8 and Appendix B; the kit's `powers11` and `over11`), in the fighter's
//! colour: several pushes, the big ring, the line, every enemy and the chain, and what every special gathers first, are
//! in [`super::sweeps`]; the waves, each by its name, in [`super::waves`]; the big fans, five of the thing the name says
//! in a half circle, in [`super::fans`]; a swarm is three comets homing in; a drop falls from the sky onto its marked
//! square; a giant gathers and blasts; a sticky a glowing orb; a guard a bubble bursting on; a freeze an ice beam; a wall
//! its bank of fog; and some have one of their own (the rewind's record, the lights going out, the tiny dart that nothing
//! stops). IDENTITY CRISIS draws the special it plays back, after a mirror's shimmer. No words: the name is on the LED
//! wall and the banner.

use super::arts::Form;
use super::cue::Sq;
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
        // (its own power, and nothing on top of it)
        Form::Once => {
            for s in &p.strikes {
                draw_strike(fx, scene, p, s, t);
            }
        }
        Form::BigRing => {
            // (it is one ring, down once)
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
            // (whom it reaches later the same wave hits)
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
        Form::Drop | Form::Drops | Form::Leap => feats::drops(fx, scene, p, sp.form == Form::Leap, t),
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
        Form::Sticky(_) => {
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
        Form::Rewind => {
            for s in &p.strikes {
                feats::rewind(fx, scene, p, s, s.age(t, 0.45), t);
            }
        }
        Form::LightsOut => {
            for s in &p.strikes {
                feats::lights_out(fx, scene, p, s, s.age(t, 0.75));
            }
        }
        Form::Dart => {
            for s in &p.strikes {
                feats::dart(fx, scene, p, s, s.age(t, 0.6));
            }
        }
        Form::Copy => {
            // (it plays back somebody's special, which has a picture of its own; without one, its own power)
            for s in &p.strikes {
                draw_strike(fx, scene, p, s, t);
                sweeps::burst(fx, scene, p, s, (0, 1), big, s.age(t, 0.0));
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
    use crate::dive::arts::{On, art};
    use crate::dive::cue::Plays;
    use crate::dive::fixtures::{Staged, all, few, moves};
    use crate::dive::fx::along;
    use crate::dive::powers::{Play, Powers, Strike, centre_of, look_of};
    use crate::dive::sheet::Sheet;
    use crate::dive::tests::{flat_ball, flat_floor, flat_powers, flat_sheet, lit};
    use crate::img::Rgb8;
    use bf_core::dmath;
    use bf_dive::record::move_name;

    /// Every special's own drawing shows on the boards, in the air and as light: without the wind of what it pushes, which
    /// would show without it too.
    #[test]
    fn every_special_shows() {
        for &(name, slot, st, sn) in moves().iter().filter(|m| m.1.special()) {
            let one = st.m.clock.at(st.m.turns[sn as usize - 1].hit());
            let pw = Powers::new(&st.cues, &st.geo, &st.places);
            let p = pw.plays().iter().find(|p| p.t_one == one).expect("its play");
            let sp = p.special.expect("a special");
            let cols = vec![[200.0; 3]; st.m.fighters.len()];
            let scene = scene(st, &cols);
            // (looked at until it has shown in all three: most have by their first strike)
            let shows = |most: &[usize; 3]| most[0] > 30 && most[1] > 0 && most[2] > 0;
            let mut most = [0; 3];
            let times = (p.strikes.iter()).flat_map(|s| [0.1, 0.02, -0.1, 0.3, -0.3].map(|dt| s.t + dt));
            for t in times {
                let mut sheet = Sheet::black(&st.geo);
                let mut fx = Fx::new(&mut sheet, &st.geo, Vec::new());
                draw(&mut fx, &scene, p, sp, t);
                let struck = fx.done();
                let now = [lit(&flat_sheet(&sheet, &st.geo)), struck.air.len(), struck.lights.len()];
                most = std::array::from_fn(|i| most[i].max(now[i]));
                if shows(&most) {
                    break;
                }
            }
            assert!(shows(&most), "{name} {slot:?} {sp:?} at {one:.2}: {most:?}");
        }
    }

    /// What `st` is drawn with, everybody in `cols`.
    fn scene<'s>(st: &'s Staged, cols: &'s [V3]) -> Scene<'s> {
        Scene {
            geo: &st.geo,
            fighters: &st.fighters,
            colors: cols,
            rings: cols,
        }
    }

    /// IDENTITY CRISIS is drawn as the special it plays back, by its name and with its fighter's look; when it finds nothing
    /// to play back it is its own.
    #[test]
    fn identity_crisis_draws_the_special_it_copies() {
        let mut names = Vec::new();
        for st in all() {
            let pw = Powers::new(&st.cues, &st.geo, &st.places);
            let acts = st.cues.acts.iter().filter(|a| a.plays != Plays::Nothing);
            for (p, act) in pw.plays().iter().zip(acts) {
                let Plays::Special {
                    of: Some((of, slot)), ..
                } = act.plays
                else {
                    continue;
                };
                let key = st.m.fighters[of].name.as_str();
                let sp = p.special.expect("a special");
                assert!(sp.copy && st.m.fighters[act.who].name == "EUPHONIUM");
                assert_eq!(sp.name, move_name(st.m, of, slot));
                assert_eq!(Some(sp.form), art(key).and_then(|a| a.form(slot)));
                assert_eq!(p.look, look_of(key), "with the {key}'s power");
                names.push(sp.name);
            }
        }
        names.sort_unstable();
        names.dedup();
        assert!(names.len() > 20, "{names:?}");
    }

    /// Every play of a special of `form` in a few fights, with its fight.
    fn plays_of(form: Form) -> Vec<(&'static Staged, Play)> {
        few()
            .flat_map(|st| {
                let pw = Powers::new(&st.cues, &st.geo, &st.places);
                let its = pw
                    .plays()
                    .iter()
                    .filter(|p| p.special.is_some_and(|sp| sp.form == form));
                its.map(|p| (st, p.clone())).collect::<Vec<_>>()
            })
            .collect()
    }

    /// What the special of `p` alone draws off the boards at `t`, the fighters in `cols`, and that in words to compare (an
    /// open pane's colour is no number, equal to none).
    fn special_at(st: &Staged, p: &Play, t: f64, cols: &[V3]) -> (Vec<Air>, String) {
        let mut sheet = Sheet::black(&st.geo);
        let mut fx = Fx::new(&mut sheet, &st.geo, Vec::new());
        draw(&mut fx, &scene(st, cols), p, p.special.expect("a special"), t);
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
        for (st, p) in plays {
            for gone in [false, true] {
                let mut p = p.clone();
                p.look = None;
                for s in &mut p.strikes {
                    s.froze.clear();
                    if gone {
                        s.hits.clear();
                    }
                }
                let cols = vec![[200.0; 3]; st.m.fighters.len()];
                let (air, _) = special_at(st, &p, p.strikes[0].t, &cols);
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
            Form::Once,
        ];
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
            Form::Sticky(On::Foe),
            Form::Wall,
            Form::Dart,
        ];
        for form in forms {
            for (st, p) in plays_of(form).into_iter().take(6) {
                let mut p = p;
                let sp = p.special.as_mut().expect("a special");
                // (the pushes its own power makes are in that power's colours, but for a copy's)
                sp.copy |= its_push.contains(&form);
                let cols = vec![[210.0, 80.0, 30.0]; st.m.fighters.len()];
                for age in [-0.2, 0.0, 0.15] {
                    let t = p.strikes[0].t + age;
                    let own = special_at(st, &p, t, &cols).1;
                    let odd = special_at(st, &odd_look(&p), t, &cols).1;
                    assert!(own == odd, "{:?} {age:+}: its power's colour shows", p.special);
                }
                if form == Form::Wall {
                    let t = p.strikes[0].t;
                    let none = Play {
                        look: None,
                        ..p.clone()
                    };
                    assert!(
                        special_at(st, &p, t, &cols).1 == special_at(st, &none, t, &cols).1,
                        "{:?}: its own power goes off",
                        p.special
                    );
                }
                seen += 1;
            }
        }
        assert!(seen > 50, "{seen} specials");
    }

    /// Whoever a big ring or a line puts out is struck a beat before the others: it is drawn once, in one place (review
    /// R5, I3).
    #[test]
    fn one_blow_struck_twice_is_drawn_once() {
        let mut seen = [0; 2];
        for (k, form) in [Form::BigRing, Form::Line].into_iter().enumerate() {
            for (st, p) in plays_of(form) {
                // all it hits in one strike, then the first of them a beat before the others
                let mut hits: Vec<_> = p.strikes.iter().flat_map(|s| s.hits.iter().cloned()).collect();
                if hits.len() < 2 {
                    continue;
                }
                let first = p.strikes[0].clone();
                // (too far apart for one ring to send them all: it lands by the first of them)
                let all = Strike {
                    hits: hits.clone(),
                    ..first.clone()
                };
                if form == Form::BigRing && centre_of(&all, 2, 4, &st.geo).is_none() {
                    continue;
                }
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
                let cols = vec![[200.0; 3]; st.m.fighters.len()];
                for age in [-0.2, 0.0, p.beat - 0.2, p.beat + 0.1] {
                    let t = whole.strikes[0].t + age;
                    assert!(
                        special_at(st, &whole, t, &cols).1 == special_at(st, &split, t, &cols).1,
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
    fn drawn(st: &Staged, t: f64, cols: &[V3], rings: &[V3]) -> Rgb8 {
        let pw = Powers::new(&st.cues, &st.geo, &st.places);
        flat_powers(st, &pw, t, cols, rings).0
    }

    /// The pixels drawn in fighter `f`'s ring colour at `t`: those that change when only its ring colour changes,
    /// all of them and those inside the ball `ball`.
    fn in_ring_colour(st: &Staged, f: usize, t: f64, ball: Option<((f64, f64), f64)>) -> (usize, usize) {
        let cols = vec![[250.0, 20.0, 200.0]; st.m.fighters.len()];
        let rings = |mine: V3| -> Vec<V3> {
            (0..st.m.fighters.len())
                .map(|g| if g == f { mine } else { [40.0, 230.0, 60.0] })
                .collect()
        };
        let (a, b) = (
            drawn(st, t, &cols, &rings([30.0, 90.0, 250.0])),
            drawn(st, t, &cols, &rings([250.0, 150.0, 30.0])),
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

    /// Stills #18, round 3: the shocks that go out round the mover (the pushes specials' burst, EVERY ENEMY's shock, the
    /// leap's landing) are in the mover's ring colour, not the fighter's own, and whole round it as they set off from its
    /// foot (its ring colour shows over its own ball); a drop's landing shock is in its target's ring colour.
    #[test]
    fn rings_round_a_fighter_take_its_ring_colour() {
        for form in [
            Form::TwoPushes,
            Form::ThreePushes,
            Form::ManyPushes,
            Form::EveryEnemy,
            Form::Leap,
        ] {
            let mut seen = 0;
            for (st, p) in plays_of(form).into_iter().take(3) {
                let s = &p.strikes[0];
                // as its shock sets off (EVERY ENEMY's first ring 0.3 s before it strikes, when there is room), and just after
                let start = match form {
                    Form::EveryEnemy => (s.t - s.ready >= 0.35).then_some(s.t - 0.30),
                    _ => Some(s.t),
                };
                let late = s.t + 0.15;
                let (all, _) = in_ring_colour(st, p.who, late, None);
                assert!(all > 40, "{form:?} at {:.2}: {all} px in the mover's ring colour", s.t);
                // (EVERY ENEMY's ring is far bigger and passes the mover's ball sooner)
                let early = start.map(|t| t + if form == Form::EveryEnemy { 0.015 } else { 0.06 });
                // (one that goes along with whom it pushes is on its way by then)
                let stands = |t: f64| {
                    let (at, stood) = (
                        st.fighters.ball(p.who, t)?,
                        st.geo.ball_at(s.from.c.into(), s.from.r.into()),
                    );
                    (dmath::hypot(at.0.0 - stood.0, at.0.1 - stood.1) < 5.0).then(|| flat_ball(at))
                };
                let me = early.and_then(stands);
                let (_, on) = in_ring_colour(st, p.who, early.unwrap_or(late), me);
                assert!(
                    me.is_none() || on > 0,
                    "{} {form:?} at {:.2}: its ring broken round the mover",
                    st.m.fighters[p.who].name,
                    s.t
                );
                seen += 1;
            }
            assert!(seen > 0, "no {form:?} in the fights");
        }
        // a drop's landing shock round who it lands on
        let mut seen = 0;
        for (st, p) in plays_of(Form::Drop).into_iter().take(12) {
            for &q in &p.marked {
                let on = |s: &'_ Strike| {
                    s.hits
                        .iter()
                        .find(|h| h.at == q && h.after == 0.0)
                        .map(|h| (s.t, h.who))
                };
                // (the thing comes down with the last hit there, after the blasts before it)
                let Some((t, who)) = p.strikes.iter().rev().find_map(on) else {
                    continue;
                };
                let (all, _) = in_ring_colour(st, who, t + 0.15, None);
                assert!(
                    all > 40,
                    "{:?} at {t:.2}: {all} px in its target's ring colour",
                    p.special
                );
                seen += 1;
            }
        }
        assert!(seen > 3, "{seen} drops on a fighter");
    }

    /// Stills #12 (PEDAL TONE, squads 21.2): as a drop lands and the moment after, the fighters it hits stay readable:
    /// what it draws in the air covers at most half of each hit fighter's ball (its middle, inside the ring), but for
    /// the impact star's two or three frames.
    #[test]
    fn a_drop_leaves_who_it_hits_readable() {
        let mut seen = 0;
        let mut worst = 0.0f64;
        for (st, p) in plays_of(Form::Drop) {
            let (geo, fs) = (&st.geo, &st.fighters);
            let pw = Powers::new(&st.cues, geo, &st.places);
            let cols = vec![[200.0; 3]; st.m.fighters.len()];
            // (as it comes down, after the blasts before it)
            for s in p.strikes.iter().filter(|s| s.t >= p.t_one - 1e-6) {
                for age in [-0.06, -0.02, 0.11, 0.2, 0.3] {
                    let t = s.t + age;
                    // on a mid grey, so the speaker's dark body shows as well as the white bursts
                    let mut fr = Frame::new([128.0; 3]);
                    let struck = pw.draw(&mut Sheet::black(geo), t, fs, &cols, &cols);
                    let whole = geo.whole();
                    let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
                    for a in &struck.air {
                        a.draw(&mut fr, &view, &[]);
                    }
                    let img = &fr.pil;
                    for h in &s.hits {
                        // (while it is still there: what lies on its square is behind it once it leaps off)
                        let was = geo.ball_at(h.at.c.into(), h.at.r.into());
                        let there = |b: &((f64, f64, f64), f64)| dmath::hypot(b.0.0 - was.0, b.0.1 - was.1) < 20.0;
                        let Some((at, r)) = fs.ball3(h.who, t).filter(there) else {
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
                            share <= 0.5,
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
        for (st, p) in plays_of(Form::Guard) {
            let cols = vec![own; st.m.fighters.len()];
            let rings = vec![ring; st.m.fighters.len()];
            let fs = &st.fighters;
            for s in &p.strikes {
                // (once the bubble is out from under it)
                let t = s.t + 0.05;
                // a guarded fighter still on the stage
                if !s.guarded.iter().any(|&f| fs.ball(f, t).is_some()) {
                    continue;
                }
                let img = drawn(st, t, &cols, &rings);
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
        for (st, p) in plays_of(Form::BigRing) {
            let geo = &st.geo;
            let cols = vec![[200.0; 3]; st.m.fighters.len()];
            // the mover's own wave goes out round it in its ring colour, not the ring's grey
            let rings = vec![[30.0, 90.0, 250.0]; st.m.fighters.len()];
            for s in &p.strikes {
                let at = sweeps::ring_spot(geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // the wave's reach, and a little for its spikes and outline
                let (rx, ry) = (2.6 * geo.cw + 22.0 * geo.k(), 2.6 * geo.ch + 22.0 * geo.k());
                for age in [0.05, 0.15, 0.3, 0.5] {
                    let img = drawn(st, s.t + age, &cols, &rings);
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
        for (st, p) in plays_of(Form::BigRing) {
            let geo = &st.geo;
            let cols = vec![[200.0; 3]; st.m.fighters.len()];
            let rings = vec![[30.0, 90.0, 250.0]; st.m.fighters.len()];
            let (k, flat) = (geo.k(), geo.ch / geo.cw);
            for s in p.strikes.iter().take(1) {
                let me = geo.ball_at(f64::from(s.from.c), f64::from(s.from.r));
                let at = sweeps::ring_spot(geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // what is drawn round the mover, where its wave would go, away from the flying ring
                let round = |age: f64| {
                    let u = seg(age, -0.7, 0.0);
                    let mut q = along(me, (sx, sy - 4.0 * k), u);
                    q.1 -= 70.0 * dmath::sin(dmath::PI * u) * k;
                    // the ring alone (not the special's gathering on the mover, nor the other plays)
                    let scene = Scene {
                        geo,
                        fighters: &st.fighters,
                        colors: &cols,
                        rings: &rings,
                    };
                    let mut sheet = Sheet::black(geo);
                    let mut fx = Fx::new(&mut sheet, geo, Vec::new());
                    sweeps::big_ring(&mut fx, &scene, &p, s, cols[0], age);
                    fx.done();
                    let img = flat_sheet(&sheet, geo);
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
