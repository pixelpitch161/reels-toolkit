//! One family of letters for the whole show: a block letter with thick stems and cut corners, at any height, always in hard
//! pixels. [`slab`] makes the big finished letters of the card, the count, the ribbons; [`mask`] the lamps of the boards and
//! the names on the scoreboard.

use std::sync::OnceLock;

use super::super::entrance::px::{Px, bayer, clamp01, f3, lerp, mixc, mul, put, sprite, u3};
use crate::img::Img;
use crate::ui::NameFace;

/// The height the letters are drawn in, in their own units.
const UNITS: f64 = 14.0;
/// The room between two letters, in the same units.
pub(super) const GAP: f64 = 1.7;
/// A piece of a letter that is put on, or cut out of what is there.
const ON: bool = true;
const CUT: bool = false;

type Piece = (bool, &'static [(f64, f64)]);

/// How wide each letter is, and its pieces in the order they are put on and cut out.
#[rustfmt::skip]
const GLYPHS: &[(char, f64, &[Piece])] = &[
    (' ', 4.6, &[
    ]),
    ('!', 4.0, &[
        (ON, &[(0.0, 0.0), (4.0, 0.0), (3.5, 9.4), (0.5, 9.4)]),
        (ON, &[(0.2, 11.0), (3.8, 11.0), (3.8, 14.0), (0.2, 14.0)]),
    ]),
    ('"', 6.0, &[
        (ON, &[(0.0, 0.0), (2.4, 0.0), (2.4, 4.6), (0.0, 4.6)]),
        (ON, &[(3.6, 0.0), (6.0, 0.0), (6.0, 4.6), (3.6, 4.6)]),
    ]),
    ('#', 10.0, &[
        (ON, &[(2.0, 1.0), (4.4, 1.0), (4.4, 13.0), (2.0, 13.0)]),
        (ON, &[(5.8, 1.0), (8.2, 1.0), (8.2, 13.0), (5.8, 13.0)]),
        (ON, &[(0.0, 3.6), (10.2, 3.6), (10.2, 5.8), (0.0, 5.8)]),
        (ON, &[(0.0, 8.2), (10.2, 8.2), (10.2, 10.4), (0.0, 10.4)]),
    ]),
    ('%', 11.0, &[
        (ON, &[(7.6, 0.0), (10.0, 0.0), (3.4, 14.0), (1.0, 14.0)]),
        (ON, &[(0.0, 0.6), (4.0, 0.6), (4.0, 5.0), (0.0, 5.0)]),
        (ON, &[(7.0, 9.0), (11.0, 9.0), (11.0, 13.4), (7.0, 13.4)]),
    ]),
    ('&', 10.6, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 4.5), (5.6, 5.4), (4.4, 5.4), (3.5, 4.5), (3.5, 3.8)]),
        (CUT, &[(4.4, 8.0), (5.6, 8.0), (6.5, 8.9), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 8.9)]),
        (CUT, &[(6.6, 5.2), (10.8, 5.2), (10.8, 8.0), (6.6, 8.0)]),
        (ON, &[(6.0, 7.0), (8.4, 7.0), (11.0, 14.0), (7.4, 14.0)]),
    ]),
    ('\'', 3.2, &[
        (ON, &[(0.0, 0.0), (3.2, 0.0), (2.6, 4.6), (0.6, 4.6)]),
    ]),
    ('(', 5.0, &[
        (ON, &[(3.0, 0.0), (5.0, 0.0), (3.6, 3.0), (3.6, 11.0), (5.0, 14.0), (3.0, 14.0), (0.0, 11.0), (0.0, 3.0)]),
    ]),
    (')', 5.0, &[
        (ON, &[(2.0, 0.0), (0.0, 0.0), (1.4, 3.0), (1.4, 11.0), (0.0, 14.0), (2.0, 14.0), (5.0, 11.0), (5.0, 3.0)]),
    ]),
    ('*', 9.0, &[
        (ON, &[(4.5, 1.0), (5.9, 5.0), (9.0, 5.4), (6.6, 8.0), (7.4, 12.0), (4.5, 10.0), (1.6, 12.0), (2.4, 8.0), (0.0, 5.4), (3.1, 5.0)]),
    ]),
    ('+', 8.0, &[
        (ON, &[(2.6, 3.0), (5.4, 3.0), (5.4, 11.0), (2.6, 11.0)]),
        (ON, &[(0.0, 5.6), (8.0, 5.6), (8.0, 8.4), (0.0, 8.4)]),
    ]),
    (',', 3.4, &[
        (ON, &[(0.0, 10.8), (3.4, 10.8), (3.4, 13.6), (1.6, 16.0), (0.2, 16.0), (1.0, 14.0), (0.0, 14.0)]),
    ]),
    ('-', 6.0, &[
        (ON, &[(0.0, 5.7), (6.0, 5.7), (6.0, 8.5), (0.0, 8.5)]),
    ]),
    ('.', 3.4, &[
        (ON, &[(0.0, 10.8), (3.4, 10.8), (3.4, 14.0), (0.0, 14.0)]),
    ]),
    ('/', 8.0, &[
        (ON, &[(5.0, 0.0), (8.0, 0.0), (3.0, 14.0), (0.0, 14.0)]),
    ]),
    ('0', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
    ]),
    ('1', 6.4, &[
        (ON, &[(2.6, 0.0), (6.4, 0.0), (6.4, 14.0), (2.7, 14.0), (2.7, 4.6), (0.0, 5.4), (0.0, 2.2)]),
    ]),
    ('2', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 14.0), (10.0, 14.0), (0.0, 14.0), (0.0, 14.0), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 5.5), (6.5, 5.5), (3.5, 5.5), (3.5, 5.5), (3.5, 3.8)]),
        (CUT, &[(-0.2, 4.7), (3.5, 4.7), (3.5, 5.6), (-0.2, 5.6)]),
        (CUT, &[(-0.2, 5.5), (6.5, 5.5), (1.6, 9.2), (-0.2, 10.2)]),
        (CUT, &[(10.2, 6.2), (10.2, 11.1), (4.6, 11.1), (8.6, 7.9)]),
    ]),
    ('3', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(3.4, 2.9), (6.5, 2.9), (6.5, 5.6), (3.4, 5.6)]),
        (CUT, &[(3.4, 8.4), (6.5, 8.4), (6.5, 11.1), (3.4, 11.1)]),
        (CUT, &[(-0.2, 4.6), (3.6, 4.6), (3.6, 9.4), (-0.2, 9.4)]),
        (CUT, &[(10.2, 5.8), (8.8, 7.0), (10.2, 8.2)]),
    ]),
    ('4', 10.4, &[
        (ON, &[(5.6, 0.0), (9.0, 0.0), (9.0, 14.0), (5.5, 14.0), (5.5, 11.2), (0.0, 11.2), (0.0, 8.2)]),
        (ON, &[(5.0, 8.3), (10.4, 8.3), (10.4, 11.2), (5.0, 11.2)]),
        (CUT, &[(5.5, 4.8), (5.5, 8.3), (3.1, 8.3)]),
    ]),
    ('5', 10.0, &[
        (ON, &[(0.0, 0.0), (10.0, 0.0), (10.0, 0.0), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 0.0)]),
        (CUT, &[(3.5, 2.9), (10.2, 2.9), (10.2, 5.2), (3.5, 5.2)]),
        (CUT, &[(10.2, 5.1), (8.0, 5.1), (10.2, 7.3)]),
        (CUT, &[(3.5, 8.0), (5.6, 8.0), (6.5, 8.9), (6.5, 10.2), (5.6, 11.1), (3.5, 11.1), (3.5, 11.1), (3.5, 8.0)]),
        (CUT, &[(-0.2, 8.0), (3.5, 8.0), (3.5, 9.5), (-0.2, 9.5)]),
    ]),
    ('6', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
        (ON, &[(3.4, 5.4), (6.6, 5.4), (6.6, 8.0), (3.4, 8.0)]),
        (CUT, &[(6.5, 4.4), (10.2, 4.4), (10.2, 5.4), (6.5, 5.4)]),
        (CUT, &[(10.2, 5.3), (8.0, 5.3), (10.2, 7.4)]),
    ]),
    ('7', 9.8, &[
        (ON, &[(0.0, 0.0), (9.8, 0.0), (9.8, 3.4), (6.2, 14.0), (2.4, 14.0), (6.0, 2.9), (0.0, 2.9)]),
    ]),
    ('8', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.2, 2.9), (5.8, 2.9), (6.5, 3.6), (6.5, 4.9), (5.8, 5.6), (4.2, 5.6), (3.5, 4.9), (3.5, 3.6)]),
        (CUT, &[(4.2, 8.4), (5.8, 8.4), (6.5, 9.1), (6.5, 10.4), (5.8, 11.1), (4.2, 11.1), (3.5, 10.4), (3.5, 9.1)]),
        (CUT, &[(10.2, 5.8), (8.9, 7.0), (10.2, 8.2)]),
        (CUT, &[(-0.2, 5.8), (1.1, 7.0), (-0.2, 8.2)]),
    ]),
    ('9', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
        (ON, &[(3.4, 6.0), (6.6, 6.0), (6.6, 8.6), (3.4, 8.6)]),
        (CUT, &[(-0.2, 8.6), (3.5, 8.6), (3.5, 9.6), (-0.2, 9.6)]),
        (CUT, &[(-0.2, 8.7), (2.0, 8.7), (-0.2, 6.6)]),
    ]),
    (':', 3.4, &[
        (ON, &[(0.0, 3.0), (3.4, 3.0), (3.4, 6.0), (0.0, 6.0)]),
        (ON, &[(0.0, 9.0), (3.4, 9.0), (3.4, 12.0), (0.0, 12.0)]),
    ]),
    ('<', 7.0, &[
        (ON, &[(4.4, 2.0), (7.0, 2.0), (3.4, 7.0), (7.0, 12.0), (4.4, 12.0), (0.0, 7.0)]),
    ]),
    ('=', 8.0, &[
        (ON, &[(0.0, 3.6), (8.0, 3.6), (8.0, 6.2), (0.0, 6.2)]),
        (ON, &[(0.0, 8.0), (8.0, 8.0), (8.0, 10.6), (0.0, 10.6)]),
    ]),
    ('>', 7.0, &[
        (ON, &[(2.6, 2.0), (0.0, 2.0), (3.6, 7.0), (0.0, 12.0), (2.6, 12.0), (7.0, 7.0)]),
    ]),
    ('?', 9.6, &[
        (ON, &[(2.5, 0.0), (7.1, 0.0), (9.6, 2.5), (9.6, 6.5), (7.1, 9.0), (0.0, 9.0), (0.0, 9.0), (0.0, 2.5)]),
        (CUT, &[(4.1, 2.9), (5.2, 2.9), (6.1, 3.8), (6.1, 5.6), (6.1, 5.6), (3.2, 5.6), (3.2, 5.6), (3.2, 3.8)]),
        (CUT, &[(-0.2, 4.7), (3.2, 4.7), (3.2, 9.2), (-0.2, 9.2)]),
        (CUT, &[(6.6, 8.0), (9.8, 8.0), (9.8, 9.2), (6.6, 9.2)]),
        (CUT, &[(9.8, 6.4), (6.6, 9.2), (9.8, 9.2)]),
        (ON, &[(3.1, 6.2), (6.6, 6.2), (6.6, 9.8), (3.1, 9.8)]),
        (ON, &[(3.0, 11.0), (6.7, 11.0), (6.7, 14.0), (3.0, 14.0)]),
    ]),
    ('@', 12.0, &[
        (ON, &[(3.0, 0.0), (9.0, 0.0), (12.0, 3.0), (12.0, 11.0), (9.0, 14.0), (3.0, 14.0), (0.0, 11.0), (0.0, 3.0)]),
        (CUT, &[(3.6, 2.2), (8.4, 2.2), (9.8, 3.6), (9.8, 10.4), (8.4, 11.8), (3.6, 11.8), (2.2, 10.4), (2.2, 3.6)]),
        (ON, &[(4.2, 4.4), (9.8, 4.4), (9.8, 9.6), (4.2, 9.6)]),
        (CUT, &[(6.2, 6.2), (7.8, 6.2), (7.8, 7.8), (6.2, 7.8)]),
        (CUT, &[(9.2, 9.6), (12.2, 9.6), (12.2, 12.0), (9.2, 12.0)]),
    ]),
    ('A', 10.0, &[
        (ON, &[(2.8, 0.0), (7.2, 0.0), (10.0, 2.8), (10.0, 14.0), (10.0, 14.0), (0.0, 14.0), (0.0, 14.0), (0.0, 2.8)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 6.7), (6.5, 6.7), (3.5, 6.7), (3.5, 6.7), (3.5, 3.8)]),
        (CUT, &[(3.5, 9.5), (6.5, 9.5), (6.5, 14.2), (3.5, 14.2)]),
    ]),
    ('B', 10.0, &[
        (ON, &[(0.0, 0.0), (7.7, 0.0), (10.0, 2.3), (10.0, 11.7), (7.7, 14.0), (0.0, 14.0), (0.0, 14.0), (0.0, 0.0)]),
        (CUT, &[(3.5, 2.9), (5.8, 2.9), (6.5, 3.6), (6.5, 4.9), (5.8, 5.6), (3.5, 5.6), (3.5, 5.6), (3.5, 2.9)]),
        (CUT, &[(3.5, 8.4), (5.8, 8.4), (6.5, 9.1), (6.5, 10.4), (5.8, 11.1), (3.5, 11.1), (3.5, 11.1), (3.5, 8.4)]),
        (CUT, &[(10.2, 5.6), (8.7, 7.0), (10.2, 8.4)]),
    ]),
    ('C', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
        (CUT, &[(6.5, 5.3), (10.2, 5.3), (10.2, 8.7), (6.5, 8.7)]),
    ]),
    ('D', 10.0, &[
        (ON, &[(0.0, 0.0), (7.1, 0.0), (10.0, 2.9), (10.0, 11.1), (7.1, 14.0), (0.0, 14.0), (0.0, 14.0), (0.0, 0.0)]),
        (CUT, &[(3.5, 2.9), (5.4, 2.9), (6.5, 4.0), (6.5, 10.0), (5.4, 11.1), (3.5, 11.1), (3.5, 11.1), (3.5, 2.9)]),
    ]),
    ('E', 9.0, &[
        (ON, &[(0.0, 0.0), (9.0, 0.0), (9.0, 14.0), (0.0, 14.0)]),
        (CUT, &[(3.5, 2.9), (9.2, 2.9), (9.2, 5.6), (3.5, 5.6)]),
        (CUT, &[(3.5, 8.4), (9.2, 8.4), (9.2, 11.1), (3.5, 11.1)]),
        (CUT, &[(8.0, 5.0), (9.2, 5.0), (9.2, 9.0), (8.0, 9.0)]),
    ]),
    ('F', 9.0, &[
        (ON, &[(0.0, 0.0), (9.0, 0.0), (9.0, 14.0), (0.0, 14.0)]),
        (CUT, &[(3.5, 2.9), (9.2, 2.9), (9.2, 5.8), (3.5, 5.8)]),
        (CUT, &[(3.5, 8.6), (9.2, 8.6), (9.2, 14.2), (3.5, 14.2)]),
        (CUT, &[(8.0, 5.0), (9.2, 5.0), (9.2, 9.0), (8.0, 9.0)]),
    ]),
    ('G', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
        (CUT, &[(6.5, 5.1), (10.2, 5.1), (10.2, 6.9), (6.5, 6.9)]),
        (ON, &[(5.3, 6.9), (10.0, 6.9), (10.0, 9.4), (5.3, 9.4)]),
    ]),
    ('H', 10.0, &[
        (ON, &[(0.0, 0.0), (10.0, 0.0), (10.0, 14.0), (0.0, 14.0)]),
        (CUT, &[(3.5, -0.2), (6.5, -0.2), (6.5, 5.6), (3.5, 5.6)]),
        (CUT, &[(3.5, 8.4), (6.5, 8.4), (6.5, 14.2), (3.5, 14.2)]),
    ]),
    ('I', 3.6, &[
        (ON, &[(0.0, 0.0), (3.6, 0.0), (3.6, 14.0), (0.0, 14.0)]),
    ]),
    ('J', 9.5, &[
        (ON, &[(0.0, 0.0), (9.5, 0.0), (9.5, 0.0), (9.5, 11.5), (7.0, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 0.0)]),
        (CUT, &[(-0.2, -0.2), (6.0, -0.2), (6.0, 8.8), (-0.2, 8.8)]),
        (CUT, &[(3.5, 8.6), (6.0, 8.6), (6.0, 8.6), (6.0, 10.3), (5.2, 11.1), (4.3, 11.1), (3.5, 10.3), (3.5, 8.6)]),
    ]),
    ('K', 10.4, &[
        (ON, &[(0.0, 0.0), (3.5, 0.0), (3.5, 14.0), (0.0, 14.0)]),
        (ON, &[(3.3, 5.4), (6.5, 0.0), (10.4, 0.0), (6.3, 7.0), (10.6, 14.0), (6.7, 14.0), (3.3, 8.7)]),
    ]),
    ('L', 8.8, &[
        (ON, &[(0.0, 0.0), (3.5, 0.0), (3.5, 14.0), (0.0, 14.0)]),
        (ON, &[(0.0, 11.1), (8.8, 11.1), (8.8, 14.0), (0.0, 14.0)]),
    ]),
    ('M', 13.4, &[
        (ON, &[(0.0, 0.0), (3.9, 0.0), (6.7, 5.4), (9.5, 0.0), (13.4, 0.0), (13.4, 14.0), (10.0, 14.0), (10.0, 6.4), (6.7, 11.6), (3.4, 6.4), (3.4, 14.0), (0.0, 14.0)]),
    ]),
    ('N', 10.6, &[
        (ON, &[(0.0, 0.0), (3.7, 0.0), (7.2, 7.0), (7.2, 0.0), (10.6, 0.0), (10.6, 14.0), (6.9, 14.0), (3.4, 7.0), (3.4, 14.0), (0.0, 14.0)]),
    ]),
    ('O', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
    ]),
    ('P', 10.0, &[
        (ON, &[(0.0, 0.0), (3.5, 0.0), (3.5, 14.0), (0.0, 14.0)]),
        (ON, &[(0.0, 0.0), (7.6, 0.0), (10.0, 2.4), (10.0, 6.6), (7.6, 9.0), (0.0, 9.0), (0.0, 9.0), (0.0, 0.0)]),
        (CUT, &[(3.5, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 5.3), (5.6, 6.2), (3.5, 6.2), (3.5, 6.2), (3.5, 2.9)]),
    ]),
    ('Q', 10.4, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2), (3.5, 3.8)]),
        (ON, &[(5.2, 8.8), (7.6, 8.8), (11.0, 14.9), (8.0, 14.9)]),
    ]),
    ('R', 10.2, &[
        (ON, &[(0.0, 0.0), (3.5, 0.0), (3.5, 14.0), (0.0, 14.0)]),
        (ON, &[(0.0, 0.0), (7.6, 0.0), (10.0, 2.4), (10.0, 6.6), (7.6, 9.0), (0.0, 9.0), (0.0, 9.0), (0.0, 0.0)]),
        (CUT, &[(3.5, 2.9), (5.6, 2.9), (6.5, 3.8), (6.5, 5.3), (5.6, 6.2), (3.5, 6.2), (3.5, 6.2), (3.5, 2.9)]),
        (ON, &[(4.0, 8.4), (7.7, 8.4), (10.4, 14.0), (6.7, 14.0)]),
    ]),
    ('S', 10.0, &[
        (ON, &[(2.5, 0.0), (7.5, 0.0), (10.0, 2.5), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 2.5)]),
        (CUT, &[(4.4, 2.9), (6.5, 2.9), (6.5, 2.9), (6.5, 5.55), (6.5, 5.55), (3.5, 5.55), (3.5, 5.55), (3.5, 3.8)]),
        (CUT, &[(6.5, 4.5), (10.2, 4.5), (10.2, 5.55), (6.5, 5.55)]),
        (CUT, &[(3.5, 8.45), (6.5, 8.45), (6.5, 8.45), (6.5, 10.2), (5.6, 11.1), (3.5, 11.1), (3.5, 11.1), (3.5, 8.45)]),
        (CUT, &[(-0.2, 8.45), (3.5, 8.45), (3.5, 9.5), (-0.2, 9.5)]),
        (CUT, &[(10.2, 5.5), (10.0, 5.5), (8.6, 5.5), (10.2, 7.2)]),
        (CUT, &[(-0.2, 8.5), (1.4, 8.5), (-0.2, 6.8)]),
    ]),
    ('T', 10.0, &[
        (ON, &[(0.0, 0.0), (10.0, 0.0), (10.0, 2.9), (0.0, 2.9)]),
        (ON, &[(3.2, 0.0), (6.8, 0.0), (6.8, 14.0), (3.2, 14.0)]),
    ]),
    ('U', 10.0, &[
        (ON, &[(0.0, 0.0), (10.0, 0.0), (10.0, 0.0), (10.0, 11.5), (7.5, 14.0), (2.5, 14.0), (0.0, 11.5), (0.0, 0.0)]),
        (CUT, &[(3.5, -0.2), (6.5, -0.2), (6.5, 10.2), (5.6, 11.1), (4.4, 11.1), (3.5, 10.2)]),
    ]),
    ('V', 10.6, &[
        (ON, &[(0.0, 0.0), (3.7, 0.0), (5.3, 8.6), (6.9, 0.0), (10.6, 0.0), (7.3, 14.0), (3.3, 14.0)]),
    ]),
    ('W', 14.4, &[
        (ON, &[(0.0, 0.0), (3.6, 0.0), (4.6, 8.0), (5.8, 2.6), (8.6, 2.6), (9.8, 8.0), (10.8, 0.0), (14.4, 0.0), (11.9, 14.0), (8.4, 14.0), (7.2, 8.4), (6.0, 14.0), (2.5, 14.0)]),
    ]),
    ('X', 10.6, &[
        (ON, &[(0.0, 0.0), (3.9, 0.0), (5.3, 3.5), (6.7, 0.0), (10.6, 0.0), (7.5, 7.0), (10.6, 14.0), (6.7, 14.0), (5.3, 10.5), (3.9, 14.0), (0.0, 14.0), (3.1, 7.0)]),
    ]),
    ('Y', 10.6, &[
        (ON, &[(0.0, 0.0), (3.8, 0.0), (5.3, 4.2), (6.8, 0.0), (10.6, 0.0), (7.1, 8.4), (7.1, 14.0), (3.5, 14.0), (3.5, 8.4)]),
    ]),
    ('Z', 9.6, &[
        (ON, &[(0.0, 0.0), (9.6, 0.0), (9.6, 3.4), (4.3, 11.1), (9.6, 11.1), (9.6, 14.0), (0.0, 14.0), (0.0, 10.6), (5.3, 2.9), (0.0, 2.9)]),
    ]),
    ('_', 8.0, &[
        (ON, &[(0.0, 12.0), (8.0, 12.0), (8.0, 14.0), (0.0, 14.0)]),
    ]),
    ('\u{b0}', 5.0, &[
        (ON, &[(1.2, 0.0), (3.8, 0.0), (5.0, 1.2), (5.0, 3.8), (3.8, 5.0), (1.2, 5.0), (0.0, 3.8), (0.0, 1.2)]),
        (CUT, &[(1.8, 1.8), (3.2, 1.8), (3.2, 3.2), (1.8, 3.2)]),
    ]),
    ('\u{d7}', 8.0, &[
        (ON, &[(0.0, 3.6), (1.8, 2.4), (4.0, 5.2), (6.2, 2.4), (8.0, 3.6), (5.6, 7.0), (8.0, 10.4), (6.2, 11.6), (4.0, 8.8), (1.8, 11.6), (0.0, 10.4), (2.4, 7.0)]),
    ]),
    ('\u{f7}', 8.0, &[
        (ON, &[(2.6, 2.0), (5.4, 2.0), (5.4, 4.4), (2.6, 4.4)]),
        (ON, &[(0.0, 5.8), (8.0, 5.8), (8.0, 8.2), (0.0, 8.2)]),
        (ON, &[(2.6, 9.6), (5.4, 9.6), (5.4, 12.0), (2.6, 12.0)]),
    ]),
];

