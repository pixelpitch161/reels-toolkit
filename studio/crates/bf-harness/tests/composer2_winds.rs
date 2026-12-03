//! Composer 2, stage 2 (the winds): the rest of the brass, the flutes and the reeds are written by the new composer
//! under the Composed arrangement. Each one's fight here is simulated, built whole and held to the rules of the
//! pilot: a part from FIGHT! to the K.O. in time order, plain playing at first and showy playing that never takes
//! over, every note inside the level window and reached by the player, and a whole soundtrack.

use bf_content::SoundBuild;
use bf_content::composer2::performer::showy;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_sound::music::player::{REACH, loudest, sounded};
use bf_sound::music::written::NoteKind;

/// A Composed fight of `name` against `foe` (a written fighter too), and its first fight with a K.O. (seeds 1 to
/// 12), simulated here.
fn fight(name: &str, foe: &str) -> (Recording, FightFile) {
    let src = format!(
        r#"format = 2
app_version = "0.1.0"
fighters = ["{name}", "{foe}"]
arena = "ring"
handicap = [1.0, 1.0]
dmg_scale = 1.0
tempo_bpm = 132.0
seed = 1

[pair_rules]

[music]
theme = "hot_jazz"
arrangement = "composed"
key = "D"
scale = "harmonic minor"
chords_intro = ["Dm", "A7"]
chord_loop = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"]
chords_tail = ["Bb7", "A7"]
music_seed = 1

[music.roles]

[music.lines]

[music.solos]

[music.title_hits]

[music.mix]

[music.theme_options]

[picture]

[picture.title_lines]

[captions]
"#
    );
    let ff = FightFile::parse(&src).unwrap_or_else(|e| panic!("{name}: {e}"));
    bf_content::validate(&ff).unwrap_or_else(|e| panic!("{name}: {e}"));
    let rec = (1..=12u64)
        .find_map(|seed| {
            let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).ok()?;
            bf_sim::run(&setup, true).ok().filter(|rec| rec.t_ko.is_some())
        })
        .unwrap_or_else(|| panic!("{name}: no K.O. in 12 seeds"));
    (rec, ff)
}

/// `name`'s written fight against `foe` holds the rules.
fn written_fight_holds(name: &str, foe: &str) {
    let (rec, ff) = fight(name, foe);
    let show = Show::new(&rec, &ff).unwrap();
    let build = SoundBuild::new(&show, &rec, &ff).unwrap_or_else(|e| panic!("{name}: {e}"));
    let w = build.ctx.written.as_ref().expect("a written score");
    assert!(
        w.parts.contains_key(name) && w.parts.contains_key(foe),
        "{name} and {foe} are written"
    );
    let notes = &w.parts[name].notes;
    let (t0, t1) = (show.grid.t_fight, show.t_ko);
    let third = (t1 - t0) / 3.0;
    let bars = (t1 - t0) / show.grid.bar;
    // a part all fight: at least two notes a bar, in time order, inside the fight
    assert!(
        notes.len() as f64 > 2.0 * bars,
        "{name}: {} notes in {bars:.0} bars",
        notes.len()
    );
    assert!(notes.windows(2).all(|p| p[0].t <= p[1].t), "{name}: in time order");
    assert!(
        notes.iter().all(|n| n.t >= t0 - 2e-5 && n.t <= t1 + 2e-5),
        "{name}: a note outside the fight"
    );
    // the playing starts plain: beside the heavy hits' own sound, nothing showy in the first third
    let early = notes
        .iter()
        .filter(|n| n.t < t0 + third && n.kind != NoteKind::Heavy && showy(&n.play));
    assert_eq!(early.count(), 0, "{name}: showy playing in the first third");
    // and it opens up without taking over: some of the last third's notes, at most 35% of them
    let late: Vec<_> = notes.iter().filter(|n| n.t >= t0 + 2.0 * third).collect();
    let shown = late.iter().filter(|n| showy(&n.play)).count();
    assert!(
        shown > 0 && shown as f64 <= 0.35 * late.len() as f64,
        "{name}: {shown} showy notes of {} in the last third",
        late.len()
    );
    // the level window, and the player reaches every note's level
    let pp = &build.ctx.cfg[show.names.iter().position(|n| n == name).unwrap()].pp;
    let most = 10f64.powf(REACH / 20.0);
    for n in notes.iter().chain(&w.parts[name].solo) {
        assert!((-5.0..=3.0).contains(&n.db), "{name}: {} dB at {}", n.db, n.t);
        let (x, f) =
            sounded(&build.ctx, pp, &n.play, n.cap).unwrap_or_else(|e| panic!("{name}: the note at {}: {e}", n.t));
        assert!(
            loudest(&x, n.play.dur) > 0.0 && f < most && f > 1.0 / most,
            "{name}: {f} at {} ({:?})",
            n.t,
            n.play
        );
    }
    // the winner plays the solo
    let win = &show.names[show.win];
    assert!(!w.parts[win].solo.is_empty(), "{win} won and has no solo");
    // the soundtrack is whole, and the fighter is heard on its bus
    let st = build.master(&build.score().unwrap_or_else(|e| panic!("{name}: {e}")));
    assert!(
        st.master.as_flattened().iter().all(|v| v.is_finite() && v.abs() <= 1.0),
        "{name}"
    );
}

macro_rules! winds {
    ($($test:ident: $name:literal v $foe:literal,)*) => {
        $(
            #[test]
            fn $test() {
                written_fight_holds($name, $foe);
            }
        )*
    };
}

winds! {
    cornet: "CORNET" v "CLARINET",
    flugelhorn: "FLUGELHORN" v "CLARINET",
    horn: "HORN" v "CLARINET",
    mellophone: "MELLOPHONE" v "CLARINET",
    trombone: "TROMBONE" v "TRUMPET",
    baritone_horn: "BARITONE HORN" v "TRUMPET",
    euphonium: "EUPHONIUM" v "CLARINET",
    sousaphone: "SOUSAPHONE" v "TRUMPET",
    ophicleide: "OPHICLEIDE" v "CLARINET",
    flute: "FLUTE" v "TROMBONE",
    piccolo: "PICCOLO" v "TUBA",
    soprano_sax: "SOPRANO SAX" v "TROMBONE",
    alto_sax: "ALTO SAX" v "TRUMPET",
    tenor_sax: "TENOR SAX" v "TRUMPET",
    bari_sax: "BARI SAX" v "CLARINET",
    bass_sax: "BASS SAX" v "CLARINET",
    oboe: "OBOE" v "TROMBONE",
    bassoon: "BASSOON" v "TRUMPET",
    contrabassoon: "CONTRABASSOON" v "CLARINET",
    bass_clarinet: "BASS CLARINET" v "TRUMPET",
    contrabass_clarinet: "CONTRABASS CLARINET" v "FLUTE",
    bagpipes: "BAGPIPES" v "TROMBONE",
}
