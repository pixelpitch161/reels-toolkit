//! Starters for every ordered pair of kit fighters, the series' handicaps and theme compatibility (milestone 3 Task
//! 59): every pair's starter is a fight the Studio accepts; the kit pairs start from their fight files in both
//! orders; every fighter has its home config.

use bf_content::{available, home_config, kit_pair_fights, pair_rules, starter, themes_for, validate};
use bf_core::fightfile::FightFile;

/// The themes every pair is offered but those whose bed has no `boom` (nor a `trailer_hit`).
const NO_BOOM: [&str; 2] = ["dark_disco", "heist"];

/// The fighters whose part plays the bed's `boom` (the HORN when the bed has no `trailer_hit`).
const PLAYS_A_BOOM: [&str; 6] = ["TROMBONE", "ORGAN", "TUBA", "EUPHONIUM", "HORN", "BARI SAX"];

/// Every ordered pair of two different kit fighters.
fn ordered_pairs() -> Vec<(&'static str, &'static str)> {
    let names = available();
    let mut out = Vec::new();
    for &a in &names {
        for &b in &names {
            if a != b {
                out.push((a, b));
            }
        }
    }
    out
}

/// What every starter sets on top of the fight it begins from.
fn as_a_starter(mut ff: FightFile, left: &str, right: &str) -> FightFile {
    ff.app_version = env!("CARGO_PKG_VERSION").to_string();
    ff.seed = None;
    ff.series_tag = None;
    ff.picture.fx_seed = None;
    ff.pair_rules = pair_rules(left, right);
    ff.captions = bf_content::draft_captions(left, right);
    ff
}

