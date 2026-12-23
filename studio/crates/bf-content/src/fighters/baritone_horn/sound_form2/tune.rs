//! The two tunes, both from *Carmen* (Bizet, 1875) and both checked against the printed notes: the refrain of the Toreador's
//! song, one bar a pass, and the first line of the Habanera for a bull in love. Notes are steps of the fight's own scale, so
//! they are in its key and its mode; how long is in beats.
//!
//! Every bar of the refrain has one shape: the horn has beats 0 to 2, and what belongs on beat 2 it never plays. That note is
//! owed ([`Bar::owed`]), and the enemy pays it with its head.

use bf_core::harmony::Harmony;

/// A note of a tune: when (beats), which step of the scale (1 home, 8 its octave, 0 and down under home), how long (beats).
pub(super) type Note = (f64, i32, f64);

/// One bar of the refrain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bar {
    pub(super) notes: &'static [Note],
    pub(super) owed: i32,
    /// The bass under it on its two beats, and a second horn a third under the tune.
    pub(super) bass: [i32; 2],
}

/// "To-re-a-dor": 5 6. 5 [3] | (4)3. 2 3. 4 [3] | 4 2. 5 [3] | 1 6. 2 [5].
pub(super) const REFRAIN: [Bar; 4] = [
    Bar {
        notes: &[(0.0, 5, 1.0), (1.0, 6, 0.75), (1.75, 5, 0.25)],
        owed: 3,
        bass: [1, -2],
    },
    Bar {
        notes: &[(0.0, 3, 0.75), (0.75, 2, 0.25), (1.0, 3, 0.75), (1.75, 4, 0.25)],
        owed: 3,
        bass: [1, -2],
    },
    Bar {
        notes: &[(0.0, 4, 1.0), (1.0, 2, 0.75), (1.75, 5, 0.25)],
        owed: 3,
        bass: [-2, -2],
    },
    Bar {
        notes: &[(0.0, 1, 1.0), (1.0, -1, 0.75), (1.75, 2, 0.25)],
        owed: -2,
        bass: [1, 2],
    },
];

/// The refrain's first two bars as the music box has them in THE ROSE, up to the note it stops before (beats from its start).
pub(super) const BOX: [Note; 9] = [
    (0.0, 5, 1.0),
    (1.0, 6, 0.75),
    (1.75, 5, 0.25),
    (2.0, 3, 1.0),
    (3.0, 3, 1.0),
    (4.0, 3, 0.75),
    (4.75, 2, 0.25),
    (5.0, 3, 0.75),
    (5.75, 4, 0.25),
];

/// The Habanera's line down, half step by half step, in half steps over home: `(beat from the first heart, half steps, beats)`.
/// (The next one, the third, is owed: by whoever is sat on.)
pub(super) const HABANERA: [(f64, i32, f64); 12] = [
    (0.0, 12, 0.5),
    (0.5, 11, 0.5),
    (1.0, 10, 1.0 / 3.0),
    (4.0 / 3.0, 10, 1.0 / 3.0),
    (5.0 / 3.0, 10, 1.0 / 3.0),
    (2.0, 9, 0.5),
    (2.5, 8, 0.5),
    (3.0, 7, 0.5),
    (3.5, 7, 0.25),
    (3.75, 7, 0.25),
    (4.0, 6, 0.5),
    (4.5, 5, 0.5),
];

/// The key of the fight as the tunes want it: home, and how far over home each step is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Key {
    /// Home, where the horn's part of the refrain sits in the middle of the instrument.
    pub(super) home: i32,
    steps: [i32; 7],
}

/// The lowest home: the refrain goes from the 5 under it to the 6 over it.
const LOW: i32 = 49;
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

impl Key {
    pub(super) fn of(h: &Harmony) -> Key {
        let mut steps = MAJOR;
        if h.scale.len() == 7 {
            steps.copy_from_slice(&h.scale);
        } else if h.scale.contains(&3) && !h.scale.contains(&4) {
            steps = [0, 2, 3, 5, 7, 8, 10];
        }
        // (a 4 and a 5 are a 4 and a 5 in every mode of this tune)
        steps[0] = 0;
        steps[3] = 5;
        steps[4] = 7;
        Key {
            home: LOW + (h.key_pc - LOW).rem_euclid(12),
            steps,
        }
    }

    /// The same home, always major.
    pub(super) fn major(&self) -> Key {
        Key { steps: MAJOR, ..*self }
    }

