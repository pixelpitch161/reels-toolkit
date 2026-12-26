//! `ballfight pairs [--seeds N] [--only NAME] [--dummy] [--classic] [--dmg X]`: fight the offered fighters against
//! each other at even handicaps and print, per fighter, how its fights go (a dev tool of the fight rework,
//! `docs/studio/2026-12-08-fight-rework-ground-rules-design.md`).
//!
//! The columns: wins (share of the fights with a K.O.), K.O. time (median, seconds after FIGHT!), hits landed per
//! 10 seconds, shut-outs (fights in which it landed nothing), its longest wait between two of its own hits
//! (median over its fights), the share of the fight the two were far apart (over 3.5), the share it was heading
//! at the enemy, rope slams it dealt per fight, and the share of the fight both were jammed in one corner.
//!
//! `--dummy` is the target check: each fighter against TARGET DUMMY for 30 seconds, once for each thing the dummy
//! can do (stand still, fly straight as balls do today, strafe in bursts, charge, keep away, dodge what is
//! announced), hits landed per 10 seconds in a column each. `--only NAME` prints that fighter's fights one opponent a row. `--classic` fights without
//! the rework's ground rules (today's fights), to compare. `--dmg X` scales every hit (a stand-in for the
//! handicaps the auto-balance will find, to measure fights of a normal length).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_core::event::Value;
use bf_core::fightfile::{Game, REWORK};
use bf_core::recording::{Array, Recording};
use bf_core::roster::FighterCfg;
use bf_sim::brain::starter::DUMMY_BEHAVIOURS;
use bf_sim::{Rules, Setup};
use serde_json::json;

use crate::{Ctx, Done, Fail, num, say, say_json};

/// The dev fighter of the target check.
const DUMMY: &str = bf_sim::brain::starter::DUMMY;
/// The tempo the fights are fought at.
const BPM: f64 = 120.0;
/// When FIGHT! is called, in seconds.
const T_FIGHT: f64 = 3.5;
/// Further apart than this (centre to centre), nothing is happening.
const FAR: f64 = 3.5;
/// How long the still-target check lasts, in seconds after FIGHT!.
const DUMMY_SECS: f64 = 30.0;

#[derive(clap::Args)]
pub struct Args {
    /// Seeds per pairing and corner order.
    #[arg(long, value_name = "N", default_value_t = 2)]
    seeds: u64,
    /// Only this fighter's fights, one opponent a row.
    #[arg(long, value_name = "NAME")]
    only: Option<String>,
    /// The still-target check: every fighter against TARGET DUMMY.
    #[arg(long)]
    dummy: bool,
    /// Fight without the rework's ground rules (today's fights).
    #[arg(long)]
    classic: bool,
    /// Scale every hit by this (a stand-in for the handicaps).
    #[arg(long, value_name = "X", default_value_t = 1.0)]
    dmg: f64,
    /// Fight only every Nth pairing (a quick sample).
    #[arg(long, value_name = "N", default_value_t = 1)]
    every: usize,
}

/// What one fighter did in one fight.
#[derive(Clone, Copy, Default)]
struct Side {
    won: bool,
    hits: usize,
    dmg: f64,
    slams: usize,
    first: Option<f64>,
    wait: f64,
    toward: f64,
}

/// One fight, measured.
#[derive(Clone, Copy, Default)]
struct One {
    /// Seconds from FIGHT! to the K.O. (or to the end of the fight).
    secs: f64,
    ko: bool,
    far: f64,
    corner: f64,
    side: [Side; 2],
}

fn int(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Int(i)) => Some(*i),
        _ => None,
    }
}

fn float(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Float(x)) => *x,
        Some(Value::Int(i)) => *i as f64,
        _ => 0.0,
    }
}

