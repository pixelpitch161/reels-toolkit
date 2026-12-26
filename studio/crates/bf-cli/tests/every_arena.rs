//! Every arena (the owner's rule, 2026-12-10): every fighter's effects must read in every arena, the original, the
//! twelve venues, the Main Event's moods and any arena added later (`bf_content::arena_check::arenas`). These tests
//! hold known moments to the every-arena check ([`bf_content::arena_check`]), each a moment an arena once broke:
//!
//! - PICCOLO's GLASS SHATTER: the floor turns to glass and its cracks light up gold. The glass never showed on the
//!   new arenas' floors and the cracks' light washed out on the bright ones.
//! - PIANO's key hits: canvas decals made on the violet canvas, lost on the dark floors (Neon Grid, Rock Festival).
//! - ENGLISH HORN's black water: a dark thing, lost on the dark floors (those two, and the Main Event's in black
//!   and gold).
//!
//! Run with `cargo test --release -p bf-cli --test every_arena` (a debug build draws slowly). The whole roster is
//! checked by `ballfight arenas <fight file> --roster` (docs/studio/HANDOFF.md, "Every arena"). A new arena joins
//! these tests by itself, through `arenas()`.

use std::path::PathBuf;
use std::sync::Arc;

use bf_content::arena_check::{self, Share};
use bf_core::event::Value;
use bf_core::fightfile::{EFFECTS, FightFile, REWORK};
use bf_core::recording::Recording;

/// The fight file the fights are made from.
fn template() -> FightFile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fights/trumpet_vs_clarinet.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    FightFile::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `a` against `b` in the bold look, their newest forms, in the original arena; `lab` stages `a`'s specials.
fn fight_file(a: &str, b: &str, lab: &[&str]) -> FightFile {
    use bf_sim::brain::starter::latest_form;
    let mut ff = template();
    ff.fighters = vec![a.to_string(), b.to_string()];
    ff.picture.effects = EFFECTS[1].to_string();
    ff.picture.designs = [a, b].map(bf_content::latest_design);
    ff.picture.venue = "original".to_string();
    ff.picture.venue_mood = "purple".to_string();
    ff.handicap = vec![1.0, 1.0];
    ff.dmg_scale = 0.45;
    let m = &mut ff.music;
    m.lines.clear();
    m.solos.clear();
    m.title_hits.clear();
    m.mix.clear();
    m.roles.clear();
    m.roles.insert(a.to_string(), "melody".to_string());
    m.roles.insert(b.to_string(), "line".to_string());
    ff.pair_rules = bf_content::pair_rules(a, b);
    let forms = [latest_form(a), latest_form(b)];
    ff.pair_rules.insert("rework".to_string(), Value::Int(REWORK));
    ff.pair_rules.insert(
        "forms".to_string(),
        Value::List(forms.iter().map(|f| Value::Int(*f)).collect()),
    );
    if !lab.is_empty() {
        let lab = lab.iter().map(|s| Value::Str((*s).to_string())).collect();
        ff.pair_rules.insert("lab".to_string(), Value::List(lab));
    }
    ff
}

/// The first seed from 1 whose fight has a K.O.
fn fought(ff: &FightFile) -> Recording {
    for seed in 1..=12 {
        let setup = bf_sim::setup_from(ff, bf_content::roster(), seed).expect("setup");
        let rec = bf_sim::run(&setup, true).expect("fight");
        if rec.t_ko.is_some() && rec.winner.is_some() {
            return rec;
        }
    }
    panic!("{}: no K.O. in 12 seeds", ff.fighters.join(" v "));
}

/// The first time fighter `k` has an event of `kind` (whose text field 1 is `name`, if given).
fn first(rec: &Recording, k: usize, kind: &str, name: Option<&str>) -> f64 {
    rec.events
        .iter()
        .find(|e| {
            e.who() == Some(k)
                && e.kind == kind
                && name.is_none_or(|n| e.fields.get(1).is_some_and(|v| matches!(v, Value::Str(s) if s == n)))
        })
        .unwrap_or_else(|| panic!("no {kind} {name:?} for fighter {k}"))
        .t
}

