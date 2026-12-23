//! The ELECTRIC guitar's second form (THE ONE WHO NEVER LOOKS BACK) as plain functions of the time: when what happens in
//! its four moves, how its cube tips over and how far its ring stands open. The engine runs the moves by them (`bf-sim`,
//! `brain::electric`), the picture draws them (`bf-content`, `fighters/electric/form2`) and the sound plays them, so they
//! live here, below all three.
//!
//! Every time is in beats, from the beat its move began (or, for the dud, from the beat its thunder was due).

use crate::dmath;

/// A point on the ring's floor.
pub type V2 = [f64; 2];

fn clamp(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}

/// 0 before `a`, 1 after `b`, smooth between.
pub fn ease(x: f64, a: f64, b: f64) -> f64 {
    let u = clamp((x - a) / (b - a).max(1e-9), 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// WAIT FOR IT's bolts: how far the blast reaches (ring units, middle to middle) by how many beats it is waited for,
/// and the long one's.
pub fn blast(wait: i64, long: bool) -> f64 {
    match (wait, long) {
        (_, true) => 2.6,
        (4, _) => 1.7,
        (2, _) => 2.1,
        _ => 2.5,
    }
}

/// The dud, from the beat on which its thunder did not come.
pub mod dud {
    /// It stands as it was caught, and turns round.
    pub const LOOKS: f64 = 2.0;
    pub const LOOKED: f64 = 2.5;
    /// Its two steps back, and its headstock on the bomb.
    pub const STEPS: [f64; 2] = [2.5, 3.0];
    pub const KNOCK: f64 = 3.5;
    /// The thunder, one bar late.
    pub const LATE: f64 = 4.0;
    /// Its glasses come down; the cable finds them; they are on again; the last of the soot is off.
    pub const FALLEN: f64 = 5.4;
    pub const FOUND: f64 = 6.6;
    pub const ON: f64 = 7.0;
    pub const CLEAN: f64 = 9.0;
}

/// DISTORTION, the stomp box and the cube.
pub mod cube {
    use super::{V2, clamp, dmath};

    /// The beat of the bar it begins on: CLANK is on the 1.
    pub const START: i64 = 3;
    /// Its mark locks; the box is down; the Electric is on it; CLICK; it hops off; the box is off again.
    pub const LOCK: f64 = 0.4;
    pub const CLANK: f64 = 1.0;
    pub const HOP: f64 = 1.5;
    pub const ON: f64 = 2.3;
    pub const CLICK: f64 = 3.0;
    pub const OFF: f64 = 3.45;
    pub const UP: f64 = 3.6;
    pub const BARE: f64 = 4.0;
    /// It tries to roll; it tips over; the last edge, on the 1.
    pub const PLOP: f64 = 5.0;
    pub const TIP: f64 = 6.0;
    pub const LEANS: f64 = 6.9;
    pub const LAST: f64 = 9.0;
    pub const END: f64 = 9.6;
    /// How long an edge takes to come over.
    pub const FALL: f64 = 0.42;
    /// Nobody in it: it tilts, the Electric is under it, it looks, CLANK, off again, two attempts to roll, round again.
    pub const TILTS: f64 = 2.6;
    pub const UNDER: f64 = 3.4;
    pub const ITSELF: f64 = 5.0;
    pub const SQUARE: f64 = 6.0;
    pub const WHUMPS: [f64; 2] = [7.0, 8.0];
    pub const ROUND: f64 = 9.0;

    /// Which way the cube goes: where it stands when the box is off, the first tip, and the way the Electric shoves it, edge
    /// by edge (`n` of them, the last cut short by the rope).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Plan {
        pub c: V2,
        pub edge: f64,
        pub first: V2,
        pub shove: V2,
        pub n: i64,
        pub room: f64,
    }

    /// Where the cube is and how it stands.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Pose {
        /// Its middle, on the floor, and how high that is above a cube's that lies flat.
        pub p: V2,
        pub up: f64,
        /// How far it is tipped (radians), and which way.
        pub tilt: f64,
        pub way: V2,
        /// Which edge it is on: 0 none yet, 1 the first tip, then the Electric's.
        pub edges: i64,
    }

    impl Plan {
        /// When edge `i` (1 the first tip) is down.
        pub fn lands(&self, i: i64) -> f64 {
            if i <= 1 {
                TIP
            } else {
                LAST - 0.5 * (self.n + 1 - i) as f64
            }
        }

        /// How far edge `i` takes it.
        fn long(&self, i: i64) -> f64 {
            if i <= self.n {
                self.edge
            } else {
                clamp(self.room - self.edge * (self.n - 1) as f64, 0.0, self.edge)
            }
        }

        /// The cube at beat `b` of the move.
        pub fn at(&self, b: f64) -> Pose {
            let mut p = Pose {
                p: self.c,
                ..Pose::default()
            };
            for i in 1..=self.n + 1 {
                let way = if i == 1 { self.first } else { self.shove };
                let t1 = self.lands(i);
                let far = self.long(i);
                if b >= t1 {
                    p.p = [p.p[0] + way[0] * far, p.p[1] + way[1] * far];
                    p.edges = i;
                    continue;
                }
                let fall = if i == 1 { 0.6 } else { FALL };
                let u = clamp(1.0 - (t1 - b) / fall, 0.0, 1.0);
                let a = std::f64::consts::FRAC_PI_2 * u * u;
                let q = a + std::f64::consts::FRAC_PI_4;
                let r = self.edge * std::f64::consts::FRAC_1_SQRT_2;
                let along = (0.5 * self.edge - r * dmath::cos(q)) * far / self.edge.max(1e-9);
                p.p = [p.p[0] + way[0] * along, p.p[1] + way[1] * along];
                p.up = r * dmath::sin(q) - 0.5 * self.edge;
                p.tilt = a;
                p.way = way;
                break;
            }
            if p.edges == 0 && p.tilt == 0.0 && b >= PLOP - 0.35 {
                // it tries to roll, and does not
                let u = clamp((b - PLOP + 0.35) / 0.35, 0.0, 1.0);
                let back = clamp((b - PLOP) / 0.12, 0.0, 1.0);
                p.tilt = 0.27 * dmath::sin(0.5 * std::f64::consts::PI * u) * (1.0 - back);
                p.way = self.first;
                p.up = 0.5 * self.edge * dmath::sin(p.tilt);
            }
            p
        }
    }
}

