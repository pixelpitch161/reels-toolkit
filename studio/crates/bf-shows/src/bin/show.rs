//! The bench for a fighter's show: its four attacks as a sheet of moments, drawn from real matches it finds itself, with
//! the real instruments in the balls; or one attack as a moving strip. From `studio/`:
//!
//! ```text
//! cargo run --profile show -p bf-shows --bin show -- TRUMPET                      the four attacks, a row each
//! cargo run --profile show -p bf-shows --bin show -- TRUMPET --attack lv2         one attack, bigger
//! cargo run --profile show -p bf-shows --bin show -- TRUMPET --attack low --at -1:1:0.1
//! cargo run --profile show -p bf-shows --bin show -- TRUMPET --attack low --strip /tmp/high_c.mp4
//! ```

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;

use bf_barfight::kit::{Form, KITS};
use bf_barfight::page::BALL_R;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Turn};
use bf_content::{bar_match, build_bar_picture_with};
use bf_core::fightfile::FightFile;
use bf_picture::img::Rgb8;
use bf_picture::page::strike::{Show, Shows};
use bf_picture::page::{BarPicture, shot_head};
use bf_shows::check::check;
use bf_shows::told::told;
use bf_shows::turns::{self, ATTACKS, ENDS, End, Which};
use bf_shows::{build_bar_picture, verbs};
use rayon::prelude::*;

