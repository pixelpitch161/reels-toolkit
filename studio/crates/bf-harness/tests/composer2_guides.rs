//! Composer 2, stage 6: a whole written fight on a theme of each family, so each family's style guide (its tune
//! rhythms, bass line, chord rhythm, drum groove and middle section) is held to the rules of the pilot, for both
//! fighters.

mod written;

/// One test a family: both fighters of a fight on one of its themes.
macro_rules! families {
    ($($test:ident: $theme:literal, $a:literal v $b:literal,)*) => {
        $(
            #[test]
            fn $test() {
                written::written_fight_holds_on($theme, $a, $b);
                written::written_fight_holds_on($theme, $b, $a);
            }
        )*
    };
}

families! {
    latin: "mambo", "TRUMPET" v "PIANO",
    jazz: "big_band_swing", "TENOR SAX" v "DRUMS",
    rock: "glam_stomp", "ELECTRIC" v "DRUMS",
    orchestral: "heroic_fanfare", "VIOLIN" v "TIMPANI",
    electronic: "dark_disco", "SYNTH" v "BASS GUITAR",
    folk: "klezmer", "CLARINET" v "ACCORDION",
    marching: "big_top", "SNARE DRUM" v "SOUSAPHONE",
}
