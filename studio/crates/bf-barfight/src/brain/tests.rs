//! The team brain's tests: small hand-made worlds, a rule each.

use super::*;
use crate::Side::{self, A, B};
use crate::kit::{Attack, Flight, KITS, Landing, kit};
use crate::page::{CoverGrid, CoverPiece, PieceKind};
use crate::shot::fire;
use crate::world::BallState;
use Flight::Straight;

/// Side A's shooter in most worlds here, as in the shots' tests: on the cell row y 321, so a level shot's points are
/// on cells' middles.
const SHOOTER: [f64; 2] = [121.0, 321.0];

/// Who lands a shot here: side A, not on purpose.
const SHOT: Owner = Owner {
    side: A,
    turn: 0,
    on_purpose: false,
};

/// Who lands an opening here: side A, on purpose.
const OPENING: Owner = Owner {
    side: A,
    turn: 1,
    on_purpose: true,
};

/// A ball of `side` with 333 HP at `at`.
fn ball(side: Side, idx: u8, [x, y]: [f64; 2]) -> BallState {
    BallState {
        side,
        idx,
        x,
        y,
        hp: 333.0,
        hp0: 333.0,
        shield: false,
        frozen: false,
        weakened: false,
        pending: Vec::new(),
    }
}

/// A world of `balls` on a page with `cover`.
fn world(balls: Vec<BallState>, cover: &[CoverPiece]) -> World {
    World {
        balls,
        cover: CoverGrid::from_pieces(cover),
    }
}

/// A note head of size `s` on (`x`, `y`), as the page prints them.
fn head(x: f64, y: f64, s: f64) -> CoverPiece {
    CoverPiece {
        kind: PieceKind::NoteHead,
        x,
        y,
        s,
        rot: 0.0,
    }
}

/// A kit whose normal attack flies `flight` and lands `landing` once. Its specials are Trumpet's, left out of `avail`
/// unless a test says otherwise.
fn kit_of(flight: Flight, landing: Landing) -> Kit {
    let attack = Attack {
        name: "TEST",
        flight,
        landing,
        hits: 1,
    };
    Kit {
        fighter: "TEST",
        attack,
        ..*kit("TRUMPET").expect("Trumpet's kit")
    }
}

/// What ball 0 of side A does with `kit` at `dmg` 1, with no special to fire, nothing the enemy did and no teammate,
/// its jitter drawn from `seed`.
fn pick(w: &World, kit: &Kit, seed: u64) -> Decision {
    let ctx = SpecialCtx::default();
    decide(w, A, 0, kit, &[], 1.0, &ctx, None, &mut Generator::new(seed))
}

/// Whether `value` is `want` but for a jitter of up to 6 either way.
fn near(value: f64, want: f64) -> bool {
    (value - want).abs() <= 6.0
}

/// Whether `rng`, from `seed`, has drawn `n` jitters and nothing more.
fn drew(rng: &mut Generator, seed: u64, n: usize) -> bool {
    let mut draws = Generator::new(seed);
    for _ in 0..n {
        draws.uniform(-6.0, 6.0);
    }
    rng.random() == draws.random()
}

/// Popping a ball beats a bigger hit on a full one: a plain hit of 130 on B0, or B1's last 100 HP and 150 for its pop.
/// Popping the last enemy ball ends the match, which is worth 1000 more.
#[test]
fn takes_the_kill() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [500.0, 261.0]),
        ball(B, 1, [500.0, 381.0]),
    ];
    balls[2].hp = 100.0;
    let mut w = world(balls, &[]);
    let plain = kit_of(Straight, Landing::Plain);
    for seed in 0..8 {
        let d = pick(&w, &plain, seed);
        assert_eq!(d.choice, Choice::Shot { target: 2, variant: 0 }, "seed {seed}");
        assert!(near(d.value, 100.0 + 150.0), "seed {seed}: {}", d.value);
    }
    w.balls[1].hp = 0.0;
    let d = pick(&w, &plain, 0);
    assert_eq!(d.choice, Choice::Shot { target: 2, variant: 0 });
    assert!(near(d.value, 100.0 + 150.0 + 1000.0), "{}", d.value);
}