fn glyph(ch: char) -> Option<&'static (char, f64, &'static [Piece])> {
    let ch = ch.to_ascii_uppercase();
    GLYPHS.iter().find(|g| g.0 == ch)
}

/// How a word is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Set {
    /// The letters' height in pixels.
    pub h: i32,
    /// How much wider or narrower they are.
    pub sx: f64,
    /// How far the top leans to the right for each pixel of height.
    pub lean: f64,
    pub gap: f64,
    /// A letter that is not there; its place stays empty.
    pub skip: Option<usize>,
}

impl Set {
    pub(super) fn new(h: i32, sx: f64, lean: f64) -> Set {
        Set {
            h,
            sx,
            lean,
            gap: GAP,
            skip: None,
        }
    }

    fn k(&self) -> f64 {
        f64::from(self.h) / UNITS
    }

    /// Where each letter of `s` begins, and how wide the word is, in pixels, without the lean.
    fn starts(&self, s: &str) -> (Vec<Option<f64>>, f64) {
        let (k, mut x) = (self.k(), 0.0);
        let at = s
            .chars()
            .map(|c| {
                let g = glyph(c)?;
                let x0 = (x * k * self.sx).round();
                x += g.1 + self.gap;
                Some(x0)
            })
            .collect();
        (at, ((x - self.gap) * k * self.sx).max(0.0))
    }

