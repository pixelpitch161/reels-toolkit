//! Whole fights of the PIANO's second form with their sound: the music does not change what happens in them, and in the
//! finished soundtrack the band and the enemy are gone where it does not dare to play the A.

use bf_content::SoundBuild;
use bf_core::event::Value;
use bf_core::fightfile::{FightFile, REWORK};
use bf_core::grid::Grid;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_harness::fight::{roster, same_event};
use bf_sim::{run, setup_from};
use bf_sound::SRF;

/// PIANO, second form, against the TRUMPET's second.
fn file(seed: u64) -> FightFile {
    let mut ff = bf_content::starter("PIANO", "TRUMPET").expect("the two can fight");
    ff.tempo_bpm = 140.0;
    ff.dmg_scale = 0.45;
    ff.seed = Some(seed);
    ff.music.arrangement = "composed".into();
    ff.pair_rules.insert("rework".into(), Value::Int(REWORK));
    ff.pair_rules
        .insert("forms".into(), Value::List(vec![Value::Int(2), Value::Int(2)]));
    ff
}

fn fight(ff: &FightFile) -> Recording {
    let seed = ff.seed.expect("a seed");
    run(&setup_from(ff, roster(), seed).expect("sets up"), true).expect("fights")
}

/// The first form's roll has the rows of its line; the second plays the same tune in every song.
#[test]
fn whole_fights_are_the_same_in_every_song() {
    let ff = file(1);
    let mut other = ff.clone();
    other.music.key = if ff.music.key == "C" { "E".into() } else { "C".into() };
    other.music.chord_loop.swap(1, 2);
    other.music.music_seed += 1;
    let (a, b) = (fight(&ff), fight(&other));
    assert!(a.events.iter().filter(|e| e.kind == "pn_note").count() > 20);
    assert_eq!(a.events.len(), b.events.len());
    assert!(a.events.iter().zip(&b.events).all(|(a, b)| same_event(a, b)));
}

/// Where it stops before the A, everybody else is at least 20 dB softer than in the beat before; and its tune is over them.
#[test]
fn whole_fights_fall_silent_where_the_a_should_be() {
    let (ff, rec) = (1..=8)
        .map(|seed| (file(seed), fight(&file(seed))))
        .find(|(_, rec)| rec.t_ko.is_some() && holes(rec).len() > 1)
        .expect("a fight in which it does not dare twice");
    let show = Show::new(&rec, &ff).unwrap();
    let build = SoundBuild::new(&show, &rec, &ff).unwrap();
    let done = build.master(&build.score().unwrap());
    let own = build.ctx.bus_of("PIANO");
    let beat = show.grid.beat;
    let rms = |mine: bool, a: f64, z: f64| {
        let [a, z] = [a, z].map(|t| (t * SRF) as usize);
        let all = done.stems.iter().filter(|(n, _)| (**n == own) == mine && *n != "fx");
        let sum: f64 = all.flat_map(|(_, x)| x[a..z].iter().flatten()).map(|v| v * v).sum();
        10.0 * (sum / (z - a) as f64 + 1e-12).log10()
    };
    for t in holes(&rec) {
        let (before, after) = (rms(false, t - beat, t - 0.1), rms(false, t + 0.03, t + 0.9 * beat));
        assert!(after < before - 20.0, "at {t}: {before:.1} dB and then {after:.1} dB");
    }
    let mut over: Vec<f64> = rec
        .events
        .iter()
        .filter(|e| e.kind == "pn_note" && e.t < show.t_ko - 0.2)
        .map(|e| rms(true, e.t, e.t + 0.15) - rms(false, e.t, e.t + 0.15))
        .collect();
    over.sort_by(f64::total_cmp);
    let middle = over[over.len() / 2];
    assert!(
        (3.0..18.0).contains(&middle),
        "its notes stand {middle:.1} dB over the rest"
    );
}

/// When a tune of it stops before the A and nothing breaks that off for a beat.
fn holes(rec: &Recording) -> Vec<f64> {
    let beat = Grid::new(140.0).beat;
    let over = rec.t_ko.unwrap_or(0.0);
    rec.events
        .iter()
        .filter(|e| e.kind == "pn_hole" && e.t + beat < over)
        .filter(|h| {
            !rec.events
                .iter()
                .any(|e| e.kind == "pn_drop" && (h.t..h.t + beat).contains(&e.t))
        })
        .map(|e| e.t)
        .collect()
}
