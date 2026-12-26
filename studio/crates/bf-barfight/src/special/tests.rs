//! The special shapes' tests: each form on a small fixed world, what a few do otherwise, and every fighter's specials on
//! real pages.

use super::*;
use crate::Side::A;
use crate::flight;
use crate::kit::{Flight, Form, KITS, Landing, Level, Trick, kit};
use crate::testing::{OWNER, SHOOTER, ball, duel, head, world};
use crate::world::apply;
use Flight::{Curve, Homing, Straight};
use HitKind::{Glance, Jump, Own, Ring, Splash};

/// A kit whose normal attack flies `flight` and lands a plain hit (its specials are Trumpet's: the tests hand
/// `fire_special` the special they fire).
fn kit_of(flight: Flight) -> Kit {
    let attack = Attack {
        name: "TEST",
        flight,
        landing: Landing::Plain,
        beats: &[(0, 1.0)],
        lobs: false,
    };
    Kit {
        fighter: "TEST",
        attack,
        ..*kit("TRUMPET").expect("Trumpet's kit")
    }
}

/// A special of `form` that strikes `beats`: an LV2 at power 1 with nothing special about it.
fn special(form: Form, beats: &'static [Beat]) -> Special {
    Special {
        level: Level::Lv2,
        name: "TEST",
        form,
        beats,
        power: 1.0,
        ignore_cover: false,
        weaken: false,
        trick: None,
        flight: None,
        how: None,
    }
}

/// `sp` done `how`.
fn done(sp: Special, how: Manner) -> Special {
    Special { how: Some(how), ..sp }
}

/// The special `fighter` has at `level`.
fn real(fighter: &str, level: Level) -> &'static Special {
    let k = kit(fighter).unwrap_or_else(|| panic!("no kit {fighter}"));
    k.specials.iter().find(|s| s.level == level).expect("every level")
}

/// `sp` fired by ball 0, flying straight, at `aim`, with nothing to copy or give back.
fn plan(w: &World, sp: &Special, aim: [f64; 2]) -> Planned {
    fire_special(w, 0, &kit_of(Straight), sp, 1.0, 0, aim, &SpecialCtx::default()).expect("it has something to work on")
}

/// The plan's hits as (slot, ball, share of D to a hundredth, kind).
fn hits(p: &Planned) -> Vec<(u8, usize, f64, HitKind)> {
    (p.hits.iter())
        .map(|h| (h.slot, h.ball, (h.damage / D * 1e2).round() / 1e2, h.kind))
        .collect()
}

/// Shots of several fall one on each beat, all on the ball the way meets first, each with its trace. No note stops or
/// weakens them: each note on their way has a hole of 24 torn in it in passing, but for a special that goes over cover.
/// Only a dome stops them.
#[test]
fn shots_fall_on_their_beats_through_every_note() {
    let notes = [head(240.0, 321.0, 0.8), head(320.0, 321.0, 0.6)];
    let mut w = duel(&[[400.0, 321.0], [600.0, 321.0]], &notes);
    let pair = special(Form::TwoShots, &[(0, 0.6), (2, 1.2)]);
    let p = plan(&w, &pair, [600.0, 321.0]);
    assert_eq!(hits(&p), [(0, 1, 0.6, Own), (2, 1, 1.2, Own)]);
    assert_eq!((p.traces.len(), p.marks.len()), (2, 1));
    assert_eq!(p.bites.len(), 2, "{:?}", p.bites);
    assert!(p.bites.iter().all(|b| b.r == 24.0 && b.on_way.is_some()));
    let over = Special {
        ignore_cover: true,
        ..pair
    };
    assert!(plan(&w, &over, [600.0, 321.0]).bites.is_empty());
    w.balls[1].shield = true;
    assert_eq!(
        apply(&mut w, &p, OWNER).landed.last().map(|l| l.hit.kind),
        Some(HitKind::ThrownBack)
    );
}

/// A mirrored pair comes from both sides: its second shot flies the first one's way mirrored. A splashing pair's second
/// splashes round the ball it hits.
#[test]
fn a_mirrored_pair_and_a_splashing_one() {
    let w = duel(&[[400.0, 321.0], [500.0, 321.0]], &[]);
    let pair = special(Form::TwoShots, &[(0, 0.9), (2, 0.9)]);
    let aim = [400.0, 321.0];
    let p = fire_special(
        &w,
        0,
        &kit_of(Curve),
        &done(pair, Manner::Mirrored),
        1.0,
        0,
        aim,
        &SpecialCtx::default(),
    )
    .expect("a pair");
    assert_eq!(hits(&p), [(0, 1, 0.9, Own), (2, 1, 0.9, Own)]);
    let beside = |k: usize| p.traces[k].path.pts[p.traces[k].path.pts.len() / 2][1] - SHOOTER[1];
    assert!(beside(0) * beside(1) < 0.0, "{} and {}", beside(0), beside(1));

    let p = plan(&w, &done(pair, Manner::Splashes), aim);
    assert_eq!(hits(&p), [(0, 1, 0.9, Own), (2, 1, 0.9, Own), (2, 2, 0.5, Splash)]);
}

