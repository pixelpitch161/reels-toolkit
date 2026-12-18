//! What is left of the first composer (milestone 5), which wrote a fighter's line and victory solo from its
//! personality: the melody style a fight gets when none is chosen, and the eighths a fighter's line is kept in.
//! Composer 2 ([`crate::composer2`]) writes every fighter's part now; a style is a lean of its writer.

use bf_core::rng::Generator;
use bf_sound::music::Style;

/// Notes a bar of a fighter's line ([`bf_sound::music::timeline::ComposedPart`]): 8ths.
pub const PER_BAR: usize = 8;

/// The seed of one side's stream of picks (2: the style's).
fn seed_of(seed: u64, side: usize) -> u64 {
    seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(side as u64 * 7919 + 17)
        & 0xFFFF_FFFF_FFFF
}

/// The melody style a fight on `theme` gets when none is chosen (the Music panel's "Auto"): one of the styles
/// that suit the theme's family, picked with the fight's music seed, the same for both fighters. A new seed is a
/// new pick; the fight file then stores the style's name, so the fight keeps it.
pub fn pick_style(theme: &str, music_seed: u64) -> Style {
    let list = crate::themes::family::styles_of(theme);
    // (the stream the first composer gave the pick, so a fight keeps the style it had)
    let mut rng = Generator::new(seed_of(music_seed, 2) ^ 0x0057_171E);
    list[pick(&mut rng, list.len())]
}

/// A pick of one of `n` things.
fn pick(rng: &mut Generator, n: usize) -> usize {
    if n <= 1 { 0 } else { rng.integers(n as u64) as usize }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Auto picks one of the theme's styles with the music seed: the same for the same seed, and over a few seeds
    /// every style of the list.
    #[test]
    fn auto_picks_from_the_themes_styles() {
        for theme in [
            "mambo",
            "hot_jazz",
            "stadium_rock",
            "starfighter",
            "dubstep",
            "klezmer",
            "big_top",
        ] {
            let list = crate::themes::family::styles_of(theme);
            let picks: Vec<Style> = (0..64).map(|seed| pick_style(theme, seed)).collect();
            for (seed, s) in picks.iter().enumerate() {
                assert!(list.contains(s), "{theme}, seed {seed}: {s:?}");
                assert_eq!(pick_style(theme, seed as u64), *s);
            }
            for s in list {
                assert!(picks.contains(s), "{theme}: {s:?} is never picked in 64 seeds");
            }
        }
    }
}