/// Draws fighter `k`'s effects at `times` in every arena and fails on every arena where they do not read.
fn check(ff: &FightFile, rec: Recording, k: usize, times: &[f64]) {
    let frames: Vec<usize> = times.iter().map(|t| (t * 30.0).round() as usize).collect();
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get());
    let drawn = arena_check::draw_all(&Arc::new(rec), ff, k, &frames, workers).expect("drawn");
    let mut bad: Vec<String> = Vec::new();
    for (f, row) in frames.iter().zip(arena_check::shares(&drawn)) {
        let s0: &Share = &row[0];
        assert!(
            s0.seen >= arena_check::MIN_SEEN,
            "frame {f}: the effects barely show in the original ({} px)",
            s0.seen
        );
        for s in row.iter().filter(|s| s.fails()) {
            bad.push(format!(
                "frame {f} {}: {:.0}% of the pixels, {:.0}% of the strength",
                arena_check::arena_name(s.arena),
                s.share() * 100.0,
                s.strength_share() * 100.0
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{}: the effects do not read in\n{}",
        ff.fighters[k],
        bad.join("\n")
    );
}

#[test]
fn glass_shatter_reads_in_every_arena() {
    let ff = fight_file("PICCOLO", "TRUMPET", &["@low:12"]);
    let rec = fought(&ff);
    let glass = first(&rec, 0, "pgf_glass", None);
    let brk = first(&rec, 0, "pgf_break", None);
    // the floor turning to glass under the blows; its cracks lit gold just before it breaks; the shards
    check(&ff, rec, 0, &[glass + 0.3, brk - 0.15, brk + 0.1]);
}

#[test]
fn piano_keys_read_in_every_arena() {
    let ff = fight_file("PIANO", "TRUMPET", &[]);
    let rec = fought(&ff);
    let t = first(&rec, 0, "hit", None);
    check(&ff, rec, 0, &[t + 0.15, t + 0.6]);
}

#[test]
fn black_water_reads_in_every_arena() {
    let ff = fight_file("ENGLISH HORN", "TRUMPET", &[]);
    let rec = fought(&ff);
    let t = first(&rec, 0, "hit", None);
    // the swan's water after its strike, and as it dries
    check(&ff, rec, 0, &[t + 0.6, t + 1.2]);
}

/// PIANO's red key stands where the Main Event Remaster hangs its ribbons: the move's words stand either side of it, and
/// the question goes before the ending is played there.
#[test]
fn the_pianos_red_key_is_seen_in_the_remaster() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fights/dev/bold_piano2.toml");
    let mut ff = FightFile::parse(&std::fs::read_to_string(&path).expect("the fight file")).expect("a fight");
    ff.picture.venue = "remaster".to_string();
    let setup = bf_sim::setup_from(&ff, bf_content::roster(), ff.seed.expect("a seed")).expect("the setup");
    let rec = bf_sim::run(&setup, true).expect("the fight");
    let pic = bf_content::build_picture(Arc::new(rec), &ff).expect("the picture");
    let p = pic.ctx();
    let says = |t: f64, words: &str| {
        let log = pic.frame_logged((t * f64::from(p.show.grid.fps)).round() as usize).1;
        // (over the ring: the scoreboard under it names the move too)
        let mut over = log.boxes.iter().filter(|b| b.y1 < 200);
        over.find(|b| b.info == words).map(|b| (b.x0, b.x1))
    };
    let named = p.status.iter().find(|s| s.2 == "RIGHT NOTE").expect("its low move").0 + 1.0;
    assert_eq!(says(named, "RIGHT NOTE"), None);
    assert!(says(named, "RIGHT").expect("the first word").1 <= 134);
    assert!(says(named, "NOTE").expect("the second word").0 >= 216);
    let (asked, back) = (p.show.cap_comment[0].t0, p.show.grid.t_glide);
    assert!(says(asked + 2.5, "COMMENT THE").is_some());
    assert!(says(back - 2.0, "COMMENT THE").is_none());
}