/// FR2: a shot that hurts a friend more than the enemy loses is left alone, though it would be worth more than a clean
/// hit elsewhere. A blast on B0 (60 HP) pops it (60 and 150 for the pop) but takes 78.2 off the friend beside it, worth
/// 131.8; a blast on the lone B1 is worth its 110.
#[test]
fn avoids_friend_when_not_worth_it() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [500.0, 380.0]),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [500.0, 150.0]),
    ];
    balls[2].hp = 60.0;
    let w = world(balls, &[]);
    let blast = kit_of(Straight, Landing::Area { r: 64.0 });
    // the blast on B0: its edge 37 from B0's middle, the friend takes 110 x (1 - 0.5 x 37 / 64)
    let at_b0 = fire(&w, 0, &blast.attack, 1.0, 0, [500.0, 321.0]);
    let done = apply(&mut w.clone(), &at_b0, SHOT);
    assert_eq!(done.popped, [2]);
    let friend: f64 = done.dealt.iter().filter(|d| d.0 == 1).map(|d| d.1).sum();
    assert!((friend - 78.203125).abs() < 1e-9, "{friend}");
    for seed in 0..8 {
        let d = pick(&w, &blast, seed);
        assert_eq!(d.choice, Choice::Shot { target: 3, variant: 0 }, "seed {seed}");
        assert!(near(d.value, 110.0), "seed {seed}: {}", d.value);
    }
}

/// FR2 keeps a shot that hurts a friend where the enemy loses more. Two enemy balls side by side with a friend just
/// behind them: a blast on either catches the other (81.6) and the friend (about 72), worth about 119.5, which beats a
/// clean shot at a shielded ball that deals nothing.
#[test]
fn takes_friend_shot_when_enemy_loses_more() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [560.0, 294.0]),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [500.0, 266.0]),
        ball(B, 2, [500.0, 100.0]),
    ];
    balls[4].shield = true;
    let w = world(balls, &[]);
    let blast = kit_of(Straight, Landing::Area { r: 64.0 });
    for seed in 0..8 {
        let d = pick(&w, &blast, seed);
        let Choice::Shot { target, variant: 0 } = d.choice else {
            panic!("seed {seed}: {:?}", d.choice)
        };
        assert!(target == 2 || target == 3, "seed {seed}: {target}");
        // the friend is hit
        assert!(d.planned.hits.iter().any(|h| h.ball == 1), "seed {seed}");
        assert!(d.value > 113.0 && d.value < 126.0, "seed {seed}: {}", d.value);
    }
}

/// AM1: with every enemy ball hidden behind cover, every shot only bites cover, so the shooter opens a way: it fires
/// at the note in front of a hidden ball on purpose, worth 0.6 of the 130 it would deal through the hole next turn (it
/// is alone, so it plans for itself). Landed, the hole lets its next shot through.
#[test]
fn opens_a_hole_when_all_hidden() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [500.0, 150.0]),
    ];
    // small note heads on the straight lines from the shooter to B0 and to B1
    let mut w = world(balls, &[head(400.0, 321.0, 0.15), head(400.0, 195.1, 0.15)]);
    let plain = kit_of(Straight, Landing::Plain);
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &plain, &[], 1.0, &SpecialCtx::default(), None, &mut rng);
        let Choice::Open { blocked, variant: 0 } = d.choice else {
            panic!("seed {seed}: {:?}", d.choice)
        };
        assert!(blocked == 1 || blocked == 2, "seed {seed}: {blocked}");
        assert!(near(d.value, 0.6 * 130.0), "seed {seed}: {}", d.value);
        assert!(d.planned.hits.is_empty() && !d.planned.bites.is_empty(), "seed {seed}");
        // a draw for each shot, then one for each opening; what an opening looks ahead to draws none
        assert!(drew(&mut rng, seed, 2 + 2), "seed {seed}");
    }
    let d = pick(&w, &plain, 0);
    let Choice::Open { blocked: b, .. } = d.choice else {
        panic!("{:?}", d.choice)
    };
    apply(&mut w, &d.planned, OPENING);
    let next = pick(&w, &plain, 1);
    assert_eq!(next.choice, Choice::Shot { target: b, variant: 0 });
    assert!(near(next.value, 130.0), "{}", next.value);
}