const HELP: &str = "show FIGHTER [options]

  Draws the fighter's attacks from real matches as a sheet: a row an attack, a column a moment.

  --attack A      only this one: ordinary, lv2, lv3 or low (drawn bigger, in rows of --cols)
  --at LIST       the moments, in beats from the hit (-4 the aim, 0 the hit, 4 the end): -3,-1,0,0.5 or a run
                  from:to:step, -1:1:0.1. An eighth is 0.5, a frame at 30 a second about 0.066; from 0 to 0.25 the
                  picture stands still on the hit
  --ball PX       how big the balls are drawn: their radius in pixels (26, a close hit's; the whole page has 14)
  --zoom Z        the same as the camera's zoom (a ball is 22 pixels at zoom 1)
  --cell WxH      the part of the frame each cell shows, in its own pixels (240x200)
  --whole         the whole frame, 360x640, as the bench's camera sees it
  --look WHERE    what its camera looks at instead of the strike: me (the shooter: what it looks at anyway for domes,
                  walls and heals), target (what is hit), page (all of it: say --zoom 0.5 too) or a page point X,Y
                  (the page is 720 by 640)
  --video         the whole frame as the video has it: its own camera, the bars and the numbers over it
  --scale N       how many times bigger the sheet is than the frame (2 for one attack, 1 for all)
  --cols N        cells in a row, for one attack (4)
  --vs NAME       the fighter it fights (TRUMPET, else TUBA, PIANO ...: the first match with a fitting turn)
  --side B        it fights from the right-hand side
  --balls N       how many balls a side (3)
  --bpm N         the tempo (118)
  --end WORD      a turn that ends so: hit (the default: a ball that stays), pop, dome, friend, note (one stopped it),
                  miss, or many (three balls or more)
  --pick N        the Nth fitting turn instead of the first (1)
  --strip FILE    one attack moving, at 30 frames a second, into an .mp4 or a .gif (needs ffmpeg), or a folder of PNGs
  --slow N        the strip this many times slower
  --out FILE      where the sheet goes (/tmp/shows/<fighter>[_<attack>].png)

  show FIGHTER --told           says what the show of each attack is told: what flies, when it leaves and lands, what it
                                hits, in beats from the hit and in balls (with --attack, --end, --balls ... as above)
  show FIGHTER --check          goes through every frame of its attacks, however they end, on both sides, and says what
                                is wrong, what the show costs and whether it flashes
  show --verbs [--out FOLDER]   every verb a show is drawn with, a picture each (/tmp/shows/verbs)
";

/// The moments of the sheet of all four, beats from the hit: the wind-up, the flight, the hit, right after it, later
/// eighths, the end.
const MOMENTS: [f64; 9] = [-3.3, -1.9, -0.9, -0.25, 0.0, 0.3, 0.62, 1.15, 2.6];
/// Those of one attack.
const CLOSER: [f64; 16] = [
    -3.6, -2.9, -2.1, -1.4, -0.7, -0.2, 0.0, 0.27, 0.4, 0.55, 0.75, 1.02, 1.3, 1.9, 2.7, 3.8,
];

/// What the bench's camera looks at instead of following the strike.
#[derive(Clone, Copy)]
enum Look {
    Me,
    Target,
    At(f64, f64),
}

struct Opts {
    name: String,
    attack: Option<Which>,
    at: Option<Vec<f64>>,
    zoom: f64,
    cell: (usize, usize),
    look: Option<Look>,
    video: bool,
    scale: Option<usize>,
    cols: usize,
    vs: Option<String>,
    right: bool,
    balls: u8,
    bpm: f64,
    end: End,
    pick: usize,
    check: bool,
    told: bool,
    strip: Option<PathBuf>,
    slow: usize,
    out: Option<PathBuf>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("show: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|w| w == "--verbs") {
        let to = match &words[1..] {
            [] => PathBuf::from("/tmp/shows/verbs"),
            [out, to] if out == "--out" => PathBuf::from(to),
            _ => return Err("--verbs takes only --out FOLDER".into()),
        };
        return all_verbs(&to);
    }
    let Some(o) = opts()? else {
        say(HELP.trim_end());
        return Ok(());
    };
    if o.check {
        return checked(&o.name);
    }
    let wanted: Vec<(Which, &str)> = ATTACKS
        .into_iter()
        .filter(|(w, _)| o.attack.is_none_or(|a| a == *w))
        .collect();
    let mut found = find(&o, &wanted)?;
    if o.told {
        for (_, scene) in &found {
            say(&scene.words);
            for line in told(&Arc::new(scene.pic.record().clone()), &scene.ff, scene.k)? {
                say(format!("  {line}"));
            }
        }
        return Ok(());
    }
    if let Some(to) = &o.strip {
        let (_, scene) = found.swap_remove(0);
        return strip(&o, &scene, to);
    }
    let one = found.len() == 1;
    let at = (o.at.clone()).unwrap_or_else(|| if one { CLOSER.to_vec() } else { MOMENTS.to_vec() });
    let scale = o.scale.unwrap_or(if one { 2 } else { 1 });
    let cols = if one { o.cols.min(at.len()).max(1) } else { at.len() };
    let jobs: Vec<(usize, f64)> = (0..found.len()).flat_map(|r| at.iter().map(move |&b| (r, b))).collect();
    let cells: Vec<Rgb8> = jobs.par_iter().map(|&(r, b)| found[r].1.cell(&o, b)).collect();
    let sheet = grid(&cells, cols, scale);
    let to = o.out.clone().unwrap_or_else(|| {
        let word = o.name.to_lowercase().replace([' ', '-'], "_");
        let attack = if one {
            format!("_{}", wanted[0].1)
        } else {
            String::new()
        };
        PathBuf::from(format!("/tmp/shows/{word}{attack}.png"))
    });
    write_png(&to, &sheet)?;
    for (_, s) in &found {
        say(&s.words);
    }
    let shown: Vec<String> = at.iter().map(|b| format!("{b}")).collect();
    say(format!("beats from the hit: {}", shown.join(" ")));
    say(to.display());
    Ok(())
}

/// Goes through all the frames of the show of the fighter `name` and says what is wrong with it.
fn checked(name: &str) -> Result<(), String> {
    let found = check(name, 1, true)?;
    if found.turns == 0 {
        say(format!("{name} has no show yet: its attacks are drawn by their forms"));
        return Ok(());
    }
    say(format!(
        "{name}: {} frames of {} turns drawn",
        found.frames, found.turns
    ));
    if let Some((mean, top, at)) = &found.cost {
        say(format!(
            "a frame takes {mean:.2} times as long as without the show, at the slowest {top:.2} times ({at})"
        ));
    }
    if let Some((step, at)) = &found.step {
        say(format!(
            "the whole picture gets brighter or darker by at most {step:.1} levels of 255 from one frame to the next ({at})"
        ));
    }
    for fault in &found.faults {
        say(format!("  wrong: {fault}"));
    }
    match found.faults.len() {
        0 => {
            say("nothing wrong");
            Ok(())
        }
        n => Err(format!("{n} things are wrong")),
    }
}

/// Prints a line; one nobody reads any more (`| head -1`) is no error.
fn say(line: impl std::fmt::Display) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// The command line's options; `None` for a call for help.
fn opts() -> Result<Option<Opts>, String> {
    let mut o = Opts {
        name: String::new(),
        attack: None,
        at: None,
        zoom: 26.0 / BALL_R,
        cell: (240, 200),
        look: None,
        video: false,
        scale: None,
        cols: 4,
        vs: None,
        right: false,
        balls: 3,
        bpm: 118.0,
        end: End::Hit,
        pick: 1,
        check: false,
        told: false,
        strip: None,
        slow: 1,
        out: None,
    };
    // (`--at=-1,0` is `--at -1,0`)
    let mut words = std::env::args().skip(1).flat_map(|w| match w.split_once('=') {
        Some((option, value)) if option.starts_with("--") => vec![option.to_string(), value.to_string()],
        _ => vec![w],
    });
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--help" | "-h" => return Ok(None),
            "--attack" => {
                let v = value()?.to_lowercase();
                let found = ATTACKS.iter().find(|(_, name)| *name == v);
                o.attack = Some(found.ok_or(format!("no attack {v}: ordinary, lv2, lv3 or low"))?.0);
            }
            "--at" => o.at = Some(moments(&value()?)?),
            "--ball" => o.zoom = number(&value()?)? / BALL_R,
            "--zoom" => o.zoom = number(&value()?)?,
            "--cell" => {
                let v = value()?;
                let (w, h) = v.split_once('x').ok_or("--cell takes a size like 240x200")?;
                o.cell = (number(w)? as usize, number(h)? as usize);
            }
            "--whole" => o.cell = (360, 640),
            "--look" => {
                let v = value()?;
                o.look = Some(match v.as_str() {
                    "me" => Look::Me,
                    "target" => Look::Target,
                    "page" => Look::At(360.0, 320.0),
                    _ => {
                        let (x, y) = v
                            .split_once(',')
                            .ok_or("--look takes me, target, page or a page point X,Y")?;
                        Look::At(number(x)?, number(y)?)
                    }
                });
            }
            "--video" => (o.video, o.cell) = (true, (360, 640)),
            "--scale" => o.scale = Some((number(&value()?)? as usize).clamp(1, 8)),
            "--cols" => o.cols = number(&value()?)? as usize,
            "--vs" => o.vs = Some(value()?.to_uppercase()),
            "--side" => o.right = value()?.eq_ignore_ascii_case("b"),
            "--balls" => o.balls = number(&value()?)? as u8,
            "--bpm" => o.bpm = number(&value()?)?,
            "--end" => {
                let v = value()?.to_lowercase();
                let found = ENDS.iter().find(|(_, name)| *name == v);
                o.end = found
                    .ok_or(format!("no end {v}: hit, pop, dome, friend, note, miss or many"))?
                    .0;
            }
            "--pick" => o.pick = (number(&value()?)? as usize).max(1),
            "--check" => o.check = true,
            "--told" => o.told = true,
            "--strip" => o.strip = Some(value()?.into()),
            "--slow" => o.slow = (number(&value()?)? as usize).max(1),
            "--out" => o.out = Some(value()?.into()),
            _ if word.starts_with("--") => return Err(format!("no option {word} (--help lists them)")),
            _ => {
                if !o.name.is_empty() {
                    o.name.push(' ');
                }
                o.name.push_str(&word.to_uppercase());
            }
        }
    }
    if o.name.is_empty() {
        return Ok(None);
    }
    for name in [Some(&mut o.name), o.vs.as_mut()].into_iter().flatten() {
        // (a fighter's file is as good as its name: bass_sax, sub_contrabass_sax)
        let letters = |s: &str| -> String { s.chars().filter(char::is_ascii_alphabetic).collect() };
        let Some(kit) = KITS.iter().find(|k| letters(k.fighter) == letters(name)) else {
            let all: Vec<&str> = KITS.iter().map(|k| k.fighter).collect();
            return Err(format!(
                "no fighter {name} with Bar Fight moves. They are: {}",
                all.join(", ")
            ));
        };
        *name = kit.fighter.to_string();
    }
    if o.strip.is_some() && o.attack.is_none() {
        return Err("--strip shows one attack: say which with --attack".into());
    }
    if o.cell.0 == 0 || o.cell.1 == 0 || o.cell.0 > 360 || o.cell.1 > 640 {
        return Err("a cell is at most the whole frame, 360x640".into());
    }
    Ok(Some(o))
}

