//! What Find fights asks of a match before it keeps it.

use crate::clock::KO_WINDOW;
use crate::kit::Slot;
use crate::record::{Match, What};

/// What Find fights asks of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// The last knock-out lands when the video needs it.
    pub on_time: bool,
    /// Whoever goes out has hurt another side before.
    pub everyone_hit: bool,
    /// Each side shows an LV2 and an LV3; in a Free For All it is enough that somebody does.
    pub specials: bool,
}

impl Verdict {
    /// Whether the match is one to keep: all three.
    pub fn fits(&self) -> bool {
        self.on_time && self.everyone_hit && self.specials
    }
}

/// What Find fights says to a match.
pub fn judge(m: &Match) -> Verdict {
    let (from, to) = KO_WINDOW;
    Verdict {
        on_time: m.t_ko().is_some_and(|t| (from..=to).contains(&t)),
        everyone_hit: everyone_hit(m),
        specials: specials(m),
    }
}

fn everyone_hit(m: &Match) -> bool {
    let mut has_hit = vec![false; m.fighters.len()];
    m.log.iter().all(|e| match e.what {
        What::Hurt { who, by: Some(by), .. } if m.side(by) != m.side(who) => {
            has_hit[by] = true;
            true
        }
        What::Out { who, .. } => has_hit[who],
        _ => true,
    })
}

fn specials(m: &Match) -> bool {
    let shown = |side: Option<u8>, slot: Slot| {
        let mut its = m.turns.iter().filter(|t| side.is_none_or(|s| t.side == s));
        its.any(|t| t.special() == Some(slot))
    };
    let both = |side| shown(side, Slot::Lv2) && shown(side, Slot::Lv3);
    if m.sides() > 2 {
        both(None)
    } else {
        m.order.iter().all(|&side| both(Some(side)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dial::dial;
    use crate::play::run;
    use crate::record::{Play, Turn};
    use crate::setup::a_duel;

    #[test]
    fn a_match_must_be_on_time_and_show_what_everybody_can() {
        let setup = a_duel("TRUMPET", "TUBA");
        let dials = dial(&setup, &|| false);
        let setup = setup.with_dials(dials.pace, &dials.home);
        let mut fights = (0..100).map(|seed| run(&setup.with_seed(seed)));
        let good = fights.find(|m| judge(m).fits()).expect("one of 100 fits");
        let ko = good.t_ko().unwrap();
        assert!((KO_WINDOW.0..=KO_WINDOW.1).contains(&ko), "{ko}");

        // Nobody won: that is never on time.
        let mut m = good.clone();
        m.winner = None;
        assert!(!judge(&m).on_time);

        // One side never shows its LV3.
        let mut m = good.clone();
        let its = |t: &&mut Turn| t.side == 1 && t.play == Play::Move(Slot::Lv3);
        m.turns
            .iter_mut()
            .filter(its)
            .for_each(|t| t.play = Play::Move(Slot::Lv2));
        assert_eq!((judge(&m).specials, judge(&m).everyone_hit), (false, true));

        // Who goes out has only been hurt.
        let mut m = good.clone();
        let out = m.outs[0].who;
        m.log
            .retain(|e| !matches!(e.what, What::Hurt { by: Some(by), .. } if by == out));
        assert_eq!((judge(&m).everyone_hit, judge(&m).fits()), (false, false));
    }
}