/// Teammates plan together. The shooter's one clear shot is weak (52 on B2 at `dmg` 0.4, under 60), so it weighs
/// opening a way. Its shot at B1 bites a small note where its line to B1 crosses its teammate's line to B0, which has
/// 30 HP: through the hole the teammate pops B0 next turn, 30 and 150 for the pop, where its best without the hole is
/// a weak 52 of its own. The opening is worth 0.6 of what the hole adds, which beats the weak shot. Planning for itself
/// (alone), the hole is no use to it, as a bigger note still hides B1 from it and a thick one B0: the opening adds
/// nothing, and it takes the weak shot.
#[test]
fn opens_for_the_next_shooter() {
    let mut balls = vec![
        ball(A, 0, [121.0, 181.0]),
        ball(A, 1, [121.0, 361.0]),
        ball(B, 0, [521.0, 181.0]),
        ball(B, 1, [521.0, 361.0]),
        ball(B, 2, [521.0, 31.0]),
    ];
    balls[2].hp = 30.0;
    let cover = [
        // where the shooter's line to B1 crosses its teammate's line to B0
        head(321.0, 271.0, 0.15),
        // on the shooter's line to B1, past the crossing
        head(421.0, 316.0, 0.5),
        // on the shooter's line to B0, too thick for one bite
        head(421.0, 181.0, 0.8),
    ];
    let w = world(balls, &cover);
    let plain = kit_of(Straight, Landing::Plain);
    let ctx = SpecialCtx::default();
    for seed in 0..8 {
        let paired = decide(&w, A, 0, &plain, &[], 0.4, &ctx, Some(1), &mut Generator::new(seed));
        assert_eq!(paired.choice, Choice::Open { blocked: 3, variant: 0 }, "seed {seed}");
        assert!(
            near(paired.value, 0.6 * (30.0 + 150.0 - 52.0)),
            "seed {seed}: {}",
            paired.value
        );
        let alone = decide(&w, A, 0, &plain, &[], 0.4, &ctx, None, &mut Generator::new(seed));
        assert_eq!(alone.choice, Choice::Shot { target: 4, variant: 0 }, "seed {seed}");
        assert!(near(alone.value, 52.0), "seed {seed}: {}", alone.value);
    }
}

/// R30: an opening is an option only where its hole adds to the next shooter's best. The teammate pops B0 (30 HP)
/// down its own clear line next turn, hole or no hole: 30 and 150 for the pop. Cover hides B0 and B1 from the shooter
/// (`dmg` 0.4), whose one clear shot is a weak 52 on B2. Its openings add nothing for the teammate, so they are no
/// option and draw no jitter, and the weak shot is taken. With B2 popped as well, the shooter's shots only bite cover:
/// still no opening is offered, so the shot whose draw is higher is taken, and never an opening on a coin flip.
#[test]
fn opening_that_adds_nothing_is_no_option() {
    let mut balls = vec![
        ball(A, 0, [121.0, 181.0]),
        ball(A, 1, [121.0, 361.0]),
        ball(B, 0, [521.0, 361.0]),
        ball(B, 1, [521.0, 181.0]),
        ball(B, 2, [521.0, 31.0]),
    ];
    balls[2].hp = 30.0;
    let cover = [
        // on the shooter's line to B0, too thick for one bite
        head(321.0, 271.0, 0.8),
        // on the shooter's line to B1
        head(421.0, 181.0, 0.15),
    ];
    let mut w = world(balls, &cover);
    let plain = kit_of(Straight, Landing::Plain);
    let ctx = SpecialCtx::default();
    // the teammate's best is the same with the hole at B1 as without it
    let brain = Brain {
        side: A,
        kit: &plain,
        avail: &[],
        dmg: 0.4,
        ctx: &ctx,
    };
    let at_b1 = fire(&w, 0, &plain.attack, 0.4, 0, [521.0, 181.0]);
    assert!(at_b1.hits.is_empty() && !at_b1.bites.is_empty());
    let mut opened = w.clone();
    apply(&mut opened, &at_b1, OPENING);
    let mut scratch = w.clone();
    assert_eq!(brain.look_ahead(&w, 1, &mut scratch), 30.0 + 150.0);
    assert_eq!(brain.look_ahead(&opened, 1, &mut scratch), 30.0 + 150.0);
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &plain, &[], 0.4, &ctx, Some(1), &mut rng);
        assert_eq!(d.choice, Choice::Shot { target: 4, variant: 0 }, "seed {seed}");
        assert!(near(d.value, 52.0), "seed {seed}: {}", d.value);
        // a draw for each shot and none for the openings
        assert!(drew(&mut rng, seed, 3), "seed {seed}");
    }

    w.balls[4].hp = 0.0;
    let shots = [
        Choice::Shot { target: 2, variant: 0 },
        Choice::Shot { target: 3, variant: 0 },
    ];
    let mut taken = [0; 2];
    for seed in 0..40 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &plain, &[], 0.4, &ctx, Some(1), &mut rng);
        let mut draws = Generator::new(seed);
        let draws = [draws.uniform(-6.0, 6.0), draws.uniform(-6.0, 6.0)];
        // the first of the higher draws
        let best = usize::from(draws[1] > draws[0]);
        assert_eq!((&d.choice, d.value), (&shots[best], draws[best]), "seed {seed}");
        assert!(drew(&mut rng, seed, 2), "seed {seed}");
        taken[best] += 1;
    }
    assert!(taken[0] > 0 && taken[1] > 0, "{taken:?}");
}