    /// The middle of letter `i` of `s` from the word's left end, at half its height.
    pub(super) fn middle(&self, s: &str, i: usize) -> Option<f64> {
        let x = (*self.starts(s).0.get(i)?)?;
        let g = glyph(s.chars().nth(i)?)?;
        Some(x + g.1 * self.k() * self.sx / 2.0 + self.lean * f64::from(self.h) / 2.0)
    }
}

/// The word as hard pixels, one channel of 0 and 1: `set.h` rows high (a comma hangs lower), as wide as its letters.
pub(super) fn mask(s: &str, set: Set) -> Img<u8> {
    /// Each pixel is looked at in this many rows and columns.
    const FINE: usize = 8;
    let k = set.k();
    let (starts, wide) = set.starts(s);
    let w = (wide + set.lean.abs() * f64::from(set.h)).ceil().max(0.0) as usize + 2;
    let h = (f64::from(set.h) * 1.18) as usize + 1;
    let mut seen = vec![0u16; w * h];
    let mut row = vec![false; w * FINE];
    for (i, (c, x0)) in s.chars().zip(&starts).enumerate() {
        let (Some(g), Some(x0)) = (glyph(c), *x0) else { continue };
        if set.skip == Some(i) {
            continue;
        }
        for sub in 0..h * FINE {
            let b = (sub as f64 + 0.5) / FINE as f64 / k;
            let lean = set.lean * (f64::from(set.h) - b * k);
            row.fill(false);
            for (on, pts) in g.2 {
                let mut cross: Vec<f64> = (0..pts.len())
                    .filter_map(|j| {
                        let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
                        ((p.1 <= b) != (q.1 <= b)).then(|| p.0 + (q.0 - p.0) * (b - p.1) / (q.1 - p.1))
                    })
                    .collect();
                cross.sort_by(f64::total_cmp);
                for pair in cross.as_chunks::<2>().0 {
                    let at = |a: f64| ((x0 + a * k * set.sx + lean) * FINE as f64).round().max(0.0) as usize;
                    let (from, to) = (at(pair[0]).min(row.len()), at(pair[1]).min(row.len()));
                    row[from..to].fill(*on);
                }
            }
            for (x, n) in seen[sub / FINE * w..][..w].iter_mut().enumerate() {
                *n += row[x * FINE..][..FINE].iter().filter(|v| **v).count() as u16;
            }
        }
    }
    let on = |x: usize, y: usize| usize::from(seen[y * w + x]) * 2 >= FINE * FINE;
    let wide = (0..w).rev().find(|&x| (0..h).any(|y| on(x, y))).map_or(1, |x| x + 1);
    let high = (0..h).rev().find(|&y| (0..w).any(|x| on(x, y))).map_or(0, |y| y + 1);
    let high = high.max(set.h.max(1) as usize);
    let mut m = Img::new(wide, high, 1);
    for y in 0..high.min(h) {
        for x in 0..wide {
            m.data[y * wide + x] = u8::from(on(x, y));
        }
    }
    m
}