fn number(s: &str) -> Result<f64, String> {
    s.trim().parse().map_err(|_| format!("{s} is no number"))
}

/// The moments of `--at`: a list, a run, or both.
fn moments(s: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let run: Vec<f64> = part.split(':').map(number).collect::<Result<_, _>>()?;
        match run[..] {
            [at] => out.push(at),
            [from, to, step] if step > 0.0 && to >= from => {
                out.extend((0..=((to - from) / step + 1e-9) as usize).map(|i| from + i as f64 * step));
            }
            _ => return Err(format!("{part} is no moment and no run from:to:step")),
        }
    }
    Ok(out)
}

/// A turn of a real match to look at.
struct Scene {
    pic: Arc<BarPicture>,
    /// The turn, and the fight file its match was played from.
    k: usize,
    ff: FightFile,
    words: String,
}

/// A turn the bench found: its match, the fight file that match was played from, and the opponent.
#[derive(Clone)]
struct Found {
    m: Arc<Match>,
    ff: FightFile,
    k: usize,
    vs: String,
}

/// A fitting turn for each of the attacks `wanted`, from as few matches as it can: against the opponent asked for, or
/// against one after the other.
fn find(o: &Opts, wanted: &[(Which, &str)]) -> Result<Vec<(Which, Scene)>, String> {
    let foes: Vec<String> = match &o.vs {
        Some(vs) => vec![vs.clone()],
        None => turns::foes(&o.name).map(String::from).collect(),
    };
    let most = if o.vs.is_some() { 400 } else { 150 };
    let me = usize::from(o.right);
    // the first turns that fit well, then any of the attack
    let mut best: Vec<Option<Found>> = vec![None; wanted.len()];
    let mut any = best.clone();
    let mut left = vec![o.pick; wanted.len()];
    for vs in &foes {
        let pair = if o.right { [vs, &o.name] } else { [&o.name, vs] };
        let ff = turns::fight(pair.map(String::as_str), o.balls, o.bpm)?;
        turns::matches(&ff, most, |m, seed| {
            let found = |k: usize| {
                let mut ff = ff.clone();
                ff.seed = Some(seed);
                Some(Found {
                    m: Arc::clone(m),
                    ff,
                    k,
                    vs: vs.clone(),
                })
            };
            for (j, (which, _)) in wanted.iter().enumerate() {
                for (k, turn) in m.turns.iter().enumerate() {
                    if best[j].is_some() || turn.side.index() != me || !turns::plays(turn, *which) {
                        continue;
                    }
                    if turns::fits(m, turn, o.end) {
                        left[j] -= 1;
                        if left[j] == 0 {
                            best[j] = found(k);
                        }
                    } else if any[j].is_none() {
                        any[j] = found(k);
                    }
                }
            }
            best.iter().all(Option::is_some)
        })?;
        if best.iter().all(Option::is_some) {
            break;
        }
    }
    let mut made: Vec<(Arc<Match>, Arc<BarPicture>)> = Vec::new();
    let mut out = Vec::new();
    for (j, (which, name)) in wanted.iter().enumerate() {
        let never = |what: &str| {
            format!(
                "{} {what} {name} in {most} matches against {} (--vs says against whom)",
                o.name,
                foes.join(", ")
            )
        };
        let Found { m, ff, k, vs } = (best[j].clone().or(any[j].clone())).ok_or(never("never fired its"))?;
        if best[j].is_none() && o.end != End::Hit {
            return Err(never("never ended so its"));
        }
        let pic = match made.iter().find(|(drawn, _)| Arc::ptr_eq(drawn, &m)) {
            Some((_, pic)) => Arc::clone(pic),
            None => {
                let pic = Arc::new(build_bar_picture(Arc::clone(&m), &ff).map_err(|e| e.to_string())?);
                made.push((Arc::clone(&m), Arc::clone(&pic)));
                pic
            }
        };
        let turn = &m.turns[k];
        let what = match &turn.play {
            Play::Special { name, form, .. } => format!("{name} ({form:?})"),
            _ => KITS
                .iter()
                .find(|k| k.fighter == o.name)
                .map_or(String::new(), |k| format!("{} ({:?})", k.attack.name, k.attack.landing)),
        };
        let words = format!(
            "{name}: {what}, match {} against {vs}, turn {}, hit at {:.2} s, {} hits",
            m.seed,
            turn.n,
            turn.t_one,
            turn.hits.iter().filter(|h| h.from_turn == turn.n).count()
        );
        out.push((*which, Scene { pic, k, ff, words }));
    }
    Ok(out)
}

