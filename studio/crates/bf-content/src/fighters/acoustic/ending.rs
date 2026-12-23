//! When what happens after the K.O. in a fight of the ACOUSTIC's second form: the picture (`pick/end.rs`) draws it and the part
//! (`sound/pick.rs`) plays it, both from here.

use bf_core::event::Event;
use bf_core::show::Show;

/// Before all that, right after the bell: beats until he looks left, then right, left and up, a look every half beat. (Until then the word FIGHT!
/// has the middle of the picture.)
pub(super) const FIRST_LOOK: f64 = 1.9;

/// Seconds from the end of the K.O.'s freeze until he stands in the middle with his guitar.
const READY: f64 = 1.7;
/// Beats from then on: the chord, the bow, the pick slips, it is in, he turns the guitar over, the first shake, one shake to the next.
pub(super) const CHORD: f64 = 1.0;
pub(super) const BOW: f64 = 2.6;
pub(super) const SLIP: f64 = 3.6;
pub(super) const PLINK: f64 = 4.8;
pub(super) const TURN: f64 = 7.0;
pub(super) const SHAKE: f64 = 8.5;
pub(super) const EACH: f64 = 2.5;
/// Beats before all that if the pick is still on his head: he looks left and right for it, bends down to look on the floor, it slides off, he
/// sees it.
pub(super) const LOOKS: [f64; 2] = [0.4, 1.0];
pub(super) const BENDS: f64 = 1.7;
pub(super) const SLIDES: f64 = 2.5;
pub(super) const SEES: f64 = 3.5;
pub(super) const LATE: f64 = 5.5;
/// What falls out of the guitar, one thing a shake; then only picks.
pub(super) const THINGS: [&str; 9] = [
    "coin",
    "sock",
    "keys",
    "sandwich",
    "glasses",
    "toaster",
    "dust_bunny",
    "plant",
    "gnome",
];
/// He lost: how long the pick flies to the winner's head (seconds), and beats from there until what is left of his guitar points at it, from
/// one try to the next, and how many tries there are: the first with three jabs, every other with one less.
pub(super) const FLIES: f64 = 1.5;
pub(super) const TELLS: f64 = 2.0;
pub(super) const AGAIN: f64 = 9.0;
pub(super) const TRIES: usize = 4;

/// Whether the recording has a second form's ACOUSTIC on side `k`.
pub(super) fn second_form(events: &[Event], k: usize) -> bool {
    events.iter().any(|e| e.kind == "ag_pose" && e.who() == Some(k))
}

/// How a fight ended for him.
#[derive(Clone, Debug, Default)]
pub(super) struct Ending {
    pub(super) won: bool,
    /// He had found the pick.
    pub(super) found: bool,
    /// The K.O.'s freeze is over; when he begins; when everything comes back together, and is back.
    pub(super) hs: f64,
    pub(super) from: f64,
    pub(super) till: f64,
    pub(super) glide: f64,
    pub(super) beat: f64,
}

impl Ending {
    pub(super) fn of(show: &Show, events: &[Event], k: usize) -> Ending {
        let has = |f: &dyn Fn(&Event) -> bool| events.iter().any(|e| e.who() == Some(k) && f(e));
        let found = has(&|e| e.kind == "agl_oh");
        let beat = show.grid.beat;
        Ending {
            won: k == show.win,
            found,
            hs: show.t_hs,
            from: show.t_hs + READY + if found { 0.0 } else { LATE * beat },
            till: show.grid.t_reassemble,
            glide: show.grid.t_glide,
            beat,
        }
    }

    /// Beats since he began with his guitar.
    pub(super) fn b(&self, t: f64) -> f64 {
        (t - self.from) / self.beat
    }

    /// When beat `b` of it is.
    pub(super) fn at(&self, b: f64) -> f64 {
        self.from + b * self.beat
    }

    /// Whether there is time for shake `n`.
    pub(super) fn fits(&self, n: usize) -> bool {
        self.at(SHAKE + EACH * n as f64 + 1.2) < self.till
    }

    /// When try `i` to show the winner begins, if there is time for it.
    pub(super) fn tries(&self, i: usize) -> Option<f64> {
        let t = self.hs + FLIES + (TELLS + AGAIN * i as f64) * self.beat;
        (i < TRIES && t + 3.0 * self.beat < self.till).then_some(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_has_looked_before_it_slides() {
        let order = [LOOKS[0], LOOKS[1], BENDS, SLIDES, SEES, LATE];
        assert!(order.is_sorted(), "{order:?}");
    }

    #[test]
    fn a_shake_or_a_try_needs_its_time() {
        let e = Ending {
            hs: 50.0,
            from: 51.7,
            till: 57.6,
            glide: 59.3,
            beat: 0.5,
            ..Ending::default()
        };
        assert!(e.fits(0) && !e.fits(1));
        assert_eq!(e.tries(0), Some(52.5));
        assert_eq!(e.tries(1), None);
        assert!((e.b(e.at(3.25)) - 3.25).abs() < 1e-9);
    }
}
