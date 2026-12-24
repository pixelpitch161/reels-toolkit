//! What some attacks want of the camera besides their blows: a second act that plays at the shooter's own ball, among all
//! the balls it is meant for, or on the page's lower edge. The camera films a turn by what it strikes; what nobody asks for
//! stays out of its picture, and with it the joke's other half.
//!
//! An attack's show says what it wants ([`crate::page::strike::Act::camera`]), a copied special's the show of the one it
//! copies; beats are counted from the turn's one, as the shows count them. In the turn of the K.O. nothing is wanted: that
//! belongs to the last ball.

use bf_barfight::Match;
use bf_barfight::page::{BALL_R, PAGE_W};

use crate::page::strike::{Shows, show_of};

/// What is wanted in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wants {
    /// The shooter and what goes on there: a circle, its middle from the shooter's in balls (toward the page's middle, and
    /// down), and its radius in balls.
    Shooter((f64, f64), f64),
    /// Every ball of the other side that stands, and this many balls round each.
    Foes(f64),
    /// The page's lower edge under the shooter and its target, this many balls wide.
    Foot(f64),
}

/// An attack's wish: what must be in the picture from which beat to which.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub wants: Wants,
    pub from: f64,
    pub to: f64,
}

impl Wish {
    /// The circles it wants whole, in page units, for a shooter at `me` and the other side's balls at `foes`: moved in from
    /// the page's sides, as nothing plays beside the page and the camera does not go there. None for the page's edge.
    pub(super) fn round(&self, me: [f64; 2], foes: &[[f64; 2]]) -> Vec<[f64; 3]> {
        match self.wants {
            Wants::Shooter((x, y), r) => {
                let r = r * BALL_R;
                let x = if me[0] < PAGE_W / 2.0 { x } else { -x };
                vec![[(me[0] + x * BALL_R).clamp(r, PAGE_W - r), me[1] + y * BALL_R, r]]
            }
            Wants::Foes(r) => {
                let r = r * BALL_R;
                foes.iter().map(|&[x, y]| [x.clamp(r, PAGE_W - r), y, r]).collect()
            }
            Wants::Foot(_) => Vec::new(),
        }
    }
}

/// What the attack of the turn `k` of `m` wants, if its show wants anything and the match does not end in it.
pub(super) fn of(shows: Shows, m: &Match, k: usize) -> Option<Wish> {
    let (show, level) = show_of(shows, m, k)?;
    show.act(level).wish().filter(|_| m.ko_turn != Some(m.turns[k].n))
}
