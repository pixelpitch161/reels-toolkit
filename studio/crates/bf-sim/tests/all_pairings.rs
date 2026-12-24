//! Every offered pairing, from both corners, fights a few seeds to the end: no panic, no number that is not finite in
//! the positions, speeds or hit points, nobody further out than a throw can carry a fighter (the ropes are at 3.0;
//! TENOR SAX's stage dive reaches 3.9 by design), and nobody left standing outside the ropes. Once as the fights made
//! before the rework were, and once under every edition of the rework's ground rules, each fighter in its newest form:
//! the newest edition is what a new fight in the app gets, and the fights made under the older ones are still opened.
//! About 15 seconds in a release build.
//!
//! Written by the code review of 2026-11-23 (findings F1 and F2). On studio-v1.8.1 it failed for TUBA v VIOLIN (every
//! seed: positions became NaN once the VIOLIN was swallowed) and for BASS GUITAR (a FRET SLIDE or SLINGSHOT dash that
//! missed near a rope carried it out of the ring); 1.8.2 fixed both. A standing quick test: every new fighter is in
//! it through the rosters (`docs/studio/HANDOFF.md`, How to add a fighter), and every rework through `latest_form`.
//! `ALL_PAIRINGS_SEEDS=40` runs more seeds per pairing (about 1.5 minutes).
//!
//! The newest forms and the check on who stays outside came with the code review of 2026-12-16: until then only the
//! fights of before the rework were swept, and two ways a held fighter was pressed out through the ropes went unseen.
//! From the second edition on they are gone (`second_edition.rs`). The fights made before it keep them, as they keep
//! everything, so only what still can be mended is held to that check.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_core::event::Value;
use bf_core::fightfile::REWORK;
use bf_core::recording::{Array, Recording};
use bf_sim::brain::starter::latest_form;
use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::{Rules, Setup, SimError, run};

/// The furthest a fighter's centre may be from the middle of the ring on either axis.
const FURTHEST: f64 = 4.0;
/// The same in a fight made before the second edition, where a fighter that cannot move away may be pressed out (up to
/// 4.8 from the middle in some 100,000 fights).
const FURTHEST_BEFORE: f64 = 5.0;
/// Where the ropes are.
const ROPES: f64 = 3.0;
/// A fighter's centre may be out over the ropes (a slide or a throw that carries it on) for this many frames in a row,
/// one second; the longest of 96,000 fights was 18.
const STAYS: usize = 30;
/// The fighters with a move that takes them out over the ropes for longer: the stage dive, the wrecking ball's swing,
/// the satellite, the serpent's head round an enemy that stands at them, and the penalty taker's run-up.
const GOES_OUT: [&str; 5] = ["TENOR SAX", "BARI SAX", "ALTO SAX", "OPHICLEIDE", "BASS DRUM"];
/// The fighters with a move that takes their enemy out over the ropes, and for how many frames at most: the shredder has
/// it for 2.4 beats, 51 frames at 84 bpm, and coughs it back into the ring; the goal's net stands behind the ropes, and
/// holds it for a beat and a half; and the last key of the PIANO (RIGHT NOTE) stands behind the corner of the ring: they sit
/// on it for three beats, 65 frames at 84 bpm, and up to 28 more of the throw there and the way back, from and to wherever
/// they are in the ring, are outside.
const TAKES_OUT: [(&str, usize); 3] = [("CONTRA-ALTO CLARINET", 55), ("BASS DRUM", 45), ("PIANO", 93)];

fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_dev.json")).expect("the dev roster loads"));
    // the retired fighters are never offered
    all.retain(|f| f.name != "GUITAR" && f.name != "SAX");
    all
}

#[test]
fn every_pairing_fights_to_the_end_inside_the_ring() {
    sweep(None);
}

#[test]
fn every_pairing_in_its_newest_forms_fights_to_the_end_inside_the_ring() {
    for edition in 1..=REWORK {
        sweep(Some(edition));
    }
}

/// One fight; `edition`: under that edition of the rework's ground rules, each fighter in its newest form.
fn fight(pair: [&FighterCfg; 2], bpm: f64, seed: u64, edition: Option<i64>) -> Result<Recording, SimError> {
    let mut rules = Rules::new(bpm, 3.5);
    if let Some(edition) = edition {
        let forms = pair.map(|f| Value::Int(latest_form(&f.name)));
        let rework = BTreeMap::from([
            ("rework".to_string(), Value::Int(edition)),
            ("forms".to_string(), Value::List(forms.to_vec())),
        ]);
        rules.apply(&rework).expect("the rework's rules");
    }
    let setup = Setup {
        fighters: pair,
        rules,
        seed,
    };
    run(&setup, true)
}

