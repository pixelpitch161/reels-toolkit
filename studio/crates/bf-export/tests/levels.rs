//! The saved levels (`ballfight levels`, `bf_content::levels_table`): the first layer of the balance. A saved level
//! puts a fighter where it belongs over the reference band, so that the trim of a fight, which reaches 9 dB up and
//! 18 down, has the way left that the fight's own band asks for.

use bf_content::levels_table::{self, Saved};
use bf_content::{SoundBuild, measure_level};
use bf_core::fightfile::FightFile;
use bf_core::show::Show;
use bf_sim::Setup;
use bf_sound::{heard, polish};

/// What `ballfight levels` measures of `fighter` in its reference fight, and how far over the band it then stands
/// in the mix of that fight, in dB.
fn measured(fighter: &str) -> (Saved, f64) {
    let file = format!("bold_{}.toml", fighter.to_lowercase().replace([' ', '-'], "_"));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fights/dev")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let ff = FightFile::parse(&text).expect("a fight file");
    assert_eq!(ff.fighters[0], fighter);
    let seed = ff.seed.expect("a seed");
    let set: Setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).expect("a set-up");
    let rec = bf_sim::run(&set, true).expect("the fight runs");
    let (_, saved) = measure_level(&rec, &ff, levels_table::of(fighter)).expect("a level");

    let show = Show::new(&rec, &ff).expect("a show");
    let build = SoundBuild::new(&show, &rec, &ff).expect("a soundtrack");
    let mix = build.score().expect("a score");
    let mut plan = build.plan(None).expect("the Composed plan");
    plan.parts[0].saved = Some(saved.gain);
    let buses = polish::treated(&mix, &build.levels(), &plan);
    let band = polish::band(&buses, &plan);
    let (from, to) = plan.window;
    let over = heard::over_band(&buses[&plan.parts[0].bus], &band, from, to).expect("it sounds");
    (saved, over)
}

/// Five fighters of different families: a low one, a piercing one, a struck one, a bowed one and a reed.
///
/// - A fighter's kind (low, piercing) is the table's: a row keeps the kind it has. So its gain is measured with the
///   treatment of that kind, the one every mix gives it. (It was measured with the treatment of the kind this run
///   alone would give it: a TRUMPET came out 0.7 dB short.)
/// - The table is up to date: each row is what is measured today, give or take 3 dB. (Every row but a few was still
///   the one from before Composer 2 wrote the parts, up to 15 dB out, and a MARIMBA stood up to 9 dB under its
///   place in three fights out of four, its trim at its limit.) When this fails, a voice, a written part or a
///   fighter's own sounds have changed: write the table again (`ballfight levels`, see HANDOFF).
#[test]
fn the_saved_levels_are_what_the_mix_needs() {
    let fighters = ["TUBA", "TRUMPET", "MARIMBA", "CELLO", "SOPRANO SAX"];
    let rows: Vec<(&str, Saved, f64)> = std::thread::scope(|s| {
        // two at a time: a mix takes over a gigabyte
        let halves: Vec<_> = fighters
            .chunks(3)
            .map(|some| s.spawn(move || some.iter().map(|f| (*f, measured(f))).collect::<Vec<_>>()))
            .collect();
        halves
            .into_iter()
            .flat_map(|h| h.join().expect("measured"))
            .map(|(f, (saved, over))| (f, saved, over))
            .collect()
    });
    let mut wrong = Vec::new();
    for (fighter, saved, over) in rows {
        let row = levels_table::of(fighter).expect("a row");
        assert_eq!(
            (saved.low(), saved.piercing()),
            (row.low(), row.piercing()),
            "{fighter}"
        );
        if (over - polish::OVER_BAND).abs() > 0.01 {
            wrong.push(format!("{fighter} stands {over:+.2} dB over its reference band"));
        }
        let stale = heard::db(saved.gain / row.gain);
        if stale.abs() > 3.0 {
            wrong.push(format!("{fighter}'s row is {stale:+.1} dB out"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