/// TAPPING, the two legs.
pub mod legs {
    /// The beat of the bar it begins on: it sits down on the 1.
    pub const START: i64 = 3;
    /// It rises on them.
    pub const RISES: f64 = 0.4;
    pub const RISEN: f64 = 1.5;
    /// Its steps, the right foot first, and the two that fence the enemy in.
    pub const STEPS: [f64; 6] = [2.0, 3.0, 4.0, 5.0, 6.0, 6.5];
    pub const FENCE: [f64; 2] = [7.0, 7.5];
    /// How long a foot is in the air, and how long before it lands its place is set.
    pub const SWING: f64 = 0.45;
    /// Nothing; it sits down; it taps on to itself; it gets up.
    pub const HUSH: f64 = 8.0;
    pub const SITS: f64 = 9.0;
    pub const UP: f64 = 10.5;
    pub const END: f64 = 11.0;

    /// How long its legs are at beat `b`, as a share of their longest.
    pub fn tall(b: f64) -> f64 {
        if b < SITS - 0.3 {
            super::ease(b, RISES, RISEN)
        } else {
            1.0 - super::ease(b, SITS - 0.3, SITS)
        }
    }
}

/// GUITAR SMASH.
pub mod smash {
    use super::{clamp, dmath, ease};

    /// The beat of the bar it begins on.
    pub const START: i64 = 0;
    /// Four steps, a chug each, and then nothing.
    pub const STEPS: i64 = 4;
    pub const NOTHING: f64 = 5.0;
    /// The glasses come off; it has turned round.
    pub const OFF: f64 = 6.0;
    pub const TURNED: f64 = 6.8;
    /// The guitar goes back, and comes down.
    pub const BACK: f64 = 7.4;
    pub const SMASH: f64 = 8.0;
    /// The enemy hangs over the gap; looks down; drops into it.
    pub const OVER: f64 = 8.8;
    pub const LOOKS: f64 = 10.0;
    pub const DROPS: f64 = 10.5;
    /// The six strings, half a beat apart; nothing; the clap.
    pub const STRINGS: f64 = 12.0;
    pub const STRING: f64 = 0.5;
    pub const HUSH: f64 = 15.0;
    pub const CLAP: f64 = 16.0;
    /// It is out, and down again; the lamps come back, a post each; the glasses are on; it turns its back.
    pub const OUT: f64 = 17.0;
    pub const DOWN: f64 = 17.9;
    pub const LAMPS: [f64; 4] = [17.0, 17.5, 18.0, 18.5];
    pub const GLASSES: f64 = 19.0;
    pub const END: f64 = 20.0;

