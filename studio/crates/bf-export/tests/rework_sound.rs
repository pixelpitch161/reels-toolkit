//! The sound of a rework fight: a fighter's part plays whatever its own moves make of the fight, however short one of
//! them comes out. A part that refuses takes the whole soundtrack with it, and the video cannot be made.

use std::collections::BTreeMap;

use bf_content::SoundBuild;
use bf_core::event::Value;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_sim::Setup;
use bf_sim::brain::starter::latest_form;
use bf_sound::mix::Mix;

/// `left` against `right` as a new fight, each in its newest form: the first seed with a K.O. and an event `kind`.
fn fight(left: &str, right: &str, kind: &str) -> (FightFile, Recording) {
    let mut ff = bf_content::starter(left, right).expect("a starter");
    let forms = vec![Value::Int(latest_form(left)), Value::Int(latest_form(right))];
    ff.pair_rules = BTreeMap::from([
        ("rework".to_string(), Value::Int(1)),
        ("forms".to_string(), Value::List(forms)),
    ]);
    ff.handicap = vec![0.45, 0.45];
    let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
    let rec = (1..60)
        .map(|seed| bf_sim::run(&Setup { seed, ..base.clone() }, true).expect("the fight runs"))
        .find(|rec| {
            rec.t_ko
                .is_some_and(|t| rec.events.iter().any(|e| e.kind == kind && e.t < t))
        })
        .unwrap_or_else(|| panic!("{left} v {right}: a seed with a K.O. and {kind}"));
    ff.seed = Some(rec.seed);
    (ff, rec)
}

/// Fighter `k`'s own sounds of the fight, without the band and the other fighter, or what they refused.
fn part(ff: &FightFile, rec: &Recording, k: usize) -> Result<Vec<[f64; 2]>, String> {
    let show = Show::new(rec, ff).map_err(|e| e.to_string())?;
    let build = SoundBuild::new(&show, rec, ff).map_err(|e| e.to_string())?;
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let sounds = [build.sounds[0].as_ref(), build.sounds[1].as_ref()];
    sounds[k]
        .play_with(&build.ctx, build.bed.as_ref(), &mut mix, sounds[1 - k])
        .map_err(|e| e.to_string())?;
    let bus = sounds[k].bus(&build.ctx);
    Ok(mix.bus(&bus).map(<[_]>::to_vec).unwrap_or_default())
}

/// HORN RIP's dashes go to the ropes: one that starts next to them flies half a unit at ten units a second. Its
/// rising call was then asked for a top note that ends before it starts, and the fight had no soundtrack.
#[test]
fn a_rip_from_next_to_the_ropes_still_sounds() {
    let (ff, mut rec) = fight("HORN", "TRUMPET", "burner_go");
    let mut dashes = 0;
    for e in &mut rec.events {
        if e.kind == "burner_go" {
            e.fields[1] = Value::Float(0.05);
            dashes += 1;
        }
    }
    assert!(dashes > 0);
    match part(&ff, &rec, 0) {
        Ok(x) => assert!(x.iter().flatten().any(|v| *v != 0.0), "the part is silent"),
        Err(e) => panic!("no part: {e}"),
    }
}

/// Every edition of the ground rules sounds the same way: what differs is the fight, not how it is played. (TUBA, FLUTE
/// and EUPHONIUM play their second form by the rules, the others by what the engine sends.)
#[test]
fn the_second_edition_of_the_ground_rules_sounds_as_the_first() {
    for name in ["TUBA", "FLUTE", "EUPHONIUM"] {
        let (ff, rec) = fight(name, "TRUMPET", "hit");
        let with = |rule: &str, v: Value| {
            let mut rec = rec.clone();
            rec.rules.insert(rule.into(), v);
            part(&ff, &rec, 0).unwrap_or_else(|e| panic!("{name}: no part: {e}"))
        };
        let first = with("rework", Value::Int(1));
        assert!(first == with("rework", Value::Int(2)), "{name} sounds different");
        let plain = with("forms", Value::List(vec![Value::Int(1), Value::Int(1)]));
        assert!(first != plain, "{name}: nothing of its second form is heard");
    }
}
