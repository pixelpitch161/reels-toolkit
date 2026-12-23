//! What the tests of the engine's modules set a match up with: a ball, a world of balls and cover, a printed note head.

use crate::Side;
use crate::page::{CoverGrid, CoverPiece, Owner, PieceKind};
use crate::world::{BallState, World};

/// Where most worlds here have side A's shooter. It is on the cell row y 321, so a level shot to the right puts its points
/// on cells' middles: x 143 (its rim), 145, 147 and on. A ball on that row whose middle has an even x is touched 21 short
/// of its middle: at 379 for a ball at 400.
pub(crate) const SHOOTER: [f64; 2] = [121.0, 321.0];

/// Who bites: side A in turn 7.
pub(crate) const OWNER: Owner = Owner {
    side: Side::A,
    turn: 7,
    on_purpose: false,
};

/// A ball of `side` with 333 HP at `at`, nothing on it.
pub(crate) fn ball(side: Side, idx: u8, [x, y]: [f64; 2]) -> BallState {
    BallState {
        side,
        idx,
        x,
        y,
        hp: 333.0,
        hp0: 333.0,
        shells: 0,
        shield: false,
        frozen: false,
        weakened: false,
        pending: Vec::new(),
    }
}

/// A world of `balls` on a page with `cover`.
pub(crate) fn world(balls: Vec<BallState>, cover: &[CoverPiece]) -> World {
    World {
        balls,
        cover: CoverGrid::from_pieces(cover),
    }
}

/// Side A's shooter at [`SHOOTER`] and enemy balls at `enemies`, on a page with `cover`.
pub(crate) fn duel(enemies: &[[f64; 2]], cover: &[CoverPiece]) -> World {
    let mut balls = vec![ball(Side::A, 0, SHOOTER)];
    balls.extend((0..).zip(enemies).map(|(idx, &at)| ball(Side::B, idx, at)));
    world(balls, cover)
}

/// A note head of size `s` on (`x`, `y`), unturned.
pub(crate) fn head(x: f64, y: f64, s: f64) -> CoverPiece {
    CoverPiece {
        kind: PieceKind::NoteHead,
        x,
        y,
        s,
        rot: 0.0,
    }
}