/// R30: an opening whose hole takes away from the next shooter's best is no option either. The teammate's pierce
/// down at B0 (115) runs on into a small note, which keeps it off the friend just behind B0. The shooter's opening at
/// B1, which that note hides, would open it, and the pierce would go on into the friend (86.25, so worth 28.75; B1's
/// dome takes the teammate's shot at it). A thick note in front of B0 hides it from the shooter, so the shooter's shots
/// only bite cover; neither opening adds anything, so only the two shots are weighed, each worth its draw.
#[test]
fn opening_that_takes_away_is_no_option() {
    let mut balls = vec![
        ball(A, 0, [100.0, 334.0]),
        ball(A, 1, [300.0, 100.0]),
        ball(A, 2, [300.0, 366.0]),
        ball(B, 0, [300.0, 300.0]),
        ball(B, 1, [500.0, 334.0]),
    ];
    balls[4].shield = true;
    let cover = [
        // in front of B0 on the shooter's line to it, too thick for one bite
        head(261.0, 307.0, 0.8),
        // between B0 and the friend, on the shooter's line to B1
        head(300.0, 334.0, 0.15),
    ];
    let w = world(balls, &cover);
    let pierce = kit_of(Straight, Landing::Pierce);
    let ctx = SpecialCtx::default();
    let brain = Brain {
        side: A,
        kit: &pierce,
        avail: &[],
        dmg: 1.0,
        ctx: &ctx,
    };
    let at_b1 = fire(&w, 0, &pierce.attack, 1.0, 0, [500.0, 334.0]);
    assert!(at_b1.hits.is_empty() && !at_b1.bites.is_empty());
    let mut opened = w.clone();
    apply(&mut opened, &at_b1, OPENING);
    let mut scratch = w.clone();
    assert_eq!(brain.look_ahead(&w, 1, &mut scratch), 115.0);
    assert_eq!(brain.look_ahead(&opened, 1, &mut scratch), 115.0 - 86.25);
    let shots = [
        Choice::Shot { target: 3, variant: 0 },
        Choice::Shot { target: 4, variant: 0 },
    ];
    let mut taken = [0; 2];
    for seed in 0..40 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &pierce, &[], 1.0, &ctx, Some(1), &mut rng);
        let mut draws = Generator::new(seed);
        let draws = [draws.uniform(-6.0, 6.0), draws.uniform(-6.0, 6.0)];
        // the first of the higher draws
        let best = usize::from(draws[1] > draws[0]);
        assert_eq!((&d.choice, d.value), (&shots[best], draws[best]), "seed {seed}");
        assert!(drew(&mut rng, seed, 2), "seed {seed}");
        taken[best] += 1;
    }
    assert!(taken[0] > 0 && taken[1] > 0, "{taken:?}");
}