/// Measures a recording from FIGHT! to `until` seconds after it (or to its K.O.).
fn measure(rec: &Recording, rules: &Rules, until: Option<f64>) -> One {
    let t0 = rules.t_fight;
    let t_end = match (rec.t_ko, until) {
        (Some(t), Some(u)) => t.min(t0 + u),
        (Some(t), None) => t,
        (None, Some(u)) => (t0 + u).min(rules.t_max),
        (None, None) => rules.t_max,
    };
    let mut one = One {
        secs: t_end - t0,
        ko: rec.t_ko.is_some_and(|t| t <= t_end),
        ..One::default()
    };
    let mut last = [t0; 2];
    for e in rec.events.iter().filter(|e| e.kind == "hit" && e.t <= t_end) {
        let Some(att) = int(e.fields.first()).filter(|a| (0..2).contains(a)) else {
            continue;
        };
        let k = att as usize;
        let s = &mut one.side[k];
        if matches!(e.fields.get(5), Some(Value::Str(kind)) if kind == "rope_slam") {
            s.slams += 1;
            continue;
        }
        s.hits += 1;
        s.dmg += float(e.fields.get(2));
        s.first.get_or_insert(e.t - t0);
        s.wait = s.wait.max(e.t - last[k]);
        last[k] = e.t;
    }
    for (k, side) in one.side.iter_mut().enumerate() {
        side.wait = side.wait.max(t_end - last[k]);
        side.won = one.ko && rec.winner == Some(k);
    }
    if let (Some(Array::F64 { data: p, .. }), Some(Array::F64 { data: v, .. })) =
        (rec.arrays.get("P"), rec.arrays.get("V"))
    {
        let fps = f64::from(rec.fps);
        let end = ((t_end * fps) as usize).min(p.len() / 4);
        let lim = rules.a - 1.3;
        let (mut n, mut far, mut corner, mut toward) = (0usize, 0usize, 0usize, [0usize; 2]);
        for f in rec.f0..end {
            let (a, b) = ([p[f * 4], p[f * 4 + 1]], [p[f * 4 + 2], p[f * 4 + 3]]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let dist = d[0].hypot(d[1]);
            n += 1;
            far += usize::from(dist > FAR);
            let cornered = |q: [f64; 2]| q[0].abs() > lim && q[1].abs() > lim;
            corner += usize::from(dist < 1.6 && cornered(a) && cornered(b));
            for k in 0..2 {
                let (vx, vy) = (v[f * 4 + k * 2], v[f * 4 + k * 2 + 1]);
                let sp = vx.hypot(vy);
                let sign = if k == 0 { 1.0 } else { -1.0 };
                let along = sign * (vx * d[0] + vy * d[1]);
                toward[k] += usize::from(sp > 1e-9 && dist > 1e-9 && along > 0.7 * sp * dist);
            }
        }
        let share = |x: usize| if n == 0 { 0.0 } else { x as f64 / n as f64 };
        one.far = share(far);
        one.corner = share(corner);
        for (side, n) in one.side.iter_mut().zip(toward) {
            side.toward = share(n);
        }
    }
    one
}

/// One fighter's fights (or its fights against one opponent), added up.
#[derive(Default)]
struct Sum {
    fights: usize,
    kos: usize,
    wins: usize,
    ko_secs: Vec<f64>,
    secs: f64,
    hits: usize,
    dmg: f64,
    shut: usize,
    waits: Vec<f64>,
    firsts: Vec<f64>,
    far: f64,
    toward: f64,
    slams: usize,
    corner: f64,
}

impl Sum {
    fn add(&mut self, one: &One, k: usize) {
        let s = &one.side[k];
        self.fights += 1;
        self.kos += usize::from(one.ko);
        self.wins += usize::from(s.won);
        if one.ko {
            self.ko_secs.push(one.secs);
        }
        self.secs += one.secs;
        self.hits += s.hits;
        self.dmg += s.dmg;
        self.shut += usize::from(s.hits == 0);
        self.waits.push(s.wait);
        if let Some(t) = s.first {
            self.firsts.push(t);
        }
        self.far += one.far;
        self.toward += s.toward;
        self.slams += s.slams;
        self.corner += one.corner;
    }

    fn row(&self) -> BTreeMap<&'static str, f64> {
        let n = self.fights.max(1) as f64;
        let mut row = BTreeMap::new();
        row.insert("fights", self.fights as f64);
        row.insert(
            "wins",
            if self.kos == 0 {
                0.5
            } else {
                self.wins as f64 / self.kos as f64
            },
        );
        row.insert("no_ko", 1.0 - self.kos as f64 / n);
        row.insert("ko_secs", median(&self.ko_secs));
        row.insert(
            "hits_10s",
            if self.secs > 0.0 {
                self.hits as f64 * 10.0 / self.secs
            } else {
                0.0
            },
        );
        row.insert("dmg", self.dmg / n);
        row.insert("shut_outs", self.shut as f64 / n);
        row.insert("wait", median(&self.waits));
        row.insert("first", median(&self.firsts));
        row.insert("far", self.far / n);
        row.insert("toward", self.toward / n);
        row.insert("slams", self.slams as f64 / n);
        row.insert("corner", self.corner / n);
        row
    }
}