/// A mirrored every ball goes along the row and all the way back: the last it struck is the first it strikes again.
#[test]
fn a_mirrored_every_ball_comes_back() {
    let w = duel(&[[400.0, 321.0], [450.0, 321.0], [500.0, 321.0]], &[]);
    let row = special(Form::EveryBall, &[(0, 0.45), (5, 0.45)]);
    let mut there = hits(&plan(&w, &done(row, Manner::Mirrored), [400.0, 321.0]));
    there.sort_by_key(|h| h.0);
    let on: Vec<_> = there.iter().map(|h| (h.0, h.1)).collect();
    assert_eq!(on, [(0, 1), (1, 2), (2, 3), (5, 3), (6, 2), (7, 1)]);
}

/// A big ring's blow lands on the one and its ring an eighth later on every other ball but the shooter whose edge is within
/// 120, a friend too: as hard at the middle, half at its edge.
#[test]
fn a_big_ring_rings_out() {
    let mut balls = duel(&[[400.0, 321.0], [500.0, 321.0], [400.0, 60.0]], &[]).balls;
    balls.push(ball(A, 1, [400.0, 179.0]));
    let p = plan(&world(balls, &[]), &special(Form::BigRing, &[(0, 1.7)]), [400.0, 321.0]);
    // 78 of its 120 out: 1.7 * (1 - 0.5 * 0.65)
    assert_eq!(hits(&p), [(0, 1, 1.7, Own), (1, 2, 1.15, Ring), (1, 4, 0.85, Ring)]);
    assert_eq!((p.marks.len(), p.marks[0].r), (1, 120.0));
}

/// A beam goes through every ball on its line, and every enemy whose edge is within 26 of it, an eighth apart as it reaches
/// them; a friend beside the line is safe. One that swings on goes from its last ball to the nearest other enemy.
#[test]
fn a_beam_is_wide_for_the_enemy_only() {
    let mut balls = duel(&[[500.0, 321.0], [300.0, 367.0], [600.0, 250.0]], &[]).balls;
    balls.push(ball(A, 1, [200.0, 280.0]));
    let w = world(balls, &[]);
    let beam = special(Form::Beam, &[(0, 1.3)]);
    let p = plan(&w, &beam, [500.0, 321.0]);
    assert_eq!(hits(&p), [(0, 2, 1.3, Own), (1, 1, 1.3, Own)]);
    let p = plan(&w, &done(beam, Manner::SwingsOn), [500.0, 321.0]);
    assert_eq!(hits(&p)[2], (2, 3, 0.7, Glance));
}

/// A wave reaches every enemy ball an eighth apart, in the order its way takes it to them: out from the middle line, back
/// from the enemy's edge or down from the top; on the edge it comes from, and half behind cover.
#[test]
fn a_wave_rolls_from_where_it_starts() {
    let enemies = [[420.0, 321.0], [600.0, 100.0], [500.0, 200.0]];
    let wave = special(Form::Wave, &[(0, 1.0)]);
    let w = duel(&enemies, &[head(450.0, 200.0, 0.6)]);
    let balls = |sp: &Special| plan(&w, sp, enemies[0]).hits.iter().map(|h| h.ball).collect::<Vec<_>>();
    assert_eq!(balls(&wave), [1, 3, 2]);
    assert_eq!(balls(&done(wave, Manner::FarEdge)), [2, 3, 1]);
    assert_eq!(balls(&done(wave, Manner::Top)), [2, 3, 1]);
    let p = plan(&w, &wave, enemies[0]);
    assert_eq!(hits(&p), [(0, 1, 1.0, Own), (1, 3, 0.5, Own), (2, 2, 1.0, Own)]);
    assert_eq!([p.hits[0].x, p.hits[0].y], [420.0 - BALL_R, 321.0]);
    let top = plan(&w, &done(wave, Manner::Top), enemies[0]);
    assert_eq!([top.hits[0].x, top.hits[0].y], [600.0, 100.0 - BALL_R]);
}