/// Every verb's picture into the folder `to`: four moments of each, side by side.
fn all_verbs(to: &Path) -> Result<(), String> {
    let mut ff = turns::fight(["TRUMPET", "TUBA"], 1, 118.0)?;
    (ff.bar.cover, ff.seed) = (0.0, Some(1));
    let m = Arc::new(bar_match(&ff, 1).map_err(|e| e.to_string())?);
    let turn = m
        .turns
        .iter()
        .find(|t| t.side.index() == 0 && t.play == Play::Shot)
        .ok_or("no shot")?;
    let one = turn.t_one;
    let shows = Shows([&verbs::SHOW, &Show::STUB]);
    let pic = build_bar_picture_with(Arc::clone(&m), &ff, 30, shows).map_err(|e| e.to_string())?;
    let me = turn.ball.map_or((360.0, 320.0), |b| (m.balls[b].x, m.balls[b].y));
    let balls: Vec<_> = m.balls.iter().map(|b| (b.x / BALL_R, b.y / BALL_R)).collect();
    for (i, v) in verbs::VERBS.iter().enumerate() {
        let (at, from) = verbs::spot(i, &balls);
        let (x, y) = at.map_or(me, |p| (p.0 * BALL_R, p.1 * BALL_R));
        let cells: Vec<Rgb8> = (v.ages.par_iter())
            .map(|a| crop(&pic.look_at(one + from + a, (x, y, 26.0 / BALL_R)), (160, 110)))
            .collect();
        // (named after the verb; a line of the guide's list)
        let word: String = (v.name.chars()).take_while(|c| c.is_ascii_alphanumeric()).collect();
        let file = format!("{}.png", word.to_lowercase());
        write_png(&to.join(&file), &grid(&cells, cells.len(), 2))?;
        say(format!("`{}`: {}.\n\n![](verbs/{file})\n", v.name, v.what));
    }
    say(to.display());
    Ok(())
}