/// How wide the word is.
pub(super) fn width(s: &str, set: Set) -> i32 {
    mask(s, set).w as i32
}

/// The largest letters, up to `set`'s, with which the word is at most `w` pixels wide: lower ones first, but not under
/// `low`, then narrower ones.
pub(super) fn fit(s: &str, w: i32, set: Set, low: i32) -> Set {
    let mut set = set;
    while set.h > low && width(s, set) > w {
        set.h -= 1;
    }
    while set.sx > 0.5 && width(s, set) > w {
        set.sx -= 0.03;
    }
    set
}

/// Whether `m` is set at `(x, y)`, off outside of it.
pub(super) fn on(m: &Img<u8>, x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < m.w as i32 && y < m.h as i32 && m.data[y as usize * m.w + x as usize] > 0
}

/// The mask with `n` pixels round everything that is on, and as many more rows and columns on every side.
pub(super) fn grown(m: &Img<u8>, n: i32) -> Img<u8> {
    let (w, h) = (m.w as i32 + 2 * n, m.h as i32 + 2 * n);
    let mut o = Img::new(w as usize, h as usize, 1);
    for y in 0..h {
        for x in 0..w {
            let near = (-n..=n).any(|j| (-n..=n).any(|i| on(m, x - n + i, y - n + j)));
            o.data[(y * w + x) as usize] = u8::from(near);
        }
    }
    o
}

