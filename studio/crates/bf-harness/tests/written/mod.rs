//! A whole written fight held to the rules of the pilot, for the suites that take one family of instruments each
//! (`composer2_winds`, `composer2_strings`, `composer2_chords`, `composer2_struck`) and the one that takes a theme of
//! each family (`composer2_guides`): a part from FIGHT! to the K.O. in time order, plain playing at first
//! and showy playing that never takes over, every note inside the level window and reached by the player, and a
//! whole soundtrack.

use bf_content::SoundBuild;
use bf_content::composer2::idiom::sheet;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_sound::music::player::{REACH, loudest, part_note};
use bf_sound::music::written::NoteKind;
use bf_sound::voice::engine2::play::Technique;

/// A Composed fight of `name` against `foe` (a written fighter too) on theme `theme`, and its first fight with a
/// K.O. (seeds 1 to 12), simulated here.
fn fight(theme: &str, name: &str, foe: &str) -> (Recording, FightFile) {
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
theme = "{theme}"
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

/// `name`'s written fight against `foe` holds the rules (on a jazz theme).
#[allow(dead_code)]
pub fn written_fight_holds(name: &str, foe: &str) {
    written_fight_holds_on("hot_jazz", name, foe);
}

/// `name`'s written fight against `foe` on theme `theme` holds the rules.
pub fn written_fight_holds_on(theme: &str, name: &str, foe: &str) {
    let (rec, ff) = fight(theme, name, foe);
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
        .filter(|n| n.t < t0 + third && n.kind != NoteKind::Heavy && n.showy);
    assert_eq!(early.count(), 0, "{name}: showy playing in the first third");
    // and it opens up without taking over: some of the last third's notes, at most 35% of them (a fight over in a
    // dozen bars has no room for the ramp: the bass drum wins its even fights that fast)
    let late: Vec<_> = notes.iter().filter(|n| n.t >= t0 + 2.0 * third).collect();
    let shown = late.iter().filter(|n| n.showy).count();
    assert!(
        (shown > 0 || bars < 14.0) && shown as f64 <= 0.35 * late.len() as f64,
        "{name}: {shown} showy notes of {} in the last third",
        late.len()
    );
    // the level window, and the player reaches every note's level (a drum's strokes keep the levels its voice
    // gives them: they only have to sound)
    let sound = &*build.sounds[show.names.iter().position(|n| n == name).unwrap()];
    let own = w.parts[name].own_levels;
    let most = 10f64.powf(REACH / 20.0);
    for n in notes.iter().chain(&w.parts[name].solo) {
        // (one note of a chord sits further under: the chord as a whole is at a backing note's level)
        let floor = if n.kind == NoteKind::Chord || n.play.together > 1 {
            -12.5
        } else {
            -5.0
        };
        assert!((floor..=3.0).contains(&n.db), "{name}: {} dB at {}", n.db, n.t);
        let (x, f) = part_note(&build.ctx, sound, &n.play, n.cap, n.t, own)
            .unwrap_or_else(|e| panic!("{name}: the note at {}: {e}", n.t));
        assert!(
            loudest(&x, n.play.dur) > 0.0 && (own || f < most && f > 1.0 / most),
            "{name}: {f} at {} ({:?})",
            n.t,
            n.play
        );
    }
    // a fighter that backs with chords plays them: struck together (or strummed, or rolled) and no louder as a whole
    // than a backing note with a hit's push on it
    if sheet(name).is_some_and(|i| i.backing.chords()) {
        let chord: Vec<_> = notes.iter().filter(|n| n.kind == NoteKind::Chord).collect();
        assert!(
            chord.len() as f64 > bars,
            "{name}: {} chord notes in {bars:.0} bars",
            chord.len()
        );
        let mut i = 0;
        let mut whole = 0;
        let mut groups = 0;
        while i < chord.len() {
            let mut j = i + 1;
            while j < chord.len() && chord[j].t - chord[i].t < 0.2 && chord[j].t - chord[j - 1].t < 0.06 {
                j += 1;
            }
            let power: f64 = chord[i..j].iter().map(|n| 10f64.powf(n.db / 10.0)).sum();
            assert!(
                10.0 * power.log10() <= 3.0,
                "{name}: a chord of {} notes at {:+.1} dB at {}",
                j - i,
                10.0 * power.log10(),
                chord[i].t
            );
            groups += 1;
            whole += usize::from(j - i >= 2);
            i = j;
        }
        assert!(
            whole * 2 >= groups,
            "{name}: {whole} of {groups} chords have two notes or more"
        );
    }
    // a drum whose voice rolls a long note plays single strokes unless its sheet asked for the roll (Aedan,
    // 2026-12-03: the snare rolled every stroke that had a gap after it)
    if let Some(most) = sheet(name).and_then(|i| i.kit()).and_then(|kit| kit.stroke_ms) {
        for n in notes.iter().chain(&w.parts[name].solo) {
            let rolled = matches!(
                n.play.technique,
                Technique::Roll | Technique::PressRoll | Technique::OpenRoll
            );
            assert!(
                rolled || n.play.dur <= f64::from(most) / 1000.0 + 1e-9,
                "{name}: a stroke {} s long at {}",
                n.play.dur,
                n.t
            );
        }
    }
    // a fighter that comps with chords is the band's player of its instrument: the band's layer on its bus rests
    if sheet(name).is_some_and(|i| i.backing.chords()) {
        assert!(
            w.band_rests.contains(&name.to_lowercase()),
            "{name}: the band's own rests"
        );
    }
    // the winner plays the solo (the kit its own, not a written one)
    let win = &show.names[show.win];
    let writes_solo = sheet(win).and_then(|i| i.kit()).is_none_or(|kit| kit.solo);
    assert_eq!(!w.parts[win].solo.is_empty(), writes_solo, "{win} won: its solo");
    // the soundtrack is whole, and the fighter is heard on its bus
    let st = build.master(&build.score().unwrap_or_else(|e| panic!("{name}: {e}")));
    assert!(
        st.master.as_flattened().iter().all(|v| v.is_finite() && v.abs() <= 1.0),
        "{name}"
    );
}

/// One test a fighter: its written fight against a foe the composer writes too.
#[allow(unused_macros)]
macro_rules! fights {
    ($($test:ident: $name:literal v $foe:literal,)*) => {
        $(
            #[test]
            fn $test() {
                written::written_fight_holds($name, $foe);
            }
        )*
    };
}
#[allow(unused_imports)]
pub(crate) use fights;
