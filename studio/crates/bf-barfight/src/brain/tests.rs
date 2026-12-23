//! The brain's tests: what a shot is worth and which one a side takes, on small fixed worlds.

use super::*;
use crate::Side::{A, B};
use crate::kit::{Attack, Beat, Flight, Landing, kit};
use crate::testing::{SHOOTER, ball, duel, head, world};
use Flight::{Curve, Straight};

/// A kit whose normal attack flies `flight` and lands `landing` once. Its specials are Trumpet's, left out of `avail`
/// unless a test says otherwise.
fn kit_of(flight: Flight, landing: Landing) -> Kit {
    let attack = Attack {
        name: "TEST",
        flight,
        landing,
        beats: &[(0, 1.0)],
        lobs: false,
    };
    Kit {
        fighter: "TEST",
        attack,
        ..*kit("TRUMPET").expect("Trumpet's kit")
    }
}

/// `kit` with its LV2 a special of `form` that strikes `beats`.
fn with(kit: Kit, form: Form, trick: Option<Trick>, beats: &'static [Beat]) -> Kit {
    let mut kit = kit;
    kit.specials[0] = Special {
        form,
        trick,
        beats,
        power: 1.0,
        ..kit.specials[0]
    };
    kit
}

/// What ball 0 of side A does with `kit`, its specials of `avail` ready, on its side's `chord`, for the side's `next`
/// shooter, with nothing the enemy did.
fn pick(w: &World, kit: &Kit, avail: &[Level], next: Option<usize>, chord: Option<Chord>, seed: u64) -> Decision {
    let ctx = SpecialCtx::default();
    let turned = Turned { ctx: &ctx, next, chord };
    decide(w, A, 0, kit, avail, 1.0, &turned, &mut Generator::new(seed))
}

/// A shot at the ball `target` in its first shape.
fn shot(target: usize) -> Choice {
    Choice::Shot { target, variant: 0 }
}

/// Popping a ball beats a bigger hit on a full one: it is worth its last HP and 150, and what is left over flies on. The
/// last one ends the match, worth 1000 more.
#[test]
fn takes_the_kill() {
    let mut w = duel(&[[500.0, 261.0], [500.0, 381.0]], &[]);
    w.balls[2].hp = 100.0;
    let plain = kit_of(Straight, Landing::Plain);
    let d = pick(&w, &plain, &[], None, None, 0);
    assert_eq!((d.choice, d.value), (shot(2), 100.0 + 150.0 + 30.0));
    w.balls[1].hp = 0.0;
    let d = pick(&w, &plain, &[], None, None, 0);
    assert_eq!((d.choice, d.value), (shot(2), 100.0 + 150.0 + 1000.0));
}

/// No dice on the target: of two shots worth as much the side takes the ball of its chord, then the one with the least HP,
/// then the nearest, whatever the seed.
#[test]
fn stays_on_its_ball() {
    let mut w = duel(&[[400.0, 321.0], [500.0, 200.0]], &[]);
    let plain = kit_of(Straight, Landing::Plain);
    for seed in 0..6 {
        assert_eq!(pick(&w, &plain, &[], None, None, seed).choice, shot(1), "the nearest");
        let hunts = Some(Chord { ball: 2, notes: 1 });
        let d = pick(&w, &plain, &[], None, hunts, seed);
        assert_eq!((d.choice, d.value), (shot(2), 130.0 * 1.25 + 30.0), "its chord's");
        assert_eq!(d.planned.hits.len(), 2, "its plan has the note");
    }
    w.balls[2].hp = 332.0;
    assert_eq!(pick(&w, &plain, &[], None, None, 0).choice, shot(2), "the least HP");
}

/// Which of the ways at its target it takes the generator draws, once a decision.
#[test]
fn draws_the_way_once() {
    let w = duel(&[[400.0, 321.0]], &[]);
    let curve = kit_of(Curve, Landing::Plain);
    let ways: Vec<u8> = (0..16)
        .map(|seed| match pick(&w, &curve, &[], None, None, seed).choice {
            Choice::Shot { target: 1, variant } => variant,
            other => panic!("{other:?}"),
        })
        .collect();
    assert!(ways.contains(&0) && ways.contains(&1), "{ways:?}");
    for w in [w, duel(&[[400.0, 321.0], [500.0, 100.0]], &[head(300.0, 321.0, 0.8)])] {
        let (mut rng, mut same) = (Generator::new(5), Generator::new(5));
        let ctx = SpecialCtx::default();
        let turned = Turned {
            ctx: &ctx,
            next: None,
            chord: None,
        };
        let all = [Level::Lv2, Level::Lv3, Level::Low];
        decide(&w, A, 0, &curve, &all, 0.1, &turned, &mut rng);
        same.random();
        assert_eq!(rng.random(), same.random());
    }
}

/// FR2: a shot that hurts a friend more than the enemy loses is left alone, though it would be worth more with its pop; one
/// that hurts the enemy more is taken.
#[test]
fn spares_its_friends() {
    // a blast on the first takes 97.9 off the friend that touches it
    let mut balls = duel(&[[500.0, 261.0], [500.0, 60.0]], &[]).balls;
    balls.push(ball(A, 1, [544.0, 261.0]));
    // (what is left of the blow is too little to fly on)
    balls[1].hp = 96.0;
    let blast = kit_of(Straight, Landing::Area { r: 100.0 });
    let mut w = world(balls, &[]);
    assert_eq!(pick(&w, &blast, &[], None, None, 0).choice, shot(2));
    w.balls[1].hp = 100.0;
    let d = pick(&w, &blast, &[], None, None, 0);
    assert_eq!(d.choice, shot(1));
    assert!((d.value - (100.0 + POP - 97.9)).abs() < 1e-9, "{}", d.value);
}

