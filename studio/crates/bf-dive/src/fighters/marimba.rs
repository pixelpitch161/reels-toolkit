//! Marimba, the piñata party: A children's party out of control: blindfold, sweets, a grandmother, and it is quite sure that you are the piñata.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "MARIMBA",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "No peeking",
            "Blindfolded, it whacks a fighter up to 2 squares away with its party stick. Sweets fall out onto the squares beside it: a part of its health. Whoever walks over one, friend or foe, gets that health.",
        ),
        Move::new(
            "YOUR TURN",
            "Ties its blindfold on an enemy up to 3 squares away and spins it round. On its next turn that enemy sees nothing: it can only find, and hit, somebody right next to it.",
        ),
        Move::new(
            "GRANDMA'S TURN",
            "A tiny grandmother takes an enemy by the ear, wherever it stands, and marches it into the nearest corner, one smack with her slipper on every beat. In the corner it gets the big one.",
        ),
        Move::new(
            "CONGA LINE",
            "All enemies have to join a conga line behind the Marimba and hop after it for three squares, wherever it leads. On the big beat everybody in the line kicks out backwards and hits the one behind.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}