/// From above: every ball strikes each enemy, the nearest first; a crash strikes the one it is aimed at and splashes round it
/// an eighth later, a friend too; one that walks goes on to the nearest other enemy that still stands with each blow, and
/// stays where there is none.
#[test]
fn what_falls_from_above() {
    let mut w = duel(&[[600.0, 100.0], [400.0, 321.0], [500.0, 321.0]], &[]);
    let every = special(Form::EveryBall, &[(0, 0.9)]);
    let p = plan(&w, &every, [600.0, 100.0]);
    assert_eq!(hits(&p), [(0, 2, 0.9, Own), (1, 3, 0.9, Own), (2, 1, 0.9, Own)]);
    let crash = special(Form::Crash, &[(0, 2.0)]);
    let p = plan(&w, &crash, [400.0, 321.0]);
    assert_eq!(hits(&p), [(0, 2, 2.0, Own), (1, 3, 0.5, Splash)]);
    assert_eq!([p.hits[0].x, p.hits[0].y], [400.0, 321.0 - BALL_R]);

    let walks = done(special(Form::Crash, &[(0, 1.0), (1, 1.0), (2, 1.0)]), Manner::Walks);
    w.balls[2].hp = 100.0;
    let p = plan(&w, &walks, [400.0, 321.0]);
    // (the first pops the ball it is aimed at)
    assert_eq!(p.hits.iter().map(|h| h.ball).collect::<Vec<_>>(), [2, 3, 1]);
    let alone = duel(&[[400.0, 321.0]], &[]);
    assert_eq!(plan(&alone, &walks, [400.0, 321.0]).hits.len(), 3);
}

/// Who lies under a crash as wide as BASS DROP's record is splashed, also where its edge is farther off than a plain
/// crash's splash reaches; and the last blow of one that walks (SUDDEN DEATH's volley) leaves the last ball but one a last sip,
/// whatever the spread, but pops the last.
#[test]
fn a_wide_record_and_a_last_sip() {
    // the edge 110 from the middle of the crash
    let w = duel(&[[400.0, 321.0], [400.0 + 110.0 + BALL_R, 321.0]], &[]);
    let crash = special(Form::Crash, &[(0, 2.0)]);
    assert_eq!(plan(&w, &crash, [400.0, 321.0]).hits.len(), 1);
    let p = plan(&w, &done(crash, Manner::Splashes), [400.0, 321.0]);
    assert_eq!(hits(&p), [(0, 1, 2.0, Own), (1, 2, 0.5, Splash)]);

    let walks = done(special(Form::Crash, &[(0, 0.2), (1, 0.2), (2, 2.0)]), Manner::Walks);
    let mut w = duel(&[[400.0, 321.0], [500.0, 321.0]], &[]);
    w.balls[1].hp = 150.0;
    let took = |w: &World| {
        let p = plan(w, &walks, [400.0, 321.0]);
        (p.hits.iter().filter(|h| h.ball == 1)).map(|h| h.damage).sum::<f64>()
    };
    assert!((1.15 * took(&w) - 148.0).abs() < 1e-6, "{}", took(&w));
    w.balls[2].hp = 0.0;
    assert!(took(&w) > 150.0, "the last ball goes");
}

/// A sweep strikes every enemy within 40 degrees of its aim once, the aimed one first, through everything. One across takes
/// all on a line instead, one over all every ball; several beats strike each ball, or go round them one by one.
#[test]
fn a_sweep_strikes_all_it_turns_past() {
    // straight ahead, 34 degrees up, and 58
    let w = duel(&[[500.0, 321.0], [300.0, 200.0], [240.0, 130.0]], &[]);
    let fan = special(Form::Fan, &[(0, 0.8)]);
    let p = plan(&w, &fan, [500.0, 321.0]);
    assert_eq!(hits(&p), [(0, 1, 0.8, Own), (1, 2, 0.8, Own)]);
    assert_eq!(p.traces.len(), 2);
    assert_eq!(plan(&w, &done(fan, Manner::Across), [300.0, 200.0]).hits.len(), 2);

    let run: &[Beat] = &[(0, 0.3), (1, 0.3), (2, 0.3), (3, 0.3)];
    let all = plan(&w, &done(special(Form::Fan, run), Manner::OverAll), [500.0, 321.0]);
    assert_eq!(all.hits.len(), 12);
    assert_eq!(all.hits[..3].iter().map(|h| h.slot).collect::<Vec<_>>(), [0, 0, 0]);
    let dealt = plan(&w, &done(special(Form::Fan, run), Manner::DealtOut), [500.0, 321.0]);
    let round: Vec<_> = dealt.hits.iter().map(|h| (h.slot, h.ball)).collect();
    assert_eq!(round, [(0, 1), (1, 2), (2, 1), (3, 2)]);
}