    /// How far the ring is open: 1 at its widest (68 pixels).
    pub fn open(b: f64) -> f64 {
        const AFTER: [f64; 7] = [1.0, 0.85, 0.69, 0.53, 0.37, 0.27, 0.19];
        if b < SMASH || b > CLAP + 0.1 {
            return 0.0;
        }
        if b < STRINGS {
            // it breaks at once, and swings a little
            let u = b - SMASH;
            let swing = dmath::exp(-3.2 * u) * dmath::cos(9.0 * u);
            return clamp(1.0 - swing, 0.0, 1.12);
        }
        if b >= CLAP - 0.08 {
            return AFTER[6] * (1.0 - clamp((b - CLAP + 0.08) / 0.08, 0.0, 1.0));
        }
        let i = clamp(((b - STRINGS) / STRING).floor(), 0.0, 5.0);
        let u = ease(b, STRINGS + STRING * i, STRINGS + STRING * i + 0.22);
        let i = i as usize;
        AFTER[i] + (AFTER[i + 1] - AFTER[i]) * u
    }

    /// How big the guitar beside it is, 0 to 1 (210 pixels).
    pub fn guitar(b: f64) -> f64 {
        const BIG: [f64; 5] = [0.0, 0.29, 0.48, 0.71, 1.0];
        if b < 0.6 || b > SMASH + 1.2 {
            return 0.0;
        }
        let i = clamp((b + 0.12).floor(), 0.0, 4.0) as usize;
        if i == 0 {
            return 0.0;
        }
        let u = clamp((b + 0.12 - i as f64) / 0.16, 0.0, 1.0);
        let u = u * (2.0 - u);
        BIG[i - 1] + (BIG[i] - BIG[i - 1]) * u
    }

    /// How much light is left in the arena, 0 to 1, for a place whose post is number `post` (0 to 3) in the order the
    /// lamps come back in.
    pub fn lit(b: f64, post: usize) -> f64 {
        const DARK: f64 = 0.2;
        if b < 0.0 {
            return 1.0;
        }
        if b < LAMPS[0] {
            return 1.0 - (1.0 - DARK) * ease(b, 0.0, 0.45);
        }
        DARK + (1.0 - DARK) * ease(b, LAMPS[post.min(3)], LAMPS[post.min(3)] + 0.12)
    }
}

/// After the K.O., in seconds: `hs` the end of its freeze, `till` when the loser is put together again (the picture's grid).
pub mod ends {
    use super::clamp;

    /// The first beat at `t` or just after it.
    fn on(t: f64, beat: f64) -> f64 {
        (t / beat - 0.1).ceil() * beat
    }