impl Scene {
    fn turn(&self) -> &Turn {
        &self.pic.record().turns[self.k]
    }

    /// The video's time `b` beats from the hit.
    fn time(&self, b: f64) -> f64 {
        self.turn().t_one + b * self.pic.record().clock.bar / 4.0
    }

    /// Whether the turn is about its own side, not about what it hits: it gives its balls domes or HP, or writes walls.
    fn for_its_own(&self) -> bool {
        let turn = self.turn();
        let gives = |what: StatusKind| matches!(what, StatusKind::Shield | StatusKind::Healed(_));
        turn.status.iter().any(|st| gives(st.what)) || matches!(turn.play, Play::Special { form: Form::Cover, .. })
    }

    /// The page point the bench's camera looks at: the shooter as it winds up (a little ahead of it), the shot as it
    /// flies, what it hit after that; the shooter all the time for a turn about its own side.
    fn focus(&self, b: f64, look: Option<Look>) -> (f64, f64) {
        let (m, turn) = (self.pic.record(), self.turn());
        let me = turn.ball.map_or((360.0, 320.0), |i| (m.balls[i].x, m.balls[i].y));
        match look {
            Some(Look::Me) => return me,
            Some(Look::At(x, y)) => return (x, y),
            None if self.for_its_own() => return me,
            Some(Look::Target) | None => {}
        }
        let landed = (turn.hits.iter().rev())
            .find(|h| h.from_turn == turn.n && h.t <= self.time(b.max(0.0)) + 1e-6)
            .map(|h| (m.balls[h.ball].x, m.balls[h.ball].y))
            // (stopped by a note: there)
            .or_else(|| shot_head(m, turn, turn.t_one).map(|p| (p[0], p[1])))
            .or(turn.aim.as_ref().map(|a| (a.x, a.y)))
            .unwrap_or(me);
        let blast = (turn.marks.iter()).find(|k| k.r > 40.0).map(|k| (k.x, k.y));
        let to = blast.unwrap_or(landed);
        if b >= 0.0 || look.is_some() {
            return to;
        }
        let (dx, dy) = (to.0 - me.0, to.1 - me.1);
        let far = (dx * dx + dy * dy).sqrt().max(1.0);
        let ahead = (me.0 + dx / far * 34.0, me.1 + dy / far * 34.0);
        match shot_head(m, turn, self.time(b)) {
            Some(head) => {
                // between where it looked and where it will: never a jump
                let u = ((b + 0.55) / 0.55).clamp(0.0, 1.0);
                let v = ((b + 3.6) / 1.2).clamp(0.0, 1.0);
                let on = (ahead.0 + (head[0] - ahead.0) * v, ahead.1 + (head[1] - ahead.1) * v);
                (on.0 + (to.0 - on.0) * u, on.1 + (to.1 - on.1) * u)
            }
            None => {
                let u = ((b + 0.8) / 0.6).clamp(0.0, 1.0);
                (ahead.0 + (to.0 - ahead.0) * u, ahead.1 + (to.1 - ahead.1) * u)
            }
        }
    }