#[test]
fn every_ordered_pair_has_a_starter_the_studio_accepts() {
    let names = available();
    assert_eq!(
        names.len(),
        30 + bf_content::fighters::NEW.len(),
        "the kit's 20, the older ten and the fighters made from scratch offered: the whole roster"
    );
    let pairs = ordered_pairs();
    assert_eq!(pairs.len(), names.len() * (names.len() - 1));
    let mut problems = Vec::new();
    for &(a, b) in &pairs {
        let ff = match starter(a, b) {
            Ok(ff) => ff,
            Err(e) => {
                problems.push(format!("{a} vs {b}: {e}"));
                continue;
            }
        };
        if ff.fighters != [a, b] {
            problems.push(format!("{a} vs {b}: fighters {:?}", ff.fighters));
        }
        if let Err(e) = validate(&ff) {
            problems.push(format!("{a} vs {b}: {e}"));
        }
        if !themes_for(a, b).contains(&ff.music.theme.as_str()) {
            problems.push(format!("{a} vs {b}: theme {} is not offered", ff.music.theme));
        }
        match FightFile::parse(&ff.to_toml()) {
            Ok(back) if back == ff => {}
            Ok(_) => problems.push(format!("{a} vs {b}: the written file reads back as another fight")),
            Err(e) => problems.push(format!("{a} vs {b}: the written file: {e}")),
        }
    }
    assert!(
        problems.is_empty(),
        "{} of 552:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// The 17 kit pairs (18 configs: HORN and TROMBONE have two) start from their fight files in both orders: the
/// series' handicap and damage scale, swapped with the sides.
#[test]
fn the_kit_pairs_start_from_their_fight_files_in_both_orders() {
    let fights = kit_pair_fights();
    assert_eq!(fights.len(), 18);
    let mut pairs: Vec<[String; 2]> = fights
        .iter()
        .map(|(_, ff)| {
            let mut p = [ff.fighters[0].clone(), ff.fighters[1].clone()];
            p.sort();
            p
        })
        .collect();
    pairs.sort();
    pairs.dedup();
    assert_eq!(pairs.len(), 17, "the kit pairs");
    for (pair, ff) in &fights {
        let (a, b) = (ff.fighters[0].as_str(), ff.fighters[1].as_str());
        assert_eq!(
            ff.pair_rules,
            pair_rules(a, b),
            "{pair}: the fight file's rules are the series' table"
        );
        let got = starter(a, b).unwrap_or_else(|e| panic!("{pair}: {e}"));
        assert_eq!(got, as_a_starter((*ff).clone(), a, b), "{pair} as written");
        assert_eq!(
            (got.handicap.clone(), got.dmg_scale),
            (ff.handicap.clone(), ff.dmg_scale)
        );
        // the other order: the pair's other config when it has one (HORN and TROMBONE), else this one swapped
        let other = fights
            .iter()
            .find(|(_, o)| o.fighters == [b, a])
            .map(|(_, o)| (*o).clone());
        let want = other.unwrap_or_else(|| {
            let mut s = (*ff).clone();
            s.fighters.reverse();
            s.handicap.reverse();
            s
        });
        let got = starter(b, a).unwrap_or_else(|e| panic!("{pair} swapped: {e}"));
        assert_eq!(got, as_a_starter(want, b, a), "{pair} swapped");
    }
    // the two configs of HORN and TROMBONE, each from its own left fighter
    assert_eq!(starter("HORN", "TROMBONE").unwrap().music.chords_tail.len(), 5);
    assert_eq!(starter("TROMBONE", "HORN").unwrap().music.chords_tail.len(), 1);
    // the series' handicap, swapped with the sides
    assert_eq!(starter("FLUTE", "CLARINET").unwrap().handicap, [5.3, 0.36]);
    assert_eq!(starter("CLARINET", "FLUTE").unwrap().handicap, [0.36, 5.3]);
    assert_eq!(starter("OBOE", "CLARINET").unwrap().handicap, [1.0, 1.0]);
    assert_eq!(starter("OBOE", "CLARINET").unwrap().dmg_scale, 0.55);
}

/// Every fighter's home config: the older fighters start from their own episode's config, the fighters made from
/// scratch from their own row or FLUTE's.
#[test]
fn every_fighter_has_its_home_config() {
    // the older fighters offered (no kit config of their own) borrow FLUTE's home config
    let older: Vec<&str> = available()
        .into_iter()
        .filter(|n| bf_content::fighters::OLDER.contains(n))
        .collect();
    assert_eq!(
        older.len(),
        10,
        "TURNTABLES, BARI SAX, SYNTH, BAGPIPES, VIOLA, UKULELE, VIOLIN, HARP, ACCORDION and DRUMS"
    );
    // the older fighters start from their own episode's config (its newest one whose theme is offered), else FLUTE's
    let ported = bf_content::theme_names();
    for (name, episodes) in [
        ("BAGPIPES", &[("bagpipes_vs_accordion", "sea_shanty")][..]),
        ("ACCORDION", &[("bagpipes_vs_accordion", "sea_shanty")]),
        (
            "BARI SAX",
            &[
                ("barisax_vs_bassclarinet", "industrial"),
                ("bassoon_vs_barisax", "ska_punk"),
            ],
        ),
        ("SYNTH", &[("turntables_vs_synth", "dark_breakbeat")]),
        ("TURNTABLES", &[("turntables_vs_synth", "dark_breakbeat")]),
        ("VIOLA", &[("viola_vs_violin", "orchestral_drill")]),
        (
            "VIOLIN",
            &[
                ("viola_vs_violin", "orchestral_drill"),
                ("drums_vs_violin", "balkan_fire"),
            ],
        ),
        ("UKULELE", &[("ukulele_vs_acoustic", "spaghetti_western")]),
        ("HARP", &[("organ_vs_harp", "gothic_horror")]),
        ("DRUMS", &[("drums_vs_violin", "balkan_fire")]),
    ] {
        assert!(older.contains(&name), "{name}");
        let want = episodes
            .iter()
            .find(|(_, theme)| ported.contains(theme))
            .map_or(home_config("FLUTE"), |(pair, _)| Some(*pair));
        assert_eq!(home_config(name), want, "{name}");
    }
    // a pair with an episode config starts from its music in both orders, with a neutral handicap
    for (a, b, theme) in [
        ("BAGPIPES", "ACCORDION", "sea_shanty"),
        ("ORGAN", "HARP", "gothic_horror"),
        ("TURNTABLES", "SYNTH", "dark_breakbeat"),
        ("UKULELE", "ACOUSTIC", "spaghetti_western"),
        ("VIOLA", "VIOLIN", "orchestral_drill"),
        ("DRUMS", "VIOLIN", "balkan_fire"),
        ("TUBA", "FLUTE", "villain_march"),
        ("BASSOON", "BARI SAX", "ska_punk"),
        ("BARI SAX", "BASS CLARINET", "industrial"),
        ("CONTRABASS CLARINET", "FLUTE", "industrial"),
        ("CONTRABASSOON", "BASSOON", "industrial"),
        ("BASS SAX", "TUBA", "hot_jazz"),
    ] {
        if !ported.contains(&theme) {
            continue;
        }
        for (l, r) in [(a, b), (b, a)] {
            let ff = starter(l, r).unwrap_or_else(|e| panic!("{l} vs {r}: {e}"));
            assert_eq!(ff.music.theme, theme, "{l} vs {r}");
            assert_eq!(ff.handicap, [1.0, 1.0], "{l} vs {r}");
        }
    }
    assert_eq!(starter("BAGPIPES", "ACCORDION").unwrap().tempo_bpm, 122.0);
    assert_eq!(
        starter("UKULELE", "ACOUSTIC").unwrap().music.roles["ACOUSTIC"],
        "rhythm"
    );
    // a fighter made from scratch with no home of its own (no kit config, no episode row) borrows FLUTE's home
    // config; CONTRABASS CLARINET has its own row (against FLUTE, in industrial), CONTRABASSOON too (against
    // BASSOON, in industrial), BASS SAX too (against TUBA, in hot jazz)
    for name in bf_content::fighters::NEW
        .iter()
        .filter(|n| !["CONTRABASS CLARINET", "CONTRABASSOON", "BASS SAX"].contains(*n))
    {
        assert_eq!(home_config(name), home_config("FLUTE"), "{name}");
    }
    assert_eq!(home_config("CONTRABASS CLARINET"), Some("contrabassclarinet_vs_flute"));
    assert_eq!(home_config("CONTRABASSOON"), Some("contrabassoon_vs_bassoon"));
    assert_eq!(home_config("BASS SAX"), Some("basssax_vs_tuba"));
}

/// Ruling M3-R2: a pair with a fighter whose part plays a boom is offered neither `dark_disco` nor `heist`; every
/// other pair is offered every theme; `validate` refuses a theme left out, in Review Focus 1's words.
#[test]
fn themes_for_leaves_out_exactly_the_themes_without_a_boom() {
    let all = bf_content::theme_names();
    for (a, b) in ordered_pairs() {
        let booms = PLAYS_A_BOOM.contains(&a) || PLAYS_A_BOOM.contains(&b);
        let want: Vec<&str> = all
            .iter()
            .copied()
            .filter(|t| !(booms && NO_BOOM.contains(t)))
            .collect();
        assert_eq!(themes_for(a, b), want, "{a} vs {b}");
    }
    let mut ff = starter("PIANO", "TUBA").expect("piano vs tuba");
    for theme in NO_BOOM {
        ff.music.theme = theme.to_string();
        ff.music.theme_options.clear();
        let display = bf_content::themes::theme(theme).expect("the theme").display();
        assert_eq!(
            validate(&ff).map_err(|e| e.to_string()),
            Err(format!(
                "music.theme: {display} has no boom (a big drum hit), which the TUBA's part plays; pick another theme"
            ))
        );
    }
    let mut ff = starter("PIANO", "FLUTE").expect("piano vs flute");
    for theme in NO_BOOM {
        ff.music.theme = theme.to_string();
        assert_eq!(validate(&ff), Ok(()), "{theme}");
    }
}