/// Fights every pairing, under that edition of the rework's ground rules or without them.
fn sweep(edition: Option<i64>) {
    let all = roster();
    let seeds: u64 = std::env::var("ALL_PAIRINGS_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    // (while a fighter is being made: only its own pairings, and more seeds of them)
    let only = std::env::var("ALL_PAIRINGS_ONLY").ok();
    let bpms = [120.0, 84.0, 174.0];
    let jobs: Vec<(usize, usize)> = (0..all.len())
        .flat_map(|a| (0..all.len()).map(move |b| (a, b)))
        .filter(|&(a, b)| only.as_ref().is_none_or(|n| all[a].name == *n || all[b].name == *n))
        .collect();
    let next = AtomicUsize::new(0);
    let problems = Mutex::new(Vec::<String>::new());
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(a, b)) = jobs.get(i) else { break };
                    for seed in 1..=seeds {
                        let bpm = bpms[(seed as usize + a + b) % bpms.len()];
                        let tag = format!("{} v {} seed {seed} at {bpm} bpm", all[a].name, all[b].name);
                        let pair = [&all[a], &all[b]];
                        let fought = std::panic::catch_unwind(|| fight(pair, bpm, seed, edition));
                        let said = match fought {
                            Err(_) => Some(format!("{tag}: the fight panicked")),
                            Ok(Err(e)) => Some(format!("{tag}: {e}")),
                            Ok(Ok(rec)) => {
                                let before = edition.is_none_or(|n| n < 2);
                                let stays = [0, 1].map(|k| {
                                    let taken = TAKES_OUT.iter().find(|(name, _)| *name == pair[1 - k].name);
                                    match taken {
                                        _ if before || GOES_OUT.contains(&pair[k].name.as_str()) => usize::MAX,
                                        Some(&(_, frames)) => frames,
                                        None => STAYS,
                                    }
                                });
                                let furthest = if before { FURTHEST_BEFORE } else { FURTHEST };
                                first_problem(&rec.arrays, furthest, stays).map(|p| format!("{tag}: {p}"))
                            }
                        };
                        if let Some(said) = said {
                            problems.lock().unwrap_or_else(|e| e.into_inner()).push(said);
                        }
                    }
                }
            });
        }
    });
    let mut problems = problems.into_inner().unwrap_or_else(|e| e.into_inner());
    problems.sort();
    assert!(
        problems.is_empty(),
        "{} fights went wrong (edition {edition:?}), the first of them:\n{}",
        problems.len(),
        problems.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// The first thing wrong in a recording's per-frame arrays, in words; `furthest`: how far from the middle a fighter may
/// be, `stays`: for how many frames in a row each may be out over the ropes.
fn first_problem(arrays: &BTreeMap<String, Array>, furthest: f64, stays: [usize; 2]) -> Option<String> {
    for key in ["P", "V", "HP"] {
        let Some(Array::F64 { data, shape }) = arrays.get(key) else {
            return Some(format!("the recording has no {key} array of floats"));
        };
        let per_frame = (data.len() / shape.first().copied().unwrap_or(1).max(1)).max(1);
        if let Some(j) = data.iter().position(|x| !x.is_finite()) {
            return Some(format!("{key} is not a finite number from frame {}", j / per_frame));
        }
        if key == "P"
            && let Some(j) = data.iter().position(|x| x.abs() > furthest)
        {
            let side = if (j / 2) % 2 == 0 { "left" } else { "right" };
            return Some(format!(
                "the {side} fighter is outside the ring from frame {} (a coordinate of {:.1}, the ropes are at 3.0)",
                j / per_frame,
                data[j]
            ));
        }
        if key == "P" {
            for (k, side) in ["left", "right"].into_iter().enumerate() {
                let (from, frames) = longest_stay(data, k);
                if frames > stays[k] {
                    return Some(format!(
                        "the {side} fighter stays outside the ropes for {frames} frames from frame {from}"
                    ));
                }
            }
        }
    }
    None
}

/// The longest stay of fighter `k`'s centre outside the ropes in the positions `p`: from which frame, how many.
fn longest_stay(p: &[f64], k: usize) -> (usize, usize) {
    let mut longest = (0, 0);
    let mut now = 0;
    for (i, at) in p.as_chunks::<4>().0.iter().enumerate() {
        let out = at[2 * k].abs().max(at[2 * k + 1].abs()) > ROPES;
        now = if out { now + 1 } else { 0 };
        if now > longest.1 {
            longest = (i + 1 - now, now);
        }
    }
    longest
}
