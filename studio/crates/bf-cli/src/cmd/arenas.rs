//! `ballfight arenas <fight.toml> --out <dir> [--fighter K] [--at t,t] [--offsets o,o] [--seed N]` and
//! `ballfight arenas <template.toml> --roster [--only A,B] --out <dir>`: the every-arena check
//! ([`bf_content::arena_check`]), a dev tool and the step every new fighter, attack and effect goes through before
//! it merges (`docs/studio/HANDOFF.md`, "Every arena").
//!
//! For each moment of a fighter (the first time each of its specials fires, the first time each of its hits
//! lands, and `--at`), it draws the frames a little after it in every arena with and without that fighter's own
//! effects, counts the pixels its effects change and how far they move them, and compares each arena with the
//! original arena. An arena where the effects change less than half as many pixels, or move them less than half
//! as far, fails: the effects vanish into its floor, wash out on it, or are not drawn there; under 70% it is marked
//! weaker. Each frame with a failure or a weaker arena gets a sheet (every arena side by side, failing ones marked
//! red, weaker ones orange), and `report.json` holds every number. Exit code 1 when an arena fails.
//!
//! `--roster` checks every fighter of the roster in turn, each in its newest form against the TRUMPET (the
//! CLARINET for the TRUMPET), its specials fired early by stage directions when it has a rework form, on the
//! first seed of the template with a K.O. A fighter that could not be checked (no K.O. in [`SEEDS`] seeds, a fight
//! that could not be drawn, nothing to check) fails the check too, and a name in `--only` that is no fighter's is
//! refused before anything is drawn.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use bf_content::arena_check::{self, ArenaFrames, Share};
use bf_core::event::{Event, Value};
use bf_core::fightfile::{EFFECTS, FightFile, Game, REWORK};
use bf_core::recording::Recording;
use bf_export::output::png_bytes;
use bf_picture::font;
use bf_picture::img::Img;
use serde_json::{Value as Json, json};

use crate::{Ctx, Done, Fail, fight, load_fight, say, say_json, stopped, write_new};

/// The rows of a frame the sheets show: the ring and the crowd round it.
const ROWS: (usize, usize) = (110, 470);
/// Tiles across a sheet.
const COLS: usize = 6;
/// Hit kinds checked per fighter (the first ones to land).
const MAX_HITS: usize = 4;
/// How long the word FIGHT! covers the ring, in seconds: no moment is checked under it.
const FIGHT_STANDS: f64 = 0.9;
/// Seeds tried for a fight with a K.O. in `--roster`, at each of [`SCALES`].
const SEEDS: u64 = 12;
/// How hard the hits of a `--roster` fight are: the first ends nearly every pair in time, two light hitters
/// (ACCORDION against the TRUMPET) need the next.
const SCALES: [f64; 3] = [0.45, 0.7, 1.0];

#[derive(clap::Args)]
pub struct Args {
    /// The fight file (with `--roster`: the fight file each fighter's fight is made from).
    fight: PathBuf,
    /// The folder to write the sheets and `report.json` into (a new folder).
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
    /// The fighter whose effects are checked (0 the left, 1 the right).
    #[arg(long, value_name = "K", default_value_t = 0, value_parser = clap::value_parser!(u64).range(0..2))]
    fighter: u64,
    /// Also these times of the video, in seconds.
    #[arg(long, value_name = "LIST", value_delimiter = ',')]
    at: Vec<f64>,
    /// The offsets after each moment, in seconds, of the frames checked.
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        allow_hyphen_values = true,
        default_value = "0.15,0.6,1.2"
    )]
    offsets: Vec<f64>,
    /// Only the times of `--at`, no moments of the fight.
    #[arg(long)]
    only_at: bool,
    /// Check every fighter of the roster, each in a fight made from the fight file.
    #[arg(long)]
    roster: bool,
    /// With `--roster`: only these fighters, by their roster names.
    #[arg(long, value_name = "LIST", value_delimiter = ',', requires = "roster")]
    only: Vec<String>,
    /// A sheet for every frame, not only for the frames where an arena fails.
    #[arg(long)]
    all_sheets: bool,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
}