/// A swarm always sends all its shots, the nearest ball first and round again, and all together do what one at each ball
/// would; a chain goes on to every enemy within 260 of the last.
#[test]
fn a_swarm_and_a_chain() {
    let w = duel(&[[600.0, 100.0], [400.0, 321.0]], &[]);
    let swarm = special(Form::Swarm, &[(0, 0.85), (1, 0.85), (2, 0.85)]);
    let p = plan(&w, &swarm, [600.0, 100.0]);
    // two of 0.85 in three
    assert_eq!(hits(&p), [(0, 2, 0.57, Own), (1, 1, 0.57, Own), (2, 2, 0.57, Own)]);

    let w = duel(&[[400.0, 321.0], [600.0, 200.0], [500.0, 40.0], [130.0, 60.0]], &[]);
    let p = plan(&w, &special(Form::Chain, &[(0, 1.0)]), [400.0, 321.0]);
    assert_eq!(hits(&p), [(0, 1, 1.0, Own), (1, 2, 0.85, Jump), (2, 3, 0.72, Jump)]);
}

/// A trap leaves 1.3 D on the ball and a freeze ices it; a shield raises a dome over every ball of the side still in and a
/// cover writes a note before each, which its own shot flies through; then both shoot.
#[test]
fn what_specials_leave_on_the_page() {
    let mut balls = duel(&[[400.0, 321.0]], &[]).balls;
    balls.push(ball(A, 1, [200.0, 100.0]));
    balls.push(ball(A, 2, [60.0, 60.0]));
    balls[3].hp = 0.0;
    let w = world(balls, &[]);
    let aim = [400.0, 321.0];
    let trap = plan(&w, &special(Form::Trap, &[(0, 0.5)]), aim);
    assert_eq!((trap.pending[0].0, trap.pending[0].1.damage), (1, 1.3 * D));
    let ice = plan(&w, &special(Form::Freeze, &[(0, 0.9)]), aim);
    assert_eq!(ice.status, [(1, StatusKind::Frozen)]);
    let shield = plan(&w, &special(Form::Shield, &[(0, 1.0)]), aim);
    assert_eq!(shield.status, [(0, StatusKind::Shield), (2, StatusKind::Shield)]);
    assert_eq!(hits(&shield), [(0, 1, 1.0, Own)]);
    let fog = plan(&w, &special(Form::Cover, &[(0, 1.0)]), aim);
    assert_eq!(hits(&fog), [(0, 1, 1.0, Own)]);
    assert_eq!(fog.writes, [head(181.0, 321.0, 0.7), head(260.0, 100.0, 0.7)]);
}

/// The tricks: a copy fires the enemy's last special as the fighter's own, and has nothing to fire before there is one; a
/// shrink weakens; a slip-through goes past every ball but its own; lights-out swims round the notes.
#[test]
fn tricks_bend_their_rule() {
    let w = duel(&[[400.0, 321.0], [260.0, 321.0]], &[head(330.0, 321.0, 0.6)]);
    let aim = [400.0, 321.0];
    let trick = |trick, beats, weaken| Special {
        trick: Some(trick),
        weaken,
        ..special(Form::Trick, beats)
    };
    let copy = trick(Trick::Copy, &[], false);
    let kit = kit_of(Straight);
    let fired = |last: Option<&'static Special>| {
        let ctx = SpecialCtx {
            enemy_last: last,
            ..SpecialCtx::default()
        };
        fire_special(&w, 0, &kit, &copy, 1.0, 0, aim, &ctx)
    };
    assert_eq!(fired(None), None);
    assert_eq!(fired(Some(real("EUPHONIUM", Level::Lv3))), None, "a copy of a copy");
    let two = real("TRUMPET", Level::Lv3);
    assert_eq!(fired(Some(two)), Some(plan(&w, two, aim)));
    let small = plan(&w, &trick(Trick::Shrink, &[(0, 1.0)], true), aim);
    assert_eq!(small.status, [(2, StatusKind::Weakened)]);
    let slip = plan(&w, &trick(Trick::SlipThrough, &[(0, 1.4)], false), aim);
    assert_eq!(hits(&slip), [(0, 1, 1.4, Own)]);
    let dark = Special {
        ignore_cover: true,
        ..trick(Trick::LightsOut, &[(0, 1.6)], false)
    };
    assert_eq!(plan(&w, &dark, aim).traces[0].flight, Homing);
}