    /// The frame at `b` beats from the hit, cut to the cell.
    fn cell(&self, o: &Opts, b: f64) -> Rgb8 {
        let img = if o.video {
            self.pic
                .frame((self.time(b) * f64::from(self.pic.fps())).round() as usize)
        } else {
            let (x, y) = self.focus(b, o.look);
            self.pic.look_at(self.time(b), (x, y, o.zoom))
        };
        crop(&img, o.cell)
    }
}

/// The middle `w` by `h` pixels of `img`.
fn crop(img: &Rgb8, (w, h): (usize, usize)) -> Rgb8 {
    let (x0, y0) = ((img.w - w) / 2, (img.h - h) / 2);
    let mut out = Rgb8::new(w, h, 3);
    for y in 0..h {
        out.row_mut(y).copy_from_slice(&img.row(y0 + y)[3 * x0..3 * (x0 + w)]);
    }
    out
}

/// The cells `cols` in a row, three pixels apart, each pixel `scale` times as big.
fn grid(cells: &[Rgb8], cols: usize, scale: usize) -> Rgb8 {
    let (cw, ch) = (cells[0].w * scale, cells[0].h * scale);
    let rows = cells.len().div_ceil(cols);
    let gap = 3;
    let mut out = Rgb8::filled(cols * (cw + gap) - gap, rows * (ch + gap) - gap, &[255, 0, 160]);
    for (i, c) in cells.iter().enumerate() {
        let (x0, y0) = ((i % cols) * (cw + gap), (i / cols) * (ch + gap));
        for y in 0..ch {
            for x in 0..cw {
                let px = c.px(x / scale, y / scale);
                out.px_mut(x0 + x, y0 + y).copy_from_slice(px);
            }
        }
    }
    out
}