/// The label of an event: `ability:NAME`, `hit:how`, or its kind.
fn label_of(e: &Event) -> String {
    let text = |i: usize| match e.fields.get(i) {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    match e.kind.as_str() {
        "ability" => format!("ability:{}", text(1)),
        "hit" => format!("hit:{}", text(5)),
        k => k.to_string(),
    }
}

/// The moments of fighter `k` worth checking: the first time each of its specials fires and each of its first
/// [`MAX_HITS`] kinds of hit lands, in the order they happen.
fn moments(rec: &Recording, k: usize) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    let mut hits = 0;
    for e in &rec.events {
        if e.who() != Some(k) || !(e.kind == "ability" || e.kind == "hit") {
            continue;
        }
        let label = label_of(e);
        if out.iter().any(|m| m.0 == label) {
            continue;
        }
        if e.kind == "hit" {
            if hits >= MAX_HITS {
                continue;
            }
            hits += 1;
        }
        out.push((label, e.t));
    }
    out
}

/// One frame checked: what it shows, its number, and each arena's verdict.
struct Checked {
    fighter: String,
    label: String,
    frame: usize,
    shares: Vec<Share>,
}

impl Checked {
    fn fails(&self) -> Vec<&Share> {
        self.shares.iter().filter(|s| s.fails()).collect()
    }

    fn weak(&self) -> Vec<&Share> {
        self.shares.iter().filter(|s| s.weak()).collect()
    }

    fn json(&self) -> Json {
        json!({
            "fighter": self.fighter,
            "moment": self.label,
            "frame": self.frame,
            "seen_original": self.shares.first().map_or(0, |s| s.seen),
            "arenas": self.shares.iter().map(|s| json!({
                "arena": arena_check::arena_name(s.arena),
                "seen": s.seen,
                "share": (s.share() * 1000.0).round() / 1000.0,
                "strength": (s.strength_share() * 1000.0).round() / 1000.0,
                "fails": s.fails(),
                "weak": s.weak(),
            })).collect::<Vec<_>>(),
        })
    }
}

/// The sheet of one frame: every arena's ring side by side at half size, each labelled with its share of the
/// original arena's effect pixels, a failing one in red.
fn sheet(drawn: &[ArenaFrames], j: usize, c: &Checked) -> Img<u8> {
    let (y0, y1) = ROWS;
    let (tw, th) = (180, (y1 - y0) / 2);
    let rows = drawn.len().div_ceil(COLS);
    let mut out: Img<u8> = Img::new(tw * COLS, th * rows + 14, 3);
    let title = format!("{} {} F{}", c.fighter, c.label, c.frame).to_uppercase();
    font::stamp(
        &mut out,
        &font::text_mask(&title, 1),
        3,
        3,
        [255, 255, 255],
        None,
        false,
        1.0,
    );
    for (i, (d, s)) in drawn.iter().zip(&c.shares).enumerate() {
        let img = &d.on[j];
        let (ox, oy) = ((i % COLS) * tw, 14 + (i / COLS) * th);
        for y in 0..th {
            for x in 0..tw {
                let src = ((y0 + 2 * y).min(img.h - 1) * img.w + (2 * x).min(img.w - 1)) * 3;
                let dst = ((oy + y) * out.w + ox + x) * 3;
                out.data[dst..dst + 3].copy_from_slice(&img.data[src..src + 3]);
            }
        }
        let text = format!(
            "{} {:.0}/{:.0}%",
            arena_check::arena_name(s.arena),
            s.share() * 100.0,
            s.strength_share() * 100.0
        )
        .to_uppercase();
        let col = if s.fails() {
            [255, 70, 70]
        } else if s.weak() {
            [255, 160, 40]
        } else {
            [255, 255, 0]
        };
        font::stamp(
            &mut out,
            &font::text_mask(&text, 1),
            ox as i32 + 3,
            oy as i32 + 3,
            col,
            Some(font::OUTLINE),
            false,
            1.0,
        );
    }
    out
}

