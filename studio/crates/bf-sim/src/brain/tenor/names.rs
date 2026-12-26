//! What is left of a name when the goose has been at it: for every fighter the name on the score board after each letter
//! it takes, one letter less every time (blanks, dots and dashes do not count). Worked out by hand for the word they end in, and every step on the way
//! was read aloud first, so none of them says something it should not. TRUMPET ends as RUMP.

/// The names as the score board writes them, and what each becomes.
const LEFT: &[(&str, &[&str])] = &[
    ("ACCORDION", &["ACORDION", "ACORDON", "ACORON", "ACORN"]),
    ("ACOUSTIC", &["COUSTIC", "OUSTIC", "OUSTI", "OUST"]),
    (
        "ALTO CLARINET",
        &["ALO CLARINET", "AL CLARINET", "AL CLARNET", "AL CLARET"],
    ),
    ("ALTO SAX", &["ALT SAX", "AL SAX", "A SAX"]),
    ("BAGPIPES", &["BAGPIES", "AGPIES", "APIES", "APES"]),
    ("BARI SAX", &["BAR SAX", "BAR AX", "BAR X"]),
    ("BARITONE HORN", &["BARIONE HORN", "BARONE HORN", "BARON HORN"]),
    (
        "BASS CLARINET",
        &["BASS CLARINE", "BASS LARINE", "BASS LAINE", "BASS LINE"],
    ),
    ("BASS DRUM", &["BASS RUM", "BASS UM"]),
    ("BASS FLUTE", &["BASS FLUE", "BASS FLU"]),
    ("BASS GUITAR", &["BASS GUTAR", "BASS GUTA", "BASS GUT"]),
    ("BASS OBOE", &["BASS OBE"]),
    ("BASS RECORDER", &["BASS REORDER", "BASS EORDER", "BASS ORDER"]),
    ("BASS SAX", &["BASS AX", "BASS A", "BASS"]),
    (
        "BASS TROMBONE",
        &["BASS TOMBONE", "BASS TOMBNE", "BASS TOMBE", "BASS TOMB"],
    ),
    ("BASS TRUMPET", &["BASS RUMPET", "BASS UMPET", "BASS MPET", "BASS PET"]),
    ("BASSOON", &["BASOON", "BSOON", "SOON"]),
    ("CELLO", &["ELLO", "ELO", "LO"]),
    ("CIMBASSO", &["CIMBASO", "CIMBAO", "CIBAO", "CIAO"]),
    ("CLARINET", &["CLARNET", "CLARET"]),
    (
        "CONTRA-ALTO CL.",
        &["CNTRA-ALTO CL.", "CTRA-ALTO CL.", "CTR-ALTO CL.", "CTR-ALT CL."],
    ),
    ("CONTRABASS", &["CONRABASS", "CONABASS", "CONBASS", "ONBASS"]),
    (
        "CONTRABASS CLARINET",
        &[
            "CONTRABASS CLARNET",
            "CONTRABASS CLARET",
            "CONTRABASS CARET",
            "CONTRABASS CART",
        ],
    ),
    ("CONTRABASSOON", &["CONRABASSOON", "CONABASSOON", "CONBASSOON"]),
    ("CORNET", &["CORNE", "CORN"]),
    ("DRUMS", &["DRUM", "DUM", "UM"]),
    ("ELECTRIC", &["ELCTRIC", "ECTRIC", "ETRIC", "ERIC"]),
    ("ENGLISH HORN", &["NGLISH HORN", "GLISH HORN", "LISH HORN", "ISH HORN"]),
    ("EUPHONIUM", &["UPHONIUM", "UPHONIM", "UPHONI"]),
    ("FLUGELHORN", &["FUGELHORN", "FUELHORN"]),
    ("FLUTE", &["LUTE", "UTE"]),
    ("FRENCH HORN", &["FRENCH HON"]),
    ("GLOCKENSPIEL", &["GLOCKENPIEL", "GLOCKENPIE"]),
    ("HARP", &["HAR", "HA"]),
    ("MARIMBA", &["MARMBA", "MAMBA", "MAMA"]),
    ("MELLOPHONE", &["MELOPHONE", "MEOPHONE", "MEPHONE"]),
    ("MIC", &["MI"]),
    ("OBOE", &["BOE", "BO"]),
    ("OCTOBASS", &["CTOBASS", "TOBASS", "TOBSS", "TOSS"]),
    ("OPHICLEIDE", &["PHICLEIDE", "HICLEIDE", "HICLIDE"]),
    ("ORGAN", &["ORAN", "RAN"]),
    ("PIANO", &["PANO", "PNO", "NO"]),
    ("PICCOLO", &["PICOLO", "PIOLO", "POLO"]),
    ("SARRUSOPHONE", &["SARUSOPHONE", "SAUSOPHONE", "SASOPHONE"]),
    ("SNARE DRUM", &["NARE DRUM", "ARE DRUM", "REDRUM"]),
    ("SOPRANO SAX", &["SOPRNO SAX", "SOPRO SAX", "SPRO SAX", "PRO SAX"]),
    ("SOPRILLO SAX", &["SOPRILL SAX", "SPRILL SAX", "SPILL SAX", "PILL SAX"]),
    ("SOUSAPHONE", &["SOUAPHONE", "SOUPHONE", "SOUPONE"]),
    (
        "SUB-CONTRABASS SAX",
        &[
            "SUB-CONTRABAS SAX",
            "SUB-CONTRABA SAX",
            "SUB-CONTRAB SAX",
            "SUB-CONTRA SAX",
        ],
    ),
    ("SYNTH", &["SYTH", "STH", "SH"]),
    ("TARGET DUMMY", &["TARGET DUMY", "TARGET DUM"]),
    ("TENOR SAX", &["TENO SAX", "TEN SAX"]),
    ("TIMPANI", &["TIMPAN", "IMPAN", "IPAN", "PAN"]),
    ("TROMBONE", &["TOMBONE", "TOBONE", "TBONE", "BONE"]),
    ("TRUMPET", &["RUMPET", "RUMPE", "RUMP"]),
    ("TUBA", &["TUB"]),
    ("TURNTABLES", &["TURNTALES", "TURTALES", "TURTLES"]),
    ("UKULELE", &["UKULEE", "UKULE", "KULE"]),
    ("VIBRAPHONE", &["VIBAPHONE", "VIAPHONE", "VIPHONE"]),
    ("VIOLA", &["IOLA", "OLA", "LA"]),
    ("VIOLIN", &["VILIN", "VIIN", "VIN"]),
];