    /// It won: four steps toward us, and behind it what is left of the enemy goes up. It does not look.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Won {
        /// Its four steps, a beat each, from here.
        pub walks: f64,
        pub boom: f64,
        /// It thinks that nobody sees it, and looks over its shoulder; looks at us again; and one last piece comes down on its head.
        /// (Only if there is time for all three.)
        pub looks: Option<[f64; 3]>,
    }

    pub const STEPS: i64 = 4;

    impl Won {
        pub fn of(hs: f64, beat: f64, till: f64) -> Won {
            let walks = on(hs, beat);
            // (a fight that is over late: fewer beats of fuse)
            let boom = walks + beat * clamp(((till - walks) / beat).floor() - 2.0, 2.0, 4.0);
            let looks = [boom + 3.0 * beat, boom + 4.0 * beat, boom + 5.0 * beat];
            Won {
                walks,
                boom,
                looks: (looks[2] + beat < till).then_some(looks),
            }
        }
    }

    /// It lost: its glasses go up out of the picture and come down on the winner's nose. Far away there is a flash; four beats
    /// later, softly, the thunder.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Lost {
        pub up: f64,
        /// They are out of sight; they come back; they are on.
        pub gone: f64,
        pub back: f64,
        pub lands: f64,
        pub flash: f64,
        pub roll: f64,
    }

    impl Lost {
        pub fn of(hs: f64, beat: f64, till: f64) -> Lost {
            let b0 = on(hs, beat);
            let room = ((till - b0) / beat).floor();
            let lands = b0 + beat * clamp(room - 6.0, 3.0, 4.0);
            let flash = lands + beat * clamp(room - 9.0, 1.0, 2.0);
            Lost {
                up: hs,
                gone: hs + 1.1 * beat,
                back: lands - 0.9 * beat,
                lands,
                flash,
                roll: flash + 4.0 * beat,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ends_fit_before_the_loser_is_put_together_again() {
        let beat = 60.0 / 141.0;
        for late in 0..60 {
            let hs = 48.0 + 0.1 * f64::from(late);
            let till = 58.4;
            let w = ends::Won::of(hs, beat, till);
            assert!(
                w.walks >= hs - 0.1 * beat - 1e-9 && w.boom > w.walks + 1.9 * beat && w.boom < till,
                "{hs}"
            );
            assert!(w.looks.is_none_or(|l| l[2] < till - beat));
            let l = ends::Lost::of(hs, beat, till);
            assert!(
                l.gone < l.back && l.back < l.lands && l.lands < l.flash && l.flash < till,
                "{hs}: {l:?}"
            );
        }
        assert!(ends::Won::of(48.0, beat, 58.4).looks.is_some());
    }

    #[test]
    fn four_edges_cross_the_ring_and_the_last_is_down_on_the_one() {
        let plan = cube::Plan {
            c: [0.0, -2.4],
            edge: 1.2,
            first: [1.0, 0.0],
            shove: [0.0, 1.0],
            n: 4,
            room: 4.8,
        };
        assert_eq!(plan.lands(1), cube::TIP);
        assert_eq!(plan.lands(2), 7.5);
        assert_eq!(plan.lands(5), cube::LAST);
        let end = plan.at(cube::LAST);
        assert!((end.p[0] - 1.2).abs() < 1e-9 && (end.p[1] - 2.4).abs() < 1e-9);
        assert_eq!(end.edges, 5);
        // it never jumps
        let mut was = plan.at(4.0);
        for i in 1..=1000 {
            let now = plan.at(4.0 + 5.2 * f64::from(i) / 1000.0);
            let d = dmath::hypot(now.p[0] - was.p[0], now.p[1] - was.p[1]);
            assert!(d < 0.06, "{d}");
            was = now;
        }
    }

    #[test]
    fn the_ring_opens_at_the_smash_and_shuts_on_the_clap() {
        assert_eq!(smash::open(smash::SMASH - 0.01), 0.0);
        assert!(smash::open(9.5) > 0.9);
        let mut was = smash::open(smash::STRINGS);
        for i in 0..6 {
            let now = smash::open(smash::STRINGS + smash::STRING * f64::from(i) + 0.3);
            assert!(now < was);
            was = now;
        }
        assert!(smash::open(smash::HUSH) > 0.1);
        assert_eq!(smash::open(smash::CLAP), 0.0);
        assert_eq!(smash::START, 0);
        assert_eq!(smash::CLAP as i64 % 4, 0);
        assert_eq!((cube::START + cube::LAST as i64) % 4, 0);
        assert_eq!((legs::START + legs::SITS as i64) % 4, 0);
    }
}