/// R30: an opening must bite cover. A note hides the lone enemy ball (60 HP) from the shooter, but its bank shot flies
/// round the note, off the top or the bottom edge, and hits the ball for a weak 52 at `dmg` 0.4, biting nothing.
/// Landed, that hit would leave the ball 8 HP for the shooter to finish next turn, worth 1158 to it against 52 now;
/// but it opens no way, so it is no opening and draws no jitter: the shot is weighed as the shot it is.
#[test]
fn no_opening_without_a_bite() {
    let mut balls = vec![ball(A, 0, SHOOTER), ball(B, 0, [500.0, 321.0])];
    balls[1].hp = 60.0;
    // on the straight line between the two
    let w = world(balls, &[head(300.0, 321.0, 0.3)]);
    let bank = kit_of(Flight::Bank, Landing::Plain);
    // the premise: the note hides the ball, and both shapes of the bank shot hit it for 52 and bite nothing
    assert!(hidden(&w, 0, 1));
    for variant in 0..2 {
        let p = fire(&w, 0, &bank.attack, 0.4, variant, [500.0, 321.0]);
        assert_eq!(p.hits.len(), 1, "variant {variant}");
        assert!(p.hits[0].ball == 1 && near(p.hits[0].damage, 52.0), "variant {variant}");
        assert!(p.bites.is_empty(), "variant {variant}");
    }
    let ctx = SpecialCtx::default();
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &bank, &[], 0.4, &ctx, None, &mut rng);
        assert!(
            matches!(d.choice, Choice::Shot { target: 1, .. }),
            "seed {seed}: {:?}",
            d.choice
        );
        assert!(near(d.value, 52.0), "seed {seed}: {}", d.value);
        // a draw for each shape of the shot, none for an opening
        assert!(drew(&mut rng, seed, 2), "seed {seed}");
    }
}

/// R30 keeps FR2 out of the draws: an opening FR2 drops is still an option that draws its jitter, though it is never
/// taken. The shooter's blast at the hidden B0 lands on the small note in front of it and catches the friend beside
/// the note, so FR2 drops both the shot and the opening; but the blast's bite opens the note, through which the
/// shooter (planning for itself) would blast B0 clean next turn, 110. With nothing kept, the shooter falls back on the
/// shot, and two jitters are drawn: the shot's and the opening's.
#[test]
fn dropped_opening_still_draws() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [421.0, 380.0]),
        ball(B, 0, [521.0, 321.0]),
    ];
    let w = world(balls, &[head(421.0, 321.0, 0.15)]);
    let blast = kit_of(Straight, Landing::Area { r: 64.0 });
    // the premise: the note hides B0; the blast at it hits the friend alone and bites the note away, after which the
    // blast reaches B0 and misses the friend
    assert!(hidden(&w, 0, 2));
    let at_b0 = fire(&w, 0, &blast.attack, 1.0, 0, [521.0, 321.0]);
    assert!(at_b0.hits.iter().all(|h| h.ball == 1) && !at_b0.hits.is_empty());
    assert!(!at_b0.bites.is_empty());
    let mut opened = w.clone();
    apply(&mut opened, &at_b0, OPENING);
    let through = fire(&opened, 0, &blast.attack, 1.0, 0, [521.0, 321.0]);
    let hits: Vec<_> = through.hits.iter().map(|h| (h.ball, h.damage)).collect();
    assert_eq!(hits, [(2, 110.0)]);
    let ctx = SpecialCtx::default();
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &blast, &[], 1.0, &ctx, None, &mut rng);
        assert_eq!(d.choice, Choice::Shot { target: 2, variant: 0 }, "seed {seed}");
        assert!(drew(&mut rng, seed, 1 + 1), "seed {seed}");
    }
}

