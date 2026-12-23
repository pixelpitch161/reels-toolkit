//! The saved level of every fighter under the Composed arrangement (sound upgrade, M1), and what its sound is made
//! of. Written by `ballfight levels --write`, never by hand: each fighter is rendered against the same reference
//! fight and measured ([`bf_sound::heard`]).
//!
//! - `gain`: the bus gain that puts the fighter [`bf_sound::polish::OVER_BAND`] dB over the reference band as small
//!   speakers give it.
//! - `rumble`: the part of its energy under 200 Hz, before any treatment. Over 0.5 it is a low instrument: its
//!   lows are made audible on a phone (M2), it sends little to the room, and as the bass it takes the band's bass
//!   layers' place (C6).
//! - `piercing`: the part of its energy between 2 and 6 kHz. Over 0.25 its highs are tamed (M3).

/// A fighter's saved level and make-up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    pub gain: f64,
    pub rumble: f64,
    pub piercing: f64,
}

impl Saved {
    /// A low instrument (M2, C6).
    pub fn low(&self) -> bool {
        self.rumble > 0.5
    }

    /// A piercing instrument (M3).
    pub fn piercing(&self) -> bool {
        self.piercing > 0.25
    }
}

/// The saved level of fighter `name`, if it has one (a fighter added since the table was written has none, and
/// plays at its part's own bus gain until the table is written again).
pub fn of(name: &str) -> Option<Saved> {
    LEVELS
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|&(_, gain, rumble, piercing)| Saved { gain, rumble, piercing })
}

/// The line the table starts after and the one it ends before, for `ballfight levels --write`.
pub const TABLE_OPENS: &str = "pub const LEVELS: &[(&str, f64, f64, f64)] = &[";
pub const TABLE_CLOSES: &str = "];";

/// A row of the table as the source holds it.
pub fn row(name: &str, saved: Saved) -> String {
    format!(
        "    ({name:?}, {:.4}, {:.3}, {:.3}),",
        saved.gain, saved.rumble, saved.piercing
    )
}

/// `(fighter, gain, rumble, piercing)`, in roster order.
#[rustfmt::skip]
pub const LEVELS: &[(&str, f64, f64, f64)] = &[
    ("PIANO", 5.0251, 0.023, 0.019),
    ("DRUMS", 12.2331, 0.777, 0.035),
    ("VIOLIN", 2.5981, 0.002, 0.294),
    ("BAGPIPES", 3.3698, 0.000, 0.660),
    ("ACCORDION", 5.6913, 0.073, 0.092),
    ("TUBA", 3.3528, 0.703, 0.001),
    ("FLUTE", 4.1636, 0.000, 0.035),
    ("TROMBONE", 3.7010, 0.037, 0.015),
    ("HORN", 3.6561, 0.033, 0.008),
    ("ORGAN", 4.9596, 0.140, 0.127),
    ("HARP", 4.7057, 0.019, 0.009),
    ("UKULELE", 4.7851, 0.000, 0.209),
    ("ACOUSTIC", 6.6391, 0.157, 0.153),
    ("TRUMPET", 3.4566, 0.001, 0.393),
    ("TURNTABLES", 3.6133, 0.078, 0.029),
    ("SYNTH", 3.0830, 0.061, 0.047),
    ("CLARINET", 3.4599, 0.026, 0.018),
    ("OBOE", 3.1331, 0.000, 0.021),
    ("BASS CLARINET", 3.9923, 0.661, 0.003),
    ("EUPHONIUM", 4.2023, 0.036, 0.006),
    ("BASSOON", 3.2455, 0.003, 0.002),
    ("BARI SAX", 4.0163, 0.209, 0.006),
    ("VIOLA", 3.1302, 0.040, 0.056),
    ("ELECTRIC", 3.7136, 0.003, 0.141),
    ("CELLO", 3.9602, 0.316, 0.036),
    ("CONTRABASS", 6.6483, 0.750, 0.003),
    ("ALTO SAX", 3.6428, 0.014, 0.045),
    ("TENOR SAX", 3.2728, 0.058, 0.017),
    ("SOUSAPHONE", 4.8125, 0.754, 0.001),
    ("BASS DRUM", 1.6511, 0.989, 0.000),
    ("CORNET", 4.0624, 0.004, 0.034),
    ("CONTRABASS CLARINET", 4.1543, 0.670, 0.001),
    ("MARIMBA", 4.1753, 0.037, 0.004),
    ("PICCOLO", 3.6502, 0.001, 0.406),
    ("SOPRANO SAX", 3.5888, 0.000, 0.108),
    ("MELLOPHONE", 3.8906, 0.011, 0.034),
    ("TIMPANI", 5.8392, 0.733, 0.000),
    ("CONTRABASSOON", 4.0507, 0.015, 0.001),
    ("FLUGELHORN", 4.3585, 0.014, 0.007),
    ("SNARE DRUM", 9.9695, 0.212, 0.351),
    ("OCTOBASS", 9.0188, 0.924, 0.000),
    ("BASS GUITAR", 5.7464, 0.705, 0.002),
    ("OPHICLEIDE", 4.2289, 0.764, 0.004),
    ("BARITONE HORN", 4.1824, 0.060, 0.014),
    ("BASS SAX", 4.3330, 0.234, 0.002),
    ("ENGLISH HORN", 4.7884, 0.006, 0.004),
    ("SUB-CONTRABASS SAX", 4.0873, 0.714, 0.005),
    ("SOPRILLO SAX", 3.5241, 0.000, 0.370),
    ("BASS TRUMPET", 2.6055, 0.033, 0.049),
    ("VOICE", 2.0349, 0.001, 0.007),
    ("BASS RECORDER", 3.5063, 0.073, 0.045),
    ("CONTRA-ALTO CLARINET", 2.7996, 0.665, 0.011),
    ("CIMBASSO", 6.0649, 0.190, 0.014),
    ("BASS FLUTE", 3.4420, 0.014, 0.060),
    ("BASS TROMBONE", 6.5892, 0.188, 0.018),
    ("ALTO CLARINET", 4.5723, 0.070, 0.007),
    ("SARRUSOPHONE", 1.6561, 0.203, 0.046),
    ("GLOCKENSPIEL", 1.3241, 0.000, 0.016),
    ("BASS OBOE", 8.8721, 0.053, 0.002),
    ("VIBRAPHONE", 4.4273, 0.263, 0.006),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row is a roster fighter, once, with a gain above zero and shares that are shares.
    #[test]
    fn the_table_holds_roster_fighters() {
        for (i, &(name, gain, rumble, piercing)) in LEVELS.iter().enumerate() {
            assert!(
                crate::roster().iter().any(|f| f.name == name),
                "{name} is not in the roster"
            );
            assert!(LEVELS[..i].iter().all(|(n, ..)| *n != name), "{name} is listed twice");
            assert!(gain > 0.0 && gain.is_finite(), "{name}: gain {gain}");
            assert!(
                (0.0..=1.0).contains(&rumble) && (0.0..=1.0).contains(&piercing),
                "{name}"
            );
        }
        assert_eq!(of("no such fighter"), None);
        let saved = Saved {
            gain: 1.5,
            rumble: 0.61234,
            piercing: 0.0,
        };
        assert_eq!(row("TUBA", saved), "    (\"TUBA\", 1.5000, 0.612, 0.000),");
        assert!(saved.low() && !saved.piercing());
    }
}