/// It sees a dome: the shot is worth nothing there and comes back.
#[test]
fn leaves_a_dome_alone() {
    let mut w = duel(&[[400.0, 321.0], [600.0, 200.0]], &[]);
    w.balls[1].shield = true;
    let plain = kit_of(Straight, Landing::Plain);
    let d = pick(&w, &plain, &[], None, None, 0);
    assert_eq!((d.choice, d.value), (shot(2), 130.0));
    w.balls[2].shield = true;
    assert_eq!(pick(&w, &plain, &[], None, None, 0).value, -65.0);
    let through = kit_of(Straight, Landing::Pierce);
    assert_eq!(pick(&w, &through, &[], None, None, 0).choice, shot(1));
}

/// A special is worth what it does and 40, its states on top: ice 110, a weakened ball 40, the domes 90 however many stand,
/// a ball brought back 200 and its HP. What it leaves on a ball counts like damage.
#[test]
fn what_a_special_is_worth() {
    let mut balls = duel(&[[400.0, 321.0]], &[]).balls;
    balls.push(ball(A, 1, [200.0, 100.0]));
    let w = world(balls, &[]);
    let plain = kit_of(Straight, Landing::Plain);
    let worth = |kit: &Kit, w: &World, ctx: &SpecialCtx| {
        let turned = Turned {
            ctx,
            next: None,
            chord: None,
        };
        let d = decide(w, A, 0, kit, &[Level::Lv2], 1.0, &turned, &mut Generator::new(0));
        (matches!(d.choice, Choice::Special { .. }), d.value.round())
    };
    let none = SpecialCtx::default();
    let ice = with(plain, Form::Freeze, None, &[(0, 0.9)]);
    assert_eq!(worth(&ice, &w, &none), (true, 117.0 + 110.0 + 40.0));
    let domes = with(plain, Form::Shield, None, &[(0, 1.0)]);
    assert_eq!(worth(&domes, &w, &none), (true, 130.0 + 90.0 + 40.0));
    let trap = with(plain, Form::Trap, None, &[(0, 0.5)]);
    assert_eq!(worth(&trap, &w, &none), (true, 65.0 + 169.0 + 40.0));
    let small = with(plain, Form::Wave, None, &[(0, 0.5)]);
    assert_eq!(worth(&small, &w, &none), (false, 130.0), "worse than its shot");

    let rewind = with(plain, Form::Trick, Some(Trick::Rewind), &[]);
    assert_eq!(worth(&rewind, &w, &none), (false, 130.0), "nothing to give back");
    let mut w = w;
    w.balls[2].hp = 0.0;
    let lost = SpecialCtx {
        lost_last_enemy_turn: vec![(2, 80.0)],
        enemy_shooter: Some(1),
        ..SpecialCtx::default()
    };
    assert_eq!(worth(&rewind, &w, &lost), (true, 80.0 + 200.0 + 40.0 + 40.0));
}

/// A special that would take nothing from anybody is no option, however much its form is worth: a wave onto domes.
#[test]
fn never_wastes_a_special() {
    let mut w = duel(&[[400.0, 321.0], [600.0, 200.0]], &[]);
    (w.balls[1].shield, w.balls[2].shield) = (true, true);
    let wave = with(kit_of(Straight, Landing::Plain), Form::Wave, None, &[(0, 1.0)]);
    let d = pick(&w, &wave, &[Level::Lv2], None, None, 0);
    assert!(matches!(d.choice, Choice::Shot { .. }), "{:?}", d.choice);
}

/// Opening a way: where its best is weak and cover hides an enemy, the shooter bites the cover for the side's next shooter,
/// if that adds more to the next one's best than its own best is worth; else it just shoots.
#[test]
fn opens_a_way_for_the_next() {
    // both see the enemy through the same note, and the shooter's shots are domed off
    let mut balls = duel(&[[500.0, 321.0]], &[]).balls;
    balls.push(ball(A, 1, [80.0, 321.0]));
    balls[1].shield = true;
    let w = world(balls, &[head(300.0, 321.0, 0.8)]);
    let plain = kit_of(Straight, Landing::Plain);
    let d = pick(&w, &plain, &[], Some(2), None, 0);
    assert!(d.value <= 0.0, "{d:?}");
    let mut w = w;
    w.balls[1].shield = false;
    let d = pick(&w, &plain, &[], Some(2), None, 0);
    assert_eq!(
        (d.choice, d.value),
        (shot(1), 65.0),
        "half a blow is worth more than a hole"
    );
}

/// The same world, choices and seed make the same decision.
#[test]
fn same_seed_same_choice() {
    let w = duel(
        &[[400.0, 321.0], [500.0, 100.0], [600.0, 300.0]],
        &[head(300.0, 321.0, 0.8)],
    );
    let kit = *kit("VIOLIN").expect("Violin's kit");
    let all = [Level::Lv2, Level::Lv3, Level::Low];
    let one = pick(&w, &kit, &all, None, None, 11);
    assert_eq!(pick(&w, &kit, &all, None, None, 11), one);
    assert_eq!(SHOOTER, [w.balls[0].x, w.balls[0].y]);
    assert!(w.stands(B));
}