/// One colour through a mask with its top left at `(x, y)`.
pub(super) fn stamp(img: &mut Img<u8>, m: &Img<u8>, (x, y): (i32, i32), c: Px) {
    for j in 0..m.h {
        for i in 0..m.w {
            if m.data[j * m.w + i] > 0 {
                put(img, x + i as i32, y + j as i32, c);
            }
        }
    }
}

/// A word made of lamps: bright, its upper half nearly white, a dim halo round it.
pub(super) fn lamps(img: &mut Img<u8>, m: &Img<u8>, (x, y): (i32, i32), c: Px, halo: f64) {
    stamp(img, &grown(m, 1), (x - 1, y - 1), mul(c, halo));
    let light = mixc(c, [255, 253, 244], 0.5);
    for j in 0..m.h {
        for i in 0..m.w {
            if m.data[j * m.w + i] > 0 {
                put(img, x + i as i32, y + j as i32, if j < m.h / 2 { light } else { c });
            }
        }
    }
}

/// A colour at its brightest.
pub(super) fn vivid(c: Px, top: f64) -> Px {
    let m = f64::from(c.iter().copied().max().unwrap_or(0).max(1));
    c.map(|v| (f64::from(v) * top / m).min(255.0) as u8)
}

/// The five tones of a letter's face from a fighter's colour: cream light above, the pure colour, a dark line of horizon,
/// light again below.
pub(super) fn faces(c: Px) -> [Px; 5] {
    let c = vivid(c, 246.0);
    [
        mixc(c, [255, 252, 240], 0.86),
        mixc(c, [255, 248, 232], 0.56),
        mixc(c, [255, 240, 220], 0.16),
        mul(c, 0.80),
        mul(c, 0.62),
    ]
}

