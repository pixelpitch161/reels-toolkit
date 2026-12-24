//! `ballfight lab`: fights one fighter as it ships, or with its rework try-outs switched on (the pair rule `lab`,
//! `bf_sim::brain::lab`), and prints what happened: the events and the hits by kind. A dev tool of the fighter
//! rework pages.

use std::collections::BTreeMap;

use bf_core::event::Value;
use bf_core::fightfile::REWORK;
use bf_sim::{Rules, Setup};

use crate::{Ctx, Done, Fail, say};

/// `ballfight lab`'s arguments.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The fighter with the try-outs (left corner).
    pub left: String,
    /// Its opponent.
    pub right: String,
    /// The try-outs to switch on, comma separated (`EA1,ES1`): the fighter then fights in the form after its
    /// newest merged one. None, or only stage directions (`@low:12`): the fighter as it ships.
    #[arg(long, default_value = "")]
    pub lab: String,
    /// The opponent's form (the dummy's behaviours are its forms 1 to 6); its newest when left out.
    #[arg(long)]
    pub form: Option<i64>,
    /// How many fights.
    #[arg(long, default_value_t = 12)]
    pub seeds: u64,
    /// The damage scale.
    #[arg(long, default_value_t = 0.45)]
    pub dmg: f64,
    /// Print one fight's events of these kinds (comma separated) instead of the sums; `*` prints every event of every
    /// fight.
    #[arg(long)]
    pub show: Option<String>,
}

pub fn run(a: &Args, _ctx: &Ctx) -> Done {
    let roster = bf_content::roster();
    let find = |name: &str| {
        let name = name.to_uppercase();
        roster
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| Fail(format!("{name:?} is not a fighter.")))
    };
    let (left, right) = (find(&a.left)?, find(&a.right)?);
    let codes: Vec<String> = a.lab.split(',').filter(|c| !c.is_empty()).map(str::to_string).collect();
    let latest = |name: &str| bf_sim::brain::starter::latest_form(name);
    let trying = codes.iter().any(|c| !c.starts_with('@'));
    let forms = [
        latest(&left.name) + i64::from(trying),
        a.form.unwrap_or_else(|| latest(&right.name)),
    ];
    let mut events: BTreeMap<String, usize> = BTreeMap::new();
    let mut hits: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    let (mut wins, mut kos, mut secs, mut taken) = (0, 0, 0.0, 0.0);
    for seed in 1..=a.seeds {
        let mut rules = Rules::new(120.0, 3.5);
        rules.dmg_scale = a.dmg;
        rules
            .apply(&bf_content::pair_rules(&left.name, &right.name))
            .map_err(|e| Fail(e.to_string()))?;
        rules.rework = Some(REWORK);
        rules.forms = Some(forms);
        rules.lab.clone_from(&codes);
        let t_max = rules.t_max;
        let t_fight = rules.t_fight;
        let setup = Setup {
            fighters: [left, right],
            rules,
            seed,
        };
        let rec = bf_sim::run(&setup, true).map_err(|e| Fail(format!("seed {seed}: {e}")))?;
        secs += rec.t_ko.unwrap_or(t_max) - t_fight;
        kos += usize::from(rec.t_ko.is_some());
        wins += usize::from(rec.winner == Some(0));
        for e in &rec.events {
            if let Some(show) = &a.show
                && (seed == 1 || show.starts_with('*'))
                && show.split(',').any(|k| k == e.kind || k == "*")
            {
                say(&format!("{:7.3} {} {:?}", e.t - t_fight, e.kind, e.fields));
            }
            let mine = matches!(e.fields.first(), Some(Value::Int(0)));
            if e.kind == "hit" {
                let dmg = match e.fields.get(2) {
                    Some(Value::Float(d)) => *d,
                    _ => 0.0,
                };
                if mine {
                    let kind = match e.fields.get(5) {
                        Some(Value::Str(s)) => s.clone(),
                        _ => "?".to_string(),
                    };
                    let h = hits.entry(kind).or_default();
                    h.0 += 1;
                    h.1 += dmg;
                } else {
                    taken += dmg;
                }
            } else if mine {
                *events.entry(e.kind.clone()).or_default() += 1;
            }
        }
    }
    let n = a.seeds as f64;
    let total: f64 = hits.values().map(|h| h.1).sum();
    say(&format!(
        "{} [{}] (form {}) v {} (form {}): {} fights, {:.0} s each, K.O.s {}, wins {}; damage dealt {:.0} a fight, taken {:.0}",
        left.name,
        a.lab,
        forms[0],
        right.name,
        forms[1],
        a.seeds,
        secs / n,
        kos,
        wins,
        total / n,
        taken / n
    ));
    let ev: Vec<String> = events
        .iter()
        .map(|(k, c)| format!("{k} {:.1}", *c as f64 / n))
        .collect();
    say(&format!("  events a fight: {}", ev.join(", ")));
    let hs: Vec<String> = hits
        .iter()
        .map(|(k, (c, d))| format!("{k} {:.1}x {:.1}", *c as f64 / n, d / *c as f64))
        .collect();
    say(&format!("  hits a fight: {}", hs.join(", ")));
    Ok(())
}

/// `ballfight events`' arguments.
#[derive(clap::Args, Debug)]
pub struct EventsArgs {
    /// The fight file.
    pub fight: std::path::PathBuf,
    /// The kinds of event to print, comma separated (`hit:cannon` for one kind of hit); none: a count of each.
    #[arg(long, default_value = "")]
    pub show: String,
}

/// Fights a fight file and prints its events with their times in the video: for finding a clip's moment.
pub fn events(a: &EventsArgs, _ctx: &Ctx) -> Done {
    let ff = crate::load_fight(&a.fight)?;
    crate::boxing_only(&ff, &a.fight, "events")?;
    let seed = crate::seed_of(&ff, &a.fight, None)?;
    let rec = crate::fight(&ff, &a.fight, seed, true)?;
    let kinds: Vec<&str> = a.show.split(',').filter(|k| !k.is_empty()).collect();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for e in &rec.events {
        let how = match (e.kind.as_str(), e.fields.get(5)) {
            ("hit", Some(Value::Str(s))) => format!("hit:{s}"),
            _ => e.kind.clone(),
        };
        *counts.entry(how.clone()).or_default() += 1;
        if kinds.iter().any(|k| *k == how || *k == e.kind) {
            let fields: Vec<String> = e
                .fields
                .iter()
                .map(|v| match v {
                    Value::Float(x) => format!("{x:.2}"),
                    Value::Int(n) => n.to_string(),
                    Value::Str(s) => s.clone(),
                    other => format!("{other:?}"),
                })
                .collect();
            say(&format!("{:7.2} {how} {}", e.t, fields.join(" ")));
        }
    }
    let all: Vec<String> = counts.iter().map(|(k, n)| format!("{k} {n}")).collect();
    say(&format!(
        "K.O. {:?}, winner {:?}; {}",
        rec.t_ko,
        rec.winner,
        all.join(", ")
    ));
    Ok(())
}