fn median(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return f64::NAN;
    }
    let mut xs = xs.to_vec();
    xs.sort_by(f64::total_cmp);
    xs[xs.len() / 2]
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let roster = bf_content::roster();
    let offered = bf_content::offered(Game::Boxing);
    let find = |name: &str| -> Result<&'static FighterCfg, Fail> {
        roster
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| Fail(format!("{name:?} is not a fighter.")))
    };
    let only = match &a.only {
        Some(name) => {
            let name = name.to_uppercase();
            if !offered.contains(&name.as_str()) {
                return Err(Fail(format!("{name:?} is not an offered fighter.")));
            }
            Some(name)
        }
        None => None,
    };
    if a.seeds == 0 || a.every == 0 || a.dmg.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return Err(Fail::new("--seeds, --every and --dmg must be above 0."));
    }
    // the jobs: (left, right), each pairing from both corners
    let mut jobs: Vec<(&'static FighterCfg, &'static FighterCfg)> = Vec::new();
    if a.dummy {
        let dummy = find(DUMMY)?;
        for name in offered.iter().filter(|n| only.as_deref().is_none_or(|o| o == **n)) {
            jobs.push((find(name)?, dummy));
        }
    } else {
        let mut n = 0;
        for (i, x) in offered.iter().enumerate() {
            for y in &offered[i + 1..] {
                if only.as_deref().is_some_and(|o| o != *x && o != *y) {
                    continue;
                }
                n += 1;
                if only.is_none() && n % a.every != 0 {
                    continue;
                }
                jobs.push((find(x)?, find(y)?));
                jobs.push((find(y)?, find(x)?));
            }
        }
    }
    let until = a.dummy.then_some(DUMMY_SECS);
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, usize, One)>> = Mutex::new(Vec::new());
    // the dummy's behaviours (its forms 1..), or the one fight of two fighters
    let forms: Vec<i64> = if a.dummy && !a.classic {
        (1..=DUMMY_BEHAVIOURS.len() as i64).collect()
    } else {
        vec![1]
    };
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..ctx.workers.max(1) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(left, right)) = jobs.get(i) else { break };
                    if ctx.cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    for (seed, &form) in (1..=a.seeds).flat_map(|s| forms.iter().map(move |f| (s, f))) {
                        let mut rules = Rules::new(BPM, T_FIGHT);
                        rules.dmg_scale = a.dmg;
                        let fought = rules
                            .apply(&bf_content::pair_rules(&left.name, &right.name))
                            .and_then(|()| {
                                if !a.classic {
                                    rules.rework = Some(REWORK);
                                    // every fighter as it ships (its newest form); the dummy's form is its
                                    // behaviour
                                    let own = |f: &FighterCfg| bf_sim::brain::starter::latest_form(&f.name);
                                    let pair = [own(left), if a.dummy { form } else { own(right) }];
                                    rules.forms = (pair != [1, 1]).then_some(pair);
                                }
                                let setup = Setup {
                                    fighters: [left, right],
                                    rules: rules.clone(),
                                    seed: seed + 7919 * i as u64,
                                };
                                bf_sim::run(&setup, true)
                            });
                        match fought {
                            Ok(rec) => {
                                let one = measure(&rec, &rules, until);
                                let at = form as usize - 1;
                                done.lock().unwrap_or_else(|e| e.into_inner()).push((i, at, one));
                            }
                            Err(e) => {
                                let why = format!("{} v {} seed {seed}: {e}", left.name, right.name);
                                *failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(why);
                            }
                        }
                    }
                }
            });
        }
    });
    if ctx.cancel.load(Ordering::Relaxed) {
        return Err(Fail::new("the fights were stopped (Ctrl+C)."));
    }
    if let Some(why) = failed.into_inner().unwrap_or_else(|e| e.into_inner()) {
        return Err(Fail(format!("{why}.")));
    }
    let done = done.into_inner().unwrap_or_else(|e| e.into_inner());

    // per fighter, or per opponent of the one fighter
    let mut sums: BTreeMap<&str, Sum> = BTreeMap::new();
    let mut all = Sum::default();
    let mut versus: BTreeMap<(&str, usize), Sum> = BTreeMap::new();
    for (i, at, one) in &done {
        let (left, right) = jobs[*i];
        if a.dummy {
            versus.entry((left.name.as_str(), *at)).or_default().add(one, 0);
        }
        for (k, me, foe) in [(0, left, right), (1, right, left)] {
            if me.name == DUMMY {
                continue;
            }
            let key = match &only {
                Some(o) if !a.dummy => {
                    if me.name != *o {
                        continue;
                    }
                    foe.name.as_str()
                }
                _ => me.name.as_str(),
            };
            sums.entry(key).or_default().add(one, k);
            all.add(one, k);
        }
    }
    let mut rows: Vec<(&str, BTreeMap<&'static str, f64>)> = sums.iter().map(|(n, s)| (*n, s.row())).collect();
    let by = if a.dummy { "hits_10s" } else { "wins" };
    rows.sort_by(|x, y| x.1[by].total_cmp(&y.1[by]).then(x.0.cmp(y.0)));
    let total = all.row();
    if ctx.json {
        let out = |row: &BTreeMap<&'static str, f64>| -> serde_json::Value {
            serde_json::Value::Object(row.iter().map(|(k, v)| (k.to_string(), num(*v))).collect())
        };
        say_json(&json!({
            "rework": !a.classic,
            "dummy": a.dummy,
            "only": only,
            "seeds": a.seeds,
            "dmg": num(a.dmg),
            "rows": rows.iter().map(|(n, r)| json!({"name": n, "stats": out(r)})).collect::<Vec<_>>(),
            "dummy_hits_10s": versus
                .iter()
                .map(|((n, at), s)| json!({"name": n, "behaviour": DUMMY_BEHAVIOURS[*at].0, "hits_10s": num(s.row()["hits_10s"])}))
                .collect::<Vec<_>>(),
            "all": out(&total),
        }));
        return Ok(());
    }
    let what = if a.classic { "today's fights" } else { "rework fights" };
    if a.dummy {
        say(&format!(
            "target dummy, {DUMMY_SECS:.0} s each, {what}, {} seeds: hits landed per 10 s",
            a.seeds
        ));
        let cols = if a.classic { 1 } else { DUMMY_BEHAVIOURS.len() };
        let mut head = format!("{:<20}", "fighter");
        for (name, _) in &DUMMY_BEHAVIOURS[..cols] {
            head.push_str(&format!(" {:>9}", if a.classic { "today" } else { name }));
        }
        say(&head);
        for (name, _) in &rows {
            let mut line = format!("{name:<20}");
            for at in 0..cols {
                let hits = versus.get(&(*name, at)).map_or(f64::NAN, |s| s.row()["hits_10s"]);
                line.push_str(&format!(" {hits:>9.1}"));
            }
            say(&line);
        }
        return Ok(());
    }
    let head = match &only {
        Some(o) => format!("{o} against each opponent"),
        None => "each fighter against the rest".to_string(),
    };
    say(&format!("{head}, {what}, {} seeds a corner, hits x{}", a.seeds, a.dmg));
    say(&format!(
        "{:<20} {:>5} {:>6} {:>6} {:>8} {:>5} {:>6} {:>5} {:>7} {:>6} {:>7}",
        "name", "wins", "no KO", "KO s", "hits/10s", "shut", "wait", "far", "toward", "slams", "corner"
    ));
    let line = |name: &str, r: &BTreeMap<&'static str, f64>| {
        format!(
            "{name:<20} {:>4.0}% {:>5.0}% {:>6.1} {:>8.1} {:>4.0}% {:>6.1} {:>4.0}% {:>6.0}% {:>6.1} {:>6.1}%",
            r["wins"] * 100.0,
            r["no_ko"] * 100.0,
            r["ko_secs"],
            r["hits_10s"],
            r["shut_outs"] * 100.0,
            r["wait"],
            r["far"] * 100.0,
            r["toward"] * 100.0,
            r["slams"],
            r["corner"] * 100.0,
        )
    };
    for (name, r) in &rows {
        say(&line(name, r));
    }
    say(&line("ALL", &total));
    // who landed nothing on whom, most often first
    let mut shut: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (i, _, one) in &done {
        let (left, right) = jobs[*i];
        for (k, me, foe) in [(0, left, right), (1, right, left)] {
            if one.side[k].hits == 0 {
                *shut.entry((me.name.as_str(), foe.name.as_str())).or_default() += 1;
            }
        }
    }
    let mut shut: Vec<_> = shut.into_iter().collect();
    shut.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    let fights = (a.seeds * 2) as usize;
    say(&format!("shut-outs: {} pairings", shut.len()));
    for ((me, foe), n) in shut.iter().take(60) {
        say(&format!("  {me} landed nothing on {foe} in {n} of {fights}"));
    }
    Ok(())
}
