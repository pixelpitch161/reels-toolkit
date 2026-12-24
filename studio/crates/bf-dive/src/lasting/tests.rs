use super::*;
use crate::fighters::testing::{log, losses, on_stage, play_at, q, sq, turn, walks};
use crate::record::{Play, Way};

#[test]
fn the_floor_takes_along_what_stands_on_it() {
    let mut fight = on_stage(&[("FLUTE", (0, 3)), ("TUBA", (4, 3))]);
    let (here, there) = (q(&fight, 3, 3), q(&fight, 1, 0));
    play_at(&mut fight, 0, Slot::Lv2, Aim::Square(here));
    assert_eq!(losses(&fight, 1).len(), 1);
    // The basket goes over to the other end of the stage, and the Tuba can walk as it likes.
    fight.carry(&[(here, there), (there, here)], Way::flies(1.0, 1.0));
    assert!(fight.stood.shut.has(there) && !fight.stood.shut.has(here));
    walks(&mut fight, 1, &[(3, 3)]);
    assert_eq!((losses(&fight, 1).len(), sq(&fight, 1)), (1, (3, 3)));
    let told = log(&fight)
        .iter()
        .any(|e| matches!(&e.what, What::Does { name, sq, .. } if name == CARRIED && sq.len() == 4));
    assert!(told, "the picture knows it too");
    // Somebody rides along with its square, and comes to stand next to the basket.
    let next_to = q(&fight, 2, 1);
    fight.carry(&[(here, next_to), (next_to, here)], Way::slides(1.0));
    assert_eq!(
        (losses(&fight, 1).len(), sq(&fight, 1), fight.who(here)),
        (2, (2, 1), None)
    );
}

#[test]
fn the_number_of_the_last_hit_is_there_to_be_read() {
    let mut fight = on_stage(&[("EUPHONIUM", (0, 3)), ("TUBA", (4, 3))]);
    assert_eq!(fight.now.number, None);
    let play = turn(&mut fight, 0, &[(1, 3)], Some((Slot::Ability, Aim::Foe(1))));
    let number = fight.now.number.expect("a number");
    assert_eq!((play, number.d), (Play::Move(Slot::Ability), losses(&fight, 1)[0].1));
    assert_eq!(fight.hit_for(1, 0, f64::from(number.d)), number.d);
    let last = fight.last.as_ref().expect("a turn before this one");
    assert_eq!(
        (last.who, last.before.at[0], last.before.hp[1]),
        (0, q(&fight, 0, 3) as u8, 1000)
    );
}

#[test]
fn what_somebody_leaves_behind_stops_nobody_elses_move() {
    let who = [
        ("PICCOLO", (0, 3)),
        ("FLUTE", (0, 6)),
        ("VIOLIN", (3, 3)),
        ("HARP", (6, 3)),
    ];
    let mut fight = on_stage(&who);
    // The Piccolo has the Violin's blade over it, and shoots the Violin from the top of the LED wall: that is out, the
    // blade falls, and the Piccolo is up there all the same.
    play_at(&mut fight, 2, Slot::Low, Aim::Foe(0));
    fight.of_mut(2).hp = 10;
    play_at(&mut fight, 0, Slot::Lv3, Aim::Foe(2));
    let its = fight.stays_of(0).count();
    assert_eq!((fight.alive(2), fight.of(0).away, its), (false, true, 1));
}