/// A rewind gives each ball of the side back what the enemy's last turn took, at most what it is short of, brings a popped
/// one back with it, and half of it all hits the ball that shot. With nothing to give back it is nothing.
#[test]
fn a_rewind_brings_back_the_dead() {
    let mut balls = duel(&[[400.0, 321.0], [600.0, 321.0]], &[]).balls;
    balls.push(ball(A, 1, [200.0, 100.0]));
    (balls[0].hp, balls[3].hp) = (300.0, 0.0);
    let w = world(balls, &[]);
    let rewind = Special {
        trick: Some(Trick::Rewind),
        ..special(Form::Trick, &[])
    };
    let kit = kit_of(Straight);
    let fired = |lost: &[(usize, f64)]| {
        let ctx = SpecialCtx {
            lost_last_enemy_turn: lost.to_vec(),
            enemy_shooter: Some(2),
            ..SpecialCtx::default()
        };
        fire_special(&w, 0, &kit, &rewind, 1.0, 0, [400.0, 321.0], &ctx)
    };
    assert_eq!(fired(&[]), None);
    assert_eq!(fired(&[(1, 50.0)]), None, "the enemy's loss");
    let p = fired(&[(0, 60.0), (3, 90.0), (3, 30.0)]).expect("something to give back");
    assert_eq!(
        p.status,
        [(0, StatusKind::Healed(33.0)), (3, StatusKind::Returned(120.0))]
    );
    assert_eq!((p.hits.len(), p.hits[0].ball, p.hits[0].damage), (1, 2, 76.5));
}

/// Every fighter's specials on a page as matches draw them (3 a side, half cover, one ball popped), from every ball at every
/// enemy in every shape of its flight, with an enemy special to copy and HP lost to give back: each has something to work on,
/// always hits somebody, and plans the same again for the same shot; its hits, bites and marks are on the eighths of
/// the bar in order; it never hits the shooter or a popped ball; it flies the flight [`flight_of`] names; its statuses and
/// pendings are on balls still in; and it leaves a mark.
#[test]
fn every_special_plans_on_a_real_page() {
    use crate::page::{cover_pieces, spots};
    use bf_core::rng::Generator;

    let mut rng = Generator::new(2);
    let placed = spots(3, &mut rng);
    let cover = cover_pieces(0.5, 0.5, &placed, &mut rng);
    let balls = placed.iter().map(|s| ball(s.side, s.idx, [s.x, s.y])).collect();
    let mut w = world(balls, &cover);
    for b in &mut w.balls {
        b.hp = 300.0;
    }
    w.balls[4].hp = 0.0;
    let copied = real("TRUMPET", Level::Lv3);
    for kit in KITS.iter() {
        for sp in &kit.specials {
            let flies = flight_of(kit, if sp.trick == Some(Trick::Copy) { copied } else { sp });
            for (shooter, me) in w.balls.iter().enumerate().filter(|(_, b)| b.alive()) {
                let ctx = SpecialCtx {
                    enemy_last: Some(copied),
                    lost_last_enemy_turn: vec![(shooter, 10.0)],
                    enemy_shooter: (0..w.balls.len()).find(|&i| w.balls[i].side != me.side && w.balls[i].alive()),
                };
                for target in w.balls.iter().filter(|b| b.side != me.side && b.alive()) {
                    for variant in 0..flies.map_or(1, flight::variants) {
                        let aim = [target.x, target.y];
                        let what = format!("{} {} from {shooter} at {aim:?}, {variant}", kit.fighter, sp.name);
                        let p = fire_special(&w, shooter, kit, sp, 1.0, variant, aim, &ctx).expect(&what);
                        let again = fire_special(&w, shooter, kit, sp, 1.0, variant, aim, &ctx);
                        assert_eq!(again.as_ref(), Some(&p), "{what}");
                        assert!(p.hits.is_sorted_by_key(|h| h.slot) && p.bites.is_sorted_by_key(|b| b.slot));
                        assert!(p.marks.is_sorted_by_key(|m| m.slot) && !p.marks.is_empty(), "{what}");
                        let mut slots = (p.hits.iter().map(|h| h.slot))
                            .chain(p.bites.iter().map(|b| b.slot))
                            .chain(p.marks.iter().map(|m| m.slot));
                        assert!(slots.all(|s| s <= LAST_SLOT), "{what}");
                        assert!(!p.hits.is_empty(), "{what}");
                        for h in &p.hits {
                            assert!(h.ball != shooter && w.balls[h.ball].alive() && h.damage > 0.0, "{what}");
                        }
                        assert_eq!(p.traces.first().map(|t| t.flight), flies, "{what}");
                        let mut on = p.status.iter().map(|s| s.0).chain(p.pending.iter().map(|q| q.0));
                        assert!(on.all(|i| w.balls[i].alive()), "{what}");
                    }
                }
            }
        }
    }
}