/// How a word of thick letters is made.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slab {
    pub set: Set,
    /// The face from its top to its foot, and the thickness.
    pub face: [Px; 5],
    pub side: Px,
    pub ink: Px,
    /// A second outline round everything.
    pub line: Option<Px>,
    /// The lit edge.
    pub rim: Px,
    /// Where a streak of light runs over it, 0 to 1.
    pub gleam: Option<f64>,
}

impl Slab {
    pub(super) fn new(set: Set, face: [Px; 5], side: Px) -> Slab {
        Slab {
            set,
            face,
            side,
            ink: super::INK,
            line: None,
            rim: [255, 253, 244],
            gleam: None,
        }
    }

    fn depth(&self) -> i32 {
        ((f64::from(self.set.h) * 0.16).round() as i32).max(2)
    }

    /// How far inside the picture the letters begin.
    pub(super) fn pad(&self) -> i32 {
        3 + i32::from(self.set.h >= 26) + (self.set.h / 30).max(1)
    }

    /// Paints the word. Its letters start at [`Slab::pad`] from the left and from the top.
    pub(super) fn paint(&self, s: &str) -> Img<u8> {
        let (h, depth, p) = (self.set.h, self.depth(), self.pad());
        let m = mask(s, self.set);
        let (w0, h0) = (m.w as i32, m.h as i32);
        let (w, hh) = (w0 + 2 * p + depth, h0 + 2 * p + depth);
        let mut o = sprite(w as usize, hh as usize);
        // the letters and their thickness as one body
        let mut body = Img::new((w0 + depth / 2) as usize, (h0 + depth) as usize, 1);
        for e in 0..=depth {
            for y in 0..h0 {
                for x in 0..w0 {
                    if on(&m, x, y) {
                        body.data[(y + e) as usize * body.w + (x + e / 2) as usize] = 1;
                    }
                }
            }
        }
        let n = if h < 26 { 1 } else { 2 };
        if let Some(c) = self.line {
            let q = n + (h / 30).max(1);
            stamp(&mut o, &grown(&body, q), (p - q, p - q), c);
        }
        stamp(&mut o, &grown(&body, n), (p - n, p - n), self.ink);
        for e in (1..=depth).rev() {
            let k = if f64::from(e) > f64::from(depth) * 0.6 {
                0.55
            } else if e > 1 {
                0.8
            } else {
                1.05
            };
            stamp(&mut o, &m, (p + e / 2, p + e), mul(self.side, k));
        }
        let b = ((f64::from(h) / 22.0).round() as i32).max(1);
        let edge = Edges::of(&m, b);
        for y in 0..h0 {
            for x in 0..w0 {
                if on(&m, x, y) {
                    let c = self.shade(x, y, (w0, h0), edge.at(&m, x, y));
                    put(&mut o, p + x, p + y, c);
                }
            }
        }
        o
    }

