//! A 60 fps video is drawn from the same fight as the 30 fps one: the fight steps 120 times a second whatever the
//! frame rate, so recording it twice as often changes nothing in it.

use bf_core::fightfile::FightFile;
use bf_core::recording::Array;

/// Every fight file of `studio/fights`, each fought with a few seeds at 30 and at 60 frames a second: the same
/// winner at the same moment, the same events, and every other frame of the 60 fps recording is the 30 fps one.
#[test]
fn a_fight_recorded_at_60_is_the_fight_at_30() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("the fights folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let mut fought = 0;
    for path in files {
        let ff = FightFile::parse(&std::fs::read_to_string(&path).expect("read")).expect("a fight file");
        for seed in [1u64, 7, 12345] {
            let Ok(setup) = bf_sim::setup_from(&ff, bf_content::roster(), seed) else {
                continue;
            };
            let at30 = bf_sim::run(&setup, true).expect("30");
            let mut setup60 = setup.clone();
            setup60.rules.fps = 60;
            let at60 = bf_sim::run(&setup60, true).expect("60");
            let name = format!("{} seed {seed}", path.display());
            assert_eq!((at60.fps, at30.fps), (60, 30), "{name}");
            assert_eq!((at60.winner, at60.t_ko), (at30.winner, at30.t_ko), "{name}");
            assert_eq!(at60.events, at30.events, "{name}");
            let (Some(Array::F64 { data: p60, .. }), Some(Array::F64 { data: p30, .. })) =
                (at60.arrays.get("P"), at30.arrays.get("P"))
            else {
                panic!("{name}: no P");
            };
            let (n60, n30) = (p60.len() / 4, p30.len() / 4);
            // (a K.O. between two frames is a last frame of its own in both)
            for i in 0..n30 - 1 {
                assert_eq!(
                    p30[i * 4..i * 4 + 4],
                    p60[2 * i * 4..2 * i * 4 + 4],
                    "{name}: frame {i}"
                );
            }
            if at30.t_ko.is_some() {
                assert_eq!(p30[(n30 - 1) * 4..], p60[(n60 - 1) * 4..], "{name}: the K.O. frame");
            }
            fought += 1;
        }
    }
    assert!(fought >= 10, "only {fought} fights");
}