/// The attack moving, from its aim to its end, into `to`.
fn strip(o: &Opts, s: &Scene, to: &Path) -> Result<(), String> {
    let beat = s.pic.record().clock.bar / 4.0;
    let fps = 30.0;
    let (b0, b1) = match &o.at {
        Some(at) => (at[0], at[at.len() - 1]),
        None => (-4.0, 4.4),
    };
    let n = ((b1 - b0) * beat * fps) as usize;
    let beats: Vec<f64> = (0..=n).map(|i| b0 + i as f64 / fps / beat).collect();
    let frames: Vec<Rgb8> = beats.par_iter().map(|&b| s.cell(o, b)).collect();
    let scale = o.scale.unwrap_or(2);
    say(&s.words);
    let kind = to.extension().and_then(|e| e.to_str()).unwrap_or("");
    if !matches!(kind, "mp4" | "gif") {
        for (i, f) in frames.iter().enumerate() {
            write_png(
                &to.join(format!("{i:03}.png")),
                &grid(std::slice::from_ref(f), 1, scale),
            )?;
        }
        say(format!("{} ({} frames)", to.display(), frames.len()));
        return Ok(());
    }
    folder(to)?;
    let (w, h) = (o.cell.0 * scale / 2 * 2, o.cell.1 * scale / 2 * 2);
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24"])
        .args([
            "-s",
            &format!("{}x{}", o.cell.0, o.cell.1),
            "-r",
            &format!("{}", fps / o.slow as f64),
        ])
        .args(["-i", "-"]);
    if kind == "gif" {
        cmd.args([
            "-vf",
            &format!(
                "scale={w}:{h}:flags=neighbor,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=none"
            ),
        ]);
    } else {
        cmd.args([
            "-vf",
            &format!("scale={w}:{h}:flags=neighbor"),
            "-c:v",
            "libx264",
            "-crf",
            "16",
        ])
        .args(["-pix_fmt", "yuv420p"]);
    }
    let mut child = cmd
        .arg(to)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg did not start ({e}): give --strip a folder for PNGs instead"))?;
    if let Some(mut pipe) = child.stdin.take() {
        for f in &frames {
            pipe.write_all(&f.data).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        }
    }
    let done = child.wait().map_err(|e| e.to_string())?;
    if !done.success() {
        return Err("ffmpeg failed".into());
    }
    say(format!("{} ({} frames)", to.display(), frames.len()));
    Ok(())
}

fn folder(to: &Path) -> Result<(), String> {
    match to.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))
        }
        _ => Ok(()),
    }
}

fn write_png(to: &Path, img: &Rgb8) -> Result<(), String> {
    folder(to)?;
    let say = |e: &dyn std::fmt::Display| format!("{}: {e}", to.display());
    let file = std::fs::File::create(to).map_err(|e| say(&e))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.w as u32, img.h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    let mut w = enc.write_header().map_err(|e| say(&e))?;
    w.write_image_data(&img.data).map_err(|e| say(&e))
}