    fn shade(&self, x: i32, y: i32, (w, _): (i32, i32), edge: Edge) -> Px {
        let h = f64::from(self.set.h);
        let v = clamp01(f64::from(y) / (h - 1.0).max(1.0)) * 4.0;
        let i = (v + (bayer(x, y) - 0.5) * 0.8).floor().clamp(0.0, 4.0) as usize;
        let mut c = f3(self.face[i]);
        match edge {
            Edge::None => {}
            Edge::Low => c = c.map(|v| v * 0.68),
            Edge::High(low) => {
                let c0 = if low { c.map(|v| v * 0.68) } else { c };
                let rim = f3(self.rim);
                c = std::array::from_fn(|i| lerp(c0[i], rim[i], 0.72));
            }
        }
        if let Some(u) = self.gleam {
            let g = f64::from(x) + f64::from(y) * 0.5 - u * (f64::from(w) + h) + h * 0.25;
            if g.abs() < h * 0.10 || (g - h * 0.24).abs() < h * 0.04 {
                c = std::array::from_fn(|i| lerp(c[i], [255.0, 255.0, 250.0][i], 0.8));
            }
        }
        u3(c)
    }
}

/// What a pixel of a letter's face is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    None,
    /// On its lower or its right edge.
    Low,
    /// On its upper or its left edge; `true` if the edges below are near too.
    High(bool),
}

