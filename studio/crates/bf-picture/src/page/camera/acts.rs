//! What some attacks want of the camera besides their blows: a second act that plays at the shooter's own ball, or on the
//! page's lower edge. The camera films a turn by what it strikes; without a row here it would stay there and nobody
//! would see the joke's other half.
//!
//! A row only where it is needed. An attack is known by its fighter and its level (`None` for the ordinary one), a copied
//! special by the one it copies; beats are counted from the turn's one, as the shows count them. In the turn of the K.O.
//! no row counts: that belongs to the last ball.

use bf_barfight::Match;
use bf_barfight::kit::Level::{self, Low, Lv2, Lv3};
use bf_barfight::page::{BALL_R, PAGE_W};

/// What is wanted in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wants {
    /// The shooter and what goes on there: a circle, its middle from the shooter's in balls (toward the page's middle, and
    /// down), and its radius in balls.
    Shooter((f64, f64), f64),
    /// The page's lower edge under the shooter and its target, this many balls wide.
    Foot(f64),
}

/// An attack's wish: what must be in the picture from which beat to which.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Act {
    pub(super) fighter: &'static str,
    level: Option<Level>,
    pub(super) wants: Wants,
    pub(super) from: f64,
    pub(super) to: f64,
}

/// The attacks that want something.
pub(super) const ACTS: [Act; 8] = [
    // Hammer throw: the chain winds its own thrower up, who stands there dizzy and bursts out of it
    act("BASS TRUMPET", None, Wants::Shooter((0.0, 0.0), 1.7), 2.0, 3.0),
    // CATHEDRAL: a little ghost rings the bell to one side of the shooter's window, on beats 1, 2 and 3
    act("ORGAN", Some(Lv2), Wants::Shooter((0.0, 0.6), 4.1), 1.0, 3.0),
    // WORLD RECORD: the tallest horn there is stands up at the shooter's, is honoured, and falls on the enemy's head
    act(
        "SUB-CONTRABASS SAX",
        Some(Lv3),
        Wants::Shooter((0.0, -1.6), 2.9),
        -4.0,
        1.0,
    ),
    // SLINGSHOT: it tumbles home, and its slingshot falls over
    act("BASS GUITAR", Some(Low), Wants::Shooter((0.0, 0.6), 2.2), 1.5, 3.0),
    // GLASS SHATTER: the baby's dummy falls out, it takes its breath and screams, and at the end the dummy goes back in
    act("PICCOLO", Some(Low), Wants::Shooter((0.0, 0.3), 2.4), -4.0, 3.0),
    // RHAPSODY: the cat with its chin on the page's edge pulls the yarn tight
    act("CLARINET", Some(Low), Wants::Foot(10.0), 2.0, 3.0),
    // GLASSES OFF: it comes toward us step by step, takes its glasses off, looks at everybody, and then at us
    act("ELECTRIC", Some(Low), Wants::Shooter((3.9, 0.6), 3.3), -4.0, 3.0),
    // BAD HAIR DAY: Medusa sits between the shooter and all it strikes, wakes, and sees herself in the mirror
    act("OPHICLEIDE", Some(Low), Wants::Shooter((4.4, 0.0), 2.9), -4.0, 3.4),
];

/// A row of the table.
const fn act(fighter: &'static str, level: Option<Level>, wants: Wants, from: f64, to: f64) -> Act {
    Act {
        fighter,
        level,
        wants,
        from,
        to,
    }
}

impl Act {
    /// The circle round the shooter at `me`, in page units, where it wants one: moved in from the page's sides, as nothing
    /// plays beside the page and the camera does not go there.
    pub(super) fn round(&self, me: [f64; 2]) -> Option<[f64; 3]> {
        match self.wants {
            Wants::Shooter((x, y), r) => {
                let r = r * BALL_R;
                let x = if me[0] < PAGE_W / 2.0 { x } else { -x };
                Some([(me[0] + x * BALL_R).clamp(r, PAGE_W - r), me[1] + y * BALL_R, r])
            }
            Wants::Foot(_) => None,
        }
    }
}

/// What the attack of the turn `k` of `m` wants, if it wants anything and the match does not end in it.
pub(super) fn of(m: &Match, k: usize) -> Option<&'static Act> {
    let turn = &m.turns[k];
    let (side, level) = match m.fired(k) {
        Some(fired) => (fired.of, Some(fired.special.level)),
        None => (turn.side, None),
    };
    let fighter = &m.names[side.index()];
    ACTS.iter()
        .find(|act| act.fighter == fighter && act.level == level)
        .filter(|_| m.ko_turn != Some(turn.n))
}
