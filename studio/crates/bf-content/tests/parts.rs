//! The parts' hooks that the example episode's own soundtrack never runs: what a fight file asks of them that they
//! cannot play is an error in words, and every chord type walks and climbs.

mod common;

use bf_content::SoundBuild;
use bf_core::fightfile::FightFile;
use bf_core::show::Show;
use bf_sound::mix::Mix;

use common::episode;

/// What a fight file can ask of the parts that they cannot play: each is an error.
#[test]
fn a_fight_file_the_parts_cannot_play_is_an_error() {
    let ep = episode();
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let play = |ff: &FightFile, k: usize, what: &str| -> String {
        let b = SoundBuild::new(&show, &ep.rec, ff).unwrap();
        let mut mix = Mix::new(show.grid.dur + 4.0);
        let (part, bed) = (b.sounds[k].as_ref(), b.bed.as_ref());
        let result = match what {
            "title_blast" => part.title_blast(&b.ctx, bed, &mut mix, 0.004),
            "play" => part.play(&b.ctx, bed, &mut mix),
            "solo" => part.solo(&b.ctx, bed, &mut mix, show.t_solo),
            _ => unreachable!(),
        };
        result.unwrap_err().to_string()
    };
    // No title hits at all (Python: `hits[-1]` of an empty tuple).
    let mut ff = ep.ff.clone();
    ff.music.title_hits.insert("FLUTE".into(), Vec::new());
    ff.music.title_hits.insert("TROMBONE".into(), Vec::new());
    assert_eq!(play(&ff, 0, "title_blast"), "FLUTE: the title hits are an empty list");
    assert_eq!(
        play(&ff, 1, "title_blast"),
        "TROMBONE: the title hits are an empty list"
    );
    // A rest in the FLUTE's line, which plays a note on every 8th (Python: `int(None)`).
    let mut ff = ep.ff.clone();
    ff.music.lines.get_mut("FLUTE").unwrap().fill(None);
    let e = play(&ff, 0, "play");
    assert!(e.starts_with("FLUTE: FLUTE's line has a rest at "), "{e}");
    // An empty solo for the TROMBONE (Python: `max()` of nothing); the FLUTE just plays none.
    let mut ff = ep.ff.clone();
    ff.music.solos.insert("TROMBONE".into(), Vec::new());
    assert_eq!(play(&ff, 1, "solo"), "TROMBONE: TROMBONE's solo has no notes");
    // A note no trombone can make (a MIDI note so high that no harmonic fits under 7 kHz).
    let mut ff = ep.ff.clone();
    ff.music.title_hits.insert("TROMBONE".into(), vec![40, 127]);
    let e = play(&ff, 1, "title_blast");
    assert!(
        e.starts_with("note: TROMBONE gives samples that are not numbers for MIDI note 127"),
        "{e}"
    );
}

/// A chord too small for the TROMBONE's bass would be an error in words, not a panic (`walk_note` needs a second
/// note above the root, the climb in `last_bar` at least one note): every chord type the kit names has three
/// notes or more, so through the public hooks each one walks and climbs.
#[test]
fn every_chord_type_walks_and_climbs() {
    use bf_content::fighters::trombone::TromboneSound;
    use bf_core::harmony::QUALITY;
    let ep = episode();
    for (quality, intervals) in QUALITY {
        let chord = format!("E{quality}");
        let mut ff = ep.ff.clone();
        ff.music.chords_intro.iter_mut().for_each(|c| *c = chord.clone());
        ff.music.chord_loop.iter_mut().for_each(|c| *c = chord.clone());
        let show = Show::new(&ep.rec, &ff).unwrap();
        let b = SoundBuild::new(&show, &ep.rec, &ff).unwrap_or_else(|e| panic!("{chord}: {e}"));
        let grid = &show.grid;
        // The third 8th of bar 4: `table[2]`, the root (E2, the register's bottom) plus the chord's second note.
        let t = grid.bar_t(4.0) + grid.beat;
        let walk = TromboneSound::new(1, "bass").walk_note(&b.ctx, t);
        assert_eq!(walk, Ok(40 + intervals[1]), "{chord}");
        let mut mix = Mix::new(grid.dur + 4.0);
        b.sounds[1]
            .last_bar(&b.ctx, b.bed.as_ref(), &mut mix)
            .unwrap_or_else(|e| panic!("{chord}: {e}"));
        let bus = mix
            .bus("trombone")
            .unwrap_or_else(|| panic!("{chord}: the climb played nothing"));
        assert!(bus.iter().any(|f| *f != [0.0, 0.0]), "{chord}: the climb is silent");
    }
}