/// The lit and the dark edges of a word, `b` pixels wide.
struct Edges {
    hi: Img<u8>,
    lo: Img<u8>,
}

impl Edges {
    fn of(m: &Img<u8>, b: i32) -> Edges {
        let (w, h) = (m.w as i32, m.h as i32);
        // how near the letter's outside is
        let near = |x: i32, y: i32| (-b..=b).any(|j| (-b..=b).any(|i| i * i + j * j <= b * b && !on(m, x + i, y + j)));
        let first = |dx: i32, dy: i32| {
            let mut a: Img<u8> = Img::new(m.w, m.h, 1);
            for y in 0..h {
                for x in 0..w {
                    let e = on(m, x, y) && (!on(m, x, y - dy) || !on(m, x - dx, y));
                    a.data[(y * w + x) as usize] = u8::from(e);
                }
            }
            for _ in 1..b {
                let was = a.clone();
                for y in 0..h {
                    for x in 0..w {
                        if on(m, x, y) && (on(&was, x, y - dy) || on(&was, x - dx, y)) && near(x, y) {
                            a.data[(y * w + x) as usize] = 1;
                        }
                    }
                }
            }
            a
        };
        Edges {
            hi: first(1, 1),
            lo: first(-1, -1),
        }
    }

    fn at(&self, m: &Img<u8>, x: i32, y: i32) -> Edge {
        let foot = !on(m, x, y + 1) || !on(m, x + 1, y);
        let low = on(&self.lo, x, y);
        if on(&self.hi, x, y) && !foot {
            Edge::High(low)
        } else if low {
            Edge::Low
        } else {
            Edge::None
        }
    }
}

/// The height of the names on the scoreboard. They are written letter by letter, never closer than one pixel.
pub(crate) const BLOCK_H: i32 = 10;
/// How many widths they come in.
const WIDTHS: usize = 25;

fn block_set(n: u8) -> Set {
    Set::new(BLOCK_H, 0.98 - 0.02 * f64::from(n), 0.0)
}

/// How wide the letter `ch` is on the scoreboard in the `n`th width, and how far the next one stands from it.
pub(crate) fn block_size(n: u8, ch: char) -> (i32, i32) {
    static ALL: OnceLock<Vec<[(i32, i32); 128]>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        (0..WIDTHS as u8)
            .map(|n| {
                let set = block_set(n);
                std::array::from_fn(|c| {
                    let ch = c as u8 as char;
                    let Some(g) = glyph(ch) else { return (0, 0) };
                    let step = ((g.1 + set.gap) * set.k() * set.sx).round() as i32;
                    if ch == ' ' {
                        return (1, step);
                    }
                    let w = width(&ch.to_string(), set);
                    (w, step.max(w + 1))
                })
            })
            .collect()
    });
    let odd = all[usize::from(n)][usize::from(b'-')];
    all[usize::from(n)].get(ch as usize).copied().unwrap_or(odd)
}

/// The widest letters in which `name` has room on the scoreboard.
pub(crate) fn block_face(name: &str, room: i32) -> NameFace {
    (0..WIDTHS as u8)
        .map(NameFace::Block)
        .find(|f| f.width(name) <= room)
        .unwrap_or(NameFace::Block(WIDTHS as u8 - 1))
}

/// Draws a letter of a name, made of lamps, with its upper left corner at `at`.
pub(crate) fn block_letter(img: &mut Img<u8>, n: u8, ch: char, at: (i32, i32), c: Px) {
    if ch != ' ' {
        lamps(img, &mask(&ch.to_string(), block_set(n)), at, c, 0.32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_of_the_small_letters_has_a_block_letter() {
        // (and what a handle may have besides)
        for c in crate::font::glyph_chars().chars().chain("@_".chars()) {
            assert!(glyph(c).is_some(), "{c:?}");
        }
    }

    #[test]
    fn a_word_fits_the_room_it_was_fitted_to() {
        for s in ["TUBA", "CONTRABASS CLARINET", "SUB-CONTRABASS SAX", "I"] {
            for w in [90, 170, 300] {
                let set = fit(s, w, Set::new(58, 1.0, 0.12), 10);
                assert!(width(s, set) <= w, "{s} {w} {set:?}");
            }
        }
    }

    #[test]
    fn letters_never_touch() {
        for h in [10, 11, 14, 25, 58] {
            for (a, b) in [('A', 'V'), ('L', 'T'), ('I', 'I'), ('M', 'W'), ('R', 'K')] {
                let m = mask(&format!("{a}{b}"), Set::new(h, 1.0, 0.0));
                let gaps = (0..m.w).filter(|&x| (0..m.h).all(|y| m.data[y * m.w + x] == 0));
                assert!(gaps.count() >= 1, "{a}{b} {h}");
            }
        }
    }

    #[test]
    fn a_letter_taken_out_leaves_its_place() {
        let set = Set::new(40, 1.0, 0.0);
        let (all, some) = (mask("K.O.", set), mask("K.O.", Set { skip: Some(0), ..set }));
        assert_eq!(all.w, some.w);
        let k = set.middle("K.O.", 0).expect("a K") as usize;
        assert!((0..some.h).all(|y| some.data[y * some.w + k] == 0));
        assert!((0..all.h).any(|y| all.data[y * all.w + k] > 0));
    }
}
