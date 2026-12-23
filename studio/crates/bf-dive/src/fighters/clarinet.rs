//! Clarinet, the knight: It never comes straight at you: two squares ahead, one to the side, and it stands where you stood.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CLARINET",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Knight move",
            "Jumps like the knight in chess, two squares straight and one to the side, over anybody and any gap, but only onto an enemy. It takes that square, and the enemy is knocked onto the next one.",
        ),
        Move::new(
            "SQUEAK",
            "Squeaks like a mouse, and the squeak gets stuck in an enemy up to 5 squares away: a giant cat’s paw swats it. Until the Clarinet has played again, every hit makes that enemy squeak, and the paw is back.",
        ),
        Move::new(
            "PROMOTION",
            "Sets a little chess pawn beside an enemy up to 3 squares away; it stabs, then marches straight on, one square every turn. When it reaches the edge it becomes a queen and sweeps through a whole line.",
        ),
        Move::new(
            "RHAPSODY",
            "3 by 3 squares under an enemy anywhere grow into blue skyscrapers, the middle one the highest, the others lower like steps. Then it falls from roof to roof, onto a friend if one is near.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}
