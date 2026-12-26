//! The dev command of Composer 2: what the composer wrote for a recorded fight, and how level its notes are.
//!
//! ```text
//! cargo run --release -p bf-harness --example written_report -- <fight.toml> <fight.bfrec> [--bars] [--notes | --all] [--master]
//! ```
//!
//! For each written fighter: its notes by kind, the ways they are played (techniques, mutes, slurs, bends), the
//! share of showy notes in each third of the fight, and the level of every note as the player plays it (the held
//! part of the note, the player's level factor and its place in the window), against the fighter's usual tune note. Then what the
//! band reads: the kicks, the bars its own bass rests, the middle section's chords. `--bars` also prints the parts
//! bar by bar. It renders notes, it is not a test run.

use std::collections::BTreeMap;

use bf_content::SoundBuild;
use bf_content::composer2::idiom::Set;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::music::player::{REACH, loudest, sounded};
use bf_sound::music::written::{NoteKind, WrittenNote};
use bf_sound::voice::engine2::play::Stops;

/// An organ's registrations, to name a note's stops.
const SETS: [Set; 9] = [
    Set::Soft,
    Set::Flutes,
    Set::Strings,
    Set::Principal,
    Set::Chorus,
    Set::Grand,
    Set::Full,
    Set::Trumpet,
    Set::Oboe,
];

fn db(x: f64) -> f64 {
    20.0 * x.max(1e-12).log10()
}

