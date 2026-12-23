use super::*;
use crate::fighters::has_new_moves;
use crate::fighters::testing::{on_stage, sq};
use crate::kit::KITS;
use crate::record::{Cause, How};

#[test]
fn everybody_has_its_moves() {
    // (the new ones are looked at in their fighters' own files)
    for kit in KITS.iter().filter(|k| !has_new_moves(k.key)) {
        for (act, slot) in acts(kit.key).iter().zip(Slot::ALL) {
            let guard = matches!(act, Act::Guard(_));
            assert_eq!(guard, kit.mv(slot).guard, "{} {slot:?}", kit.key);
        }
    }
}

#[test]
fn nobody_lands_on_somebody() {
    let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (3, 3))]);
    fight.put(0, fight.at(1), How::Dive);
    assert_eq!(fight.apart(0, 1), 1);
    fight.now.hitting = true;
    fight.hurt(1, 1000.0, Some(0), Cause::Hit);
    let there = sq(&fight, 1);
    fight.put(1, 0, How::Push);
    assert_eq!((sq(&fight, 1), fight.who(0)), (there, None));
}