/// What the score board calls the fighter with this roster name (`bf_picture::names::hud`).
pub fn board(roster_name: &str) -> &str {
    match bf_core::roster::shown_name(roster_name) {
        "CONTRA-ALTO CLARINET" => "CONTRA-ALTO CL.",
        name => name,
    }
}

/// The letters of a name, without blanks, dots and dashes.
fn letters(name: &str) -> Vec<char> {
    name.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The letter that `from` has and `to` has not.
pub fn taken(from: &str, to: &str) -> char {
    let (a, b) = (letters(from), letters(to));
    let i = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(b.len());
    a.get(i).copied().unwrap_or('?')
}

/// The name of the fighter called `roster_name` after each theft. One that is not in the table loses its first letters,
/// as long as four are left.
pub fn left(roster_name: &str) -> Vec<String> {
    let name = board(roster_name);
    if let Some((_, l)) = LEFT.iter().find(|(n, _)| *n == name) {
        return l.iter().map(|s| (*s).to_string()).collect();
    }
    let n = letters(name).len();
    let mut now = name.to_string();
    let mut out = Vec::new();
    for _ in 0..n.saturating_sub(4).min(3) {
        now = now.chars().skip(1).collect::<String>().trim_start().to_string();
        out.push(now.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theft_takes_one_letter_and_keeps_the_order() {
        for (name, l) in LEFT {
            let mut was = (*name).to_string();
            for now in *l {
                let (a, b) = (letters(&was), letters(now));
                assert_eq!(a.len(), b.len() + 1, "{name}: {was} to {now}");
                let c = taken(&was, now);
                let i = (0..a.len()).find(|&i| {
                    let mut x = a.clone();
                    x.remove(i);
                    x == b
                });
                assert!(i.is_some_and(|i| a[i] == c), "{name}: {was} to {now} by {c}");
                was = (*now).to_string();
            }
        }
        assert_eq!(left("TRUMPET").last().map(String::as_str), Some("RUMP"));
        assert_eq!(left("HORN"), ["FRENCH HON"]);
        assert_eq!(left("SOMETHING NEW"), ["OMETHING NEW", "METHING NEW", "ETHING NEW"]);
    }

    #[test]
    fn no_step_says_what_it_should_not() {
        for (name, l) in LEFT {
            for now in *l {
                for word in now.split([' ', '-']) {
                    assert!(
                        !["TRUMP", "ASS", "CLINT", "HOR", "TIT", "CUM"].contains(&word),
                        "{name}: {now}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_fighter_of_the_roster_is_in_the_table() {
        for cfg in &crate::testing::roster() {
            let name = board(&cfg.name);
            assert!(LEFT.iter().any(|(n, _)| *n == name), "{name}");
        }
    }
}