/// A special that does more than the normal attack is fired: Trumpet's DOUBLE TONGUE, two shots of 117 and 40 for a
/// special, over its valve combo's 149.5; with no special available, the valve combo.
#[test]
fn uses_special_when_better() {
    let w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [500.0, 321.0])], &[]);
    let trumpet = kit("TRUMPET").expect("Trumpet's kit");
    let ctx = SpecialCtx::default();
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, trumpet, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
        let want = Choice::Special {
            level: Level::Lv3,
            target: 1,
            variant: 0,
        };
        assert_eq!(d.choice, want, "seed {seed}");
        assert!(near(d.value, 2.0 * 0.9 * 130.0 + 40.0), "seed {seed}: {}", d.value);
        let d = decide(&w, A, 0, trumpet, &[], 1.0, &ctx, None, &mut Generator::new(seed));
        assert_eq!(d.choice, Choice::Shot { target: 1, variant: 0 }, "seed {seed}");
        assert!(near(d.value, 149.5), "seed {seed}: {}", d.value);
    }
}

/// Brains play from the seed: the same generator makes the same choice. The jitter, one draw per option in the
/// options' order, settles a tie: two balls placed alike are worth 130 each, and the one whose draw is higher is shot
/// (the first where they are as high); nothing more is drawn.
#[test]
fn same_rng_same_choice() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [500.0, 261.0]),
        ball(B, 1, [500.0, 381.0]),
    ];
    let w = world(balls, &[]);
    let plain = kit_of(Straight, Landing::Plain);
    let ctx = SpecialCtx::default();
    let mut shot = [false; 2];
    for seed in 0..40 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &plain, &[], 1.0, &ctx, None, &mut rng);
        assert_eq!(pick(&w, &plain, seed), d, "seed {seed}");
        // the options' draws: at B0, then at B1
        let mut draws = Generator::new(seed);
        let at_b0 = 130.0 + draws.uniform(-6.0, 6.0);
        let at_b1 = 130.0 + draws.uniform(-6.0, 6.0);
        let (target, value) = if at_b1 > at_b0 { (2, at_b1) } else { (1, at_b0) };
        assert_eq!(d.choice, Choice::Shot { target, variant: 0 }, "seed {seed}");
        assert_eq!(d.value, value, "seed {seed}");
        assert_eq!(rng.random(), draws.random(), "seed {seed}: one draw per option");
        shot[target - 1] = true;
    }
    assert_eq!(shot, [true, true]);
}