fn name(m: f64) -> String {
    const N: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
    let k = m.round() as i32;
    format!("{}{}", N[k.rem_euclid(12) as usize], k.div_euclid(12) - 1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(fight), Some(rec)) = (args.first(), args.get(1)) else {
        eprintln!("written_report <fight.toml> <fight.bfrec> [--bars] [--notes | --all] [--master]");
        std::process::exit(1);
    };
    let bars = args.iter().any(|a| a == "--bars");
    let levels = args.iter().any(|a| a == "--master");
    let each = args.iter().any(|a| a == "--notes" || a == "--all");
    let all = args.iter().any(|a| a == "--all");
    let ff = FightFile::parse(&std::fs::read_to_string(fight).expect("the fight file reads")).expect("it parses");
    let rec = Recording::read(std::path::Path::new(rec)).expect("the recording reads");
    let show = Show::new(&rec, &ff).expect("the fight has a K.O.");
    let build = SoundBuild::new(&show, &rec, &ff).expect("the build");
    let ctx = &build.ctx;
    let grid = &show.grid;
    let Some(written) = &ctx.written else {
        println!("no written score: no fighter of this fight has an idiom sheet (or both are pinned)");
        return;
    };
    let (t0, t1) = (grid.t_fight, show.t_ko);
    println!(
        "{} v {}, theme {}, FIGHT! {:.2} s (bar {}), K.O. {:.2} s (bar {}), {} wins",
        show.names[0],
        show.names[1],
        ff.music.theme,
        t0,
        (t0 / grid.bar).round(),
        t1,
        (t1 / grid.bar).floor(),
        show.names[show.win]
    );
    let fight_bars = (t0 / grid.bar).round() as usize..=(t1 / grid.bar).floor() as usize;
    let chords: Vec<String> = fight_bars
        .clone()
        .filter_map(|b| ctx.harmony.chords.get(b).map(|c| format!("{b}:{c}")))
        .collect();
    println!("chords {}", chords.join(" "));
    println!(
        "band: {} kicks on heavy hits; its bass rests in {} of {} fight bars",
        written.kicks.len(),
        fight_bars
            .clone()
            .filter(|b| written.band_bass.get(*b) == Some(&false))
            .count(),
        fight_bars.clone().count()
    );
    for (k, fighter) in show.names.iter().enumerate() {
        let Some(part) = written.parts.get(fighter) else {
            println!("\n{fighter}: not written (plays as in 1.10.0)");
            continue;
        };
        let pp = &ctx.cfg[k].pp;
        let notes = &part.notes;
        println!("\n{fighter}: {} notes, {} in its solo", notes.len(), part.solo.len());
        let mut kinds: BTreeMap<NoteKind, usize> = BTreeMap::new();
        let mut ways: BTreeMap<String, usize> = BTreeMap::new();
        for n in notes {
            *kinds.entry(n.kind).or_default() += 1;
            let p = &n.play;
            let mut tags = Vec::new();
            if format!("{:?}", p.technique) != "Normal" {
                tags.push(format!("{:?}", p.technique));
            }
            if format!("{:?}", p.mute) != "Open" {
                tags.push(format!("mute {:?}", p.mute));
            }
            if let Some(at) = p.position {
                tags.push(if at < 0.1 { "sul ponticello" } else { "sul tasto" }.into());
            }
            if p.slur_from.is_some() {
                tags.push(if p.bend.is_some_and(|b| b.cents == 0.0) {
                    "glide".into()
                } else {
                    "slur".into()
                });
            }
            if let Some(b) = p.bend.filter(|b| b.cents != 0.0) {
                tags.push(if b.cents < -150.0 {
                    "fall".into()
                } else if b.cents > 0.0 {
                    "doit".into()
                } else {
                    "bend".to_string()
                });
            }
            if p.scoop.is_some() {
                tags.push("scoop".into());
            }
            if p.swell.is_some() {
                tags.push(if p.swell.is_some_and(|s| s.from > s.to) {
                    "sforzando".into()
                } else {
                    "swell".into()
                });
            }
            if p.vibrato.is_some() {
                tags.push("vibrato".into());
            }
            if p.accent > 0.0 {
                tags.push("accent".into());
            }
            // a piano's pedals, an organ's stops and box, an accordion's registers
            if p.pedals.sustain >= 0.95 {
                tags.push("sustain pedal".into());
            } else if p.pedals.sustain > 0.0 {
                tags.push("half pedal".into());
            }
            if p.pedals.soft {
                tags.push("soft pedal".into());
            }
            if p.pedals.sostenuto {
                tags.push("middle pedal".into());
            }
            if let Some(stops) = p.stops {
                let plain = Stops { octave: false, ..stops };
                let set = SETS.iter().find(|set| set.stops() == plain);
                tags.push(set.map_or("stops (other)".to_string(), |set| format!("stops {set:?}")));
                if stops.octave {
                    tags.push("octave coupler".into());
                }
            }
            if p.expression.is_some() && format!("{:?}", p.mute) != "Plunger" {
                tags.push("swell box".into());
            }
            if let Some(r) = p.register {
                tags.push(format!("register {r:?}"));
            }
            // a mallet instrument's choice of mallet (a kit's stick is no choice)
            if let Some(m) = p.mallet.filter(|m| format!("{m:?}") != "Stick") {
                tags.push(format!("mallet {m:?}"));
            }
            for t in tags {
                *ways.entry(t).or_default() += 1;
            }
        }
        // the ways that are extra notes: a chord rolled under a note, the octave under it, tremolo picking
        for (i, n) in notes.iter().enumerate() {
            if n.kind == NoteKind::Chord {
                continue;
            }
            let under: Vec<&WrittenNote> = notes
                .iter()
                .filter(|o| {
                    o.kind == NoteKind::Chord && o.t > n.t - 0.25 && o.t < n.t + 0.12 && o.play.midi < n.play.midi
                })
                .collect();
            if under.len() >= 2 {
                *ways.entry("rolled chord".into()).or_default() += 1;
            } else if under.len() == 1 && (n.play.midi - under[0].play.midi - 12.0).abs() < 0.6 {
                *ways.entry("octave".into()).or_default() += 1;
            }
            let again = |a: &WrittenNote, b: &WrittenNote| {
                b.kind == a.kind && b.play.midi == a.play.midi && b.t - a.t < 0.13 && b.t > a.t
            };
            let run = notes[i..].windows(2).take_while(|w| again(&w[0], &w[1])).count();
            if run >= 2 && (i == 0 || !again(&notes[i - 1], n)) {
                *ways.entry("tremolo picking".into()).or_default() += 1;
            }
        }
        println!("  kinds {kinds:?}");
        println!("  ways  {ways:?}");
        let third = (t1 - t0) / 3.0;
        let shares: Vec<String> = (0..3)
            .map(|i| {
                let span: Vec<&WrittenNote> = notes
                    .iter()
                    .filter(|n| n.t >= t0 + third * i as f64 && (i == 2 || n.t < t0 + third * (i + 1) as f64))
                    .collect();
                let n = span.iter().filter(|n| n.showy).count();
                format!(
                    "{n}/{} ({:.0}%)",
                    span.len(),
                    100.0 * n as f64 / span.len().max(1) as f64
                )
            })
            .collect();
        println!("  showy notes by third of the fight: {}", shares.join(", "));
        // (a heavy hit's own sound is showy from the first bar: how many of each third's showy notes are those)
        let heavy: Vec<String> = (0..3)
            .map(|i| {
                let n = notes
                    .iter()
                    .filter(|n| n.t >= t0 + third * i as f64 && (i == 2 || n.t < t0 + third * (i + 1) as f64))
                    .filter(|n| n.showy && n.kind == NoteKind::Heavy)
                    .count();
                n.to_string()
            })
            .collect();
        println!("  of those, heavy hits' own sound: {}", heavy.join(", "));
        // each note's level as the player plays it: the held part of the note, its way's factor, its `db`
        let mut levels: Vec<(f64, &WrittenNote)> = Vec::new();
        // (and the notes at the end of the player's reach: what each would need)
        let mut reach: Vec<(f64, f64, &WrittenNote)> = Vec::new();
        for n in notes {
            let (full, f) = sounded(ctx, pp, &n.play, n.cap).expect("the note");
            reach.push((f, loudest(&full, n.play.dur), n));
            let held = ((n.play.dur.max(0.06)) * SRF) as usize;
            let x = &full[..full.len().min(held)];
            let rms = (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
            levels.push((db(rms * f) + n.db, n));
        }
        // (the victory solo's notes too)
        for n in &part.solo {
            let (full, f) = sounded(ctx, pp, &n.play, n.cap).expect("the note");
            reach.push((f, loudest(&full, n.play.dur), n));
        }
        let inside = |f: f64| db(f).abs() < REACH - 0.01;
        // (a drum's strokes are not levelled)
        let levelled = !part.own_levels;
        if let Some(reference) = reach
            .iter()
            .find(|(f, ..)| levelled && inside(*f))
            .map(|(f, l, _)| f * l)
        {
            for (_, l, n) in reach.iter().filter(|(f, ..)| !inside(*f)) {
                println!(
                    "  out of the player's reach: {:+.1} dB wanted at {:.2} s {} {:?} {:?} vel {} dur {:.3} at {:?}",
                    db(reference / l),
                    n.t,
                    name(n.play.midi),
                    n.kind,
                    n.play.technique,
                    n.play.vel,
                    n.play.dur,
                    n.play.position
                );
            }
        }
        let mut plain: Vec<f64> = levels
            .iter()
            .filter(|(_, n)| n.kind == NoteKind::Tune && n.db == 0.0)
            .map(|(l, _)| *l)
            .collect();
        plain.sort_by(f64::total_cmp);
        let usual = plain.get(plain.len() / 2).copied().unwrap_or(0.0);
        let rel: Vec<f64> = levels.iter().map(|(l, _)| l - usual).collect();
        let (lo, hi) = rel
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, z), v| (a.min(*v), z.max(*v)));
        let mut sorted = rel.clone();
        sorted.sort_by(f64::total_cmp);
        let pct = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
        println!(
            "  note levels against the usual tune note: lowest {lo:+.1} dB, 5% {:+.1}, 95% {:+.1}, highest {hi:+.1} dB \
             (window {:.1} dB, 5% to 95% {:.1} dB)",
            pct(0.05),
            pct(0.95),
            hi - lo,
            pct(0.95) - pct(0.05)
        );
        for kind in [
            NoteKind::Tune,
            NoteKind::Backing,
            NoteKind::Bass,
            NoteKind::Chord,
            NoteKind::Heavy,
            NoteKind::Restrike,
            NoteKind::Ko,
        ] {
            let ls: Vec<f64> = levels
                .iter()
                .filter(|(_, n)| n.kind == kind)
                .map(|(l, _)| l - usual)
                .collect();
            if ls.is_empty() {
                continue;
            }
            let mean = ls.iter().sum::<f64>() / ls.len() as f64;
            let (a, z) = ls.iter().fold((f64::MAX, f64::MIN), |(a, z), v| (a.min(*v), z.max(*v)));
            println!(
                "    {kind:?}: {} notes, mean {mean:+.1} dB, {a:+.1} to {z:+.1}",
                ls.len()
            );
        }
        let mut out: Vec<(f64, &WrittenNote)> = levels
            .iter()
            .map(|(l, n)| (l - usual, *n))
            // (one note of a chord sits further under: the chord as a whole is at a backing note's level)
            .filter(|(l, n)| *l > 3.0 || *l < if n.kind == NoteKind::Chord { -14.0 } else { -5.0 })
            .collect();
        out.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        for (l, n) in out.iter().take(14) {
            println!(
                "    outside: {l:+.1} dB at {:.2} s {} {:?} {:?} {:?} vel {} dur {}",
                n.t,
                name(n.play.midi),
                n.kind,
                n.play.technique,
                n.play.mute,
                n.play.vel,
                n.play.dur
            );
        }
        if each {
            // every note that is not a plain one, with how it is played: to find a sound someone heard
            for n in notes.iter().chain(&part.solo) {
                let p = &n.play;
                let plain = p.technique == bf_sound::voice::engine2::play::Technique::Normal
                    && p.mute == bf_sound::voice::engine2::play::Mute::Open
                    && p.bend.is_none()
                    && p.scoop.is_none()
                    && p.position.is_none();
                if !plain || all {
                    println!(
                        "    {:6.2} s {:4} {:?} {:?} {:?} dur {} bend {:?} scoop {:?} at {:?} level {:+.1} vel {} accent {}",
                        n.t,
                        name(p.midi),
                        n.kind,
                        p.technique,
                        p.mute,
                        p.dur,
                        p.bend.map(|b| b.cents),
                        p.scoop.map(|b| b.cents),
                        p.position,
                        n.db,
                        p.vel,
                        p.accent
                    );
                }
            }
        }
        if bars {
            let mut by_bar: BTreeMap<i64, Vec<String>> = BTreeMap::new();
            for n in notes {
                let bar = (n.t / grid.bar + 1e-6).floor() as i64;
                let s = ((n.t - bar as f64 * grid.bar) / grid.s16 * 10.0).round() / 10.0;
                let p = &n.play;
                let mut tag = String::new();
                if p.slur_from.is_some() {
                    tag.push('~');
                }
                if n.showy {
                    tag.push('*');
                }
                if n.kind == NoteKind::Heavy || n.kind == NoteKind::Ko {
                    tag.push('!');
                }
                let kind = match n.kind {
                    NoteKind::Tune => "",
                    NoteKind::Backing => "b",
                    NoteKind::Bass => "B",
                    NoteKind::Chord => "c",
                    NoteKind::Restrike => "r",
                    _ => "",
                };
                by_bar
                    .entry(bar)
                    .or_default()
                    .push(format!("{s}:{kind}{}{tag}", name(p.midi)));
            }
            for (bar, row) in by_bar {
                let chord = ctx.harmony.chords.get(bar as usize).map_or("", String::as_str);
                println!("  {bar:3} {chord:5} {}", row.join(" "));
            }
        }
    }
    if levels {
        // how the master set the two fighters against the band: each one's stand over the band before its trim,
        // what its target gave back for its lows, its trim, and what the hold moved after
        match build.score().ok().and_then(|mix| build.master_report(&mix)) {
            Some((_, r)) => {
                println!(
                    "master title card: fighters {:+.1} dB, band {:+.1} dB",
                    r.intro, -r.intro
                );
                for (k, fighter) in show.names.iter().enumerate() {
                    println!(
                        "master {fighter}: over the band {:?} dB, meets {:+.1}, trim {:+.1}, held {:+.1}",
                        r.over_band[k].map(|o| (o * 10.0).round() / 10.0),
                        r.meets[k],
                        r.trims[k],
                        r.held[k]
                    );
                }
            }
            None => println!("master: no polish on this fight"),
        }
    }
}