/// Checks fighter `k` of the fight `rec` of `ff`; writes the sheets into `out`, named after `stem`. An error when
/// there is nothing to check.
#[allow(clippy::too_many_arguments)]
fn check_fight(
    a: &Args,
    ctx: &Ctx,
    ff: &FightFile,
    rec: Recording,
    k: usize,
    out: &Path,
    stem: &str,
    checked: &mut Vec<Checked>,
) -> Done {
    let fps = f64::from(bf_picture::config::FPS);
    let name = rec.names[k].clone();
    let mut tiles: Vec<(String, usize)> = Vec::new();
    let frame_of = |t: f64| (t * fps).round().max(0.0) as usize;
    let rec = Arc::new(rec);
    if !a.only_at {
        // (the word FIGHT! stands before the ring at first, larger in one arena than in the other)
        let pic = bf_content::build_picture(Arc::clone(&rec), ff).map_err(|e| Fail(format!("{e}.")))?;
        let clear = frame_of(pic.ctx().show.grid.t_fight + FIGHT_STANDS);
        for (label, t) in moments(&rec, k) {
            for off in &a.offsets {
                let f = frame_of(t + off);
                if f < clear {
                    continue;
                }
                if !tiles.iter().any(|x| x.1 == f) {
                    tiles.push((format!("{label} {off:+.2}"), f));
                }
            }
        }
    }
    for t in &a.at {
        tiles.push((format!("at {t:.2}"), frame_of(*t)));
    }
    if tiles.is_empty() {
        return Err(Fail(
            "there is nothing to check (no special or hit of its in this fight).".into(),
        ));
    }
    let frames: Vec<usize> = tiles.iter().map(|t| t.1).collect();
    stopped(ctx, "the check")?;
    let drawn = arena_check::draw_all(&rec, ff, k, &frames, ctx.workers).map_err(|e| Fail(format!("{e}.")))?;
    for (j, (row, (label, f))) in arena_check::shares(&drawn).into_iter().zip(tiles).enumerate() {
        let c = Checked {
            fighter: name.clone(),
            label,
            frame: f,
            shares: row,
        };
        let (bad, weak) = (c.fails(), c.weak());
        if !bad.is_empty() || !weak.is_empty() || a.all_sheets {
            let mark = if !bad.is_empty() {
                "_FAIL"
            } else if !weak.is_empty() {
                "_WEAK"
            } else {
                ""
            };
            write_new(
                &out.join(format!("{stem}_f{f:04}{mark}.png")),
                &png_bytes(&sheet(&drawn, j, &c)),
            )?;
        }
        if !ctx.json {
            let names = |v: &[&Share]| -> String {
                v.iter()
                    .map(|s| {
                        format!(
                            "{} {:.0}/{:.0}%",
                            arena_check::arena_name(s.arena),
                            s.share() * 100.0,
                            s.strength_share() * 100.0
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let mut line = format!(
                "{} {} f{}: {} px in the original",
                c.fighter, c.label, c.frame, c.shares[0].seen
            );
            if !bad.is_empty() {
                line += &format!("; FAILS in {}", names(&bad));
            }
            if !weak.is_empty() {
                line += &format!("; weaker in {}", names(&weak));
            }
            say(&line);
        }
        checked.push(c);
    }
    Ok(())
}

/// The fight file of `name` against its rival, made from `base`: the bold effects, even corners, the rework's
/// ground rules with both in their newest forms, `name`'s specials fired early when it has a rework form.
fn roster_fight(base: &FightFile, name: &str) -> FightFile {
    use bf_sim::brain::starter::latest_form;
    let rival = if name == "TRUMPET" { "CLARINET" } else { "TRUMPET" };
    let mut ff = base.clone();
    ff.fighters = vec![name.to_string(), rival.to_string()];
    ff.picture.effects = EFFECTS[1].to_string();
    ff.picture.designs = [name, rival].map(bf_content::latest_design);
    ff.picture.venue = "original".to_string();
    ff.picture.venue_mood = "purple".to_string();
    ff.handicap = vec![1.0, 1.0];
    ff.dmg_scale = SCALES[0];
    let m = &mut ff.music;
    m.lines.clear();
    m.solos.clear();
    m.title_hits.clear();
    m.mix.clear();
    m.roles.clear();
    m.roles.insert(name.to_string(), "melody".to_string());
    m.roles.insert(rival.to_string(), "line".to_string());
    ff.pair_rules = bf_content::pair_rules(name, rival);
    let forms = [latest_form(name), latest_form(rival)];
    ff.pair_rules.insert("rework".to_string(), Value::Int(REWORK));
    ff.pair_rules.insert(
        "forms".to_string(),
        Value::List(forms.iter().map(|f| Value::Int(*f)).collect()),
    );
    if forms[0] >= 2 {
        let lab = ["@1:10", "@2:24", "@low:38"].map(|s| Value::Str(s.to_string()));
        ff.pair_rules.insert("lab".to_string(), Value::List(lab.to_vec()));
    }
    ff
}

/// The fight `--roster` checks `name` in, and its file (made from `base`, the file at `path`): the first of [`SEEDS`]
/// seeds from `first` that ends in a K.O., with harder hits ([`SCALES`]) when none does.
fn roster_ko(base: &FightFile, path: &Path, name: &str, first: u64) -> Option<(FightFile, Recording)> {
    let mut ff = roster_fight(base, name);
    for scale in SCALES {
        ff.dmg_scale = scale;
        for seed in first..first + SEEDS {
            match fight(&ff, path, seed, true) {
                Ok(rec) if rec.t_ko.is_some() && rec.winner.is_some() => return Some((ff, rec)),
                Ok(_) => {}
                Err(e) => say(&format!("{name}: seed {seed}: {}", e.0)),
            }
        }
    }
    None
}

/// The fighters `--roster` checks, in roster order: every one the app offers, or those named in `only`.
///
/// # Errors
/// Names in `only` that are no such fighter's.
fn checked_names(only: &[String]) -> Result<Vec<String>, Fail> {
    let all = bf_content::offered(Game::Boxing);
    let asked = |n: &str| only.iter().any(|o| o.trim().eq_ignore_ascii_case(n));
    let unknown: Vec<&str> = only
        .iter()
        .map(|o| o.trim())
        .filter(|o| !all.iter().any(|n| n.eq_ignore_ascii_case(o)))
        .collect();
    if !unknown.is_empty() {
        return Err(Fail(format!(
            "no fighter is called {} (the names are the roster's, as in a fight file).",
            unknown.join(", ")
        )));
    }
    Ok(all
        .into_iter()
        .filter(|n| only.is_empty() || asked(n))
        .map(str::to_string)
        .collect())
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let base = load_fight(&a.fight)?;
    crate::boxing_only(&base, &a.fight, "arenas")?;
    let names = if a.roster { checked_names(&a.only)? } else { Vec::new() };
    if std::fs::symlink_metadata(&a.out).is_ok() {
        return Err(Fail(format!(
            "{} already exists, and ballfight never replaces a file; choose another name or delete it first.",
            a.out.display()
        )));
    }
    std::fs::create_dir_all(&a.out)
        .map_err(|e| Fail(format!("the folder {} cannot be made ({e}).", a.out.display())))?;
    let mut checked: Vec<Checked> = Vec::new();
    let mut unchecked: Vec<String> = Vec::new();
    if a.roster {
        for name in names {
            stopped(ctx, "the check")?;
            let first = a.seed.or(base.seed).unwrap_or(1);
            let Some((ff, rec)) = roster_ko(&base, &a.fight, &name, first) else {
                say(&format!(
                    "{name}: no seed of {SEEDS} from {first} ends in a K.O.; not checked."
                ));
                unchecked.push(name);
                continue;
            };
            let stem = name.to_lowercase().replace(' ', "_");
            if let Err(e) = check_fight(a, ctx, &ff, rec, 0, &a.out, &stem, &mut checked) {
                stopped(ctx, "the check")?;
                say(&format!("{name}: not checked: {}", e.0));
                unchecked.push(name);
            }
        }
    } else {
        let rec = crate::the_fight(&base, &a.fight, None, a.seed, true)?;
        crate::need_ko(&rec)?;
        let k = a.fighter as usize;
        let name = rec.names[k].clone();
        let stem = name.to_lowercase().replace(' ', "_");
        if let Err(e) = check_fight(a, ctx, &base, rec, k, &a.out, &stem, &mut checked) {
            stopped(ctx, "the check")?;
            return Err(Fail(format!("{name}: {}", e.0)));
        }
    }
    let failing: Vec<&Checked> = checked.iter().filter(|c| !c.fails().is_empty()).collect();
    let report = json!({
        "seen_step": arena_check::SEEN_STEP,
        "min_seen": arena_check::MIN_SEEN,
        "min_share": arena_check::MIN_SHARE,
        "min_strength": arena_check::MIN_STRENGTH,
        "frames": checked.len(),
        "failing": failing.len(),
        "unchecked": unchecked,
        "checked": checked.iter().map(Checked::json).collect::<Vec<_>>(),
    });
    write_new(&a.out.join("report.json"), crate::json_text(&report).as_bytes())?;
    if ctx.json {
        say_json(&report);
    } else {
        say(&format!(
            "{} frames checked in {} arenas; {} with an arena where the effects do not read. Sheets and report.json in {}.",
            checked.len(),
            arena_check::arenas().len(),
            failing.len(),
            a.out.display()
        ));
    }
    verdict(checked.len(), failing.len(), &unchecked)
}

/// How the check ends: `failing` of the `frames` checked have an arena where the effects do not read, and the
/// fighters `unchecked` were not checked at all. Passes only when something was checked and all of it reads.
fn verdict(frames: usize, failing: usize, unchecked: &[String]) -> Done {
    let mut why: Vec<String> = Vec::new();
    if failing > 0 {
        why.push(format!(
            "the effects do not read in every arena on {failing} of {frames} frames (see the sheets)"
        ));
    }
    if !unchecked.is_empty() {
        why.push(format!("not checked: {}", unchecked.join(", ")));
    }
    if why.is_empty() && frames == 0 {
        why.push("nothing was checked".into());
    }
    if why.is_empty() {
        Ok(())
    } else {
        Err(Fail(format!("{}.", why.join("; "))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The check passes only when every fighter asked for was checked and reads everywhere.
    #[test]
    fn a_fighter_that_was_not_checked_does_not_pass() {
        let no = |n: usize, failing: usize, left: &[&str]| {
            let left: Vec<String> = left.iter().map(|s| (*s).to_string()).collect();
            verdict(n, failing, &left).err().map(|e| e.0)
        };
        assert_eq!(no(12, 0, &[]), None);
        assert!(no(12, 2, &[]).is_some_and(|w| w.contains("2 of 12 frames")));
        assert!(no(12, 0, &["TUBA"]).is_some_and(|w| w.contains("TUBA")));
        assert!(no(12, 1, &["TUBA"]).is_some_and(|w| w.contains("1 of 12 frames") && w.contains("TUBA")));
        assert!(no(0, 0, &[]).is_some());
    }

    /// Every fighter of the roster gets a fight that ends in a K.O., so every one of them can be checked: also the
    /// one whose hits are too light for the others' scale (ACCORDION against the TRUMPET).
    #[test]
    fn every_fighter_of_the_roster_gets_a_fight_with_a_ko() {
        let base = bf_content::starter("HORN", "TRUMPET").expect("a starter fight");
        let none: Vec<&str> = bf_content::offered(Game::Boxing)
            .into_iter()
            .filter(|name| roster_ko(&base, Path::new("the starter fight"), name, 630).is_none())
            .collect();
        assert!(none.is_empty(), "no K.O. for {none:?}");
    }
}