/// Tricks are not chosen while they have nothing to work on (design 5.6), and draw no jitter. Euphonium's IDENTITY
/// CRISIS copies nothing before the enemy has fired a special, so the options are only its bell mortar's four shapes;
/// with Trumpet's DOUBLE TONGUE to copy, it fires that back, down the mortar's four shapes. Against two enemy balls,
/// Turntables' REWIND gives nothing back to balls at their starting HP, whatever the enemy took last turn, so the
/// options are only its boomerang's two shapes at each; with the shooter 300 short, it gives that back (300 and 40 for
/// a special), once, aimed at the first enemy ball.
#[test]
fn no_trick_with_nothing_to_work_on() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 520.0]),
        ball(B, 0, [500.0, 321.0]),
    ];
    let mut w = world(balls, &[]);

    let euphonium = kit("EUPHONIUM").expect("Euphonium's kit");
    let mut ctx = SpecialCtx::default();
    let mut rng = Generator::new(3);
    let d = decide(&w, A, 0, euphonium, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
    assert!(matches!(d.choice, Choice::Shot { target: 2, .. }), "{:?}", d.choice);
    assert!(drew(&mut rng, 3, 4));
    // the copy flies the two shots down the bell mortar's curve: four shapes of it
    ctx.enemy_last = Some(&kit("TRUMPET").expect("Trumpet's kit").specials[1]);
    let mut rng = Generator::new(3);
    let d = decide(&w, A, 0, euphonium, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
    // its LV3, the one special it may fire
    assert!(matches!(d.choice, Choice::Special { target: 2, .. }), "{:?}", d.choice);
    assert!(drew(&mut rng, 3, 4 + 4));

    w.balls.push(ball(B, 1, [500.0, 100.0]));
    let turntables = kit("TURNTABLES").expect("Turntables' kit");
    let ctx = SpecialCtx {
        enemy_last: None,
        lost_last_enemy_turn: vec![(0, 300.0), (1, 80.0)],
    };
    let mut rng = Generator::new(3);
    let d = decide(&w, A, 0, turntables, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
    assert!(matches!(d.choice, Choice::Shot { .. }), "{:?}", d.choice);
    assert!(drew(&mut rng, 3, 2 * 2));
    w.balls[0].hp = 33.0;
    let mut rng = Generator::new(3);
    let d = decide(&w, A, 0, turntables, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
    let want = Choice::Special {
        level: Level::Lv3,
        target: 2,
        variant: 0,
    };
    assert_eq!(d.choice, want);
    assert!(near(d.value, 300.0 + 40.0), "{}", d.value);
    assert!(drew(&mut rng, 3, 2 * 2 + 1));
}

/// A swarm picks its own balls, the nearest the shooter first, wherever it is aimed, so it is one option a shape of its
/// flight, aimed at the first live enemy ball, however many enemy balls are left, and it draws one jitter a shape.
/// Soprano Sax's KICK THE HIVE (LV2) flies the fighter's own flight: one shape with a straight normal attack, four
/// with its own homing.
#[test]
fn swarm_fires_once_a_shape() {
    let balls = vec![
        ball(A, 0, SHOOTER),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [520.0, 150.0]),
        ball(B, 2, [540.0, 500.0]),
    ];
    let mut w = world(balls, &[]);
    let sax = kit("SOPRANO SAX").expect("Soprano Sax's kit");
    assert_eq!(sax.specials[0].form, Form::Swarm);
    let straight = Kit {
        attack: kit_of(Straight, Landing::Plain).attack,
        ..*sax
    };
    let ctx = SpecialCtx::default();
    for live in [3, 2, 1] {
        // the first live enemy ball: those before it have popped
        let first = 4 - live;
        for (k, shapes) in [(&straight, 1), (sax, 4)] {
            let brain = Brain {
                side: A,
                kit: k,
                avail: &[Level::Lv2],
                dmg: 1.0,
                ctx: &ctx,
            };
            let mut swarms = Vec::new();
            brain.options(&w, 0, |choice, _| {
                if matches!(choice, Choice::Special { .. }) {
                    swarms.push(choice);
                }
            });
            let level = Level::Lv2;
            let want: Vec<Choice> = (0..shapes)
                .map(|variant| Choice::Special {
                    level,
                    target: first,
                    variant,
                })
                .collect();
            assert_eq!(swarms, want, "{live} left, {shapes} shapes");
            // a draw for each shot, then one for each swarm
            let mut rng = Generator::new(5);
            decide(&w, A, 0, k, &[level], 1.0, &ctx, None, &mut rng);
            let shapes = usize::from(shapes);
            assert!(
                drew(&mut rng, 5, live * shapes + shapes),
                "{live} left, {shapes} shapes"
            );
        }
        w.balls[first].hp = 0.0;
    }
}

/// Every special of every kit is fired once a shape, aimed at the first live enemy ball, exactly where its plan is the
/// same wherever it is aimed: a wave, every ball, a swarm and a rewind (a copy as the special it copies); any other
/// once a shape at each live enemy ball. Here a copy has a swarm to copy, and a rewind 50 to give back.
#[test]
fn aim_free_specials_fire_once_a_shape() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [150.0, 520.0]),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [520.0, 150.0]),
        ball(B, 2, [540.0, 500.0]),
    ];
    balls[0].hp = 283.0;
    let w = world(balls, &[]);
    let ctx = SpecialCtx {
        enemy_last: Some(&kit("SOPRANO SAX").expect("Soprano Sax's kit").specials[0]),
        lost_last_enemy_turn: vec![(0, 50.0)],
    };
    let enemies = [2, 3, 4];
    for k in KITS.iter() {
        for sp in &k.specials {
            let fired = fired_as(sp, &ctx).expect("a copy has a swarm to copy");
            let shapes = flight_of(k, fired).map_or(1, flight::variants);
            let plan = |b: usize, variant| fire_special(&w, 0, k, sp, 1.0, variant, middle(&w, b), &ctx);
            let same = (0..shapes).all(|v| enemies.iter().all(|&b| plan(b, v) == plan(enemies[0], v)));
            let aim_free =
                matches!(fired.form, Form::Wave | Form::EveryBall | Form::Swarm) || fired.trick == Some(Trick::Rewind);
            assert_eq!(same, aim_free, "{}: {}", k.fighter, sp.name);
            let targets = if same { &enemies[..1] } else { &enemies[..] };
            let level = sp.level;
            let want: Vec<Choice> = (targets.iter())
                .flat_map(|&target| (0..shapes).map(move |variant| Choice::Special { level, target, variant }))
                .collect();
            let brain = Brain {
                side: A,
                kit: k,
                avail: &[level],
                dmg: 1.0,
                ctx: &ctx,
            };
            let mut got = Vec::new();
            brain.options(&w, 0, |choice, _| {
                if matches!(choice, Choice::Special { .. }) {
                    got.push(choice);
                }
            });
            assert_eq!(got, want, "{}: {}", k.fighter, sp.name);
        }
    }
}

