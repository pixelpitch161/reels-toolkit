//! The CIMBASSO's picture and sound copy the engine's numbers (`bf_content::fighters::cimbasso::nums`; that crate does
//! not see the engine): here they are held to it.

use bf_content::fighters::cimbasso::nums;
use bf_sim::brain::cimbasso::{self as brain, doors, glass, house};

#[test]
fn the_picture_and_the_engine_agree() {
    let ours: Vec<[f64; 2]> = nums::KINDS.iter().map(|k| [k.half, k.tall]).collect();
    let its: Vec<[f64; 2]> = brain::KINDS.iter().map(|k| [k.half, k.tall]).collect();
    assert_eq!(ours, its, "the houses");
    for (what, ours, its) in [
        ("HOLE_W", nums::HOLE_W, brain::HOLE_W),
        ("HOLE_H", nums::HOLE_H, brain::HOLE_H),
        ("REACH", nums::REACH, brain::REACH),
        ("BLOW", nums::BLOW, brain::BLOW),
        ("SLAM", nums::SLAM, brain::SLAM),
        ("CLAP", nums::CLAP, brain::CLAP),
        ("HANG", nums::HANG, brain::HANG),
        ("TOOT", nums::TOOT, brain::TOOT),
        ("WRONG", nums::WRONG, brain::WRONG),
        ("glass STAND", nums::glass::STAND, glass::STAND),
        ("glass DASH", nums::glass::DASH, glass::DASH),
        ("glass ROPE", nums::glass::ROPE, glass::ROPE),
        ("glass AGAIN", nums::glass::AGAIN, glass::AGAIN),
        ("glass ASIDE", nums::glass::ASIDE, glass::ASIDE),
        ("glass TWANG", nums::glass::TWANG, glass::TWANG),
        ("glass CRASH2", nums::glass::CRASH2, glass::CRASH2),
        ("glass TINK", nums::glass::TINK, glass::TINK),
        ("glass END", nums::glass::END, glass::END),
        ("glass PANE", nums::glass::PANE, glass::PANE),
        ("glass PANE2", nums::glass::PANE2, glass::PANE2),
        ("doors TALL", nums::doors::TALL, doors::TALL),
        ("doors HALF", nums::doors::HALF, doors::HALF),
        ("theatre BLOW", nums::theatre::BLOW, house::BLOW),
        ("theatre SLAM", nums::theatre::SLAM, house::SLAM),
        ("theatre TINK", nums::theatre::TINK, house::TINK),
    ] {
        assert_eq!(ours, its, "{what}");
    }
    assert_eq!(nums::doors::DOORS, doors::DOORS, "the doors");
    assert_eq!(nums::doors::LAST, doors::LAST, "the door that falls on the enemy");
    assert_eq!(nums::theatre::SPOT, house::SPOT, "the theatre's window");
}
