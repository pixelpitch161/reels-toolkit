//! Composer 2, stage 1 (the pilot): TRUMPET, CLARINET and TUBA are written by the new composer under the Composed
//! arrangement, on real recorded fights. A written fight is the same twice, its heavy-hit notes are on the hits'
//! exact times, its showy playing comes in after the first third, and every note sits inside the level window. A
//! fighter without an idiom sheet, a pinned fighter and a Classic build are as they were.

use bf_content::SoundBuild;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_harness::episode::fight_file;
use bf_sound::music::player::{REACH, loudest, sounded};
use bf_sound::music::written::{NoteKind, Written};

/// The pair's fight file, and its first fight with a K.O. (seeds 1 to 12), simulated here.
fn fight(pair: &str) -> (Recording, FightFile) {
    let ff = fight_file(pair);
    let rec = (1..=12u64)
        .find_map(|seed| {
            let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).ok()?;
            bf_sim::run(&setup, true).ok().filter(|rec| rec.t_ko.is_some())
        })
        .expect("a K.O. in 12 seeds");
    (rec, ff)
}

fn composed(pair: &str) -> (Recording, FightFile) {
    let (rec, mut ff) = fight(pair);
    ff.music.arrangement = "composed".into();
    bf_content::validate(&ff).unwrap();
    (rec, ff)
}

fn written(rec: &Recording, ff: &FightFile) -> Option<Written> {
    let show = Show::new(rec, ff).unwrap();
    SoundBuild::new(&show, rec, ff).unwrap().ctx.written
}

#[test]
fn trumpet_v_clarinet_is_written_on_the_fight() {
    let (rec, ff) = composed("trumpet_vs_clarinet");
    let show = Show::new(&rec, &ff).unwrap();
    let build = SoundBuild::new(&show, &rec, &ff).unwrap();
    let w = build.ctx.written.as_ref().expect("both fighters have an idiom sheet");
    assert_eq!(w.parts.keys().collect::<Vec<_>>(), ["CLARINET", "TRUMPET"]);
    // the same fight is written the same twice
    assert_eq!(written(&rec, &ff).as_ref(), Some(w));
    let (t0, t1) = (show.grid.t_fight, show.t_ko);
    let third = (t1 - t0) / 3.0;
    for (name, part) in &w.parts {
        let notes = &part.notes;
        assert!(notes.len() > 40, "{name}: {} notes", notes.len());
        assert!(notes.windows(2).all(|p| p[0].t <= p[1].t), "{name}: in time order");
        for n in notes {
            assert!(
                n.t >= t0 - 2e-5 && n.t <= t1 + 2e-5,
                "{name}: {:?} at {} outside {t0} to {t1}",
                n.kind,
                n.t
            );
        }
        // a heavy-hit note is on its hit's exact time, where the band's drummer kicks
        for n in notes.iter().filter(|n| n.kind == NoteKind::Heavy) {
            assert!(
                w.kicks.iter().any(|k| (k - n.t).abs() < 2e-5),
                "{name}: heavy note at {}",
                n.t
            );
        }
        // the playing starts plain: beside the heavy hits' own sound, nothing showy in the first third
        let early = notes
            .iter()
            .filter(|n| n.t < t0 + third && n.kind != NoteKind::Heavy && n.showy);
        assert_eq!(early.count(), 0, "{name}: showy playing in the first third");
        // and it never takes over: at most 35% of the last third's notes
        let late: Vec<_> = notes.iter().filter(|n| n.t >= t0 + 2.0 * third).collect();
        let shown = late.iter().filter(|n| n.showy).count();
        assert!(
            shown > 0 && shown as f64 <= 0.35 * late.len() as f64,
            "{name}: {shown} of {}",
            late.len()
        );
        // the level window: 8 dB, at most 3 dB over the tune, and the player reaches every note's level
        let pp = &build.ctx.cfg[show.names.iter().position(|n| n == name).unwrap()].pp;
        let most = 10f64.powf(REACH / 20.0);
        for n in notes {
            assert!((-5.0..=3.0).contains(&n.db), "{name}: {} dB at {}", n.db, n.t);
            let (x, f) = sounded(&build.ctx, pp, &n.play, n.cap).unwrap();
            assert!(
                loudest(&x, n.play.dur) > 0.0 && f < most && f > 1.0 / most,
                "{name}: {f} at {}",
                n.t
            );
        }
        // the tune is the part the rest of the build reads
        assert!(build.ctx.composed.contains_key(name));
    }
    assert!(w.kicks.iter().all(|k| *k > t0 && *k < t1) && !w.kicks.is_empty());
    // no fighter plays bass here: the band's bass plays every bar
    assert!(w.band_bass.iter().all(|b| *b));
    // the winner ends on its K.O. note and plays the solo; the loser has none
    let (win, lose) = (&w.parts[&show.names[show.win]], &w.parts[&show.names[1 - show.win]]);
    let last = win.notes.last().unwrap();
    assert!(last.kind == NoteKind::Ko && (last.t - t1).abs() < 2e-5);
    assert!(
        !win.solo.is_empty()
            && win
                .solo
                .iter()
                .all(|n| n.t >= show.t_solo - 2e-5 && n.kind == NoteKind::Solo)
    );
    assert!(lose.solo.is_empty() && lose.notes.iter().all(|n| n.kind != NoteKind::Ko));
    // the soundtrack is whole
    let st = build.master(&build.score().unwrap());
    assert!(st.master.as_flattened().iter().all(|v| v.is_finite() && v.abs() <= 1.0));
}