/// When FR2 leaves no option, the brain falls back on its normal attack at the nearest live enemy ball in its first
/// shape, weighed as usual. A friend in front of the shooter takes every pierce first: the shot at B0 pierces on into
/// it (86.25 against the friend's 115, worth -28.75), the shot at the nearer B1 breaks its dome (0 against 115, worth
/// -115); Trumpet's two shots hit the friend twice. Every dropped option still draws its jitter: the fallback, the
/// second option, is worth -115 and the second draw, and four are drawn.
#[test]
fn fr2_falls_back_to_the_nearest_enemy() {
    let mut balls = vec![
        ball(A, 0, SHOOTER),
        ball(A, 1, [180.0, 321.0]),
        ball(B, 0, [500.0, 321.0]),
        ball(B, 1, [400.0, 400.0]),
    ];
    balls[3].shield = true;
    let w = world(balls, &[]);
    let pierce = kit_of(Straight, Landing::Pierce);
    let ctx = SpecialCtx::default();
    for seed in 0..8 {
        let mut rng = Generator::new(seed);
        let d = decide(&w, A, 0, &pierce, &[Level::Lv3], 1.0, &ctx, None, &mut rng);
        assert_eq!(d.choice, Choice::Shot { target: 3, variant: 0 }, "seed {seed}");
        let mut draws = Generator::new(seed);
        draws.uniform(-6.0, 6.0);
        assert_eq!(d.value, -115.0 + draws.uniform(-6.0, 6.0), "seed {seed}");
        assert!(drew(&mut rng, seed, 4), "seed {seed}");
    }
}

/// The highest value wins, the earlier option where two are level, of those FR2 keeps. With the jitter two options
/// are hardly ever level, so the rule is checked on its own.
#[test]
fn ties_go_to_the_earlier_option() {
    let option = |value: f64, kept: bool| Weighed {
        choice: Choice::Shot { target: 1, variant: 0 },
        plan: 0,
        value,
        enemy: value,
        kept,
    };
    let weighed = [option(5.0, true), option(7.0, false), option(5.0, true)];
    assert_eq!(best_of(&weighed), Some(0));
    let weighed = [option(5.0, true), option(6.0, true), option(6.0, true)];
    assert_eq!(best_of(&weighed), Some(1));
    assert_eq!(best_of(&[option(9.0, false)]), None);
}

/// A sticky shot is worth what it leaves on the ball too: Cornet's plunger mute deals 55 now and leaves 95, 150 in
/// all. On a ball with 100 HP the 95 counts only up to the 45 left after the 55.
#[test]
fn sticky_counts_its_pending() {
    let mut w = world(vec![ball(A, 0, SHOOTER), ball(B, 0, [500.0, 321.0])], &[]);
    let cornet = kit("CORNET").expect("Cornet's kit");
    assert_eq!(cornet.attack.landing, Landing::Sticky);
    for seed in 0..8 {
        let d = pick(&w, cornet, seed);
        assert_eq!(d.choice, Choice::Shot { target: 1, variant: 0 }, "seed {seed}");
        assert!(near(d.value, 55.0 + 95.0), "seed {seed}: {}", d.value);
    }
    w.balls[1].hp = 100.0;
    let d = pick(&w, cornet, 0);
    assert!(near(d.value, 55.0 + 45.0), "{}", d.value);
}