    /// Step `s` as a MIDI note (1 is home, 8 its octave, -2 the 5 under home).
    pub(super) fn at(&self, s: i32) -> i32 {
        let (oct, step) = ((s - 1).div_euclid(7), (s - 1).rem_euclid(7));
        self.home + 12 * oct + self.steps[step as usize]
    }

    /// Home from `low` up.
    pub(super) fn home_from(&self, low: i32) -> i32 {
        low + (self.home - low).rem_euclid(12)
    }
}

/// `m` moved by octaves into `lo..=hi`, as near as it gets to where it is.
pub(super) fn into(m: i32, (lo, hi): (i32, i32)) -> i32 {
    let out = |v: i32| (lo - v).max(0) + (v - hi).max(0);
    (0..=5)
        .flat_map(|k| [m - 12 * k, m + 12 * k])
        .fold(m, |best, v| if out(v) < out(best) { v } else { best })
}

#[cfg(test)]
pub(super) mod tests {
    use bf_core::grid::Grid;
    use bf_core::harmony::{chords_for, scale};

    use super::*;

    /// A fight at 140 in `key`, `mode`.
    pub(in super::super) fn harmony(key: &str, mode: &str) -> (Harmony, Grid) {
        let g = Grid::new(140.0);
        let one = vec![if mode == "major" { key.into() } else { format!("{key}m") }];
        let chords = chords_for(&one, &one, &one, g.n_bars);
        let h = Harmony::new(&g, key, scale(mode).unwrap(), chords, Some(one), 2).unwrap();
        (h, g)
    }

    /// The printed notes: in F, C D C A | (Bb)A G A Bb A | Bb G C A | F D G C; and in D minor.
    #[test]
    fn the_refrain_is_the_printed_one() {
        let names = |key: Key| -> Vec<Vec<i32>> {
            REFRAIN
                .iter()
                .map(|b| {
                    let mut x: Vec<i32> = b.notes.iter().map(|n| key.at(n.1)).collect();
                    x.push(key.at(b.owed));
                    x
                })
                .collect()
        };
        let f = Key::of(&harmony("F", "major").0);
        assert_eq!(f.home, 53);
        assert_eq!(
            names(f),
            [
                vec![60, 62, 60, 57],
                vec![57, 55, 57, 58, 57],
                vec![58, 55, 60, 57],
                vec![53, 50, 55, 48]
            ]
        );
        let d = Key::of(&harmony("D", "harmonic minor").0);
        assert_eq!(
            names(d),
            [
                vec![57, 58, 57, 53],
                vec![53, 52, 53, 55, 53],
                vec![55, 52, 57, 53],
                vec![50, 46, 52, 45]
            ]
        );
        assert_eq!(names(d.major())[0], [57, 59, 57, 54]);
        for b in REFRAIN {
            // whole bars: from LOCK to the crash without a hole, and the last note is short
            let mut at = 0.0;
            for n in b.notes {
                assert_eq!(n.0, at);
                at += n.2;
            }
            assert_eq!(at, 2.0);
            assert_eq!(b.notes.last().unwrap().2, 0.25);
            assert!(b.owed != 1, "nobody plays home before the K.O.");
        }
    }

    /// In every key the horn has all of the refrain, and in every mode it ends where it should.
    #[test]
    fn every_key_and_mode_fits_the_horn() {
        for key in ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"] {
            for (mode, third) in [
                ("major", 4),
                ("minor", 3),
                ("harmonic minor", 3),
                ("dorian", 3),
                ("mixolydian", 4),
            ] {
                let k = Key::of(&harmony(key, mode).0);
                assert!(k.at(-2) >= 44 && k.at(6) <= 70, "{key} {mode}");
                assert_eq!(k.at(3) - k.at(1), third);
                assert_eq!((k.at(8), k.at(-2)), (k.home + 12, k.home - 5));
            }
        }
        assert_eq!(
            [into(57, (60, 80)), into(57, (28, 45)), into(57, (40, 70))],
            [69, 45, 57]
        );
    }

    /// The Habanera goes down by half steps from home to the 4, without a hole, and stops before the third.
    #[test]
    fn the_habanera_walks_down() {
        let mut at = 0.0;
        for (b, _, long) in HABANERA {
            assert!((b - at).abs() < 1e-9, "{b}");
            at += long;
        }
        assert!((at - 5.0).abs() < 1e-9);
        assert!(HABANERA.windows(2).all(|w| (0..=1).contains(&(w[0].1 - w[1].1))));
        assert_eq!((HABANERA[0].1, HABANERA[11].1), (12, 5));
    }
}
