//! The fight file's tests: the example episode, round trips, every error text, the search key.

use super::*;

const EPISODE: &str = include_str!("../../../../fights/flute_vs_trombone.toml");

/// The example as milestones 1 and 2 wrote it (format 1), kept as it was.
const FORMAT1: &str = include_str!("flute_vs_trombone.format1.toml");

fn episode() -> FightFile {
    FightFile::parse(EPISODE).expect("the example fight file parses")
}

/// The example with `old` replaced by `new` (which must be there exactly once).
fn with(old: &str, new: &str) -> String {
    assert_eq!(EPISODE.matches(old).count(), 1, "{old:?} is in the example once");
    EPISODE.replace(old, new)
}

/// The error `text` gives, as one line.
fn parse_err(text: &str) -> String {
    let e = FightFile::parse(text)
        .expect_err("this fight file is rejected")
        .to_string();
    assert!(!e.contains('\n'), "one line: {e:?}");
    e
}

/// The roster as the content registry reports it, for `validate`.
fn names(n: &str) -> NameStatus {
    match n {
        "FLUTE" | "TROMBONE" | "TUBA" => NameStatus::Known,
        _ => NameStatus::Unknown,
    }
}

fn validate_err(ff: &FightFile) -> String {
    let e = ff
        .validate(&names)
        .expect_err("this fight file is rejected")
        .to_string();
    assert!(!e.contains('\n'), "one line: {e:?}");
    e
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn parses_the_episode() {
    let ff = episode();
    assert_eq!(ff.format, FIGHT_FORMAT);
    assert_eq!(ff.app_version, "0.1.0");
    assert_eq!(ff.fighters, strings(&["FLUTE", "TROMBONE"]));
    assert_eq!(ff.arena, "ring");
    assert_eq!(ff.handicap.len(), 2);
    assert_eq!(ff.handicap[0].to_bits(), 2.0f64.to_bits());
    assert_eq!(ff.handicap[1].to_bits(), 0.40f64.to_bits());
    assert_eq!(ff.dmg_scale.to_bits(), 1.0f64.to_bits());
    assert_eq!(ff.pair_rules.len(), 1);
    assert_eq!(ff.pair_rules["swat_cobras"], Value::Bool(true));
    assert_eq!(ff.tempo_bpm.to_bits(), 132.0f64.to_bits());
    assert_eq!(ff.seed, Some(392));
    assert_eq!(ff.series_tag.as_deref(), Some("BALLFIGHT #15"));
    let m = &ff.music;
    assert_eq!(m.theme, "big_top");
    assert_eq!(m.arrangement, "classic");
    assert_eq!(m.key, "E");
    assert_eq!(m.scale, "harmonic minor");
    assert_eq!(m.chords_intro, strings(&["Em", "B7"]));
    assert_eq!(m.chord_loop, strings(&["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]));
    assert_eq!(m.music_seed, 1);
    assert_eq!(m.roles.len(), 2);
    assert_eq!(m.roles["TROMBONE"], "bass");
    assert_eq!(m.roles["FLUTE"], "melody");
    assert_eq!(m.lines.len(), 1);
    let line = &m.lines["FLUTE"];
    assert_eq!(line.len(), 64);
    assert_eq!(&line[..8], &[76, 79, 83, 79, 76, 75, 76, 71].map(Some));
    assert_eq!(&line[56..], &[78, 75, 71, 75, 78, 81, 83, 75].map(Some));
    assert_eq!(line.iter().map(|n| n.unwrap()).sum::<i32>(), 5087); // Python: sum(LINES["FLUTE"])
    let flute = &m.solos["FLUTE"];
    assert_eq!(flute.len(), 15);
    assert_eq!(flute[0], (0.0, SoloNote::Note(83), 0.5));
    assert_eq!(flute[14], (6.0, SoloNote::Note(76), 1.5));
    let trombone = &m.solos["TROMBONE"];
    assert_eq!(trombone.len(), 22);
    assert_eq!(trombone[9], (5.0, SoloNote::Note(60), 0.75));
    assert_eq!(trombone[21], (11.0, SoloNote::Note(45), 1.0));
    assert_eq!(m.title_hits["FLUTE"], vec![76, 79, 83, 84, 86, 87, 88]);
    assert_eq!(m.title_hits["TROMBONE"], vec![40, 52]);
    assert_eq!(ff.picture.shard_seed, 271);
    assert_eq!(ff.picture.fx_seed, Some(41));
    assert_eq!(ff.fx_seed(), 41);
    let c = &ff.captions;
    assert_eq!(
        c.caption,
        "The front row vs the back row 🪈🎺 Comment the next match-up 👇"
    );
    assert!(c.instagram.starts_with("#ballfight #flute") && c.instagram.ends_with("#satisfying #music"));
    assert_eq!(
        c.tiktok,
        "#fyp #ballfight #flute #trombone #bandkid #musictok #pixelart #satisfying #bandtok #music"
    );
    assert_eq!(c.shorts.len(), 3);
    assert_eq!(c.shorts[0], "Flute vs Trombone: the front row fights back");
    assert!(m.chords_tail.is_empty() && m.mix.is_empty() && m.theme_options.is_empty());
    let p = &ff.picture;
    assert!(p.title_lines.is_empty() && p.title_balls.is_none() && p.middle.is_none());
    assert_eq!(ff.grid().n_bars, 34);
    assert_eq!(ff.chords(34), FightFile::parse(FORMAT1).unwrap().chords(34));
    assert_eq!(ff.validate(&names), Ok(()));
}

#[test]
fn to_toml_round_trips() {
    let ff = episode();
    let text = ff.to_toml();
    // the example is written in the canonical layout, so it comes back byte for byte
    assert_eq!(text, EPISODE);
    let back = FightFile::parse(&text).expect("to_toml output parses");
    assert_eq!(back, ff);
    assert_eq!(back.to_toml(), text);
}

#[test]
fn floats_round_trip_bit_for_bit() {
    let mut ff = episode();
    let odd = [
        0.1 + 0.2,
        1.0 / 3.0,
        5e-324,
        2.2250738585072014e-308,
        1.7976931348623157e308,
        1e16,
        123456789012345680.0,
        1e-7,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    for (i, x) in odd.iter().enumerate() {
        ff.pair_rules.insert(format!("odd_{i:02}"), Value::Float(*x));
    }
    ff.pair_rules.insert(
        "list".into(),
        Value::List(vec![
            Value::Int(-7),
            Value::Str("a \"q\" \\ \t é".into()),
            Value::Bool(false),
        ]),
    );
    ff.handicap = vec![0.1 + 0.2, 1.0 / 3.0];
    ff.dmg_scale = 0.7000000000000001;
    ff.tempo_bpm = 133.7704918032787;
    ff.music.solos.get_mut("FLUTE").unwrap()[3] = (1e-7, SoloNote::Note(81), 2.0 / 3.0);
    let back = FightFile::parse(&ff.to_toml()).expect("parses");
    assert_eq!(back, ff);
    for (i, x) in odd.iter().enumerate() {
        match &back.pair_rules[&format!("odd_{i:02}")] {
            Value::Float(y) => assert_eq!(y.to_bits(), x.to_bits(), "{x:?}"),
            v => panic!("{v:?}"),
        }
    }
    assert_eq!(back.handicap[0].to_bits(), (0.1f64 + 0.2).to_bits());
    assert_eq!(back.to_toml(), ff.to_toml());
}

#[test]
fn a_whole_number_is_accepted_where_a_decimal_is_expected() {
    let ff = FightFile::parse(&with("tempo_bpm = 132.0", "tempo_bpm = 132")).expect("parses");
    assert_eq!(ff.tempo_bpm.to_bits(), 132.0f64.to_bits());
    let ff = FightFile::parse(&with("handicap = [2.0, 0.4]", "handicap = [2, 0.4]")).expect("parses");
    assert_eq!(ff.handicap[0].to_bits(), 2.0f64.to_bits());
    let ff = FightFile::parse(&with("[0.0, 83, 0.5]", "[0, 83, 0.5]")).expect("parses");
    assert_eq!(ff.music.solos["FLUTE"][0], (0.0, SoloNote::Note(83), 0.5));
    // the canonical text writes it back as a decimal
    assert_eq!(ff.to_toml(), EPISODE);
}

#[test]
fn optional_settings_take_the_series_defaults() {
    let text = [
        "format = 2",
        "app_version = \"0.1.0\"",
        "fighters = [\"FLUTE\", \"TROMBONE\"]",
        "tempo_bpm = 132",
        "[music]",
        "theme = \"big_top\"",
        "key = \"E\"",
        "chords_intro = [\"Em\", \"B7\"]",
        "chord_loop = [\"Em\", \"Am\", \"B7\", \"Em\", \"C\", \"Am\", \"B7\", \"B7\"]",
        "music_seed = 7",
    ]
    .join("\n");
    let ff = FightFile::parse(&text).expect("parses");
    assert_eq!(ff.arena, "ring");
    assert_eq!(ff.handicap, vec![1.0, 1.0]);
    assert_eq!(ff.dmg_scale, 1.0);
    assert!(ff.pair_rules.is_empty());
    assert_eq!(ff.seed, None);
    assert_eq!(ff.series_tag, None);
    assert_eq!(ff.music.arrangement, "classic");
    assert_eq!(ff.music.scale, "minor");
    assert!(ff.music.roles.is_empty() && ff.music.lines.is_empty());
    assert!(ff.music.solos.is_empty() && ff.music.title_hits.is_empty());
    assert_eq!(ff.picture.shard_seed, 271);
    assert_eq!(ff.picture.fx_seed, None);
    // Python: sum(map(ord, 'FLUTE' + 'TROMBONE')) % 1000
    assert_eq!(ff.fx_seed(), 998);
    assert_eq!(ff.captions.caption, "");
    assert!(ff.captions.shorts.is_empty());
    // None stays None through the canonical text
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff));
}

#[test]
fn search_key_ignores_music() {
    let ff = episode();
    let key = ff.search_key(&[false, false]);
    assert!(!key.is_empty());
    let mut m = ff.clone();
    m.music.theme = "noir_jazz".into();
    m.music.key = "D".into();
    m.music.music_seed = 99;
    m.music.chord_loop[4] = "Am".into();
    m.music.roles.clear();
    m.seed = Some(7);
    m.captions.caption = "other".into();
    m.picture.fx_seed = None;
    m.series_tag = None;
    assert_eq!(
        m.search_key(&[false, false]),
        key,
        "music, seed, captions and picture do not feed the fight"
    );

    let changed = |f: &dyn Fn(&mut FightFile)| {
        let mut c = ff.clone();
        f(&mut c);
        c.search_key(&[false, false])
    };
    assert_ne!(changed(&|c| c.handicap[1] = 0.41), key);
    assert_ne!(changed(&|c| c.dmg_scale = 1.1), key);
    assert_ne!(changed(&|c| c.tempo_bpm = 120.0), key);
    assert_ne!(changed(&|c| c.fighters.reverse()), key, "sides");
    assert_ne!(changed(&|c| c.fighters[1] = "TUBA".into()), key);
    assert_ne!(changed(&|c| c.arena = "cage".into()), key);
    assert_ne!(
        changed(&|c| _ = c.pair_rules.insert("swat_cobras".into(), Value::Bool(false))),
        key
    );
    assert_ne!(changed(&|c| c.pair_rules.clear()), key);
    assert_ne!(changed(&|c| _ = c.pair_rules.insert("x".into(), Value::Int(1))), key);
    // an Int and a Float that are numerically equal are different rules
    let i = changed(&|c| _ = c.pair_rules.insert("n".into(), Value::Int(1)));
    let f = changed(&|c| _ = c.pair_rules.insert("n".into(), Value::Float(1.0)));
    assert_ne!(i, f);

    // a fighter whose notes are its weapon: the chord loop, key and music seed feed the fight
    let fed = ff.search_key(&[true, false]);
    assert_ne!(fed, key);
    let mut c = ff.clone();
    c.music.chord_loop[4] = "Am".into();
    assert_ne!(c.search_key(&[true, false]), fed);
    let mut c = ff.clone();
    c.music.key = "D".into();
    assert_ne!(c.search_key(&[true, false]), fed);
    let mut c = ff.clone();
    c.music.music_seed = 2;
    assert_ne!(c.search_key(&[true, false]), fed);
    let mut c = ff.clone();
    c.music.theme = "noir_jazz".into();
    assert_eq!(c.search_key(&[true, false]), fed, "the theme never feeds the fight");
}

#[test]
fn search_key_is_a_fixed_string() {
    // the same inputs give these bytes on any PC and any run
    assert_eq!(
        episode().search_key(&[false, false]),
        "fight-key 2;fighters=[5:FLUTE,8:TROMBONE];arena=4:ring;handicap=[4000000000000000,3fd999999999999a];\
         dmg_scale=3ff0000000000000;tempo_bpm=4060800000000000;pair_rules=[11:swat_cobras=b:true];music=none"
    );
    let fed = episode().search_key(&[false, true]);
    assert!(fed.ends_with(
        "music=[key=1:E;scale=14:harmonic minor;chords_intro=[2:Em,2:B7];\
         chord_loop=[2:Em,2:Am,2:B7,2:Em,1:C,2:Am,2:B7,2:B7];chords_tail=[];music_seed=1;lines=[]]"
    ));
    // Version 1 of the key, which milestone 2's shortlists were cached under, wrote the same string with
    // `fight-key 1` at its start and, when music fed the fight, no `chords_tail`: the version 2 key of a fight
    // is a new key (its shortlist is searched once more), and two fights share a version 2 key exactly when they
    // shared a version 1 key.
    let v1 = |key: &str| {
        key.replacen("fight-key 2;", "fight-key 1;", 1)
            .replacen(";chords_tail=[]", "", 1)
    };
    assert_eq!(
        v1(&episode().search_key(&[false, false])),
        "fight-key 1;fighters=[5:FLUTE,8:TROMBONE];arena=4:ring;handicap=[4000000000000000,3fd999999999999a];\
         dmg_scale=3ff0000000000000;tempo_bpm=4060800000000000;pair_rules=[11:swat_cobras=b:true];music=none"
    );
    assert!(v1(&fed).ends_with("chord_loop=[2:Em,2:Am,2:B7,2:Em,1:C,2:Am,2:B7,2:B7];music_seed=1;lines=[]]"));
    // separators inside names cannot fake another key
    let mut a = episode();
    a.fighters = strings(&["A,1:B", "C"]);
    let mut b = episode();
    b.fighters = strings(&["A", "B,1:C"]);
    assert_ne!(a.search_key(&[false, false]), b.search_key(&[false, false]));
}

#[test]
fn unknown_fighter() {
    let mut ff = episode();
    ff.fighters[1] = "KAZOO".into();
    assert_eq!(validate_err(&ff), r#"fighters[1]: "KAZOO" is not in the roster"#);
    // the file names KAZOO everywhere TROMBONE was (its music too), so only the roster can refuse it
    let text = EPISODE.replace("TROMBONE", "KAZOO");
    let parsed = FightFile::parse(&text).expect("the file itself is well formed");
    assert_eq!(validate_err(&parsed), r#"fighters[1]: "KAZOO" is not in the roster"#);
}

#[test]
fn the_same_fighter_twice() {
    let text = with(
        r#"fighters = ["FLUTE", "TROMBONE"]"#,
        r#"fighters = ["FLUTE", "FLUTE"]"#,
    );
    assert_eq!(parse_err(&text), r#"fighters[1]: "FLUTE" is already fighters[0]"#);
}

#[test]
fn one_fighter_or_three() {
    let text = with(r#"fighters = ["FLUTE", "TROMBONE"]"#, r#"fighters = ["FLUTE"]"#);
    assert_eq!(parse_err(&text), "fighters: 2 fighters needed, found 1");
    let text = with(
        r#"fighters = ["FLUTE", "TROMBONE"]"#,
        r#"fighters = ["FLUTE", "TROMBONE", "TUBA"]"#,
    );
    assert_eq!(parse_err(&text), "fighters: 2 fighters needed, found 3");
}

#[test]
fn format_newer_than_the_app() {
    let text = with("format = 2", "format = 3");
    assert_eq!(
        parse_err(&text),
        "format: this app reads fight files up to format 2 (this file is format 3)"
    );
    // a newer file is refused for its format, before any setting this app does not know
    let text = with("format = 2", "format = 7\nwings = true");
    assert_eq!(
        parse_err(&text),
        "format: this app reads fight files up to format 2 (this file is format 7)"
    );
    // and one built in code
    let mut ff = episode();
    ff.format = 3;
    assert_eq!(
        validate_err(&ff),
        "format: this app reads fight files up to format 2 (this file is format 3)"
    );
}

#[test]
fn format_zero_or_missing() {
    assert_eq!(
        parse_err(&with("format = 2", "format = 0")),
        "format: 0 is not a fight file format (they start at 1)"
    );
    assert_eq!(
        parse_err(&with("format = 2\n", "")),
        "format: missing (a fight file starts with format = 2)"
    );
    assert_eq!(
        parse_err(&with("format = 2", "format = -1")),
        "format: must be a whole number from 0 up, found -1"
    );
    assert_eq!(
        parse_err(&with("format = 2", "format = \"1\"")),
        "format: must be a whole number, found a text"
    );
}

#[test]
fn a_seven_chord_loop() {
    let text = with(
        r#"chord_loop = ["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]"#,
        r#"chord_loop = ["Em", "Am", "B7", "Em", "C", "Am", "B7"]"#,
    );
    assert_eq!(parse_err(&text), "music.chord_loop: 4 or 8 chords needed, found 7");
}

#[test]
fn an_unparseable_chord() {
    let text = with(
        r#"chord_loop = ["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]"#,
        r#"chord_loop = ["Em", "Am", "H7", "Em", "C", "Am", "B7", "B7"]"#,
    );
    assert_eq!(
        parse_err(&text),
        r#"music.chord_loop[2]: "H7" is not a chord name (a root such as E, F# or Bb, then a quality)"#
    );
    let text = with(r#"chords_intro = ["Em", "B7"]"#, r#"chords_intro = ["Em", "B13"]"#);
    assert_eq!(
        parse_err(&text),
        r#"music.chords_intro[1]: "B13" is not a chord name (a root such as E, F# or Bb, then a quality)"#
    );
    let text = with(r#"key = "E""#, r#"key = "X""#);
    assert_eq!(
        parse_err(&text),
        r#"music.key: "X" is not a note name (A to G, then # or b)"#
    );
    let text = with(r#"scale = "harmonic minor""#, r#"scale = "harmonic""#);
    assert_eq!(parse_err(&text), r#"music.scale: "harmonic" is not a known scale"#);
}

#[test]
fn an_empty_file() {
    assert_eq!(parse_err(""), "format: missing (a fight file starts with format = 2)");
    assert_eq!(
        parse_err("\n\n  \n"),
        "format: missing (a fight file starts with format = 2)"
    );
}

#[test]
fn text_that_is_not_toml() {
    let e = parse_err("format = 1\nthis is not a fight file\n");
    assert!(e.starts_with("line 2: not TOML: "), "{e}");
    let e = parse_err("{\"format\": 1}");
    assert!(e.starts_with("line 1: not TOML: "), "{e}");
    let e = parse_err(&with("[captions]", "[captions"));
    assert!(e.contains(": not TOML: "), "{e}");
}

#[test]
fn a_wrong_type() {
    assert_eq!(
        parse_err(&with("tempo_bpm = 132.0", "tempo_bpm = \"fast\"")),
        "tempo_bpm: must be a number, found a text"
    );
    assert_eq!(
        parse_err(&with("seed = 392", "seed = 392.5")),
        "seed: must be a whole number, found a decimal"
    );
    assert_eq!(
        parse_err(&with("fighters = [\"FLUTE\", \"TROMBONE\"]", "fighters = \"FLUTE\"")),
        "fighters: must be a list, found a text"
    );
    assert_eq!(
        parse_err(&with("swat_cobras = true", "swat_cobras = { on = true }")),
        "pair_rules.swat_cobras: must be true or false, a number, a text or a list, found a table"
    );
    assert_eq!(
        parse_err(&with("[0.0, 83, 0.5]", "[0.0, 83]")),
        "music.solos.FLUTE[0]: must be [beat, note, beats] or, for a chord, [beat, [note, ...], beats]"
    );
    assert_eq!(
        parse_err(&with(
            "76, 79, 83, 79, 76, 75, 76, 71,",
            "76, 79, 83, 79, 76, 75, 76, 7.1,"
        )),
        "music.lines.FLUTE[7]: must be a MIDI note (0 to 127) or \"rest\", found a decimal"
    );
}

#[test]
fn a_rest_in_a_line() {
    let ff = FightFile::parse(&with(
        "76, 79, 83, 79, 76, 75, 76, 71,",
        "76, \"rest\", 83, 79, 76, 75, 76, 71,",
    ))
    .expect("parses");
    assert_eq!(ff.music.lines["FLUTE"][1], None);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff));
}

#[test]
fn a_negative_handicap() {
    let text = with("handicap = [2.0, 0.4]", "handicap = [2.0, -0.4]");
    assert_eq!(parse_err(&text), "handicap[1]: must be above 0, found -0.4");
    let text = with("handicap = [2.0, 0.4]", "handicap = [0, 0.4]");
    assert_eq!(parse_err(&text), "handicap[0]: must be above 0, found 0.0");
    let text = with("handicap = [2.0, 0.4]", "handicap = [nan, 0.4]");
    assert_eq!(parse_err(&text), "handicap[0]: must be above 0, found NaN");
}

#[test]
fn a_handicap_of_the_wrong_length() {
    let text = with("handicap = [2.0, 0.4]", "handicap = [2.0, 0.4, 1.0]");
    assert_eq!(
        parse_err(&text),
        "handicap: 2 numbers needed (one per fighter), found 3"
    );
    let text = with("handicap = [2.0, 0.4]", "handicap = [2.0]");
    assert_eq!(
        parse_err(&text),
        "handicap: 2 numbers needed (one per fighter), found 1"
    );
}

#[test]
fn unknown_settings_are_named() {
    assert_eq!(
        parse_err(&with("seed = 392", "seed = 392\ntempo = 120")),
        "tempo: unknown setting (check the spelling)"
    );
    assert_eq!(
        parse_err(&with("music_seed = 1", "music_seed = 1\nmusic_sead = 2")),
        "music.music_sead: unknown setting (check the spelling)"
    );
    assert_eq!(
        parse_err(&with("fx_seed = 41", "fx_seed = 41\nfx_sed = 41")),
        "picture.fx_sed: unknown setting (check the spelling)"
    );
    assert_eq!(
        parse_err(&with("[captions]", "[captions]\ntwitter = \"x\"")),
        "captions.twitter: unknown setting (check the spelling)"
    );
    assert_eq!(
        parse_err(&with("[picture]", "[pictures]")),
        "pictures: unknown setting (check the spelling)"
    );
}

#[test]
fn an_old_fight_bar_is_refused_by_name() {
    // #28 and #29 fought from bar 1 (no VS card): the Studio has one beat sheet, FIGHT! on bar 2
    assert_eq!(
        parse_err(&with("seed = 392", "seed = 392\nfight_bar = 1")),
        "fight_bar: FIGHT! is on bar 2 in every fight (the VS card on bar 0, the count-in on bar 1); an old \
         episode's FIGHT! bar is not a setting (found 1)"
    );
    assert!(parse_err(&with("seed = 392", "seed = 392\nfight_bar = 2")).starts_with("fight_bar: FIGHT! is on bar 2"));
    assert!(parse_err(&with("seed = 392", "seed = 392\nfight_bar = \"1\"")).ends_with("(found \"1\")"));
}

#[test]
fn a_roster_pin_is_refused_by_name() {
    // #40's sim pinned the BARI SAX's `steer` off for its own process: a fight file has today's roster only
    let text = with(
        "seed = 392",
        "seed = 392\nroster = { \"BARI SAX\" = { steer = false } }",
    );
    assert_eq!(
        parse_err(&text),
        "roster: every fight uses today's roster; a fight file cannot pin a fighter's numbers (found a table)"
    );
}

#[test]
fn a_missing_vs_card_is_refused_by_name() {
    let msg = "every fight opens on the VS card (bar 0); it cannot be left out (found false)";
    assert_eq!(
        parse_err(&with("[picture]", "[picture]\nvs_card = false")),
        format!("picture.vs_card: {msg}")
    );
    assert_eq!(
        parse_err(&with("seed = 392", "seed = 392\nvs_card = false")),
        format!("vs_card: {msg}")
    );
    // a format 1 file is refused the same way (an old timeline is no format's setting)
    let text = FORMAT1.replacen("seed = 392", "seed = 392\nfight_bar = 1", 1);
    assert!(parse_err(&text).starts_with("fight_bar: FIGHT! is on bar 2"));
}

#[test]
fn music_for_someone_not_fighting() {
    let text = with("FLUTE = \"melody\"", "TUBA = \"melody\"");
    assert_eq!(parse_err(&text), "music.roles.TUBA: TUBA is not one of the fighters");
    let text = with("TROMBONE = [40, 52]", "TROMBONE = [40, 152]");
    assert_eq!(
        parse_err(&text),
        "music.title_hits.TROMBONE[1]: 152 is not a MIDI note (0 to 127)"
    );
}

#[test]
fn other_values_out_of_range() {
    assert_eq!(
        parse_err(&with("tempo_bpm = 132.0", "tempo_bpm = 1e300")),
        "tempo_bpm: must be from 30 to 300, found 1e300"
    );
    assert_eq!(
        parse_err(&with("dmg_scale = 1.0", "dmg_scale = -1.0")),
        "dmg_scale: must be above 0, found -1.0"
    );
    assert_eq!(
        parse_err(&with("arena = \"ring\"", "arena = \"cage\"")),
        r#"arena: "cage" is not an arena (this app has: ring)"#
    );
    assert_eq!(
        parse_err(&with("arrangement = \"classic\"", "arrangement = \"remix\"")),
        r#"music.arrangement: "remix" is not an arrangement (this app has: classic, composed)"#
    );
    assert_eq!(
        parse_err(&with(r#"chords_intro = ["Em", "B7"]"#, r#"chords_intro = ["Em"]"#)),
        "music.chords_intro: 2 chords needed (the title card and the count-in), found 1"
    );
    assert_eq!(
        parse_err(&with("seed = 392", "seed = -392")),
        "seed: must be a whole number from 0 up, found -392"
    );
    assert_eq!(parse_err(&with("theme = \"big_top\"\n", "")), "music.theme: missing");
    assert_eq!(
        parse_err(&with("[music]", "[musik]")),
        "musik: unknown setting (check the spelling)"
    );
}

#[test]
fn no_input_text_panics() {
    // every prefix of the example, and of a few broken files, gives a result, never a panic
    let mut cut: Vec<usize> = EPISODE.char_indices().map(|(i, _)| i).collect();
    cut.push(EPISODE.len());
    for i in cut {
        let _ = FightFile::parse(&EPISODE[..i]);
    }
    for text in [
        "\u{0}",
        "format = 1\n[[music]]\n",
        "format = 9999999999999",
        "format = 1\nfighters = [[[]]]",
        "format = 2\n[music]\nmix = { a = [1] }\n",
        "format = 2\n[picture]\nmiddle = [[], []]\ntitle_balls = [[1, 2], 3]\n",
    ] {
        let _ = FightFile::parse(text);
    }
    let mut cut: Vec<usize> = FORMAT1.char_indices().map(|(i, _)| i).collect();
    cut.push(FORMAT1.len());
    for i in cut {
        let _ = FightFile::parse(&FORMAT1[..i]);
    }
}

// ---------------------------------------------------------------- format 2

/// The format 1 text with `old` replaced by `new` (which must be there exactly once).
fn with1(old: &str, new: &str) -> String {
    assert_eq!(
        FORMAT1.matches(old).count(),
        1,
        "{old:?} is in the format 1 example once"
    );
    FORMAT1.replace(old, new)
}

/// The rematch's settings (`projects/ballfight_horn_vs_trombone_rematch/episode.py`) as a format 2 text, from the
/// example: an 8-chord loop with a 5-bar tail, `MIX`, `TRAILER`, `MIDDLE`, and a line of an extra name.
fn format2_text() -> String {
    with(
        r#"chords_tail = []"#,
        r#"chords_tail = ["Dm", "Bb", "Gm", "A", "A"]"#,
    )
    .replace(
        "[music.mix]\n",
        "[music.mix]\n\"bass clarinet\" = [1.95, 0.25]\ntrombone = [2.3, 0.2]\n",
    )
    .replace("[music.theme_options]\n", "[music.theme_options]\nplugged = \"FLUTE\"\nsequel = true\n")
    .replace(
        "fx_seed = 41\n",
        "fx_seed = 41\ntitle_balls = [[74.0, 250.0, 54.0], [282.0, 396.0, 56.0]]\nmiddle = [\"REMATCH\", \"divider\"]\n",
    )
    .replace("[picture.title_lines]\n", "[picture.title_lines]\nFLUTE = [\"SILVER\", \"FLUTE\"]\n")
    .replace(
        "]\n\n[music.solos]",
        "]\n\"FLUTE THEME\" = [\n    76, 79, 83, 79, 76, 75, 76, 71,\n]\n\n[music.solos]",
    )
}

#[test]
fn a_format_1_file_reads_to_the_same_fight() {
    // The example as milestone 1 wrote it and as it is written now are one fight.
    let old = FightFile::parse(FORMAT1).expect("the format 1 example parses");
    assert_eq!(old, episode());
    // A format 1 file has no tail, no mix overrides, no theme options and no title opt-ins, and it is written
    // back as format 2 with the same grid and chords: that text is the format 2 example byte for byte.
    assert_eq!(old.format, FIGHT_FORMAT);
    assert!(old.music.chords_tail.is_empty() && old.music.mix.is_empty() && old.music.theme_options.is_empty());
    assert_eq!(old.to_toml(), EPISODE);
    let again = FightFile::parse(&old.to_toml()).unwrap();
    assert_eq!(again.grid(), old.grid());
    assert_eq!(again.chords(again.grid().n_bars), old.chords(old.grid().n_bars));
    // Its search key is the format 2 example's.
    for feeds in [[false, false], [true, false], [false, true]] {
        assert_eq!(old.search_key(&feeds), episode().search_key(&feeds));
    }
    // Reading writes nothing: the text is a `&str`, and the reader has no file to touch. Only the canonical
    // writer makes format 2 text, and only when it is asked to.
    assert!(FORMAT1.starts_with("format = 1\n"));
}

#[test]
fn a_format_1_file_cannot_hold_format_2_settings() {
    let text = with1("chord_loop = [", "chords_tail = []\nchord_loop = [");
    assert_eq!(
        parse_err(&text),
        "music.chords_tail: not a setting of format 1 fight files (it came in format 2: a file with it says format \
         = 2)"
    );
    let text = with1("[picture]\n", "[picture]\nmiddle = [\"REMATCH\", \"divider\"]\n");
    assert_eq!(
        parse_err(&text),
        "picture.middle: not a setting of format 1 fight files (it came in format 2: a file with it says format = \
         2)"
    );
    let text = with1("[picture]\n", "[music.mix]\ntrombone = [2.3, 0.2]\n\n[picture]\n");
    assert!(parse_err(&text).starts_with("music.mix: not a setting of format 1"));
    // A format 1 file with a 4-chord loop is fine: the loop's length is checked by the same rule in both.
    let text = with1(
        r#"chord_loop = ["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]"#,
        r#"chord_loop = ["Em", "Am", "B7", "B7"]"#,
    );
    assert_eq!(FightFile::parse(&text).unwrap().music.chord_loop.len(), 4);
}

#[test]
fn format_2_settings_read_and_write_back() {
    let text = format2_text();
    let ff = FightFile::parse(&text).expect("the format 2 text parses");
    let m = &ff.music;
    assert_eq!(m.chords_tail, strings(&["Dm", "Bb", "Gm", "A", "A"]));
    assert_eq!(m.mix["trombone"], (2.3, 0.2));
    assert_eq!(m.mix["bass clarinet"], (1.95, 0.25));
    assert_eq!(m.theme_options["sequel"], OptionValue::Bool(true));
    assert_eq!(m.theme_options["plugged"], OptionValue::Str("FLUTE".into()));
    assert_eq!(m.lines["FLUTE THEME"].len(), 8);
    let p = &ff.picture;
    assert_eq!(p.title_balls, Some([[74.0, 250.0, 54.0], [282.0, 396.0, 56.0]]));
    assert_eq!(p.middle, Some(("REMATCH".to_string(), Middle::Divider)));
    assert_eq!(p.title_lines["FLUTE"], ("SILVER".to_string(), "FLUTE".to_string()));
    // the canonical text, and back
    assert_eq!(ff.to_toml(), text);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff.clone()));
    // a turned word instead of the divider
    let mut turned = ff.clone();
    turned.picture.middle = Some(("BOUT 2".into(), Middle::Degrees(-12.5)));
    assert!(turned.to_toml().contains("middle = [\"BOUT 2\", -12.5]\n"));
    assert_eq!(FightFile::parse(&turned.to_toml()), Ok(turned));
    // the tail sits on the last bars: 34 bars are the intro, 27 bars of the loop, the tail
    let chords = ff.chords(34);
    assert_eq!(chords.len(), 34);
    assert_eq!(&chords[29..], &strings(&["Dm", "Bb", "Gm", "A", "A"])[..]);
    assert_eq!(&chords[..2], &strings(&["Em", "B7"])[..]);
    assert_eq!(chords[2 + 24..29], ff.music.chord_loop[..3]);
}

#[test]
fn format_2_settings_are_checked() {
    let text = format2_text();
    let bad = |old: &str, new: &str| {
        assert_eq!(text.matches(old).count(), 1, "{old:?}");
        parse_err(&text.replace(old, new))
    };
    assert_eq!(
        bad(
            r#"chords_tail = ["Dm", "Bb", "Gm", "A", "A"]"#,
            r#"chords_tail = ["Dm", "Bb", "Gm", "A", "A", "A", "A", "A", "A"]"#
        ),
        "music.chords_tail: at most 8 chords (the bars after the last whole loop), found 9"
    );
    assert_eq!(
        bad(r#""Gm", "A", "A"]"#, r#""Gm", "A", "Q"]"#),
        r#"music.chords_tail[4]: "Q" is not a chord name (a root such as E, F# or Bb, then a quality)"#
    );
    assert_eq!(
        bad("trombone = [2.3, 0.2]", "trombone = [2.3]"),
        "music.mix.trombone: must be [gain, reverb send]"
    );
    assert_eq!(
        bad("trombone = [2.3, 0.2]", "trombone = [-2.3, 0.2]"),
        "music.mix.trombone: the gain must be 0 or more, found -2.3"
    );
    assert_eq!(
        bad("trombone = [2.3, 0.2]", "trombone = [2.3, nan]"),
        "music.mix.trombone: the reverb send must be 0 or more, found NaN"
    );
    assert_eq!(
        bad("sequel = true", "sequel = [true]"),
        "music.theme_options.sequel: must be true or false, a number or a text, found a list"
    );
    assert_eq!(
        bad("sequel = true", "sequel = inf"),
        "music.theme_options.sequel: must be a finite number, found inf"
    );
    assert_eq!(
        bad("FLUTE = [\"SILVER\", \"FLUTE\"]", "TUBA = [\"BIG\", \"TUBA\"]"),
        "picture.title_lines.TUBA: TUBA is not one of the fighters"
    );
    assert_eq!(
        bad("FLUTE = [\"SILVER\", \"FLUTE\"]", "FLUTE = [\"SILVER\"]"),
        "picture.title_lines.FLUTE: must be two texts (the first line and the second)"
    );
    assert_eq!(
        bad("[282.0, 396.0, 56.0]]", "[282.0, 396.0, 0.0]]"),
        "picture.title_balls[1]: the radius must be above 0, found 0.0"
    );
    assert_eq!(
        bad("[282.0, 396.0, 56.0]]", "[282.0, 396.0]]"),
        "picture.title_balls: must be two balls, each [cx, cy, r]"
    );
    assert_eq!(
        bad(
            r#"middle = ["REMATCH", "divider"]"#,
            r#"middle = ["REMATCH", "diagonal"]"#
        ),
        r#"picture.middle: must be [word, "divider"] or [word, an angle in degrees]"#
    );
    assert_eq!(
        bad(r#"middle = ["REMATCH", "divider"]"#, r#"middle = ["", "divider"]"#),
        "picture.middle: the word needs a text"
    );
}

#[test]
fn a_4_chord_loop_and_the_lines_that_fit_it() {
    let four = with(
        r#"chord_loop = ["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]"#,
        r#"chord_loop = ["Em", "Am", "B7", "B7"]"#,
    );
    // the 64-note line is 16 a bar over 4 chords: it fits
    let ff = FightFile::parse(&four).expect("a 4-chord loop");
    assert_eq!(
        ff.chords(10),
        strings(&["Em", "B7", "Em", "Am", "B7", "B7", "Em", "Am", "B7", "B7"])
    );
    // a line must fill every bar of the loop with the same number of notes
    let text = with("    78, 75, 71, 75, 78, 81, 83, 75,\n", "    78, 75, 71, 75, 78, 81,\n");
    assert_eq!(
        parse_err(&text),
        "music.lines.FLUTE: 62 notes do not fit the 8-chord loop (every bar needs the same number of notes)"
    );
    let short = "FLUTE = [\n    76, 79, 83,\n]\n";
    let text = EPISODE.replacen(
        &EPISODE[EPISODE.find("FLUTE = [\n    76").unwrap()..EPISODE.find("\n[music.solos]").unwrap()],
        short,
        1,
    );
    assert_eq!(
        parse_err(&text),
        "music.lines.FLUTE: at least 8 notes needed (one a bar), found 3"
    );
    // an extra line is named after its fighter; any other name is refused
    let text = format2_text().replace("\"FLUTE THEME\" = [", "\"TUBA THEME\" = [");
    assert_eq!(
        parse_err(&text),
        "music.lines.TUBA THEME: TUBA THEME is not one of the fighters (an extra line is named after its fighter, \
         such as \"HORN THEME\")"
    );
    for name in ["FLUTEY", "FLUTE ", "FLUTE  "] {
        let text = format2_text().replace("\"FLUTE THEME\" = [", &format!("\"{name}\" = ["));
        assert!(
            parse_err(&text).starts_with(&format!("music.lines.{name}: ")),
            "{name:?}"
        );
    }
    assert!(is_extra_line("HORN THEME", "HORN") && !is_extra_line("HORN", "HORN"));
    assert!(!is_extra_line("HORNTHEME", "HORN") && !is_extra_line("HORN  ", "HORN"));
}

#[test]
fn search_key_counts_the_tail_only_when_music_feeds_the_fight() {
    let ff = episode();
    let mut tail = ff.clone();
    tail.music.chords_tail = strings(&["Am", "B7"]);
    assert_eq!(tail.search_key(&[false, false]), ff.search_key(&[false, false]));
    assert_ne!(tail.search_key(&[true, false]), ff.search_key(&[true, false]));
    assert!(tail.search_key(&[true, false]).contains(";chords_tail=[2:Am,2:B7];"));
    // the mix, the theme's options and the title card's opt-ins never feed the fight
    let mut other = ff.clone();
    other.music.mix.insert("trombone".into(), (2.3, 0.2));
    other
        .music
        .theme_options
        .insert("sequel".into(), OptionValue::Bool(true));
    other.picture.middle = Some(("REMATCH".into(), Middle::Divider));
    other.picture.title_balls = Some([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    other
        .picture
        .title_lines
        .insert("FLUTE".into(), ("A".into(), "B".into()));
    for feeds in [[false, false], [true, true]] {
        assert_eq!(other.search_key(&feeds), ff.search_key(&feeds));
    }
}

#[test]
fn check_line_is_the_line_check() {
    assert_eq!(check_line("FLUTE", &[Some(60); 64], 8), Ok(()));
    assert_eq!(check_line("HORN THEME", &[Some(60); 8], 4), Ok(()));
    assert_eq!(check_line("PIANO", &[Some(60), None, Some(62), None], 4), Ok(()));
    assert_eq!(
        check_line("FLUTE", &[Some(60); 30], 8).unwrap_err().to_string(),
        "music.lines.FLUTE: 30 notes do not fit the 8-chord loop (every bar needs the same number of notes)"
    );
    assert_eq!(
        check_line("FLUTE", &[Some(60); 3], 4).unwrap_err().to_string(),
        "music.lines.FLUTE: at least 4 notes needed (one a bar), found 3"
    );
    assert_eq!(
        check_line("FLUTE", &[Some(60), Some(128), None, None], 4)
            .unwrap_err()
            .to_string(),
        "music.lines.FLUTE[1]: 128 is not a MIDI note (0 to 127)"
    );
    // the fight file's own check says the same
    let text = with(
        "    78, 75, 71, 75, 78, 81, 83, 75,
",
        "    78, 75, 71, 75, 78, 81,
",
    );
    let mut short = episode().music.lines["FLUTE"].clone();
    short.truncate(62);
    assert_eq!(
        parse_err(&text),
        check_line("FLUTE", &short, 8).unwrap_err().to_string()
    );
}

#[test]
fn to_toml_writes_the_newest_format() {
    let mut ff = episode();
    ff.format = 1;
    assert!(ff.to_toml().starts_with(
        "format = 2
"
    ));
    assert_eq!(FightFile::parse(&ff.to_toml()).unwrap().format, FIGHT_FORMAT);
}

#[test]
fn mix_levels_have_bounds() {
    let mut ff = episode();
    ff.music.mix.insert("trombone".into(), (10.0, 1.0));
    assert_eq!(ff.validate(&names), Ok(()));
    ff.music.mix.insert("trombone".into(), (10.5, 0.2));
    assert_eq!(
        validate_err(&ff),
        "music.mix.trombone: the gain must be at most 10.0, found 10.5"
    );
    ff.music.mix.insert("trombone".into(), (2.3, 1.5));
    assert_eq!(
        validate_err(&ff),
        "music.mix.trombone: the reverb send must be at most 1.0, found 1.5"
    );
}

/// A theme option is always a value TOML can write (there is no null to drop): every kind writes and reads back.
#[test]
fn every_theme_option_writes_and_reads_back() {
    let mut ff = episode();
    for (k, v) in [
        ("a", OptionValue::Bool(false)),
        ("b", OptionValue::Int(-3)),
        ("c", OptionValue::Float(0.1 + 0.2)),
        ("d", OptionValue::Str("ELECTRIC".into())),
    ] {
        ff.music.theme_options.insert(k.into(), v);
    }
    let text = ff.to_toml();
    assert!(text.contains(
        "[music.theme_options]
a = false
b = -3
c = 0.30000000000000004
d = \"ELECTRIC\"
"
    ));
    assert_eq!(FightFile::parse(&text), Ok(ff));
}

// ---------------------------------------------------------------- a chord in a solo

/// The ACOUSTIC's fingerpicked solo of `projects/ballfight_electric_vs_acoustic/episode.py`: picked notes, and the
/// open shapes `EM`, `C`, `D` (tuples of notes) strummed.
fn acoustic_solo() -> Vec<(f64, SoloNote, f64)> {
    let em = || SoloNote::Chord(vec![40, 47, 52, 55, 59, 64]);
    let c = SoloNote::Chord(vec![48, 52, 55, 60, 64]);
    let d = SoloNote::Chord(vec![50, 57, 62, 66]);
    let n = SoloNote::Note;
    vec![
        (0.0, n(40), 0.5),
        (0.5, n(55), 0.5),
        (1.0, n(59), 0.5),
        (1.5, n(64), 0.5),
        (2.0, n(52), 0.5),
        (2.5, n(59), 0.5),
        (3.0, em(), 1.0),
        (4.0, n(48), 0.5),
        (4.5, n(55), 0.5),
        (5.0, n(60), 0.5),
        (5.5, n(64), 0.5),
        (6.0, c, 0.5),
        (6.5, n(67), 0.5),
        (7.0, n(64), 0.5),
        (7.5, n(60), 0.5),
        (8.0, n(43), 0.5),
        (8.5, n(55), 0.5),
        (9.0, n(59), 0.5),
        (9.5, n(67), 0.5),
        (10.0, d, 0.5),
        (10.5, n(66), 0.5),
        (11.0, n(62), 0.5),
        (11.5, n(57), 0.5),
        (12.0, em(), 2.0),
    ]
}

/// The example with the TROMBONE's place taken by the ACOUSTIC (its line, solo, role and title hits renamed).
fn with_acoustic() -> FightFile {
    FightFile::parse(&EPISODE.replace("TROMBONE", "ACOUSTIC")).expect("parses")
}

#[test]
fn a_chord_in_a_solo_writes_plainly_and_reads_back() {
    let mut ff = with_acoustic();
    ff.music.solos.insert("ACOUSTIC".into(), acoustic_solo());
    let text = ff.to_toml();
    assert!(
        text.contains(
            "ACOUSTIC = [
    [0.0, 40, 0.5], [0.5, 55, 0.5], [1.0, 59, 0.5], [1.5, 64, 0.5],
    [2.0, 52, 0.5], [2.5, 59, 0.5], [3.0, [40, 47, 52, 55, 59, 64], 1.0], [4.0, 48, 0.5],
    [4.5, 55, 0.5], [5.0, 60, 0.5], [5.5, 64, 0.5], [6.0, [48, 52, 55, 60, 64], 0.5],
    [6.5, 67, 0.5], [7.0, 64, 0.5], [7.5, 60, 0.5], [8.0, 43, 0.5],
    [8.5, 55, 0.5], [9.0, 59, 0.5], [9.5, 67, 0.5], [10.0, [50, 57, 62, 66], 0.5],
    [10.5, 66, 0.5], [11.0, 62, 0.5], [11.5, 57, 0.5], [12.0, [40, 47, 52, 55, 59, 64], 2.0],
]
"
        ),
        "{text}"
    );
    let back = FightFile::parse(&text).expect("parses");
    assert_eq!(back, ff);
    assert_eq!(back.to_toml(), text);
    assert_eq!(back.music.solos["ACOUSTIC"][6].1.notes(), &[40, 47, 52, 55, 59, 64]);
    assert_eq!(back.music.solos["ACOUSTIC"][6].1.single(), None);
    assert_eq!(back.music.solos["ACOUSTIC"][0].1.single(), Some(40));
    // a one-note chord stays a chord (the kit strums a one-tuple; it does not pick it)
    ff.music.solos.get_mut("ACOUSTIC").unwrap()[0].1 = SoloNote::Chord(vec![40]);
    let text = ff.to_toml();
    assert!(text.contains("[0.0, [40], 0.5]"), "{text}");
    assert_eq!(FightFile::parse(&text), Ok(ff));
    // a solo of single notes is written as before: the example, byte for byte
    assert_eq!(episode().to_toml(), EPISODE);
    assert_eq!(FightFile::parse(FORMAT1).unwrap().to_toml(), EPISODE);
}

#[test]
fn a_chord_only_where_the_fighters_part_can_strum_it() {
    // the FLUTE's part stops on a tuple of notes (`M.note('FLUTE', m, ...)`: `int(m)`)
    let text = with("[1.0, 81, 0.5],", "[1.0, [81, 84], 0.5],");
    assert_eq!(
        parse_err(&text),
        "music.solos.FLUTE[3]: a chord, but FLUTE's solo plays one note at a time (the kit's FLUTE part stops on a \
         chord; only ACOUSTIC can strum one)"
    );
    let mut ff = episode();
    ff.music.solos.get_mut("TROMBONE").unwrap()[0].1 = SoloNote::Chord(vec![40, 47]);
    assert!(validate_err(&ff).starts_with("music.solos.TROMBONE[0]: a chord, but TROMBONE's solo"));
    // the ACOUSTIC's: every note a MIDI note, at least one
    let text = EPISODE
        .replace("TROMBONE", "ACOUSTIC")
        .replacen("[0.0, 40, 0.5]", "[0.0, [40, 140], 0.5]", 1);
    assert_eq!(
        parse_err(&text),
        "music.solos.ACOUSTIC[0]: note 2 of the chord: 140 is not a MIDI note (0 to 127)"
    );
    let text = EPISODE
        .replace("TROMBONE", "ACOUSTIC")
        .replacen("[0.0, 40, 0.5]", "[0.0, [], 0.5]", 1);
    assert_eq!(
        parse_err(&text),
        "music.solos.ACOUSTIC[0]: a chord needs at least one note"
    );
    let text = EPISODE
        .replace("TROMBONE", "ACOUSTIC")
        .replacen("[0.0, 40, 0.5]", "[0.0, [40, 4.5], 0.5]", 1);
    assert_eq!(
        parse_err(&text),
        "music.solos.ACOUSTIC[0]: must be [beat, note, beats] or, for a chord, [beat, [note, ...], beats]"
    );
    let mut ff = with_acoustic();
    ff.music.solos.insert("ACOUSTIC".into(), acoustic_solo());
    assert_eq!(ff.music.check(&ff.fighters), Ok(()));
    ff.music.solos.get_mut("ACOUSTIC").unwrap()[6].1 = SoloNote::Chord(vec![40, 200]);
    assert_eq!(
        ff.music.check(&ff.fighters).unwrap_err().to_string(),
        "music.solos.ACOUSTIC[6]: note 2 of the chord: 200 is not a MIDI note (0 to 127)"
    );
    ff.music.solos.get_mut("ACOUSTIC").unwrap()[6].1 = SoloNote::Chord(Vec::new());
    assert_eq!(
        ff.music.check(&ff.fighters).unwrap_err().to_string(),
        "music.solos.ACOUSTIC[6]: a chord needs at least one note"
    );
}

#[test]
fn a_format_1_file_cannot_hold_a_chord_in_a_solo() {
    let text = with1("[0.0, 83, 0.5]", "[0.0, [83, 88], 0.5]");
    assert_eq!(
        parse_err(&text),
        "music.solos.FLUTE[0]: a chord in a solo is not a setting of format 1 fight files (it came in format 2: a \
         file with it says format = 2)"
    );
}

#[test]
fn the_effects_default_to_classic_and_bold_is_opt_in() {
    // a file that says nothing draws as it always did, and is written back without the setting
    let ff = episode();
    assert_eq!(ff.picture.effects, "classic");
    assert!(!ff.bold());
    assert!(!ff.to_toml().contains("effects"));
    // the bold effects: read, written and read back
    let mut bold = ff.clone();
    bold.picture.effects = "bold".into();
    assert!(bold.bold());
    let text = bold.to_toml();
    assert!(text.contains("effects = \"bold\""));
    let back = FightFile::parse(&text).expect("the bold file reads back");
    assert_eq!(back, bold);
    // they never feed the fight
    for feeds in [[false, false], [true, true]] {
        assert_eq!(bold.search_key(&feeds), ff.search_key(&feeds));
    }
    // another word is refused by name
    let mut odd = ff.clone();
    odd.picture.effects = "sparkly".into();
    let e = validate_err(&odd);
    assert!(e.starts_with("picture.effects: must be one of classic, bold"), "{e}");
    // and a format 1 file cannot hold it
    assert!(FORMAT1.contains("[picture]"));
    let e = parse_err(&FORMAT1.replace("[picture]", "[picture]\neffects = \"bold\""));
    assert!(e.contains("effects"), "{e}");
}

/// The arenas (2026-12-09): a file without a venue is the original arena, written back without it; a venue and a
/// mood read, write and read back, never feed the fight, and another word is refused by name.
#[test]
fn venue_defaults_to_original_and_round_trips() {
    let ff = episode();
    assert_eq!(ff.picture.venue, "original");
    assert_eq!(ff.picture.venue_mood, "purple");
    let text = ff.to_toml();
    assert!(!text.contains("venue"), "{text}");
    let mut neon = ff.clone();
    neon.picture.venue = "neon_grid".into();
    neon.picture.venue_mood = "ice_blue".into();
    let text = neon.to_toml();
    assert!(text.contains("venue = \"neon_grid\""), "{text}");
    assert!(text.contains("venue_mood = \"ice_blue\""), "{text}");
    assert_eq!(FightFile::parse(&text).expect("reads back"), neon);
    for feeds in [[false, false], [true, true]] {
        assert_eq!(neon.search_key(&feeds), ff.search_key(&feeds));
    }
    let mut odd = ff.clone();
    odd.picture.venue = "sparkly".into();
    let e = validate_err(&odd);
    assert!(
        e.starts_with("picture.venue: must be one of original, main_event"),
        "{e}"
    );
    let mut odd = ff.clone();
    odd.picture.venue_mood = "sparkly".into();
    let e = validate_err(&odd);
    assert!(
        e.starts_with("picture.venue_mood: must be one of purple, red_hot"),
        "{e}"
    );
}

/// The damage numbers' size (2026-12-10): a file without it is 1.0 and written back without it, so older files
/// keep their bytes; another size reads, writes and reads back, never feeds the fight, and a size out of range is
/// refused by name.
#[test]
fn number_size_defaults_to_one_and_round_trips() {
    let ff = episode();
    assert_eq!(ff.picture.number_size, 1.0);
    assert!(!ff.to_toml().contains("number_size"));
    let mut small = ff.clone();
    small.picture.number_size = 0.75;
    let text = small.to_toml();
    assert!(text.contains("number_size = 0.75"), "{text}");
    assert_eq!(FightFile::parse(&text).expect("reads back"), small);
    for feeds in [[false, false], [true, true]] {
        assert_eq!(small.search_key(&feeds), ff.search_key(&feeds));
    }
    for odd in [0.4, 1.6, f64::NAN] {
        let mut big = ff.clone();
        big.picture.number_size = odd;
        let e = validate_err(&big);
        assert!(e.starts_with("picture.number_size: must be from 0.5 to 1.5"), "{e}");
    }
}

/// The melody style of the Composed arrangement (sound upgrade, 2026-11-25): an optional word after the music
/// seed. A file without it reads as none and is written back without it, so every older file is unchanged.
#[test]
fn the_melody_style_is_optional_and_written_back() {
    let plain = FightFile::parse(EPISODE).expect("the example parses");
    assert_eq!(plain.music.melody_style, None);
    assert!(!plain.to_toml().contains("melody_style"));
    let text = with("music_seed = 1", "music_seed = 1\nmelody_style = \"runs\"");
    let ff = FightFile::parse(&text).expect("a fight with a melody style parses");
    assert_eq!(ff.music.melody_style.as_deref(), Some("runs"));
    assert_eq!(ff.to_toml(), text);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff.clone()));
    // it never feeds the fight: the search key is the same with and without it
    assert_eq!(ff.search_key(&[true, true]), plain.search_key(&[true, true]));
    let wrong = parse_err(&with("music_seed = 1", "music_seed = 1\nmelody_style = 3"));
    assert!(wrong.starts_with("music.melody_style: must be a text"), "{wrong}");
}

/// The Band slider (2026-11-26): an optional number of dB after the melody style, written back only when set, never
/// feeding the fight, and within BAND_LEVEL either way.
#[test]
fn the_band_level_is_optional_bounded_and_written_back() {
    let plain = FightFile::parse(EPISODE).expect("the example parses");
    assert_eq!(plain.music.band_level, None);
    assert!(!plain.to_toml().contains("band_level"));
    let text = with("music_seed = 1", "music_seed = 1\nband_level = -2.5");
    let ff = FightFile::parse(&text).expect("a fight with a band level parses");
    assert_eq!(ff.music.band_level, Some(-2.5));
    assert_eq!(ff.to_toml(), text);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff.clone()));
    assert_eq!(ff.search_key(&[true, true]), plain.search_key(&[true, true]));
    let mut far = ff.clone();
    far.music.band_level = Some(BAND_LEVEL + 0.5);
    let e = validate_err(&far);
    assert!(e.starts_with("music.band_level:"), "{e}");
    let wrong = parse_err(&with("music_seed = 1", "music_seed = 1\nband_level = \"loud\""));
    assert!(wrong.starts_with("music.band_level:"), "{wrong}");
}

/// A fighter's tuning (`music.tuning`): optional, written only when a fighter is tuned, bounded, and only for a
/// fighter of the fight.
#[test]
fn a_fighters_tuning_is_optional_bounded_and_written_back() {
    let plain = FightFile::parse(EPISODE).expect("the example parses");
    assert!(plain.music.tuning.is_empty());
    assert!(!plain.to_toml().contains("tuning"));
    let mut ff = plain.clone();
    ff.music.tuning.insert(
        "FLUTE".into(),
        Tuning {
            level: -2.5,
            showy: 1,
            busy: -1,
            ..Tuning::default()
        },
    );
    // a fighter at the usual tuning is not written
    ff.music.tuning.insert("TROMBONE".into(), Tuning::default());
    ff.validate(&names).expect("in range");
    let text = ff.to_toml();
    assert!(
        text.contains("\n[music.tuning]\nFLUTE = { level = -2.5, showy = 1, busy = -1 }\n"),
        "{text}"
    );
    assert!(!text.contains("TROMBONE = {"));
    let back = FightFile::parse(&text).expect("it reads back");
    assert_eq!(back.music.tuning.len(), 1);
    assert_eq!(back.music.tuning["FLUTE"], ff.music.tuning["FLUTE"]);
    assert_eq!(back.to_toml(), text);
    // a setting left out is the usual one
    let some = text.replace("{ level = -2.5, showy = 1, busy = -1 }", "{ level = 3 }");
    let t = FightFile::parse(&some).expect("a level alone").music.tuning["FLUTE"];
    assert_eq!((t.level, t.showy, t.busy), (3.0, 0, 0));
    // out of range, not a fighter, not a setting
    for (bad, why) in [
        ("{ level = 6.5 }", "music.tuning.FLUTE:"),
        ("{ showy = 2 }", "music.tuning.FLUTE:"),
        ("{ busy = -2 }", "music.tuning.FLUTE:"),
        ("{ loud = 1 }", "music.tuning.FLUTE:"),
        ("{ showy = 0.5 }", "music.tuning.FLUTE:"),
    ] {
        let e = match FightFile::parse(&text.replace("{ level = -2.5, showy = 1, busy = -1 }", bad)) {
            Ok(ff) => validate_err(&ff),
            Err(e) => e.to_string(),
        };
        assert!(e.starts_with(why), "{bad}: {e}");
    }
    let mut other = plain.clone();
    other.music.tuning.insert(
        "KAZOO".into(),
        Tuning {
            level: 1.0,
            ..Tuning::default()
        },
    );
    assert!(
        validate_err(&other).starts_with("music.tuning"),
        "{}",
        validate_err(&other)
    );
}

/// The backing hits (`music.backing_hits`, and `hits` and `limit` in a fighter's tuning): on by default, written only
/// when not the usual, bounded, and read back the same.
#[test]
fn backing_hits_and_hit_tuning_round_trip() {
    let plain = FightFile::parse(EPISODE).expect("the example parses");
    assert!(plain.music.backing_hits);
    assert!(!plain.to_toml().contains("backing_hits"));
    let mut ff = plain.clone();
    ff.music.backing_hits = false;
    ff.music.tuning.insert(
        "FLUTE".into(),
        Tuning {
            hits: -2.5,
            limit: 4,
            ..Tuning::default()
        },
    );
    ff.validate(&names).expect("in range");
    let text = ff.to_toml();
    assert!(text.contains("\nbacking_hits = false\n"), "{text}");
    assert!(
        text.contains("\nFLUTE = { level = 0.0, showy = 0, busy = 0, hits = -2.5, limit = 4 }\n"),
        "{text}"
    );
    let back = FightFile::parse(&text).expect("it reads back");
    assert!(!back.music.backing_hits);
    assert_eq!(back.music.tuning["FLUTE"], ff.music.tuning["FLUTE"]);
    assert_eq!(back.to_toml(), text);
}

/// A tuning row from before the backing hits reads with the usual ones and writes back unchanged.
#[test]
fn an_old_tuning_row_reads_with_the_usual_hits() {
    let text = FightFile::parse(EPISODE).expect("the example parses").to_toml()
        + "\n[music.tuning]\nFLUTE = { level = -2.5, showy = 1, busy = -1 }\n";
    let ff = FightFile::parse(&text).expect("it parses");
    let t = ff.music.tuning["FLUTE"];
    assert_eq!((t.hits, t.limit), (0.0, HIT_LIMIT));
    assert!(
        ff.to_toml()
            .contains("\nFLUTE = { level = -2.5, showy = 1, busy = -1 }\n")
    );
}

/// The backing hits' level and limit are checked, and so is the switch's value.
#[test]
fn hits_and_limit_are_checked() {
    let text = FightFile::parse(EPISODE).expect("the example parses").to_toml();
    for bad in [
        "{ hits = 6.5 }",
        "{ limit = 3 }",
        "{ limit = -1 }",
        "{ hits = \"loud\" }",
    ] {
        let e = match FightFile::parse(&format!("{text}\n[music.tuning]\nFLUTE = {bad}\n")) {
            Ok(ff) => validate_err(&ff),
            Err(e) => e.to_string(),
        };
        assert!(e.starts_with("music.tuning.FLUTE:"), "{bad}: {e}");
    }
    let wrong = parse_err(&with("music_seed = 1", "music_seed = 1\nbacking_hits = 1"));
    assert!(wrong.starts_with("music.backing_hits:"), "{wrong}");
}

/// The colour designs (`picture.designs`): none by default and written only when a fighter wears one.
#[test]
fn designs_are_none_by_default_and_round_trip() {
    let plain = FightFile::parse(FORMAT1).expect("format 1");
    assert_eq!(plain.picture.designs, [0, 0]);
    assert!(!plain.to_toml().contains("designs"));
    let mut ff = FightFile::parse(&plain.to_toml()).expect("format 2");
    ff.picture.designs = [1, 0];
    let text = ff.to_toml();
    assert!(text.contains("\ndesigns = [1, 0]\n"), "{text}");
    let back = FightFile::parse(&text).expect("reads back");
    assert_eq!(back.picture.designs, [1, 0]);
    assert_eq!(back.to_toml(), text);
    for bad in [
        "designs = [1]",
        "designs = [1, -1]",
        "designs = [1, \"a\"]",
        "designs = true",
    ] {
        let e = FightFile::parse(&text.replace("designs = [1, 0]", bad)).expect_err(bad);
        assert!(e.to_string().contains("picture.designs"), "{e}");
    }
}

/// The bold hit effects (`picture.hit_fx`): on by default and written only when off; they need the bold effects.
#[test]
fn hit_fx_is_on_by_default_and_needs_bold() {
    let plain = FightFile::parse(EPISODE).expect("the example parses");
    assert!(plain.picture.hit_fx);
    assert!(!plain.hit_fx(), "classic has no hit effects");
    assert!(!plain.to_toml().contains("hit_fx"));
    let mut ff = plain.clone();
    ff.picture.effects = "bold".into();
    assert!(ff.hit_fx());
    ff.picture.hit_fx = false;
    assert!(!ff.hit_fx());
    let text = ff.to_toml();
    assert!(text.contains("\nhit_fx = false\n"), "{text}");
    let back = FightFile::parse(&text).expect("it reads back");
    assert!(!back.picture.hit_fx);
    assert_eq!(back.to_toml(), text);
    let e = FightFile::parse(&text.replace("hit_fx = false", "hit_fx = 2")).expect_err("not a bool");
    assert!(e.to_string().contains("picture.hit_fx"), "{e}");
}

// ---------------------------------------------------------------- the opening's hooks (2026-12-09)
/// The episode with the bold effects and `extra` lines in its `[picture]` table.
fn with_picture(extra: &str) -> String {
    with("[picture]\n", &format!("[picture]\neffects = \"bold\"\n{extra}"))
}

const OPENING_ALL: &str = "opening = [\"together\", \"question\"]\nrequested_by = [\"@bandkid_22\", \"@tbone.tina\"]\n\
    request_comment = \"flute vs trombone!!\"\nrequest_pick = \"TROMBONE\"\nrequest_count = 7\n\
    teams = [\"WOODWINDS\", \"BRASS\"]\nrecords = [[4, 4], [7, 2]]\n";

#[test]
fn the_opening_keys_round_trip() {
    let ff = FightFile::parse(&with_picture(OPENING_ALL)).unwrap();
    let o = ff.opening().expect("a bold fight with the key has an opening");
    assert!(o.together && o.question);
    assert_eq!(o.requested_by, strings(&["@bandkid_22", "@tbone.tina"]));
    assert_eq!(o.comment, "flute vs trombone!!");
    assert_eq!(o.pick.as_deref(), Some("TROMBONE"));
    assert_eq!(o.pick_side(&ff.fighters), Some(1));
    assert_eq!(o.count, 7);
    assert_eq!(o.teams, Some(["WOODWINDS".to_string(), "BRASS".to_string()]));
    assert_eq!(o.records, Some(vec![[4, 4], [7, 2]]));
    let again = FightFile::parse(&ff.to_toml()).unwrap();
    assert_eq!(again, ff);
    // an empty list is still an opening: the marker of a fight made with the hooks
    let bare = FightFile::parse(&with_picture("opening = []\n")).unwrap();
    assert_eq!(bare.opening(), Some(&Opening::default()));
    assert_eq!(FightFile::parse(&bare.to_toml()).unwrap(), bare);
}

#[test]
fn records_are_one_a_fighter() {
    let e = parse_err(&with_picture("opening = []\nrecords = [[1, 2], [3, 4], [5, 6]]\n"));
    assert!(e.contains("picture.records: 2 records needed"), "{e}");
    let dive = |records: &str| {
        let text = stage_dive_text(TEAMS);
        let old = "[picture]\n";
        assert!(text.contains(old));
        text.replace(old, &format!("{old}opening = []\nrecords = {records}\n"))
    };
    // everybody's in a Stage Dive, side after side; the pair's alone in a file made before its card showed them
    for (records, n) in [
        ("[[1, 0], [1, 0], [2, 3], [0, 4], [0, 4], [0, 4]]", 6),
        ("[[1, 0], [0, 4]]", 2),
    ] {
        let ff = FightFile::parse(&dive(records)).unwrap_or_else(|e| panic!("{records}: {e}"));
        let text = ff.to_toml();
        assert!(text.contains(&format!("records = {records}\n")), "{text}");
        assert_eq!(
            ff.picture.opening.expect("the opening").records.map(|r| r.len()),
            Some(n)
        );
    }
    let e = parse_err(&dive("[[1, 0], [1, 0], [2, 3]]"));
    assert!(e.contains("picture.records: 6 records needed"), "{e}");
}

#[test]
fn a_file_without_opening_writes_no_new_key() {
    let text = episode().to_toml();
    for key in ["opening", "requested_by", "request_", "teams", "records"] {
        assert!(!text.contains(key), "{key} in a file without the hooks");
    }
    assert_eq!(episode().opening(), None);
}

#[test]
fn request_keys_need_opening() {
    let e = parse_err(&with_picture("requested_by = [\"@a\"]\n"));
    assert!(
        e.contains("picture.requested_by") && e.contains("picture.opening"),
        "{e}"
    );
    let e = parse_err(&with_picture("records = [[1, 2], [3, 4]]\n"));
    assert!(e.contains("picture.records"), "{e}");
}

#[test]
fn an_unknown_opening_word_is_refused() {
    let e = parse_err(&with_picture("opening = [\"pips\"]\n"));
    assert!(e.contains("picture.opening") && e.contains("pips"), "{e}");
    let e = parse_err(&with_picture("opening = []\nrecords = [[1, 2]]\n"));
    assert!(e.contains("picture.records"), "{e}");
    let e = parse_err(&with_picture("opening = []\nrecords = [[1, -2], [0, 0]]\n"));
    assert!(e.contains("picture.records"), "{e}");
}

#[test]
fn a_pick_must_be_a_fighter() {
    let e = parse_err(&with_picture("opening = []\nrequest_pick = \"TUBA\"\n"));
    assert!(e.contains("picture.request_pick") && e.contains("TUBA"), "{e}");
}

#[test]
fn opening_is_none_without_bold() {
    let ff = FightFile::parse(&with("[picture]\n", "[picture]\nopening = [\"together\"]\n")).unwrap();
    assert!(ff.picture.opening.is_some());
    assert_eq!(ff.opening(), None, "the hooks ride the bold effects");
}

/// Every edition of the fight rework's ground rules is the rework: its hit points show times ten, and a fighter's
/// form counts. A number no edition has is none.
#[test]
fn every_edition_of_the_ground_rules_is_the_rework() {
    use crate::recording::{RECORDING_FORMAT, Recording, Source};
    let of = |rule: Option<i64>| {
        let mut ff = episode();
        ff.pair_rules
            .insert("forms".into(), Value::List(vec![Value::Int(2), Value::Int(1)]));
        if let Some(n) = rule {
            ff.pair_rules.insert("rework".into(), Value::Int(n));
        }
        let rec = Recording {
            format: RECORDING_FORMAT,
            source: Source::studio(),
            names: ff.fighters.clone(),
            seed: 1,
            winner: None,
            t_ko: None,
            f0: 0,
            fps: 30,
            corner: Vec::new(),
            rules: ff.pair_rules.clone(),
            events: Vec::new(),
            arrays: BTreeMap::new(),
        };
        assert_eq!(rec.reworked(), ff.reworked());
        (ff.hp_shown(), rec.form(0), rec.form(1))
    };
    assert_eq!(of(None), (1.0, 0, 0));
    assert_eq!(of(Some(1)), (10.0, 2, 1));
    assert_eq!(of(Some(2)), (10.0, 2, 1));
    assert_eq!(of(Some(REWORK)), (10.0, 2, 1));
    assert_eq!(of(Some(REWORK + 1)), (1.0, 0, 0));
    assert_eq!(of(Some(0)), (1.0, 0, 0));
}

// ---------------------------------------------------------------- the game (Bar Fight, 2026-12-17)

/// The example with `game = "bar_fight"` after the app version.
fn bar_fight_example() -> String {
    with(
        "app_version = \"0.1.0\"\n",
        "app_version = \"0.1.0\"\ngame = \"bar_fight\"\n",
    )
}

/// The example as a Bar Fight with a `[bar_fight]` table of these lines before the pair rules: the canonical layout
/// when all three settings are given.
fn bar_fight_text(settings: &str) -> String {
    let text = bar_fight_example();
    assert_eq!(text.matches("\n[pair_rules]\n").count(), 1);
    text.replace(
        "\n[pair_rules]\n",
        &format!("\n[bar_fight]\n{settings}\n[pair_rules]\n"),
    )
}

#[test]
fn bar_fight_round_trips() {
    let text = bar_fight_text("balls = 2\ncover = 0.25\nmix = 1.0\n");
    let ff = FightFile::parse(&text).expect("a Bar Fight parses");
    assert_eq!(ff.game, Game::BarFight);
    assert_eq!(
        ff.bar,
        BarSettings {
            balls: 2,
            cover: 0.25,
            mix: 1.0
        }
    );
    // everything else is the example's
    let boxing = FightFile {
        game: Game::Boxing,
        bar: BarSettings::DEFAULT,
        ..ff.clone()
    };
    assert_eq!(boxing, episode());
    // the canonical text is the text read, and it reads back to the same fight
    assert_eq!(ff.to_toml(), text);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff));
    // each setting may be left out: it is the default's, and the canonical text says it
    let bare = FightFile::parse(&bar_fight_example()).expect("a Bar Fight without its table");
    assert_eq!(bare.bar, BarSettings::DEFAULT);
    assert_eq!(bare.to_toml(), bar_fight_text("balls = 3\ncover = 0.5\nmix = 0.5\n"));
    let some = FightFile::parse(&bar_fight_text("cover = 0.75\n")).expect("cover alone");
    assert_eq!(
        some.bar,
        BarSettings {
            cover: 0.75,
            ..BarSettings::DEFAULT
        }
    );
}

/// Every boxing fight under `studio/fights/` is written back as boxing always was: no `game` key and no
/// `[bar_fight]` table. A Bar Fight file there is not boxing and is left to the Bar Fight tests.
#[test]
fn boxing_text_unchanged() {
    let fights = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights");
    let mut files = Vec::new();
    toml_files(&fights, &mut files);
    let mut boxing = 0;
    for file in &files {
        let name = file.display();
        let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{name}: {e}"));
        let ff = FightFile::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        if ff.game != Game::Boxing {
            continue;
        }
        assert_eq!(ff.bar, BarSettings::DEFAULT, "{name}");
        let written = ff.to_toml();
        let top: toml::Table = written.parse().expect("the canonical text is TOML");
        assert!(
            !top.contains_key("game") && !top.contains_key("bar_fight"),
            "{name}:\n{written}"
        );
        assert_eq!(FightFile::parse(&written).as_ref(), Ok(&ff), "{name}");
        boxing += 1;
    }
    assert!(boxing > 0, "no boxing fights under {}", fights.display());
}

/// Every `.toml` file under `dir`, sorted, recursively.
fn toml_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("a folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            toml_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "toml") {
            out.push(path);
        }
    }
}

#[test]
fn bad_bar_settings_refused() {
    // the field the Bar Fight with these `[bar_fight]` lines is refused for
    let field = |settings: &str| FightFile::parse(&bar_fight_text(settings)).expect_err(settings).field;
    for balls in ["0", "5", "-1", "300"] {
        assert_eq!(field(&format!("balls = {balls}\n")), "bar_fight.balls", "{balls}");
    }
    assert_eq!(
        parse_err(&bar_fight_text("balls = 5\n")),
        "bar_fight.balls: must be from 1 to 4 balls a side, found 5"
    );
    assert_eq!(
        parse_err(&bar_fight_text("balls = 2.5\n")),
        "bar_fight.balls: must be a whole number, found a decimal"
    );
    assert_eq!(
        parse_err(&bar_fight_text("cover = 1.5\n")),
        "bar_fight.cover: must be from 0 to 1, found 1.5"
    );
    for mix in ["-0.5", "nan", "inf"] {
        assert_eq!(field(&format!("mix = {mix}\n")), "bar_fight.mix", "{mix}");
    }
    assert_eq!(
        parse_err(&bar_fight_text("lives = 3\n")),
        "bar_fight.lives: unknown setting (check the spelling)"
    );
    // the ends of every range are settings
    for ends in ["balls = 1\ncover = 0\nmix = 1\n", "balls = 4\ncover = 1\nmix = 0\n"] {
        FightFile::parse(&bar_fight_text(ends)).expect(ends);
    }
    // a word that is no game
    let darts = with(
        "app_version = \"0.1.0\"\n",
        "app_version = \"0.1.0\"\ngame = \"darts\"\n",
    );
    assert_eq!(
        parse_err(&darts),
        r#"game: must be one of boxing, bar_fight, stage_dive, found "darts""#
    );
    // a Bar Fight built in code is checked the same way
    let mut ff = FightFile::parse(&bar_fight_example()).expect("a Bar Fight");
    ff.bar.balls = 0;
    assert_eq!(ff.validate(&names).expect_err("0 balls").field, "bar_fight.balls");
    ff.bar = BarSettings {
        cover: 1.5,
        ..BarSettings::DEFAULT
    };
    assert_eq!(validate_err(&ff), "bar_fight.cover: must be from 0 to 1, found 1.5");
    // the game came in format 2
    let old = with1(
        "app_version = \"0.1.0\"\n",
        "app_version = \"0.1.0\"\ngame = \"bar_fight\"\n",
    );
    assert!(
        parse_err(&old).starts_with("game: not a setting of format 1 fight files"),
        "{}",
        parse_err(&old)
    );
}

#[test]
fn search_key_differs_by_game() {
    let boxing = episode();
    let bar = FightFile::parse(&bar_fight_example()).expect("the example as a Bar Fight");
    for feeds in [[false, false], [true, false], [false, true], [true, true]] {
        assert_ne!(bar.search_key(&feeds), boxing.search_key(&feeds), "{feeds:?}");
    }
    // a boxing key is today's, byte for byte (`search_key_is_a_fixed_string`)
    let today = "fight-key 2;fighters=[5:FLUTE,8:TROMBONE];arena=4:ring;handicap=[4000000000000000,3fd999999999999a];\
                 dmg_scale=3ff0000000000000;tempo_bpm=4060800000000000;pair_rules=[11:swat_cobras=b:true];music=none";
    assert_eq!(boxing.search_key(&[false, false]), today);
    // a Bar Fight's is the same key with the game and its settings after it, whether music feeds the fight or not
    assert_eq!(
        bar.search_key(&[false, false]),
        format!("{today}|game=bar_fight|balls=3|cover=3fe0000000000000|mix=3fe0000000000000")
    );
    let fed = boxing.search_key(&[false, true]);
    assert_eq!(
        bar.search_key(&[false, true]),
        format!("{fed}|game=bar_fight|balls=3|cover=3fe0000000000000|mix=3fe0000000000000")
    );
    // every setting feeds a Bar Fight; none feeds a boxing fight, which has none
    for settings in [
        BarSettings {
            balls: 2,
            ..BarSettings::DEFAULT
        },
        BarSettings {
            cover: 0.25,
            ..BarSettings::DEFAULT
        },
        BarSettings {
            mix: 1.0,
            ..BarSettings::DEFAULT
        },
    ] {
        let other = FightFile {
            bar: settings,
            ..bar.clone()
        };
        assert_ne!(
            other.search_key(&[false, false]),
            bar.search_key(&[false, false]),
            "{settings:?}"
        );
        let unused = FightFile {
            bar: settings,
            ..boxing.clone()
        };
        assert_eq!(unused.search_key(&[false, false]), today, "{settings:?}");
    }
}

#[test]
fn bar_table_needs_bar_game() {
    // no game: the file is boxing, which has no Bar Fight settings
    let text = with("\n[pair_rules]\n", "\n[bar_fight]\nballs = 2\n\n[pair_rules]\n");
    assert_eq!(
        parse_err(&text),
        r#"bar_fight: needs game = "bar_fight" beside it (only a Bar Fight has these settings)"#
    );
    // nor has a file that says boxing
    let said = "app_version = \"0.1.0\"\ngame = \"boxing\"\n";
    let text = text.replacen("app_version = \"0.1.0\"\n", said, 1);
    assert!(
        parse_err(&text).starts_with("bar_fight: needs game"),
        "{}",
        parse_err(&text)
    );
    // a file that says boxing is boxing, written back as every boxing file is, without the word
    let boxing = FightFile::parse(&with("app_version = \"0.1.0\"\n", said)).expect("boxing, said");
    assert_eq!(boxing, episode());
    assert_eq!(boxing.to_toml(), EPISODE);
}

/// The game and a Bar Fight's settings go through JSON and back (a saved draft and a match record keep them), the
/// game as its fight-file word; settings left to their default are the fight file's defaults.
#[test]
fn game_and_bar_settings_round_trip_through_json() {
    for (game, json) in [(Game::Boxing, r#""boxing""#), (Game::BarFight, r#""bar_fight""#)] {
        assert_eq!(serde_json::to_string(&game).expect("a game is JSON"), json);
        assert_eq!(json, format!("\"{}\"", game.word()));
        assert_eq!(serde_json::from_str::<Game>(json).expect("the game reads back"), game);
    }
    let bar = BarSettings {
        balls: 2,
        cover: 0.25,
        mix: 1.0,
    };
    let json = serde_json::to_string(&bar).expect("settings are JSON");
    assert_eq!(json, r#"{"balls":2,"cover":0.25,"mix":1.0}"#);
    assert_eq!(
        serde_json::from_str::<BarSettings>(&json).expect("the settings read back"),
        bar
    );
    assert_eq!(
        BarSettings::default(),
        BarSettings {
            balls: 3,
            cover: 0.5,
            mix: 0.5
        }
    );
}

// ---------------------------------------------------------------- Stage Dive (2026-12-17, its full health rules 2026-12-23)

/// The example with `game = "stage_dive"` after the app version.
fn stage_dive_example() -> String {
    with(
        "app_version = \"0.1.0\"\n",
        "app_version = \"0.1.0\"\ngame = \"stage_dive\"\n",
    )
}

/// The example as a Stage Dive with a `[stage_dive]` table of these lines before the pair rules.
fn stage_dive_text(settings: &str) -> String {
    stage_dive_example().replace(
        "\n[pair_rules]\n",
        &format!("\n[stage_dive]\n{settings}\n[pair_rules]\n"),
    )
}

/// Two Flutes and a Tuba against three Trombones on a stage of the user's own, both dials set, as the canonical text
/// writes them.
const TEAMS: &str = "kind = \"teams\"\nsides = [[\"FLUTE\", \"FLUTE\", \"TUBA\"], [\"TROMBONE\", \"TROMBONE\", \"TROMBONE\"]]\n\
                     stage = \"own\"\nname = \"My pier\"\nmap = [\"###..###\", \"###==###\", \"###..###\"]\nstart = \"hand\"\n\
                     squares = [[1, 0], [0, 1], [1, 2], [6, 0], [7, 1], [6, 2]]\npace = 1.25\nhome = [1.0, 1.1]\n";

/// A Stage Dive of `sides` (one text line, TOML) from `start` with no squares, on the plain square.
fn dive_of(kind: &str, sides: &str, start: &str) -> String {
    stage_dive_text(&format!(
        "kind = \"{kind}\"\nsides = {sides}\nstage = \"plain\"\nstart = \"{start}\"\nsquares = []\n"
    ))
}

#[test]
fn stage_dive_round_trips() {
    let text = stage_dive_text(TEAMS);
    let ff = FightFile::parse(&text).expect("a Stage Dive parses");
    assert_eq!(ff.game, Game::StageDive);
    assert_eq!(
        ff.dive,
        DiveSettings {
            kind: "teams".into(),
            sides: vec![strings(&["FLUTE", "FLUTE", "TUBA"]), strings(&["TROMBONE"; 3])],
            stage: "own".into(),
            name: "My pier".into(),
            map: strings(&["###..###", "###==###", "###..###"]),
            start: "hand".into(),
            squares: vec![[1, 0], [0, 1], [1, 2], [6, 0], [7, 1], [6, 2]],
            pace: 1.25,
            home: vec![1.0, 1.1],
        }
    );
    ff.validate(&names).expect("the roster knows them");
    // everything else is the example's, and the canonical text is the text read
    let boxing = FightFile {
        game: Game::Boxing,
        dive: DiveSettings::default(),
        ..ff.clone()
    };
    assert_eq!(boxing, episode());
    assert_eq!(ff.to_toml(), text);
    assert_eq!(FightFile::parse(&ff.to_toml()), Ok(ff.clone()));
    // every kind writes and reads back, a Free For All's pair its first two; a dial that is not set is not written
    for (kind, sides, start) in [
        ("duel", r#"[["FLUTE"], ["TROMBONE"]]"#, "line"),
        ("teams", r#"[["FLUTE", "TUBA"], ["TROMBONE", "FLUTE"]]"#, "arrow"),
        ("free_for_all", r#"[["FLUTE"], ["TROMBONE"], ["TUBA"]]"#, "apart"),
    ] {
        let text = dive_of(kind, sides, start);
        let ff = FightFile::parse(&text).unwrap_or_else(|e| panic!("{kind}: {e}"));
        ff.validate(&names).unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!(ff.to_toml(), text, "{kind}");
        assert_eq!((ff.dive.pace, ff.dive.home.len()), (0.0, 0));
    }
    // the defaults: teams on the plain square from Line, no squares, no dials; settings left out are the default's
    let some = FightFile::parse(&stage_dive_text(
        "sides = [[\"FLUTE\", \"FLUTE\", \"FLUTE\"], [\"TROMBONE\", \"TROMBONE\", \"TROMBONE\"]]\n",
    ))
    .expect("sides alone");
    assert_eq!(
        some.dive,
        DiveSettings {
            kind: "teams".into(),
            sides: vec![strings(&["FLUTE"; 3]), strings(&["TROMBONE"; 3])],
            stage: PLAIN_STAGE.into(),
            name: String::new(),
            map: vec![],
            start: "line".into(),
            squares: vec![],
            pace: 0.0,
            home: vec![],
        }
    );
    // the settings go through JSON and back (a saved draft keeps them), the game as its word
    assert_eq!(
        serde_json::to_string(&Game::StageDive).expect("JSON"),
        r#""stage_dive""#
    );
    let json = serde_json::to_string(&ff.dive).expect("settings are JSON");
    assert_eq!(
        serde_json::from_str::<DiveSettings>(&json).expect("they read back"),
        ff.dive
    );
}

/// Every fight under `studio/fights/` (boxing; a Bar Fight there too) is written back as it was before Stage Dive: no
/// `stage_dive` key, the canonical text a fixed point, and the Bar Fight example's text itself. Stage Dive's own
/// samples, all in `fights/dive`, need only read back as written. The bytes before and
/// after were also compared once with the commit before this one (all files, every search key: the same).
#[test]
fn boxing_and_bar_text_unchanged() {
    let fights = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights");
    let mut files = Vec::new();
    toml_files(&fights, &mut files);
    assert!(!files.is_empty(), "no fights under {}", fights.display());
    for file in &files {
        let name = file.display();
        let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{name}: {e}"));
        let ff = FightFile::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let written = ff.to_toml();
        // fights/dive holds Stage Dive's own sample files: they only need to read back as written
        if ff.game != Game::StageDive {
            assert_eq!(ff.dive, DiveSettings::default(), "{name}");
            let top: toml::Table = written.parse().expect("the canonical text is TOML");
            assert!(!top.contains_key("stage_dive"), "{name}:\n{written}");
        } else {
            assert!(
                file.parent().is_some_and(|d| d.ends_with("dive")),
                "{name}: a Stage Dive file outside fights/dive"
            );
        }
        let again = FightFile::parse(&written).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(again, ff, "{name}");
        assert_eq!(again.to_toml(), written, "{name}");
    }
    for text in [
        bar_fight_text("balls = 2\ncover = 0.25\nmix = 1.0\n"),
        EPISODE.to_string(),
    ] {
        assert_eq!(FightFile::parse(&text).expect("parses").to_toml(), text);
    }
}

#[test]
fn bad_dive_settings_refused() {
    let teams = |a: &str, b: &str| format!("[[{a}], [{b}]]");
    let (f2, f3, t2, t3) = (
        r#""FLUTE", "FLUTE""#,
        r#""FLUTE", "FLUTE", "FLUTE""#,
        r#""TROMBONE", "TROMBONE""#,
        r#""TROMBONE", "TROMBONE", "TROMBONE""#,
    );
    let plain = |from: &str, to: &str| dive_of("teams", &teams(f2, t2), "line").replace(from, to);
    // (the [stage_dive] lines, the one-line error)
    let cases: Vec<(String, &str)> = vec![
        (
            dive_of("squads", &teams(f2, t2), "line"),
            r#"stage_dive.kind: must be one of duel, teams, free_for_all, found "squads""#,
        ),
        (
            dive_of("duel", &teams(f2, t2), "line"),
            "stage_dive.sides: a one on one has one fighter a side",
        ),
        (
            dive_of("teams", r#"[["FLUTE"], ["TROMBONE"]]"#, "line"),
            "stage_dive.sides: teams are two sides of 2 to 4 fighters",
        ),
        (
            dive_of("teams", &teams(f2, t3), "line"),
            "stage_dive.sides: both teams have the same number of fighters",
        ),
        (
            dive_of("free_for_all", r#"[["FLUTE"], ["TROMBONE"]]"#, "apart"),
            "stage_dive.sides: a Free For All has 3 to 6 fighters, one a side",
        ),
        (
            dive_of("teams", &teams(t2, f2), "line"),
            r#"fighters: must be the first two sides' first fighters in stage_dive.sides, "TROMBONE" and "FLUTE""#,
        ),
        (
            plain(r#""plain""#, r#""The Club""#),
            r#"stage_dive.stage: must be plain, own or a ready stage, found "The Club""#,
        ),
        (
            plain(r#""plain""#, r#""own""#),
            "stage_dive.map: a stage of your own needs its rows",
        ),
        (
            plain("\nstart", "\nmap = [\"####\"]\nstart"),
            "stage_dive.map: only a stage of your own has rows here",
        ),
        (
            plain("\nstart", "\nname = \"Pier\"\nstart"),
            "stage_dive.name: only a stage of your own has a name here",
        ),
        (
            plain("stage = \"plain\"", "stage = \"own\"\nmap = [\"###\", \"#x#\"]"),
            "stage_dive.map[1]: must be # floor, = bridge and . gap, found 'x'",
        ),
        (
            plain("stage = \"plain\"", "stage = \"own\"\nmap = [\"###\", \"##\"]"),
            "stage_dive.map[1]: must be as long as the first row",
        ),
        (
            dive_of("teams", &teams(f2, t2), "spiral"),
            r#"stage_dive.start: must be one of line, wall, arrow, apart, dice, hand, found "spiral""#,
        ),
        (
            dive_of("teams", &teams(f2, t2), "apart"),
            "stage_dive.start: apart is a Free For All's start (two sides start from line, wall, arrow, dice or hand)",
        ),
        (
            dive_of("free_for_all", r#"[["FLUTE"], ["TROMBONE"], ["TUBA"]]"#, "wall"),
            "stage_dive.start: wall is a start for two sides (a Free For All starts from apart, dice or hand)",
        ),
        (
            dive_of("teams", &teams(f2, t2), "dice"),
            "stage_dive.squares: a start from dice needs its squares, one a fighter (4)",
        ),
        (
            plain("squares = []", "squares = [[1, 1]]"),
            "stage_dive.squares: must be none or one a fighter (4), found 1",
        ),
        (
            stage_dive_text(TEAMS).replace("[7, 1]", "[4, 0]"),
            "stage_dive.squares[4]: [4, 0] is off the stage",
        ),
        (
            stage_dive_text(TEAMS).replace("[7, 1]", "[4, 3]"),
            "stage_dive.squares[4]: [4, 3] is off the stage",
        ),
        (
            plain("squares = []", "squares = [[1, 1], [1, 3], [4, 1], [1, 3]]"),
            "stage_dive.squares[3]: [1, 3] is already stage_dive.squares[1]",
        ),
        (
            plain("squares = []", "squares = [[1, 1, 1]]"),
            "stage_dive.squares[0]: must be a square, [column, row]",
        ),
        (
            plain("squares = []", "squares = [[1, 300]]"),
            "stage_dive.squares[0]: must be a whole number from 0 to 255, found 300",
        ),
        (
            plain("squares = []", "squares = []\npace = 99.0"),
            "stage_dive.pace: must be 0 (not set) or 0.05 to 20, found 99",
        ),
        (
            plain("squares = []", "squares = []\nhome = [1.0]"),
            "stage_dive.home: must be none or one a side (2), found 1",
        ),
        (
            plain("squares = []", "squares = []\nhome = [1.0, 0.0]"),
            "stage_dive.home[1]: must be 0.05 to 20, found 0",
        ),
        (
            stage_dive_text(&format!("sides = {}\nlives = 3\n", teams(f3, t3))),
            "stage_dive.lives: unknown setting (check the spelling)",
        ),
        (
            stage_dive_example(),
            "stage_dive.sides: teams are two sides of 2 to 4 fighters",
        ),
    ];
    for (text, want) in &cases {
        assert_eq!(&parse_err(text), want);
    }
    // the ends of every range are settings, and any word may name a ready stage (the engine knows them)
    for text in [
        dive_of(
            "teams",
            &teams(r#""FLUTE", "FLUTE", "TUBA", "FLUTE""#, r#""TROMBONE", "A", "B", "C""#),
            "wall",
        ),
        dive_of(
            "free_for_all",
            r#"[["FLUTE"], ["TROMBONE"], ["A"], ["B"], ["C"], ["D"]]"#,
            "apart",
        ),
        plain(r#""plain""#, r#""twin""#).replace("squares = []", "squares = [[0, 0], [3, 9], [3, 0], [0, 9]]"),
        plain("squares = []", "squares = []\npace = 0.05\nhome = [20.0, 0.05]"),
    ] {
        FightFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    }
    // validate names each side's fighters against the roster
    let mut ff = FightFile::parse(&dive_of(
        "free_for_all",
        r#"[["FLUTE"], ["TROMBONE"], ["TUBA"]]"#,
        "apart",
    ))
    .expect("a Free For All");
    ff.validate(&names).expect("known");
    ff.dive.sides[2] = strings(&["BANJO"]);
    assert_eq!(
        validate_err(&ff),
        r#"stage_dive.sides[2][0]: "BANJO" is not in the roster"#
    );
    ff.dive.sides[2] = strings(&["GUITAR"]);
    assert_eq!(validate_err(&ff), r#"stage_dive.sides[2][0]: "GUITAR" is retired"#);
    // and a Stage Dive built in code is checked as one read
    ff.dive.sides[2] = strings(&["TUBA"]);
    ff.dive.start = "line".into();
    assert_eq!(ff.validate(&names).expect_err("line").field, "stage_dive.start");
    // the game came in format 2
    let old = with1(
        "app_version = \"0.1.0\"\n",
        "app_version = \"0.1.0\"\ngame = \"stage_dive\"\n",
    );
    assert!(
        parse_err(&old).starts_with("game: not a setting of format 1"),
        "{}",
        parse_err(&old)
    );
}

#[test]
fn search_key_differs_by_game_and_match() {
    let boxing = episode();
    let bar = FightFile::parse(&bar_fight_example()).expect("a Bar Fight");
    let dive = FightFile::parse(&stage_dive_text(TEAMS)).expect("a Stage Dive");
    let today = boxing.search_key(&[false, false]);
    let sides = "[[5:FLUTE,5:FLUTE,4:TUBA],[8:TROMBONE,8:TROMBONE,8:TROMBONE]]";
    let bits = |x: f64| format!("{:016x}", x.to_bits());
    assert_eq!(
        dive.search_key(&[false, false]),
        format!(
            "{today}|game=stage_dive|kind=teams|sides={sides}|stage=own|map=###..###/###==###/###..###|start=hand|squares=[(1,0),(0,1),(1,2),(6,0),(7,1),(6,2)]|pace={}|home=[{},{}]",
            bits(1.25),
            bits(1.0),
            bits(1.1)
        )
    );
    for feeds in [[false, false], [true, false], [false, true], [true, true]] {
        let key = dive.search_key(&feeds);
        assert!(key.starts_with(&boxing.search_key(&feeds)), "{feeds:?}");
        assert_ne!(key, boxing.search_key(&feeds), "{feeds:?}");
        assert_ne!(key, bar.search_key(&feeds), "{feeds:?}");
    }
    // each setting that changes the fight changes the key; what the user calls the stage does not
    let changed = |f: &dyn Fn(&mut DiveSettings)| {
        let mut other = dive.clone();
        f(&mut other.dive);
        other.search_key(&[false, false])
    };
    let key = dive.search_key(&[false, false]);
    let changes: [&dyn Fn(&mut DiveSettings); 8] = [
        &|d| d.kind = "duel".into(),
        &|d| d.sides[1].truncate(2),
        &|d| d.stage = "twin".into(),
        &|d| d.map[1] = "########".into(),
        &|d| d.start = "dice".into(),
        &|d| d.squares[4] = [4, 1],
        &|d| d.pace = 1.0,
        &|d| d.home[0] = 0.9,
    ];
    for change in changes {
        assert_ne!(changed(change), key);
    }
    assert_eq!(changed(&|d| d.name = "Another".into()), key);
    // a boxing fight's unused Stage Dive settings never count
    let unused = FightFile {
        dive: dive.dive.clone(),
        ..boxing.clone()
    };
    assert_eq!(unused.search_key(&[false, false]), today);
}

#[test]
fn dive_table_needs_dive_game() {
    let table = "\n[stage_dive]\nkind = \"duel\"\n\n[pair_rules]\n";
    let text = with("\n[pair_rules]\n", table);
    assert_eq!(
        parse_err(&text),
        r#"stage_dive: needs game = "stage_dive" beside it (only a Stage Dive has these settings)"#
    );
    // nor may a Bar Fight have one
    let bar = bar_fight_example().replace("\n[pair_rules]\n", table);
    assert!(
        parse_err(&bar).starts_with("stage_dive: needs game"),
        "{}",
        parse_err(&bar)
    );
    // and a Stage Dive has no Bar Fight settings
    let dive = stage_dive_text(TEAMS).replace("\n[pair_rules]\n", "\n[bar_fight]\nballs = 2\n\n[pair_rules]\n");
    assert!(
        parse_err(&dive).starts_with("bar_fight: needs game"),
        "{}",
        parse_err(&dive)
    );
}