#[test]
fn the_tuba_takes_the_bass_in_turns_against_an_unwritten_bass_drum() {
    let (rec, mut ff) = composed("bassdrum_vs_tuba");
    // the bass drum is pinned: it plays its composed part as before
    ff.music.pinned = vec!["BASS DRUM".into()];
    bf_content::validate(&ff).unwrap();
    let show = Show::new(&rec, &ff).unwrap();
    let build = SoundBuild::new(&show, &rec, &ff).unwrap();
    let w = build.ctx.written.as_ref().expect("the tuba has an idiom sheet");
    assert_eq!(w.parts.keys().collect::<Vec<_>>(), ["TUBA"]);
    assert!(build.ctx.composed.contains_key("TUBA"));
    let tuba = &w.parts["TUBA"].notes;
    let (bass, tune) = (
        tuba.iter().filter(|n| n.kind == NoteKind::Bass).count(),
        tuba.iter().filter(|n| n.kind == NoteKind::Tune).count(),
    );
    assert!(bass > 8 && tune > 8, "{bass} bass notes, {tune} tune notes");
    // the band's bass rests in the bars the tuba plays bass, and plays in the others
    let bar = show.grid.bar;
    let fight = (show.grid.t_fight / bar).round() as usize..(show.t_ko / bar).floor() as usize;
    let rests = fight.clone().filter(|b| !w.band_bass[*b]).count();
    assert!(rests > 0 && rests < fight.len(), "{rests} of {}", fight.len());
    for n in tuba.iter().filter(|n| n.kind == NoteKind::Bass) {
        assert!(
            !w.band_bass[(n.t / bar + 1e-6).floor() as usize],
            "the band's bass under the tuba's at {}",
            n.t
        );
    }
    let st = build.master(&build.score().unwrap());
    assert!(st.master.as_flattened().iter().all(|v| v.is_finite() && v.abs() <= 1.0));
}

#[test]
fn a_pinned_fighter_a_sheetless_fight_and_classic_are_not_written() {
    // a pinned fighter keeps its lines: the composer writes the other one only
    let (rec, mut ff) = composed("trumpet_vs_clarinet");
    ff.music.pinned = vec!["TRUMPET".into()];
    bf_content::validate(&ff).unwrap();
    let w = written(&rec, &ff).expect("the clarinet is written");
    assert_eq!(w.parts.keys().collect::<Vec<_>>(), ["CLARINET"]);
    // both pinned: nothing is written
    ff.music.pinned = vec!["TRUMPET".into(), "CLARINET".into()];
    assert_eq!(written(&rec, &ff), None);
    // a drum is written too, and pinned it is not: with both pinned the build is 1.10.0's
    let (rec, mut ff) = composed("bassdrum_vs_tuba");
    ff.music.pinned = vec!["TUBA".into()];
    bf_content::validate(&ff).unwrap();
    let w = written(&rec, &ff).expect("the bass drum is written");
    assert_eq!(w.parts.keys().collect::<Vec<_>>(), ["BASS DRUM"]);
    assert!(w.parts["BASS DRUM"].own_levels);
    ff.music.pinned = vec!["TUBA".into(), "BASS DRUM".into()];
    bf_content::validate(&ff).unwrap();
    assert_eq!(written(&rec, &ff), None);
    // Classic has no written score, whoever fights
    let (rec, ff) = fight("trumpet_vs_clarinet");
    assert_eq!(ff.music.arrangement, "classic");
    assert_eq!(written(&rec, &ff), None);
}
