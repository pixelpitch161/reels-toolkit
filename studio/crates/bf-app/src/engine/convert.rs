//! Between the interface's draft and the engine's fight file, and from engine errors to words.
//!
//! A draft is a thin layer of choices over a fight file: [`fight_file`] lays the draft's choices over the file it
//! was opened from (its `base`), or over the pair's written fight for a new match-up, so everything the draft does
//! not hold (the hand-written lines, the solos, the title hits, an old episode's tags and seeds) is kept.
//! [`draft_of`] is the way back. [`plain`] is the one place an engine error becomes a sentence for the screen.
//!
//! Two edge cases of the captions are accepted: a Shorts text that ends in a line break reopens with one line more
//! (its last text is empty), and an opened file whose `caption` holds a line break moves its second line into the
//! Instagram tags when it is saved again (the Instagram text's first line is the caption).

use bf_core::event::Value;
use bf_core::fightfile::{BarSettings, Captions, DiveSettings, FightFile, Game, Music, REWORK};
use bf_sound::music::Style;

use crate::model::draft::{CaptionTexts, DiveDraft, Draft, FighterTuning, Request};
use crate::model::roster::{BASS_ROLE, parts_with_bass};
use crate::seam::IntroPlan;
use crate::wording;

/// The part a fighter plays when its fight file names none (the kit's `T.ROLES.get(name, 'melody')`).
const MELODY: &str = "melody";

/// Why a draft has no fight file.
pub(crate) enum Unusable {
    /// A new match-up whose music is not written yet (no base, no starter).
    NoMusic,
    /// Anything else, already in words.
    Other(String),
}

/// The fight file a draft is laid over: the file it was opened from (its `base`) while that is a fight of these two
/// fighters (either way round), since its lines, solos and title hits are written for them by name; else the
/// pair's starter (`bf_content::starter`: the kit config of a kit pair, the left fighter's home config otherwise).
pub(crate) fn base_of(draft: &Draft) -> Result<FightFile, Unusable> {
    Ok(base_and_origin(draft)?.0)
}

/// [`base_of`], and whether that is the fight file the draft was opened from (`false`: a fight started in the
/// app, from the pairing's starter).
fn base_and_origin(draft: &Draft) -> Result<(FightFile, bool), Unusable> {
    let [left, right] = [draft.fighters[0].as_str(), draft.fighters[1].as_str()];
    let base = match &draft.base {
        Some(text) => Some(read_fight(text).map_err(|e| unusable(&e))?),
        None => None,
    };
    let same_pair = |ff: &FightFile| {
        let mut a: Vec<&str> = ff.fighters.iter().map(String::as_str).collect();
        let mut b = vec![left, right];
        a.sort_unstable();
        b.sort_unstable();
        a == b
    };
    match base.filter(same_pair) {
        Some(ff) => Ok((ff, true)),
        None => bf_content::starter(left, right)
            .map(|ff| (ff, false))
            .map_err(|e| match e {
                bf_content::ContentError::NoMusic { .. } => Unusable::NoMusic,
                other => unusable(&other),
            }),
    }
}

/// The fight rework's switch for a fight of `left` against `right` started in the app today: the newest edition of its
/// ground rules, and each fighter in its newest form (written down, so the fight replays the same after a later
/// edition or a later rework ships).
fn rework_rules(left: &str, right: &str) -> [(String, Value); 2] {
    use bf_sim::brain::starter::latest_form;
    let forms = vec![Value::Int(latest_form(left)), Value::Int(latest_form(right))];
    [
        ("rework".to_string(), Value::Int(REWORK)),
        ("forms".to_string(), Value::List(forms)),
    ]
}

/// What an opened file writes for its left and its right fighter changes corners with them: each one's form under the
/// rework, its colour design, and its team and record on the intro card. (The handicap is the draft's own.)
fn swap_corners(ff: &mut FightFile) {
    if let Some(Value::List(forms)) = ff.pair_rules.get_mut("forms")
        && forms.len() == 2
    {
        forms.swap(0, 1);
    }
    ff.picture.designs.swap(0, 1);
    if let Some(o) = &mut ff.picture.opening {
        if let Some(teams) = &mut o.teams {
            teams.swap(0, 1);
        }
        if let Some(records) = &mut o.records
            && records.len() == 2
        {
            records.swap(0, 1);
        }
    }
}

/// The part each of `fighters` plays in `ff`, left then right, as the fight file writes it (the melody when it
/// names none, as the kit reads it).
pub(crate) fn written_parts(ff: &FightFile, fighters: &[String; 2]) -> [String; 2] {
    fighters
        .clone()
        .map(|name| ff.music.roles.get(&name).cloned().unwrap_or_else(|| MELODY.to_string()))
}

/// The melody style a draft plays under Composed: the owner's pick, else Auto's for its theme and music seed.
pub fn melody_style(draft: &Draft) -> Style {
    draft
        .melody_style
        .as_deref()
        .and_then(Style::from_key)
        .unwrap_or_else(|| bf_content::composer::pick_style(&draft.theme, draft.music_seed))
}

/// The music of `m` set in `theme` with the theme's chord loop `chord_loop`. The loop's key, scale, opening chords
/// and tail come with it, from the kit config the theme ships that loop in (or the theme's own key and scale, with no
/// opening chords and no tail, when none does), and any hand-written lines, solos and title hits are dropped, since
/// they were written over other chords in another key (the kit then plays its sketch line, solo and title hits, as a
/// starter of a pair with no kit config does). The file's own music is kept as it is while the theme is its own and
/// the loop is its own: the same loop of the theme, or one past the theme's last loop when its loop is none of them.
/// In another theme the file's theme options and mix (the old theme's) are dropped, so the new theme plays at its
/// defaults.
pub(crate) fn set_music(m: &mut Music, theme: &str, chord_loop: usize) {
    let same_theme = m.theme == theme;
    let card = bf_content::theme_card(theme);
    let loops = card.map_or(&[][..], |c| c.chord_loops);
    let chosen = match loops.get(chord_loop) {
        Some(chords) => Some(*chords),
        None if same_theme => None,
        None => loops.first().copied(),
    };
    if let (Some(card), Some(chords)) = (card, chosen) {
        let own = m.chord_loop.len() == chords.len() && m.chord_loop.iter().zip(chords).all(|(a, b)| a == b);
        if !(same_theme && own) {
            let strings = |list: &[&str]| list.iter().map(|c| c.to_string()).collect::<Vec<_>>();
            match card.presets.iter().find(|p| p.chord_loop == chords) {
                Some(p) => {
                    m.key = p.key.to_string();
                    m.scale = p.scale.to_string();
                    m.chords_intro = strings(&p.intro);
                    m.chords_tail = strings(p.tail);
                }
                None => {
                    m.key = card.key.to_string();
                    m.scale = card.scale.to_string();
                    m.chords_intro.clear();
                    m.chords_tail.clear();
                }
            }
            m.chord_loop = strings(chords);
            // written over the old chords, in the old key: the kit's sketch line, solo and title hits play instead
            m.lines.clear();
            m.solos.clear();
            m.title_hits.clear();
        }
    }
    if !same_theme {
        m.theme = theme.to_string();
        m.theme_options.clear();
        m.mix.clear();
    }
}

/// The fight file of a draft, as [`fight_file`] makes it, keeping apart the pair that has no music. Everything the
/// engine makes of a draft (its card, balance, search, take, pictures and job) starts here, so here the draft's game is
/// asked first whether it has moves for the two, and for whoever is in a Stage Dive's places ([`no_moves`]).
pub(crate) fn build(draft: &Draft) -> Result<FightFile, Unusable> {
    if let Some(problem) = no_moves(draft.game, &draft.everyone_in(draft.game)) {
        return Err(Unusable::Other(problem));
    }
    let [left, right] = [draft.fighters[0].as_str(), draft.fighters[1].as_str()];
    let (mut ff, from_file) = base_and_origin(draft)?;
    // Opened from its file and then the corners changed over: what the file has for each side goes along.
    if from_file && ff.fighters.iter().map(String::as_str).eq([right, left]) {
        swap_corners(&mut ff);
    }
    // Every fight made in the Studio is drawn with the bold effects (the upgraded attack visuals, 2026-11-24). A
    // series episode opened from its own file (it carries its "BALLFIGHT #N" tag) keeps the look it was posted with.
    if ff.series_tag.is_none() {
        ff.picture.effects = bf_core::fightfile::EFFECTS[1].to_string();
    }
    // The colour designs (2026-12-09): in every fight made in the Studio each fighter wears its newest colour design
    // (none for a fighter without one), written down in the file. A series episode keeps the look it was posted with.
    if ff.series_tag.is_none() {
        ff.picture.designs = [left, right].map(bf_content::latest_design);
    }
    // The arena (2026-12-09): the draft's, which is the Main Event for a new fight and the file's own for one opened
    // from its file. It only changes the picture.
    ff.picture.venue = draft.venue.clone();
    ff.picture.venue_mood = draft.venue_mood.clone();
    // The game (Bar Fight and Stage Dive, 2026-12-17). Each game's file carries its own settings only, and the
    // defaults of the others (ruling R10), which are never written; the draft keeps them all for a flip back.
    ff.game = draft.game;
    ff.bar = match draft.game {
        Game::Boxing | Game::StageDive => BarSettings::DEFAULT,
        Game::BarFight => draft.bar,
    };
    ff.dive = match draft.game {
        Game::Boxing | Game::BarFight => DiveSettings::default(),
        Game::StageDive => dive_settings(draft)?,
    };
    let written = written_parts(&ff, &draft.fighters);
    ff.fighters = vec![left.to_string(), right.to_string()];
    ff.handicap = draft.handicap.to_vec();
    ff.tempo_bpm = draft.tempo_bpm();
    // The fight rework (2026-12-08): a fight started in the app is fought under its ground rules. A fight opened
    // from its own file keeps what it was fought under, so every fight made before the rework replays as it was.
    let rework: Vec<(String, Value)> = if from_file {
        let kept = |k: &str| ff.pair_rules.get(k).map(|v| (k.to_string(), v.clone()));
        ["rework", "forms"].into_iter().filter_map(kept).collect()
    } else {
        rework_rules(left, right).into()
    };
    ff.pair_rules = bf_content::pair_rules(left, right);
    ff.pair_rules.extend(rework);
    ff.seed = draft.seed;
    set_music(&mut ff.music, &draft.theme, draft.chord_loop);
    // The parts are the file's own; the one change the app makes is who plays bass (ruling M3-R8).
    let can = draft
        .fighters
        .clone()
        .map(|name| bf_content::card(&name).is_some_and(|c| c.can_play_bass));
    let parts = parts_with_bass(&written, draft.bass, can);
    for (name, part) in draft.fighters.iter().zip(parts) {
        ff.music.roles.insert(name.clone(), part);
    }
    ff.music.music_seed = draft.music_seed;
    if let Some(arrangement) = &draft.arrangement {
        ff.music.arrangement.clone_from(arrangement);
    }
    // the melody style (sound upgrade, C11): the owner's, else the one Auto picks for the theme and music seed;
    // written only when it changes what the file plays, so a file opened and saved again stays as it was
    if ff.music.arrangement == bf_content::themes::COMPOSED {
        let chosen = melody_style(draft);
        if bf_content::composed_parts::style_of(ff.music.melody_style.as_deref()) != chosen {
            ff.music.melody_style = Some(chosen.key().to_string());
        }
        // the Band slider (the usual mix writes nothing)
        ff.music.band_level = draft.band_level.filter(|level| *level != 0.0);
        // the Backing hits switch (on writes nothing)
        ff.music.backing_hits = draft.backing_hits != Some(false);
        // each fighter's tuning (the usual one writes nothing)
        ff.music.tuning = draft
            .tuning
            .iter()
            .filter(|t| !t.is_usual())
            .map(|t| {
                let tuning = bf_core::fightfile::Tuning {
                    level: t.level,
                    showy: t.showy,
                    busy: t.busy,
                    hits: t.hits,
                    limit: t.limit,
                };
                (t.fighter.clone(), tuning)
            })
            .collect();
    }
    ff.music.tuning.retain(|name, _| draft.fighters.contains(name));
    if let Some(pinned) = &draft.pinned {
        ff.music.pinned = pinned.iter().filter(|p| draft.fighters.contains(p)).cloned().collect();
    } else {
        ff.music.pinned.retain(|p| draft.fighters.contains(p));
    }
    // The opening's hooks (2026-12-09): a fight started in the app has them, with the draft's request. A fight
    // opened from its own file keeps its opening or its lack of one, so every fight made before them replays as
    // it was, unless a requester is typed for it on the Match-up screen: crediting them needs the opening. A series
    // episode (its "BALLFIGHT #N" tag) never gets one.
    let asked = !draft.request.handles().is_empty();
    if (!from_file || asked) && ff.series_tag.is_none() && ff.picture.opening.is_none() {
        ff.picture.opening = Some(bf_core::fightfile::Opening {
            together: true,
            question: true,
            ..Default::default()
        });
    }
    if let Some(o) = &mut ff.picture.opening {
        let r = &draft.request;
        o.requested_by = r.handles();
        o.comment = r.comment.trim().to_string();
        o.pick = r.pick.and_then(|k| draft.fighters.get(k).cloned());
        o.count = r.count.unwrap_or(0);
        // (a Stage Dive's are everybody's, and who is in it may have changed since the file; they are worked out again
        // when a card is drawn or a video starts)
        if (o.records.as_ref()).is_some_and(|all| ff.game == Game::StageDive || all.len() != draft.fighters.len()) {
            o.records = None;
        }
    }
    ff.captions = captions(&draft.captions);
    ff.app_version = env!("CARGO_PKG_VERSION").to_string();
    bf_content::validate(&ff).map_err(|e| unusable(&e))?;
    Ok(ff)
}

/// A Stage Dive draft's `[stage_dive]` settings ([`DiveDraft::settings`]), refused in words while a spot has nobody yet;
/// the fight file's own checks do the rest.
fn dive_settings(draft: &Draft) -> Result<DiveSettings, Unusable> {
    if draft.dive.everyone(&draft.fighters).iter().any(String::is_empty) {
        return Err(Unusable::Other(wording::EVERY_SPOT.to_string()));
    }
    Ok(draft.dive.settings(&draft.fighters))
}

/// The fight file in `text`, or why it is none, in words. A fight of the first Stage Dive, whose rules are gone, is said
/// to be one.
pub(crate) fn read_fight(text: &str) -> Result<FightFile, String> {
    FightFile::parse(text).map_err(|e| {
        if is_first_dive(text) {
            wording::FIRST_DIVE.to_string()
        } else {
            e.to_string()
        }
    })
}

/// Whether `text` is a fight file of the first Stage Dive, where a stage was a number and teams were squads and pairs.
fn is_first_dive(text: &str) -> bool {
    let Ok(file) = text.parse::<toml::Table>() else {
        return false;
    };
    let dive = file.get("stage_dive").and_then(toml::Value::as_table);
    dive.is_some_and(|d| {
        d.get("stage").is_some_and(toml::Value::is_integer)
            || d.contains_key("shape")
            || (d.get("kind").and_then(toml::Value::as_str)).is_some_and(|k| matches!(k, "squads" | "pairs"))
    })
}

/// Lays what the interface worked out for the opening over a fight file that has one: Settings' "Both names
/// first" and "Who wins question" switches, each fighter's section as its team, and the records. A fight file
/// without `picture.opening` is left exactly as it is.
pub fn apply_intro(ff: &mut FightFile, plan: &IntroPlan) {
    let teams = match ff.fighters.as_slice() {
        [a, b] => team(a).zip(team(b)).map(|(a, b)| [a.to_string(), b.to_string()]),
        _ => None,
    };
    if let Some(o) = &mut ff.picture.opening {
        o.together = plan.together;
        o.question = plan.question;
        o.teams = teams;
        o.records = plan.records.clone();
    }
}

/// Dresses the card of `ff` as a video of it is made: `intro` laid over its opening (when it has one, and
/// `intro` is given), then REMATCH in place of VS when `rematch`, the file has no middle word of its own and the word
/// fits. Whether anything changed.
pub fn dress_card(ff: &mut FightFile, intro: Option<&IntroPlan>, rematch: bool) -> bool {
    let mut changed = false;
    if let Some(plan) = intro
        && ff.picture.opening.is_some()
    {
        apply_intro(ff, plan);
        changed = true;
    }
    if rematch && ff.picture.middle.is_none() {
        let mut re = ff.clone();
        re.picture.middle = Some((
            crate::state::queue_run::REMATCH.to_string(),
            bf_core::fightfile::Middle::Divider,
        ));
        if let [a, b] = re.fighters.as_slice()
            && bf_picture::title::layout::Layout::new(a, b, &re.picture).is_ok()
        {
            *ff = re;
            changed = true;
        }
    }
    changed
}

/// [`apply_intro`] on a copy.
pub fn with_intro(ff: &FightFile, plan: &IntroPlan) -> FightFile {
    let mut ff = ff.clone();
    apply_intro(&mut ff, plan);
    ff
}

/// A fighter's team on the intro card: its section of the score.
fn team(name: &str) -> Option<&'static str> {
    use bf_content::Section;
    Some(match bf_content::section(name)? {
        Section::Woodwinds => "WOODWINDS",
        Section::Brass => "BRASS",
        Section::Strings => "STRINGS",
        Section::Keys => "KEYS",
        Section::Percussion => "PERCUSSION",
        Section::Misc => "MISC",
    })
}

/// A fight file this app refuses, in words.
fn unusable(e: &dyn std::fmt::Display) -> Unusable {
    Unusable::Other(plain(&format!("This fight cannot be used: {e}")))
}

/// The fight file of a draft: the file it was opened from (or, for a new match-up, the pair's written fight) with
/// the draft's game (and a Bar Fight's or a Stage Dive's settings), fighters in its order, handicap, tempo, the pair's
/// rules, seed, theme, chord loop, who plays bass, music seed, captions and this app's version, checked against what
/// this app has.
///
/// # Errors
/// Why the draft cannot be a fight, as a sentence for the screen ("This fight cannot be used: The left fighter's
/// handicap must be above 0, found 0.0.", or "No music is written for Flute vs Piano yet.").
pub fn fight_file(draft: &Draft) -> Result<FightFile, String> {
    build(draft).map_err(|why| match why {
        Unusable::NoMusic => plain(&no_music_sentence(&draft.fighters)),
        Unusable::Other(text) => text,
    })
}

/// "No music is written for Flute vs Piano yet.", from the roster names.
fn no_music_sentence(fighters: &[String; 2]) -> String {
    format!("No music is written for {} yet.", wording::versus(fighters))
}

/// The longer sentence the Match-up screen shows for a pair without music.
pub(crate) fn no_music_problem(fighters: &[String; 2]) -> String {
    format!(
        "No music is written for {} yet, so it cannot be balanced or rendered. Pick another pair.",
        wording::versus(fighters)
    )
}

/// Why `fighters` cannot fight in `game` when it has no moves for one of them ([`bf_content::without_moves`]): the first
/// such fighter in [`wording::no_moves`]'s sentence. A name the roster lacks is not that: it has words of its own.
pub(crate) fn no_moves(game: Game, fighters: &[String]) -> Option<String> {
    bf_content::without_moves(game, fighters).map(|name| wording::no_moves(game, name))
}

/// [`no_moves`] of a fight file, asked of everyone in it: its pair, and in a Stage Dive whoever is on its sides beside
/// the two.
pub(crate) fn no_moves_in(ff: &FightFile) -> Option<String> {
    let sides = ff.dive.sides.iter().flatten();
    let everyone: Vec<String> = ff.fighters.iter().chain(sides).cloned().collect();
    no_moves(ff.game, &everyone)
}

/// Why a fight file cannot be played as a Bar Fight, as the screen says it: a fighter with no Bar Fight kit by its name
/// as shown, with the two ways out; anything else in `bf_barfight`'s own words, as a sentence.
pub(crate) fn bar_problem(e: &bf_barfight::BarError) -> String {
    match e {
        bf_barfight::BarError::NoKit(name) => wording::no_moves(Game::BarFight, name),
        other => plain(other),
    }
}

/// The draft of a fight file read from `toml`: its game and a Bar Fight's or a Stage Dive's settings, fighters, theme,
/// tempo as bars (as the game plays it: a Bar Fight is never 25 bars), handicap, seed, chord loop (its
/// place among the theme's loops; one past the last when it is none of them, so the file's own loop is kept), who
/// plays bass, music seed and captions; the captions count as the owner's own (a Bar Fight's only where they differ from
/// those the app drafts for its pair), and the text is kept as the draft's base.
pub fn draft_of(ff: &FightFile, toml: &str) -> Draft {
    let name = |i: usize| ff.fighters.get(i).cloned().unwrap_or_default();
    let fighters = [name(0), name(1)];
    let handicap = |i: usize| ff.handicap.get(i).copied().unwrap_or(1.0);
    let chord_loop = bf_content::theme_card(&ff.music.theme).map_or(0, |t| {
        t.chord_loops
            .iter()
            .position(|l| {
                l.len() == ff.music.chord_loop.len() && l.iter().zip(&ff.music.chord_loop).all(|(a, b)| a == b)
            })
            .unwrap_or(t.chord_loops.len())
    });
    let bass = fighters
        .iter()
        .position(|f| ff.music.roles.get(f).is_some_and(|r| r == BASS_ROLE));
    let bars = u32::try_from(ff.grid().n_bars).unwrap_or(u32::MAX);
    Draft {
        game: ff.game,
        bar: ff.bar,
        dive: match ff.game {
            Game::Boxing | Game::BarFight => DiveDraft::default(),
            Game::StageDive => DiveDraft::of(&ff.dive),
        },
        theme: ff.music.theme.clone(),
        bars: match ff.game {
            Game::Boxing | Game::StageDive => bars,
            // the bar count bf-barfight plays the file's tempo at
            Game::BarFight => bf_barfight::time::fit_bars(bars, ff.tempo_bpm),
        },
        handicap: [handicap(0), handicap(1)],
        seed: ff.seed,
        chord_loop,
        bass,
        music_seed: ff.music.music_seed,
        captions: caption_texts(&ff.captions),
        captions_edited: ff.game == Game::Boxing
            || ff.captions != bf_content::draft_captions_in(&fighters[0], &fighters[1], ff.game),
        request: ff.picture.opening.as_ref().map_or_else(Request::default, |o| Request {
            by: o.requested_by.join(", "),
            comment: o.comment.clone(),
            pick: o.pick_side(&fighters),
            count: (o.count > 0).then_some(o.count),
            // the file does not say which request row it answered
            fight: None,
        }),
        arrangement: None,
        // the style the file plays (Signature when it names none), so opening a file never changes its melodies
        melody_style: Some(
            bf_content::composed_parts::style_of(ff.music.melody_style.as_deref())
                .key()
                .to_string(),
        ),
        band_level: ff.music.band_level.filter(|level| *level != 0.0),
        backing_hits: (!ff.music.backing_hits).then_some(false),
        tuning: ff
            .music
            .tuning
            .iter()
            .filter(|(_, t)| !t.is_usual())
            .map(|(name, t)| FighterTuning {
                fighter: name.clone(),
                level: t.level,
                showy: t.showy,
                busy: t.busy,
                hits: t.hits,
                limit: t.limit,
            })
            .collect(),
        pinned: None,
        venue: ff.picture.venue.clone(),
        venue_mood: ff.picture.venue_mood.clone(),
        base: Some(toml.to_string()),
        show: None,
        fighters,
    }
}

/// The caption fields of a fight file as the three texts the Render screen edits: Instagram's is the caption, a
/// line break and the Instagram tags; TikTok's the caption, a line break and the TikTok tags; Shorts' its texts
/// one under the other.
pub fn caption_texts(c: &Captions) -> CaptionTexts {
    CaptionTexts {
        instagram: format!("{}\n{}", c.caption, c.instagram),
        tiktok: format!("{}\n{}", c.caption, c.tiktok),
        shorts: c.shorts.join("\n"),
    }
}

/// The caption fields of the three texts, the way back from [`caption_texts`]: the caption is the Instagram text's
/// first line and the Instagram tags the rest; the TikTok tags are the TikTok text after its first line; Shorts'
/// texts are the title (first line), the description (second line) and the tags (the rest), and an empty text
/// gives none. A Shorts text of one or two lines gets empty texts for the missing ones, so the file holds three.
///
/// Windows line breaks (`\r\n`, as a pasted text may have) count as line breaks: no `\r` reaches the fight file.
pub fn captions(t: &CaptionTexts) -> Captions {
    let [ig, tt, sh] = [&t.instagram, &t.tiktok, &t.shorts].map(|s| s.replace("\r\n", "\n"));
    let (caption, instagram) = ig.split_once('\n').unwrap_or((&ig, ""));
    let tiktok = tt.split_once('\n').map_or("", |(_, rest)| rest);
    let mut shorts: Vec<String> = if sh.is_empty() {
        Vec::new()
    } else {
        sh.splitn(3, '\n').map(str::to_string).collect()
    };
    if !shorts.is_empty() {
        shorts.resize(3, String::new());
    }
    Captions {
        caption: caption.to_string(),
        instagram: instagram.to_string(),
        tiktok: tiktok.to_string(),
        shorts,
    }
}

/// A fight file's title: "Flute vs Trombone, seed 20418", or "Flute vs Trombone" before a seed is chosen.
pub fn title_of(ff: &FightFile) -> String {
    let name = |i: usize| ff.fighters.get(i).cloned().unwrap_or_default();
    let pair = wording::versus(&[name(0), name(1)]);
    match ff.seed {
        Some(seed) => format!("{pair}, seed {seed}"),
        None => pair,
    }
}

/// An engine error as a sentence for the screen: its text with a capital first letter and a full stop at the end.
/// Every error the engine sends to the interface goes through here.
///
/// A fight file's field path is put in words: where the text (or a part of it after ": ") starts with a path such
/// as `handicap[0]` followed by ": ", the path and its colon become the thing's name, and the words start with a
/// capital, as a reason after a colon does everywhere in the app. A complaint that starts with "must" follows the
/// name ("The left fighter's handicap must be above 0, found 0.0"); a fighter that is already the other one, retired
/// or not in the roster says so ("Flute is already the left fighter, so it cannot also be the right one."); any
/// other follows the name and a colon ("The Shorts text: 3 texts needed (title, description, tags), found 1"). A
/// quoted roster name is written as the screen writes it, and a path inside the complaint is named too.
pub fn plain(e: &dyn std::fmt::Display) -> String {
    let text = in_words(e.to_string().trim());
    let text = text.trim();
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return "Something went wrong in the engine.".to_string();
    };
    let mut out: String = first.to_uppercase().chain(chars).collect();
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// `text` with its first fight-file field path put in words (see [`plain`]); unchanged when it holds none.
fn in_words(text: &str) -> String {
    let starts = std::iter::once(0).chain(text.match_indices(": ").map(|(i, _)| i + 2));
    for at in starts {
        let Some((path, complaint)) = text[at..].split_once(": ") else {
            continue;
        };
        let Some(name) = field_name(path) else {
            continue;
        };
        let complaint = quoted_names(complaint)
            .replace("fighters[0]", "the left fighter")
            .replace("fighters[1]", "the right fighter");
        let complaint = complaint.trim_end_matches('.');
        let fighter = path.starts_with("fighters[");
        let words = if name.is_empty() {
            complaint.to_string()
        } else if let Some(rest) = complaint.strip_prefix("must ") {
            format!("{name} must {rest}")
        } else if fighter && complaint.contains(" is already the ") {
            // "Flute is already the left fighter, so it cannot also be the right one."
            let side = name.trim_start_matches("the ").trim_end_matches(" fighter");
            format!("{complaint}, so it cannot also be the {side} one")
        } else if fighter {
            // "Oboe is retired, so it cannot be the left fighter."
            format!("{complaint}, so it cannot be {name}")
        } else {
            format!("{name}: {complaint}")
        };
        // The words start a sentence of their own after the colon, as every reason the files handler gives.
        return format!("{}{}", &text[..at], capitalised(&words));
    }
    text.to_string()
}

/// `text` with its first letter in capitals.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `text` with each quoted roster name (`"FLUTE"`, `"BASS DRUM"`, a retired one too) written as the screen writes it
/// ("Flute", "Bass drum"), without the quotes. Any other quoted text is left as it is.
fn quoted_names(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('"') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('"') else {
            break;
        };
        let inner = &after[..close];
        out.push_str(&rest[..open]);
        let is_name = !inner.is_empty()
            && (bf_content::roster().iter().any(|f| f.name == inner) || bf_core::fightfile::RETIRED.contains(&inner));
        if is_name {
            out.push_str(&wording::display_name(inner));
        } else {
            out.push('"');
            out.push_str(inner);
            out.push('"');
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// The words for a fight file's field path (`handicap[0]`, `music.chord_loop[2]`, `line 3`), or `None` when
/// `path` is not one. Empty for a field whose complaints name it themselves (`format`).
fn field_name(path: &str) -> Option<String> {
    let (head, index) = match path.strip_suffix(']').and_then(|p| p.rsplit_once('[')) {
        Some((head, i)) if !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()) => (head, Some(i)),
        _ => (path, None),
    };
    let side = |i: &str| match i {
        "0" => Some("left"),
        "1" => Some("right"),
        _ => None,
    };
    let chord = |of: &str| -> Option<String> {
        let n = index?.parse::<usize>().ok()?;
        Some(format!("chord {} of {of}", n.checked_add(1)?))
    };
    let named = |s: &str| Some(s.to_string());
    match (head, index) {
        ("handicap", Some(i)) => Some(format!("the {} fighter's handicap", side(i)?)),
        ("handicap", None) => named("the handicaps"),
        ("fighters", Some(i)) => Some(format!("the {} fighter", side(i)?)),
        ("fighters", None) => named("the fighters"),
        // Its complaints name the format themselves.
        ("format", None) => named(""),
        ("arena", None) => named("the arena"),
        ("game", None) => named("the game"),
        ("bar_fight", None) => named("the Bar Fight settings"),
        ("bar_fight.balls", None) => named("the team size"),
        ("bar_fight.cover", None) => named("the page's cover"),
        ("bar_fight.mix", None) => named("the cover's mix"),
        ("stage_dive", None) => named("the Stage Dive settings"),
        ("stage_dive.kind", None) => named("the kind of fight"),
        ("stage_dive.sides", None) => named("the sides"),
        ("stage_dive.stage" | "stage_dive.map" | "stage_dive.name", _) => named("the stage"),
        ("stage_dive.start", None) => named("the start"),
        ("stage_dive.squares", _) => named("the start squares"),
        ("stage_dive.pace" | "stage_dive.home", _) => named("the Stage Dive's balance"),
        ("dmg_scale", None) => named("the damage scale"),
        ("tempo_bpm", None) => named("the tempo"),
        ("seed", None) => named("the seed"),
        ("music.music_seed", None) => named("the music seed"),
        ("music.theme", None) => named("the theme"),
        ("music.key", None) => named("the key"),
        ("music.scale", None) => named("the scale"),
        ("music.arrangement", None) => named("the arrangement"),
        ("music.chord_loop", None) => named("the chord loop"),
        ("music.chord_loop", Some(_)) => chord("the chord loop"),
        ("music.chords_intro", None) => named("the opening chords"),
        ("music.chords_intro", Some(_)) => chord("the opening chords"),
        ("picture.shard_seed", None) => named("the picture's shard seed"),
        ("picture.fx_seed", None) => named("the picture's particle seed"),
        ("captions.shorts", _) => named("the Shorts text"),
        _ => {
            if let Some(n) = head.strip_prefix("line ")
                && index.is_none()
                && !n.is_empty()
                && n.bytes().all(|b| b.is_ascii_digit())
            {
                return Some(format!("line {n} of the fight file"));
            }
            let parts = [
                ("music.roles.", "part"),
                ("music.lines.", "line"),
                ("music.solos.", "solo"),
                ("music.title_hits.", "title hits"),
            ];
            for (table, what) in parts {
                if let Some(name) = head.strip_prefix(table).filter(|n| !n.is_empty()) {
                    return Some(format!("{}'s {what}", wording::display_name(name)));
                }
            }
            if let Some(rule) = head.strip_prefix("pair_rules.").filter(|r| !r.is_empty()) {
                return Some(format!("the pair rule {rule}"));
            }
            if head.starts_with("captions.") {
                return named("the captions");
            }
            if head.starts_with("picture.") {
                return named("the picture settings");
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::starting_draft;

    const EPISODE: &str = include_str!("../../../../fights/flute_vs_trombone.toml");

    fn texts(instagram: &str, tiktok: &str, shorts: &str) -> CaptionTexts {
        CaptionTexts {
            instagram: instagram.to_string(),
            tiktok: tiktok.to_string(),
            shorts: shorts.to_string(),
        }
    }

    #[test]
    fn a_draft_becomes_a_valid_fight_file() {
        let mut d = starting_draft();
        d.seed = Some(7);
        let ff = fight_file(&d).expect("a fight file");
        assert_eq!(bf_content::validate(&ff), Ok(()));
        assert_eq!(ff.tempo_bpm, 34.0 * 4.0 * 60.0 / 61.0);
        assert_eq!(ff.pair_rules.get("swat_cobras"), Some(&Value::Bool(true)));
        assert_eq!(ff.seed, Some(7));
        assert_eq!(ff.fighters, ["FLUTE", "TROMBONE"]);
        // the starting pair is a kit pair: it starts from the kit's frozen handicap (ruling M3-R6)
        assert_eq!(ff.handicap, [2.0, 0.4]);
        assert_eq!(ff.music.theme, "big_top");
        assert_eq!(ff.music.roles.get("TROMBONE").map(String::as_str), Some("bass"));
        assert_eq!(ff.music.roles.get("FLUTE").map(String::as_str), Some("melody"));
        assert_eq!(ff.app_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(title_of(&ff), "Flute vs Trombone, seed 7");
        d.seed = None;
        assert_eq!(title_of(&fight_file(&d).expect("no seed")), "Flute vs Trombone");
    }

    #[test]
    fn a_new_fight_is_a_rework_fight_and_an_opened_one_keeps_its_rules() {
        // started in the app: the newest edition of the rework's ground rules, each fighter in its newest form (the
        // Flute's and the Trombone's second)
        let d = starting_draft();
        let new = fight_file(&d).expect("a fight file");
        assert_eq!(new.pair_rules.get("rework"), Some(&Value::Int(2)));
        assert_eq!(
            new.pair_rules.get("forms"),
            Some(&Value::List(vec![Value::Int(2), Value::Int(2)]))
        );
        assert_eq!(new.pair_rules.get("swat_cobras"), Some(&Value::Bool(true)));
        assert_eq!(bf_content::validate(&new), Ok(()));
        // opened from a file made before the rework: fought as it always was
        let mut old = new.clone();
        old.pair_rules.remove("rework");
        old.pair_rules.remove("forms");
        let toml = old.to_toml();
        let opened = fight_file(&draft_of(&old, &toml)).expect("the old fight");
        assert!(!opened.pair_rules.contains_key("rework") && !opened.pair_rules.contains_key("forms"));
        assert_eq!(opened.pair_rules.get("swat_cobras"), Some(&Value::Bool(true)));
        // opened from a rework fight's file: its edition of the rules and its forms, whatever the newest are by then
        let mut made = new.clone();
        made.pair_rules.insert("rework".to_string(), Value::Int(1));
        made.pair_rules
            .insert("forms".to_string(), Value::List(vec![Value::Int(1), Value::Int(2)]));
        let toml = made.to_toml();
        let opened = fight_file(&draft_of(&made, &toml)).expect("the rework fight");
        assert_eq!(opened.pair_rules.get("rework"), Some(&Value::Int(1)));
        assert_eq!(
            opened.pair_rules.get("forms"),
            Some(&Value::List(vec![Value::Int(1), Value::Int(2)]))
        );
        // a new pairing chosen in a draft opened from an old file is a new fight
        let mut d = draft_of(&old, &old.to_toml());
        d.fighters = ["TRUMPET".to_string(), "CLARINET".to_string()];
        d.bass = None;
        let other = fight_file(&d).expect("a new pairing");
        assert_eq!(other.pair_rules.get("rework"), Some(&Value::Int(2)));
    }

    #[test]
    fn a_new_fight_is_in_the_main_event_and_an_opened_one_keeps_its_arena() {
        // started in the app: the Main Event, purple (AC2)
        let mut d = starting_draft();
        let new = fight_file(&d).expect("a fight file");
        assert_eq!(
            (new.picture.venue.as_str(), new.picture.venue_mood.as_str()),
            ("main_event", "purple")
        );
        assert_eq!(bf_content::validate(&new), Ok(()));
        // another arena and mood: written to the file, the fight's search key unchanged
        d.venue = "neon_grid".into();
        d.venue_mood = "red_hot".into();
        let neon = fight_file(&d).expect("in the neon grid");
        assert_eq!(neon.picture.venue, "neon_grid");
        assert_eq!(neon.picture.venue_mood, "red_hot");
        assert_eq!(neon.search_key(&[false, false]), new.search_key(&[false, false]));
        // opened from a file made before the arenas: the original arena, as it was posted
        let mut old = new.clone();
        old.picture.venue = "original".into();
        let toml = old.to_toml();
        assert!(!toml.contains("venue"));
        let d = draft_of(&old, &toml);
        assert_eq!(d.venue, "original");
        assert_eq!(fight_file(&d).expect("the old fight").picture.venue, "original");
        // and a swap keeps the arena
        let mut d = starting_draft();
        d.venue = "ice_rink".into();
        d.fighters.swap(0, 1);
        d.handicap.swap(0, 1);
        d.bass = d.bass.map(|i| 1 - i);
        assert_eq!(fight_file(&d).expect("swapped").picture.venue, "ice_rink");
    }

    #[test]
    fn swapping_sides_swaps_the_file() {
        let mut d = starting_draft();
        d.handicap = [2.0, 0.4];
        let a = fight_file(&d).expect("as drafted");
        d.fighters.swap(0, 1);
        d.handicap.swap(0, 1);
        d.bass = d.bass.map(|i| 1 - i);
        let b = fight_file(&d).expect("swapped");
        assert_eq!(a.fighters, ["FLUTE", "TROMBONE"]);
        assert_eq!(b.fighters, ["TROMBONE", "FLUTE"]);
        assert_eq!(a.handicap, [2.0, 0.4]);
        assert_eq!(b.handicap, [0.4, 2.0]);
        // the trombone keeps the bass from either corner
        assert_eq!(a.music.roles, b.music.roles);
        assert_ne!(a.search_key(&[false, false]), b.search_key(&[false, false]));
    }

    /// What an opened file writes for its left and right fighter goes with the fighter, not the corner, when the two
    /// change corners: the FLUTE keeps fighting in the form it was made in.
    #[test]
    fn an_opened_fights_sides_swap_with_their_fighters() {
        let forms = |a, b| Some(Value::List(vec![Value::Int(a), Value::Int(b)]));
        let mut made = fight_file(&starting_draft()).expect("a fight file");
        assert_eq!(made.fighters, ["FLUTE", "TROMBONE"]);
        made.pair_rules.insert("forms".to_string(), forms(2, 1).expect("forms"));
        // (a series episode: its designs are the file's, not the newest ones)
        made.series_tag = Some("BALLFIGHT #9".to_string());
        made.picture.designs = [0, 1];
        let mut d = draft_of(&made, &made.to_toml());
        let same = fight_file(&d).expect("as it was made");
        assert_eq!(same.pair_rules.get("forms"), forms(2, 1).as_ref());
        assert_eq!(same.picture.designs, [0, 1]);
        d.fighters.swap(0, 1);
        d.handicap.swap(0, 1);
        d.bass = d.bass.map(|i| 1 - i);
        let swapped = fight_file(&d).expect("swapped");
        assert_eq!(swapped.fighters, ["TROMBONE", "FLUTE"]);
        assert_eq!(swapped.pair_rules.get("forms"), forms(1, 2).as_ref());
        assert_eq!(swapped.picture.designs, [1, 0]);
        // and back again: the file as it was
        d.fighters.swap(0, 1);
        d.handicap.swap(0, 1);
        d.bass = d.bass.map(|i| 1 - i);
        assert_eq!(fight_file(&d).expect("swapped back"), same);
    }

    #[test]
    fn music_and_captions_keep_the_search_key() {
        let d = starting_draft();
        let key = |d: &Draft| fight_file(d).expect("a fight file").search_key(&[false, false]);
        let k = key(&d);
        let mut same = d.clone();
        same.captions.instagram = "Something else\n#tags".to_string();
        same.theme = "big_top".to_string();
        same.music_seed = 99;
        same.seed = Some(5);
        assert_eq!(key(&same), k);
        // the theme field itself does not count either, even when it names a theme this app lacks
        let mut theme = fight_file(&d).expect("a fight file");
        theme.music.theme = "polka".to_string();
        assert_eq!(theme.search_key(&[false, false]), k);
        let mut bars = d.clone();
        bars.bars = 30;
        assert_ne!(key(&bars), k);
        let mut handicap = d.clone();
        handicap.handicap[1] = 1.5;
        assert_ne!(key(&handicap), k);
    }

    #[test]
    fn a_file_round_trips_through_a_draft() {
        let ff = FightFile::parse(EPISODE).expect("the episode");
        let d = draft_of(&ff, EPISODE);
        assert_eq!(d.fighters, ["FLUTE", "TROMBONE"]);
        assert_eq!(d.bars, ff.grid().n_bars as u32);
        assert_eq!(
            (d.handicap, d.seed, d.chord_loop, d.bass),
            ([2.0, 0.4], Some(392), 0, Some(1))
        );
        assert!(d.captions_edited);
        assert_eq!(d.base.as_deref(), Some(EPISODE));
        let back = fight_file(&d).expect("the episode again");
        let mut want = ff.clone();
        want.tempo_bpm = d.tempo_bpm();
        want.app_version = back.app_version.clone();
        assert_eq!(back, want);
        // what the draft does not hold came from the base
        assert_eq!(back.music.lines, ff.music.lines);
        assert_eq!(back.music.solos, ff.music.solos);
        assert_eq!(back.music.title_hits, ff.music.title_hits);
        assert_eq!(back.series_tag.as_deref(), Some("BALLFIGHT #15"));
        assert_eq!(title_of(&back), "Flute vs Trombone, seed 392");
    }

    /// The app neither shows nor edits a solo: a file's solos come back as they were, a chord (ACOUSTIC's strum)
    /// too, and a chord where the kit's part cannot play one is refused in plain words.
    #[test]
    fn a_chord_in_a_solo_is_kept_and_a_wrong_one_named() {
        let text = EPISODE.replace("TROMBONE", "ACOUSTIC").replacen(
            "[0.0, 40, 0.5]",
            "[0.0, [40, 47, 52, 55, 59, 64], 0.5]",
            1,
        );
        let ff = FightFile::parse(&text).expect("a chord in the ACOUSTIC's solo");
        let back = fight_file(&draft_of(&ff, &text)).expect("the fight file again");
        assert_eq!(back.music.solos, ff.music.solos);
        assert!(
            back.to_toml()
                .contains("ACOUSTIC = [\n    [0.0, [40, 47, 52, 55, 59, 64], 0.5],")
        );
        let wrong = EPISODE.replacen("[0.0, 83, 0.5]", "[0.0, [83, 88], 0.5]", 1);
        assert_eq!(
            plain(&FightFile::parse(&wrong).unwrap_err()),
            "Flute's solo: a chord, but FLUTE's solo plays one note at a time (the kit's FLUTE part stops on a chord; \
             only ACOUSTIC can strum one)."
        );
    }

    /// Under Composed the take plays the owner's melody style, else the one Auto picks for the theme and music seed,
    /// and the fight file says which; Classic writes none, and a file opened without one keeps playing Signature.
    #[test]
    fn the_melody_style_reaches_the_fight_file() {
        let mut d = starting_draft();
        d.arrangement = Some(bf_content::themes::COMPOSED.to_string());
        d.melody_style = Some("runs".to_string());
        assert_eq!(melody_style(&d), Style::Runs);
        assert_eq!(
            fight_file(&d).expect("composed").music.melody_style.as_deref(),
            Some("runs")
        );
        // Auto: the theme's and music seed's pick (left unwritten only when it is Signature, which a file without
        // one plays), and another music seed can pick another
        d.melody_style = None;
        let auto = bf_content::composer::pick_style(&d.theme, d.music_seed);
        assert_eq!(melody_style(&d), auto);
        let written = fight_file(&d).expect("auto").music.melody_style;
        assert_eq!(bf_content::composed_parts::style_of(written.as_deref()), auto);
        assert!((2..200).any(|seed| bf_content::composer::pick_style(&d.theme, seed) != auto));
        // a word the composer does not know is Auto
        d.melody_style = Some("polka".to_string());
        assert_eq!(melody_style(&d), auto);
        // a file opened without a style shows Signature and is written back as it was
        d.melody_style = Some("signature".to_string());
        let first = fight_file(&d).expect("signature");
        assert_eq!(
            first.music.melody_style, None,
            "Signature is what a file without one plays"
        );
        let text = first.to_toml();
        let opened = draft_of(&FightFile::parse(&text).expect("read back"), &text);
        assert_eq!(opened.melody_style.as_deref(), Some("signature"));
        assert_eq!(fight_file(&opened).expect("written again").to_toml(), text);
        // Classic plays no style and writes none
        d.arrangement = Some("classic".to_string());
        d.melody_style = Some("runs".to_string());
        assert_eq!(fight_file(&d).expect("classic").music.melody_style, None);
    }

    /// Under Composed the Band slider's level is written to the fight file and read back from it; the usual mix
    /// writes nothing, and Classic leaves the file's own.
    #[test]
    fn the_band_level_reaches_the_fight_file() {
        let mut d = starting_draft();
        d.arrangement = Some(bf_content::themes::COMPOSED.to_string());
        assert_eq!(fight_file(&d).expect("usual").music.band_level, None);
        d.band_level = Some(2.5);
        let ff = fight_file(&d).expect("louder band");
        assert_eq!(ff.music.band_level, Some(2.5));
        let text = ff.to_toml();
        assert!(text.contains("band_level = 2.5"), "{text}");
        let opened = draft_of(&FightFile::parse(&text).expect("read back"), &text);
        assert_eq!(opened.band_level, Some(2.5));
        assert_eq!(fight_file(&opened).expect("written again").to_toml(), text);
        d.band_level = Some(-1.5);
        assert_eq!(fight_file(&d).expect("quieter band").music.band_level, Some(-1.5));
        d.band_level = Some(0.0);
        assert_eq!(fight_file(&d).expect("zero").music.band_level, None);
        d.arrangement = Some("classic".to_string());
        d.band_level = Some(3.0);
        assert_eq!(fight_file(&d).expect("classic").music.band_level, None);
    }

    #[test]
    fn a_file_the_app_wrote_round_trips() {
        let mut d = starting_draft();
        d.fighters.swap(0, 1);
        d.bass = d.bass.map(|i| 1 - i);
        d.handicap = [0.4, 2.0];
        d.seed = Some(7);
        d.captions = caption_texts(&bf_content::draft_captions("TROMBONE", "FLUTE"));
        d.captions.instagram = d
            .captions
            .instagram
            .replacen("Trombone vs Flute", "The back row wins", 1);
        d.captions_edited = true;
        let first = fight_file(&d).expect("written").to_toml();
        let reread = FightFile::parse(&first).expect("read back");
        assert_eq!(
            reread.captions.caption.split(' ').take(4).collect::<Vec<_>>(),
            ["The", "back", "row", "wins"]
        );
        let second = fight_file(&draft_of(&reread, &first)).expect("written again").to_toml();
        assert_eq!(second, first);
    }

    #[test]
    fn captions_map_both_ways() {
        let c = Captions {
            caption: "Flute vs Trombone".to_string(),
            instagram: "#ig #tags".to_string(),
            tiktok: "#tt".to_string(),
            shorts: vec!["Title".to_string(), "Words".to_string(), "#tags".to_string()],
        };
        let t = caption_texts(&c);
        assert_eq!(
            t,
            texts(
                "Flute vs Trombone\n#ig #tags",
                "Flute vs Trombone\n#tt",
                "Title\nWords\n#tags"
            )
        );
        assert_eq!(captions(&t), c);
        // an empty Shorts text is no texts; a short one is padded to three; more lines stay in the tags
        let none = captions(&texts("", "", ""));
        assert_eq!(
            (none.caption.as_str(), none.instagram.as_str(), none.tiktok.as_str()),
            ("", "", "")
        );
        assert!(none.shorts.is_empty());
        assert_eq!(
            captions(&texts("Only a caption", "No tags", "Title")).shorts,
            ["Title", "", ""]
        );
        assert_eq!(
            captions(&texts("Only a caption", "No tags", "Title")).caption,
            "Only a caption"
        );
        assert_eq!(captions(&texts("Only a caption", "No tags", "Title")).tiktok, "");
        let long = captions(&texts("a\nb\nc", "x\ny\nz", "1\n2\n3\n4"));
        assert_eq!(
            (long.caption.as_str(), long.instagram.as_str(), long.tiktok.as_str()),
            ("a", "b\nc", "y\nz")
        );
        assert_eq!(long.shorts, ["1", "2", "3\n4"]);
        assert_eq!(caption_texts(&long).shorts, "1\n2\n3\n4");
        // every edited text is a fight file that validates
        let mut d = starting_draft();
        d.captions = texts("One line", "", "Two\nlines");
        assert!(fight_file(&d).is_ok());
    }

    #[test]
    fn windows_line_breaks_leave_no_carriage_return() {
        let c = captions(&texts(
            "Flute vs Trombone\r\n#ig\r\n#more",
            "Flute vs Trombone\r\n#tt",
            "Title\r\nWords\r\n#tags\r\n#more",
        ));
        assert_eq!(
            (c.caption.as_str(), c.instagram.as_str(), c.tiktok.as_str()),
            ("Flute vs Trombone", "#ig\n#more", "#tt")
        );
        assert_eq!(c.shorts, ["Title", "Words", "#tags\n#more"]);
        let all = [&c.caption, &c.instagram, &c.tiktok].into_iter().chain(&c.shorts);
        for text in all {
            assert!(!text.contains('\r'), "{text:?}");
        }
    }

    #[test]
    fn field_paths_are_put_in_words() {
        let cases = [
            (
                "This fight cannot be used: handicap[1]: must be a finite number, found inf",
                "This fight cannot be used: The right fighter's handicap must be a finite number, found inf.",
            ),
            (
                "This fight cannot be opened: fighters[1]: \"FLUTE\" is already fighters[0]",
                "This fight cannot be opened: Flute is already the left fighter, so it cannot also be the right one.",
            ),
            (
                "fighters[0]: \"BASS DRUM\" is not in the roster",
                "Bass drum is not in the roster, so it cannot be the left fighter.",
            ),
            (
                "tempo_bpm: must be from 60 to 200, found 20.0",
                "The tempo must be from 60 to 200, found 20.0.",
            ),
            (
                "This fight cannot be used: captions.shorts: 3 texts needed (title, description, tags), found 1",
                "This fight cannot be used: The Shorts text: 3 texts needed (title, description, tags), found 1.",
            ),
            (
                "this video's fight file cannot be used: music.chord_loop[2]: big_top has no voicing for \"X\"",
                "This video's fight file cannot be used: Chord 3 of the chord loop: big_top has no voicing for \"X\".",
            ),
            (
                "music.title_hits.TROMBONE[0]: 300 is not a MIDI note (0 to 127)",
                "Trombone's title hits: 300 is not a MIDI note (0 to 127).",
            ),
            (
                "This fight cannot be opened: format: this app reads fight files up to format 2 (this file is format 3)",
                "This fight cannot be opened: This app reads fight files up to format 2 (this file is format 3).",
            ),
            (
                "line 3: expected a table",
                "Line 3 of the fight file: expected a table.",
            ),
            (
                "This fight cannot be used: bar_fight.balls: must be from 1 to 4 balls a side, found 7",
                "This fight cannot be used: The team size must be from 1 to 4 balls a side, found 7.",
            ),
            (
                "bar_fight.cover: must be from 0 to 1, found 1.5",
                "The page's cover must be from 0 to 1, found 1.5.",
            ),
            (
                "bar_fight.mix: must be from 0 to 1, found -0.5",
                "The cover's mix must be from 0 to 1, found -0.5.",
            ),
            (
                "bar_fight: needs game = \"bar_fight\" beside it (only a Bar Fight has these settings)",
                "The Bar Fight settings: needs game = \"bar_fight\" beside it (only a Bar Fight has these settings).",
            ),
            (
                "game: must be one of boxing, bar_fight, found \"golf\"",
                "The game must be one of boxing, bar_fight, found \"golf\".",
            ),
        ];
        for (engine, screen) in cases {
            assert_eq!(plain(&engine), screen);
        }
        // Text with no field path is only made a sentence; a word that merely looks like one is left alone.
        assert_eq!(plain(&"the seed: 12 is fine"), "The seed: 12 is fine.");
        assert_eq!(plain(&"handicap[7]: must be above 0"), "Handicap[7]: must be above 0.");
        // No sentence a person can reach still holds a path.
        let mut d = starting_draft();
        d.handicap = [f64::NAN, 1.0];
        let text = fight_file(&d).unwrap_err();
        assert!(!text.contains("handicap[") && !text.contains("]: "), "{text}");
    }

    /// A draft of `fighters` as the interface starts it (`Roster::start_of`): the starter's theme, chord loop,
    /// handicap and the fighter on bass.
    fn started(fighters: [&str; 2]) -> Draft {
        let r = crate::engine::content::roster();
        let fighters = fighters.map(str::to_string);
        let start = r.start_of(&fighters).expect("a start");
        Draft {
            theme: start.theme.clone(),
            chord_loop: start.chord_loop,
            handicap: start.handicap,
            bass: start.roles.iter().position(|p| p == BASS_ROLE),
            fighters,
            seed: None,
            base: None,
            show: None,
            ..starting_draft()
        }
    }

    /// The fight file of a draft opened from `pair`'s kit fight file.
    fn kit_draft(pair: &str) -> (FightFile, Draft) {
        let (_, ff) = bf_content::kit_pair_fights()
            .into_iter()
            .find(|(p, _)| *p == pair)
            .expect(pair);
        let toml = ff.to_toml();
        (ff.clone(), draft_of(ff, &toml))
    }

    /// Every kit pair, in both orders, started as the interface starts it, plays the kit's own music: the same
    /// theme, key, scale, chords, lines, parts, options and mix as the engine's starter, with its handicap and
    /// damage scale (ruling M3-R6). The parts are the file's own, not "bass and melody".
    #[test]
    fn a_kit_pair_plays_its_kit_music() {
        for (pair, ff) in bf_content::kit_pair_fights() {
            for order in [[0, 1], [1, 0]] {
                let fighters = order.map(|i| ff.fighters[i].as_str());
                let d = started(fighters);
                let built = fight_file(&d).unwrap_or_else(|e| panic!("{pair} {fighters:?}: {e}"));
                let starter = bf_content::starter(fighters[0], fighters[1]).expect("a starter");
                let mut want = starter.music.clone();
                want.music_seed = built.music.music_seed;
                assert_eq!(built.music, want, "{pair} {fighters:?}");
                assert_eq!(built.handicap, starter.handicap, "{pair} {fighters:?}");
                assert_eq!(built.dmg_scale.to_bits(), starter.dmg_scale.to_bits(), "{pair}");
            }
        }
        // the parts as written: CELLO's melody and CONTRABASS's bass, TROMBONE's riff over TUBA's bass
        let parts = |a: &str, b: &str| {
            let ff = fight_file(&started([a, b])).expect("a fight file");
            [a, b].map(|n| ff.music.roles[n].clone())
        };
        assert_eq!(parts("CELLO", "CONTRABASS"), ["melody", "bass"]);
        assert_eq!(parts("TUBA", "TROMBONE"), ["bass", "riff"]);
        assert_eq!(parts("BASS DRUM", "TUBA"), ["drums", "bass"]);
    }

    /// In another theme the music is that theme's: its loop with the key, scale, opening chords and tail of the
    /// kit config it ships that loop in; the old theme's lines, options and mix are gone. Back in its own theme,
    /// the fight file's own music returns. Each of these is a fight file the engine accepts.
    #[test]
    fn a_theme_change_brings_its_own_key_and_chords() {
        let (kit, mut d) = kit_draft("bassdrum_vs_tuba");
        let own = fight_file(&d).expect("the kit's own");
        assert_eq!(own.music.theme_options, kit.music.theme_options);
        d.theme = "big_top".to_string();
        d.chord_loop = 0;
        let big = fight_file(&d).expect("in the big top");
        let card = bf_content::theme_card("big_top").expect("the big top");
        let preset = &card.presets[0];
        assert_eq!(big.music.theme, "big_top");
        assert_eq!(
            (big.music.key.as_str(), big.music.scale.as_str()),
            (preset.key, preset.scale)
        );
        assert_eq!(big.music.chords_intro, preset.intro);
        assert_eq!(big.music.chord_loop, preset.chord_loop);
        assert_eq!(big.music.chords_tail, preset.tail);
        assert!(big.music.theme_options.is_empty() && big.music.mix.is_empty() && big.music.lines.is_empty());
        // the parts stay the file's own; its solos and title hits (notes in the old key) go, so the kit plays its
        // sketch solo and title hits, as a starter of a pair with no kit config does
        assert_eq!(big.music.roles, kit.music.roles);
        assert!(
            !kit.music.solos.is_empty() && !kit.music.title_hits.is_empty(),
            "the kit's own has both"
        );
        assert!(big.music.solos.is_empty() && big.music.title_hits.is_empty());
        let crossover = bf_content::starter("CELLO", "FLUTE").expect("a crossover");
        assert!(crossover.music.solos.is_empty() && crossover.music.title_hits.is_empty());
        d.theme = kit.music.theme.clone();
        let back = fight_file(&d).expect("back home");
        assert_eq!(back.music, own.music);
        // the brass trailer's two loops each bring their own kit config's music
        let (_, mut d) = kit_draft("trombone_vs_horn");
        for (i, preset) in bf_content::theme_card("brass_trailer")
            .unwrap()
            .presets
            .iter()
            .enumerate()
        {
            let place = bf_content::theme_card("brass_trailer")
                .unwrap()
                .chord_loops
                .iter()
                .position(|l| *l == preset.chord_loop)
                .expect("a preset's loop is on the card");
            d.chord_loop = place;
            let ff = fight_file(&d).unwrap_or_else(|e| panic!("preset {i}: {e}"));
            assert_eq!(ff.music.chord_loop, preset.chord_loop, "preset {i}");
            assert_eq!(ff.music.key, preset.key, "preset {i}");
        }
    }

    /// Note 1 of the Task 60 review: the key and scale the Music screen shows (`ViewModel::key_scale`, from the
    /// description and the roster) are the fight file's, for every kit pair in both orders, in every theme it can
    /// play and every loop of it, and on the file's own loop.
    #[test]
    fn the_key_shown_is_the_fights() {
        let roster = crate::engine::content::roster();
        let (mut state, _) = crate::state::AppState::new(
            crate::model::Settings {
                output_folder: std::path::PathBuf::from("Videos"),
                workers: 4,
                encode: crate::model::EncodeChoice::Best,
                search_stop: crate::model::SearchStop::Fits1000,
                frame_rate: crate::model::FrameRate::Fps30,
                rematch_text: true,
                intro: Default::default(),
                number_size: 100,
                bar: Default::default(),
            },
            crate::model::queue::Queue::new(),
            Vec::new(),
            8,
        );
        state.apply(crate::seam::Event::Roster(roster));
        let mut vm = state.vm;
        let mut checked = 0;
        for (pair, _) in bf_content::kit_pair_fights() {
            let (_, d) = kit_draft(pair);
            vm.pair_music = Some(crate::engine::content::pair_music(
                &base_of(&d).ok().expect("a base"),
                &d.fighters,
            ));
            for theme in bf_content::themes_for(&d.fighters[0], &d.fighters[1]) {
                let loops = bf_content::theme_card(theme).unwrap().chord_loops.len();
                for chord_loop in 0..=loops {
                    vm.draft = Draft {
                        theme: theme.to_string(),
                        chord_loop,
                        ..d.clone()
                    };
                    let ff = fight_file(&vm.draft).unwrap_or_else(|e| panic!("{pair} {theme} {chord_loop}: {e}"));
                    let shown = vm.key_scale().expect("a key");
                    assert_eq!(
                        shown,
                        (ff.music.key.clone(), ff.music.scale.clone()),
                        "{pair} {theme} {chord_loop}"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 300, "{checked}");
    }

    /// Every chord loop on every offered theme's card is shipped in a kit config, so a loop always brings a key
    /// the kit played it in.
    #[test]
    fn every_loop_on_a_card_has_its_kit_config() {
        for name in bf_content::theme_names() {
            let card = bf_content::theme_card(name).expect("a card");
            for chords in card.chord_loops {
                assert!(
                    card.presets.iter().any(|p| p.chord_loop == *chords),
                    "{name}: {chords:?}"
                );
            }
        }
    }

    /// Every kit pair (both orders) and the six crossovers of Task 59, in every theme they can play and every
    /// loop of it, and with the bass moved where both can play it: a fight file the engine accepts.
    #[test]
    fn every_pair_in_every_theme_it_can_play_is_a_fight() {
        let mut pairs: Vec<[String; 2]> = Vec::new();
        for (_, ff) in bf_content::kit_pair_fights() {
            pairs.push([ff.fighters[0].clone(), ff.fighters[1].clone()]);
            pairs.push([ff.fighters[1].clone(), ff.fighters[0].clone()]);
        }
        for (a, b) in [
            ("PIANO", "TUBA"),
            ("CELLO", "FLUTE"),
            ("BASS DRUM", "HORN"),
            ("ALTO SAX", "ORGAN"),
            ("EUPHONIUM", "CLARINET"),
            ("ELECTRIC", "BASSOON"),
            ("CONTRABASS", "TUBA"),
        ] {
            pairs.push([a.to_string(), b.to_string()]);
        }
        let mut checked = 0;
        for fighters in &pairs {
            let base = started([fighters[0].as_str(), fighters[1].as_str()]);
            for theme in bf_content::themes_for(&fighters[0], &fighters[1]) {
                let loops = bf_content::theme_card(theme).unwrap().chord_loops.len();
                for chord_loop in 0..loops {
                    for bass in [Some(0), Some(1)] {
                        let d = Draft {
                            theme: theme.to_string(),
                            chord_loop,
                            bass,
                            ..base.clone()
                        };
                        fight_file(&d).unwrap_or_else(|e| panic!("{fighters:?} {theme} {chord_loop} {bass:?}: {e}"));
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 1_000, "{checked}");
    }

    /// Who plays bass swaps the two parts when both cards can play bass and one of them is the bass; in any other
    /// pair the parts stay as the file writes them.
    #[test]
    fn the_bass_moves_only_between_two_who_can_play_it() {
        let mut d = started(["TROMBONE", "TUBA"]);
        assert_eq!(d.bass, Some(1));
        let ff = fight_file(&d).expect("as written");
        assert_eq!(
            (ff.music.roles["TROMBONE"].as_str(), ff.music.roles["TUBA"].as_str()),
            ("riff", "bass")
        );
        d.bass = Some(0);
        let ff = fight_file(&d).expect("swapped");
        assert_eq!(
            (ff.music.roles["TROMBONE"].as_str(), ff.music.roles["TUBA"].as_str()),
            ("bass", "riff")
        );
        // CELLO cannot play bass: asking it to changes nothing
        let mut d = started(["CELLO", "CONTRABASS"]);
        d.bass = Some(0);
        let ff = fight_file(&d).expect("as written");
        assert_eq!(
            (ff.music.roles["CELLO"].as_str(), ff.music.roles["CONTRABASS"].as_str()),
            ("melody", "bass")
        );
    }

    /// A fight file whose chord loop is none of its theme's keeps it: the draft holds it one past the theme's last
    /// loop, and the file comes back the same.
    #[test]
    fn a_loop_of_the_files_own_is_kept() {
        let text = EPISODE.replace(
            "chord_loop = [\"Em\", \"Am\", \"B7\", \"Em\", \"C\", \"Am\", \"B7\", \"B7\"]",
            "chord_loop = [\"Em\", \"C\", \"Am\", \"B7\"]",
        );
        assert_ne!(text, EPISODE, "the loop was replaced");
        let ff = FightFile::parse(&text).expect("a fight file");
        let d = draft_of(&ff, &text);
        assert_eq!(d.chord_loop, 1, "one past the big top's one loop");
        let back = fight_file(&d).expect("kept");
        assert_eq!(back.music.chord_loop, ["Em", "C", "Am", "B7"]);
        assert_eq!(back.music.key, ff.music.key);
        // choosing the theme's own loop brings the theme's music
        let mut theirs = d.clone();
        theirs.chord_loop = 0;
        assert_eq!(
            fight_file(&theirs).expect("the theme's loop").music.chord_loop,
            ["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"]
        );
    }

    /// Review Focus 7: for a PIANO pair (its notes are its weapon) a change of key (with the theme), loop or of
    /// PIANO's own line is a new fight, so a new search; for any other pair, and for the other fighter's line, it
    /// is not.
    #[test]
    fn only_a_piano_pairs_music_changes_its_fight() {
        let key = |d: &Draft| {
            let ff = fight_file(d).expect("a fight file");
            let feeds: Vec<bool> = ff.fighters.iter().map(|n| bf_content::music_feeds_fight(n)).collect();
            ff.search_key(&feeds)
        };
        for (pair, feeds) in [
            ("piano_vs_organ", true),
            ("flute_vs_trombone", false),
            ("trombone_vs_horn", false),
        ] {
            let (kit, d) = kit_draft(pair);
            let k = key(&d);
            let mut theme = d.clone();
            theme.theme = if kit.music.theme == "big_top" {
                "dark_tango"
            } else {
                "big_top"
            }
            .to_string();
            theme.chord_loop = 0;
            assert_eq!(key(&theme) != k, feeds, "{pair}: another theme's key and loop");
            if pair == "trombone_vs_horn" {
                let mut other = d.clone();
                other.chord_loop = 1 - d.chord_loop;
                assert_eq!(key(&other), k, "{pair}: another loop of the brass trailer");
            }
        }
        // PIANO's own line feeds its fight; a line written for the ORGAN (an octave under PIANO's) does not
        let (kit, d) = kit_draft("piano_vs_organ");
        let k = key(&d);
        let mut piano = kit.clone();
        let line = piano.music.lines.get_mut("PIANO").expect("PIANO has a line");
        let first = line.iter_mut().find_map(Option::as_mut).expect("a note");
        *first += 12;
        let mut organ = kit.clone();
        let under: Vec<Option<i32>> = kit.music.lines["PIANO"].iter().map(|n| n.map(|n| n - 12)).collect();
        organ.music.lines.insert("ORGAN".to_string(), under);
        for (name, ff, changes) in [("PIANO", piano, true), ("ORGAN", organ, false)] {
            let text = ff.to_toml();
            let changed = draft_of(&FightFile::parse(&text).expect("still a fight file"), &text);
            assert_eq!(key(&changed) != k, changes, "{name}'s line");
        }
    }

    #[test]
    fn errors_are_sentences() {
        assert_eq!(plain(&"fighters: two needed"), "The fighters: two needed.");
        assert_eq!(plain(&"Already one."), "Already one.");
        assert_eq!(plain(&"  "), "Something went wrong in the engine.");
        let mut d = starting_draft();
        d.handicap[0] = 0.0;
        assert_eq!(
            fight_file(&d).unwrap_err(),
            "This fight cannot be used: The left fighter's handicap must be above 0, found 0.0."
        );
        d.handicap[0] = 1.0;
        d.base = Some("not a fight file".to_string());
        let text = fight_file(&d).unwrap_err();
        assert!(
            text.starts_with("This fight cannot be used: ") && text.ends_with('.'),
            "{text}"
        );
        d.base = None;
        // a theme the pair cannot play (ruling M3-R2: the heist has no boom for the TROMBONE's slam)
        d.theme = "heist".to_string();
        assert_eq!(
            fight_file(&d).unwrap_err(),
            "This fight cannot be used: The theme: Heist has no boom (a big drum hit), which the TROMBONE's part plays; pick another theme."
        );
        d.theme = "big_top".to_string();
        // every pair of two kit fighters has music now (Task 59); a fighter against itself has none
        d.fighters[1] = "FLUTE".to_string();
        assert_eq!(
            fight_file(&d).unwrap_err(),
            "No music is written for Flute vs Flute yet."
        );
    }

    fn asked() -> Request {
        Request {
            by: "@bandkid_22, tbone.tina".to_string(),
            comment: "flute vs trombone!!".to_string(),
            pick: Some(1),
            count: Some(7),
            fight: None,
        }
    }

    #[test]
    fn a_new_fight_has_the_opening_and_an_opened_one_keeps_its_own() {
        use bf_core::fightfile::Opening;
        let mut d = starting_draft();
        d.request = Request {
            comment: " flute vs trombone!! ".to_string(),
            ..asked()
        };
        let new = fight_file(&d).expect("a fight file");
        let o = new.picture.opening.clone().expect("the opening");
        assert!(o.together && o.question);
        assert_eq!(o.requested_by, ["@bandkid_22", "tbone.tina"]);
        assert_eq!(o.comment, "flute vs trombone!!");
        assert_eq!(o.pick.as_deref(), Some("TROMBONE"));
        assert_eq!(o.count, 7);
        // the teams and the records are worked out when a card is drawn or a video starts
        assert_eq!((o.teams, o.records), (None, None));
        // back to a draft and to a file again: the same opening
        let toml = new.to_toml();
        let back = draft_of(&FightFile::parse(&toml).expect("its own file"), &toml);
        assert_eq!(back.request, asked());
        assert_eq!(fight_file(&back).expect("again").picture.opening, new.picture.opening);
        // nobody asked: the opening with no request
        d.request = Request::default();
        let plain = fight_file(&d).expect("no request");
        let bare = Opening {
            together: true,
            question: true,
            ..Opening::default()
        };
        assert_eq!(plain.picture.opening, Some(bare));
        // a fight made before the opening, opened from its file: no opening, so it replays as it was
        let mut old = plain.clone();
        old.picture.opening = None;
        let toml = old.to_toml();
        let mut opened = draft_of(&old, &toml);
        assert_eq!(opened.request, Request::default());
        assert_eq!(fight_file(&opened).expect("the old fight").picture.opening, None);
        // unless a requester is typed for it: crediting them needs the opening
        opened.request.by = "@late".to_string();
        let credited = fight_file(&opened).expect("the old fight, credited");
        assert_eq!(
            credited.picture.opening.map(|o| o.requested_by),
            Some(vec!["@late".to_string()])
        );
        // a series episode never gets one
        let episode = FightFile::parse(EPISODE).expect("the episode");
        let mut d = draft_of(&episode, EPISODE);
        d.request.by = "@late".to_string();
        assert_eq!(fight_file(&d).expect("the episode's fight").picture.opening, None);
    }

    #[test]
    fn the_intro_plan_is_laid_over_a_fight_with_an_opening_only() {
        let mut ff = fight_file(&starting_draft()).expect("a fight file");
        let plan = IntroPlan {
            together: false,
            question: true,
            records: Some(vec![[4, 4], [7, 2]]),
        };
        apply_intro(&mut ff, &plan);
        let o = ff.picture.opening.clone().expect("the opening");
        assert!(!o.together && o.question);
        assert_eq!(o.teams, Some(["WOODWINDS".to_string(), "BRASS".to_string()]));
        assert_eq!(o.records, Some(vec![[4, 4], [7, 2]]));
        assert_eq!(bf_content::validate(&ff), Ok(()));
        let read = FightFile::parse(&ff.to_toml()).expect("its own file");
        assert_eq!(read.picture.opening, ff.picture.opening);
        // the switch off: no records on the card
        apply_intro(&mut ff, &IntroPlan { records: None, ..plan });
        assert_eq!(ff.picture.opening.as_ref().and_then(|o| o.records.clone()), None);
        // a fight without an opening is left exactly as it is
        let mut old = ff.clone();
        old.picture.opening = None;
        let before = old.to_toml();
        apply_intro(&mut old, &plan);
        assert_eq!(old.to_toml(), before);
    }

    /// The records of an opened file are of whoever was in it: a Stage Dive's, or a match of more than two played as another
    /// game, are left out until they are worked out again.
    #[test]
    fn an_opened_stage_dives_records_are_not_kept() {
        let mut ff = FightFile::parse(include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml")).unwrap();
        ff.picture.opening = Some(bf_core::fightfile::Opening {
            records: Some(vec![[3, 1]; ff.dive.heads()]),
            ..Default::default()
        });
        assert!(ff.dive.heads() > 2);
        let mut d = draft_of(&ff, &ff.to_toml());
        for game in [Game::StageDive, Game::Boxing] {
            d.game = game;
            let made = fight_file(&d).unwrap_or_else(|e| panic!("{game:?}: {e}"));
            assert_eq!(made.picture.opening.expect("the opening").records, None, "{game:?}");
        }
    }

    /// A take's or a render's card: the plan over the opening, then REMATCH when asked and when the file has no
    /// middle word of its own; nothing asked, nothing changed.
    #[test]
    fn the_card_is_dressed_as_the_preview_card_is() {
        let plain = fight_file(&starting_draft()).expect("a fight file");
        let plan = IntroPlan {
            records: Some(vec![[1, 0], [0, 1]]),
            ..IntroPlan::default()
        };
        let mut ff = plain.clone();
        assert!(dress_card(&mut ff, Some(&plan), true));
        assert_eq!(
            ff.picture.opening.as_ref().and_then(|o| o.records.clone()),
            plan.records
        );
        assert_eq!(ff.picture.middle.as_ref().map(|(w, _)| w.as_str()), Some("REMATCH"));
        let mut same = plain.clone();
        assert!(!dress_card(&mut same, None, false));
        assert_eq!(same.to_toml(), plain.to_toml());
        let mut own = plain.clone();
        own.picture.middle = Some(("AGAIN".to_string(), bf_core::fightfile::Middle::Divider));
        dress_card(&mut own, None, true);
        assert_eq!(own.picture.middle.as_ref().map(|(w, _)| w.as_str()), Some("AGAIN"));
    }

    /// `tests/compat`: the files earlier versions of the app saved, frozen (`tests/compat.rs`).
    fn compat() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/compat")
    }

    /// The render queue `version` saved (`tests/compat/<version>/queue.json`), read from a copy as the app reads its
    /// own.
    fn saved_queue(version: &str) -> crate::model::queue::Queue {
        let temp = crate::store::TempRoot::new(&format!("saved queue {version}"));
        let path = temp.0.join("queue.json");
        std::fs::copy(compat().join(version).join("queue.json"), &path).expect("a copy of the queue");
        crate::store::queue_file::load_queue(&path).0
    }

    /// Asserts that `ff` is a boxing fight and that its text is one as every fight before Bar Fight was written: no
    /// `game` key and no `[bar_fight]` table.
    #[track_caller]
    fn assert_boxing(ff: &FightFile) {
        assert_eq!((ff.game, ff.bar), (Game::Boxing, BarSettings::DEFAULT));
        assert_eq!(ff.dive, DiveSettings::default());
        let text = ff.to_toml();
        let table: toml::Table = text.parse().expect("TOML");
        assert!(
            !table.contains_key("game") && !table.contains_key("bar_fight") && !table.contains_key("stage_dive"),
            "{text}"
        );
    }

    /// A Bar Fight draft becomes a Bar Fight file with its balls a side, cover and mix, and the file opens as the
    /// same draft. The draft keeps its settings in its own TOML (the autopilot book's) and while it is a boxing draft,
    /// whose file carries the defaults (ruling R10), so flipping back to Bar Fight brings them back. Settings no Bar
    /// Fight has are refused in words.
    #[test]
    fn draft_round_trip_bar_fight() {
        let bar = BarSettings {
            balls: 2,
            cover: 0.25,
            mix: 0.75,
        };
        let mut d = starting_draft();
        d.seed = Some(7);
        d.game = Game::BarFight;
        d.bar = bar;
        // (a count that Bar Fight plays as it is: 34 bars it plays at 35)
        d.bars = 35;
        let ff = fight_file(&d).expect("a Bar Fight file");
        assert_eq!((ff.game, ff.bar), (Game::BarFight, bar));
        let text = ff.to_toml();
        let table: toml::Table = text.parse().expect("TOML");
        assert_eq!(table.get("game").and_then(toml::Value::as_str), Some("bar_fight"));
        assert!(table.contains_key("bar_fight"), "{text}");
        let opened = draft_of(&FightFile::parse(&text).expect("read back"), &text);
        assert_eq!((opened.game, opened.bar, opened.bars), (Game::BarFight, bar, d.bars));
        assert_eq!(fight_file(&opened).expect("written again").to_toml(), text);
        let saved = toml::to_string(&d).expect("a saved draft");
        assert_eq!(toml::from_str::<Draft>(&saved).expect("read back"), d);

        let boxing = Draft {
            game: Game::Boxing,
            ..d.clone()
        };
        assert_boxing(&fight_file(&boxing).expect("a boxing file"));
        let saved = toml::to_string(&boxing).expect("a saved boxing draft");
        let reread = toml::from_str::<Draft>(&saved).expect("read back");
        assert_eq!((reread.game, reread.bar), (Game::Boxing, bar));
        let back = Draft {
            game: Game::BarFight,
            ..reread
        };
        assert_eq!(fight_file(&back).expect("Bar Fight again").bar, bar);

        let wrong = Draft {
            bar: BarSettings { balls: 7, ..bar },
            ..d.clone()
        };
        assert_eq!(
            fight_file(&wrong).unwrap_err(),
            "This fight cannot be used: The team size must be from 1 to 4 balls a side, found 7."
        );
        let wrong = Draft {
            bar: BarSettings { cover: 1.5, ..bar },
            ..d
        };
        assert_eq!(
            fight_file(&wrong).unwrap_err(),
            "This fight cannot be used: The page's cover must be from 0 to 1, found 1.5."
        );
    }

    /// What was saved before Bar Fight loads as Boxing with the default settings and converts to boxing files: the
    /// autopilot book as 1.28.0 saved it (`tests/compat/autopilot-1.28.0.toml`, the autopilot store tests' book: two
    /// of its run's three pairs hold a draft), which is also written back byte for byte, and every job in every saved
    /// version's queue (`tests/compat/<version>/queue.json`).
    #[test]
    fn old_drafts_load_as_boxing() {
        use sha2::Digest as _;
        let saved = std::fs::read(compat().join("autopilot-1.28.0.toml")).expect("the 1.28.0 autopilot book");
        let sum: String = sha2::Sha256::digest(&saved)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            sum, "fad121ee20dad2e4878c4c91488c0882f103be4b92c52ca895341dbf04928e8e",
            "the frozen book was changed"
        );
        let temp = crate::store::TempRoot::new("old_drafts_load_as_boxing");
        let path = temp.0.join("autopilot.toml");
        std::fs::write(&path, &saved).expect("a copy of the book");
        let (book, notice) = crate::store::autopilot::load_autopilot(&path);
        assert_eq!(notice, None);
        let drafts: Vec<&Draft> = book
            .run
            .iter()
            .flat_map(|run| &run.pairs)
            .filter_map(|pair| pair.draft.as_ref())
            .collect();
        assert_eq!(drafts.len(), 2);
        for d in drafts {
            assert_eq!((d.game, d.bar), (Game::Boxing, BarSettings::DEFAULT));
            assert_boxing(&fight_file(d).expect("a boxing fight"));
        }
        crate::store::autopilot::save_autopilot(&path, &book).expect("saved");
        let (again, saved) = (
            std::fs::read_to_string(&path).expect("the book again"),
            String::from_utf8(saved).expect("text"),
        );
        for (n, (line, was)) in again.lines().zip(saved.lines()).enumerate() {
            assert_eq!(line, was, "line {} of the book written back", n + 1);
        }
        assert!(again == saved, "written back byte for byte");

        let mut versions = 0;
        for entry in std::fs::read_dir(compat()).expect("tests/compat") {
            let entry = entry.expect("an entry");
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let version = entry.file_name().to_string_lossy().into_owned();
            let queue = saved_queue(&version);
            assert!(!queue.jobs.is_empty(), "{version}");
            for job in &queue.jobs {
                let text = &job.spec.fight_toml;
                let ff = FightFile::parse(text).unwrap_or_else(|e| panic!("{version}: {e}"));
                assert_eq!((ff.game, ff.bar), (Game::Boxing, BarSettings::DEFAULT), "{version}");
                let d = draft_of(&ff, text);
                assert_eq!((d.game, d.bar), (Game::Boxing, BarSettings::DEFAULT), "{version}");
                assert_boxing(&fight_file(&d).unwrap_or_else(|e| panic!("{version}, job {}: {e}", job.id)));
            }
            versions += 1;
        }
        assert!(versions >= 24, "{versions}");
    }

    /// A fight file 1.28.0 wrote as today's version writes the same fight: with its own version stamp.
    fn written_today(text: &str) -> String {
        let stamp = |version: &str| format!("app_version = \"{version}\"");
        text.replace(&stamp("1.28.0"), &stamp(env!("CARGO_PKG_VERSION")))
    }

    /// The new fight of the starting pair 1.28.0 queued, as today's version starts it: with its own version stamp, and
    /// both fighters in the newest form they have by now (1.28.0's Trombone was in its first).
    fn begun_today(text: &str) -> String {
        use bf_sim::brain::starter::latest_form;
        assert!(text.contains("\nforms = [2, 1]\n"), "{text}");
        let forms = format!("forms = [{}, {}]", latest_form("FLUTE"), latest_form("TROMBONE"));
        written_today(text).replace("forms = [2, 1]", &forms)
    }

    /// A boxing draft converts to the fight file the app wrote before Bar Fight, byte for byte but for the version
    /// stamp, whatever Bar Fight settings the draft keeps (ruling R10): the two fights 1.28.0 queued (a new match-up
    /// of the starting pair at an even handicap, `tests/compat.rs`), and 1.28.0's fight file opened and written again.
    #[test]
    fn boxing_file_unchanged() {
        let queue = saved_queue("1.28.0");
        assert_eq!(queue.jobs.len(), 2);
        let kept = BarSettings {
            balls: 1,
            cover: 0.0,
            mix: 1.0,
        };
        for job in &queue.jobs {
            let text = &job.spec.fight_toml;
            let queued = FightFile::parse(text).expect("a 1.28.0 fight");
            for bar in [BarSettings::DEFAULT, kept] {
                let d = Draft {
                    handicap: [1.0, 1.0],
                    seed: Some(job.spec.seed),
                    captions: caption_texts(&queued.captions),
                    bar,
                    ..starting_draft()
                };
                let ff = fight_file(&d).expect("a boxing fight");
                assert_boxing(&ff);
                assert_eq!(ff.to_toml(), begun_today(text), "seed {}", job.spec.seed);
            }
        }
        let text = std::fs::read_to_string(compat().join("1.28.0").join("fight.toml")).expect("1.28.0's fight file");
        let d = draft_of(&FightFile::parse(&text).expect("a 1.28.0 fight"), &text);
        assert_eq!((d.game, d.bar), (Game::Boxing, BarSettings::DEFAULT));
        let again = fight_file(&d).expect("written again");
        assert_boxing(&again);
        assert_eq!(again.to_toml(), written_today(&text));
    }

    /// A Stage Dive of the starting pair (Flute and Trombone) with seed 7 and `dive`.
    fn stage_dive(dive: DiveDraft) -> Draft {
        Draft {
            game: Game::StageDive,
            seed: Some(7),
            dive,
            ..starting_draft()
        }
    }

    /// A Stage Dive draft becomes a Stage Dive file whose `[stage_dive]` table holds its line-up, stage, start and dials;
    /// the file opens as the same draft and is written again byte for byte, and the draft's own TOML (the autopilot
    /// book's) reads back the same.
    #[test]
    fn draft_round_trip_stage_dive() {
        use crate::model::draft::{Kind, Start};
        use crate::model::stages::{OwnStage, StageChoice};

        let (f, t) = ("FLUTE", "TROMBONE");
        let names = |all: &[&str]| all.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let own = StageChoice::Own(OwnStage {
            name: "Two rooms".to_string(),
            rows: names(&["####", "####", ".==.", "####", "####"]),
        });
        let teams = DiveDraft::default();
        let duel = DiveDraft {
            kind: Kind::Duel,
            stage: own,
            start: Start::Hand,
            squares: vec![[1, 1], [2, 3]],
            pace: 1.25,
            home: vec![0.9, 1.1],
            ..DiveDraft::default()
        };
        let mixed = DiveDraft {
            a_side: 2,
            mates: [names(&["CLARINET"]), names(&["TUBA"])],
            stage: StageChoice::of_key("twin"),
            start: Start::Arrow,
            ..DiveDraft::default()
        };
        let mut all = DiveDraft {
            kind: Kind::FreeForAll,
            players: 5,
            others: names(&["CLARINET", "TUBA", "VIOLIN"]),
            stage: StageChoice::of_key("corners"),
            ..DiveDraft::default()
        };
        all.start_from(Start::Dice, 3);
        let cases = [
            (teams, vec![names(&[f, f, f]), names(&[t, t, t])], "plain"),
            (duel, vec![names(&[f]), names(&[t])], "own"),
            (mixed, vec![names(&[f, "CLARINET"]), names(&[t, "TUBA"])], "twin"),
            (
                all,
                [f, t, "CLARINET", "TUBA", "VIOLIN"]
                    .map(|n| vec![n.to_string()])
                    .to_vec(),
                "corners",
            ),
        ];
        for (dive, sides, stage) in cases {
            let d = stage_dive(dive);
            let ff = fight_file(&d).unwrap_or_else(|e| panic!("{:?}: {e}", d.dive));
            assert_eq!((ff.game, ff.bar), (Game::StageDive, BarSettings::DEFAULT));
            assert_eq!((&ff.dive.sides, ff.dive.stage.as_str()), (&sides, stage));
            assert_eq!((ff.dive.pace, &ff.dive.home), (d.dive.pace, &d.dive.home));
            assert_eq!(ff.fighters, [f, t]);
            let text = ff.to_toml();
            let table: toml::Table = text.parse().expect("TOML");
            assert_eq!(table.get("game").and_then(toml::Value::as_str), Some("stage_dive"));
            assert!(
                table.contains_key("stage_dive") && !table.contains_key("bar_fight"),
                "{text}"
            );
            let opened = draft_of(&FightFile::parse(&text).expect("read back"), &text);
            assert_eq!(
                (opened.game, &opened.dive, opened.bars),
                (Game::StageDive, &d.dive, d.bars)
            );
            assert_eq!(fight_file(&opened).expect("written again").to_toml(), text);
            let saved = toml::to_string(&d).expect("a saved draft");
            assert_eq!(toml::from_str::<Draft>(&saved).expect("read back"), d, "{saved}");
        }

        // a spot nobody has yet is said in words
        let empty = stage_dive(DiveDraft {
            kind: Kind::FreeForAll,
            ..DiveDraft::default()
        });
        assert_eq!(fight_file(&empty).unwrap_err(), "Pick a fighter for every spot.");
        // a Stage Dive is played at 25 bars as they are; a Bar Fight never is
        let mut slow = stage_dive(DiveDraft::default());
        slow.bars = 25;
        let text = fight_file(&slow).expect("25 bars").to_toml();
        assert_eq!(draft_of(&FightFile::parse(&text).unwrap(), &text).bars, 25);
    }

    /// A fight of the first Stage Dive, and one on a stage that is gone, are refused in plain words, by the parser or as
    /// soon as anything is made of them.
    #[test]
    fn a_stage_dive_that_is_gone_is_said_in_words() {
        let ff = fight_file(&stage_dive(DiveDraft::default())).expect("a fight file");
        let new = ff.to_toml();
        let old = new
            .replace("kind = \"teams\"", "kind = \"squads\"")
            .replace("stage = \"plain\"", "stage = 6\nshape = \"square\"");
        assert_ne!(old, new);
        assert_eq!(read_fight(&old), Err(wording::FIRST_DIVE.to_string()));
        assert!(read_fight(&new).is_ok());
        let words = read_fight("game = 7").unwrap_err();
        assert_ne!(words, wording::FIRST_DIVE, "another broken file keeps its own words");

        let mut gone = ff;
        gone.dive.stage = "volcano".to_string();
        let text = gone.to_toml();
        let d = draft_of(&read_fight(&text).expect("the file itself is fine"), &text);
        assert_eq!(
            d.dive.trouble(&d.fighters),
            Some("There is no stage called \"volcano\".".to_string())
        );
        let why = crate::engine::dive::setup_of(&d).err();
        assert_eq!(why, Some("There is no stage called \"volcano\".".to_string()));
    }

    /// What was saved before Stage Dive loads as it did, with the default Stage Dive settings that no file carries:
    /// the 1.28.0 autopilot book (`tests/compat/autopilot-1.28.0.toml`), whose drafts save without a `dive` key and
    /// which is written back byte for byte, and every job of every saved version's queue (`tests/compat/<version>/
    /// queue.json`), whose fight opens as a draft of the default settings and converts to a file without them.
    #[test]
    fn old_drafts_load_as_before() {
        let saved = std::fs::read_to_string(compat().join("autopilot-1.28.0.toml")).expect("the 1.28.0 autopilot book");
        let temp = crate::store::TempRoot::new("old_drafts_load_as_before");
        let path = temp.0.join("autopilot.toml");
        std::fs::write(&path, &saved).expect("a copy of the book");
        let (book, notice) = crate::store::autopilot::load_autopilot(&path);
        assert_eq!(notice, None);
        let drafts: Vec<&Draft> = book
            .run
            .iter()
            .flat_map(|run| &run.pairs)
            .filter_map(|pair| pair.draft.as_ref())
            .collect();
        assert_eq!(drafts.len(), 2);
        for d in drafts {
            assert_eq!(d.dive, DiveDraft::default());
            let table: toml::Table = toml::to_string(d).expect("saved").parse().expect("TOML");
            assert!(!table.contains_key("dive"), "{table:?}");
            assert_boxing(&fight_file(d).expect("a boxing fight"));
        }
        crate::store::autopilot::save_autopilot(&path, &book).expect("saved");
        assert!(
            std::fs::read_to_string(&path).expect("the book again") == saved,
            "written back byte for byte"
        );

        let mut jobs = 0;
        for entry in std::fs::read_dir(compat()).expect("tests/compat") {
            let entry = entry.expect("an entry");
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let version = entry.file_name().to_string_lossy().into_owned();
            for job in &saved_queue(&version).jobs {
                let text = &job.spec.fight_toml;
                let ff = FightFile::parse(text).unwrap_or_else(|e| panic!("{version}: {e}"));
                assert_eq!(ff.dive, DiveSettings::default(), "{version}");
                let d = draft_of(&ff, text);
                assert_eq!(d.dive, DiveDraft::default(), "{version}");
                assert_boxing(&fight_file(&d).unwrap_or_else(|e| panic!("{version}, job {}: {e}", job.id)));
                jobs += 1;
            }
        }
        assert!(jobs >= 24, "{jobs}");
    }

    /// Whatever Stage Dive settings a boxing or a Bar Fight draft keeps, its file is the one it was without them, with
    /// no `[stage_dive]` table: the two boxing fights 1.28.0 queued, byte for byte but for the version stamp, and a
    /// Bar Fight; flipping such a draft to Stage Dive brings the settings back.
    #[test]
    fn boxing_and_bar_files_unchanged() {
        use crate::model::draft::{Kind, Start};

        let kept = DiveDraft {
            kind: Kind::FreeForAll,
            players: 3,
            others: vec!["TUBA".to_string()],
            stage: crate::model::stages::StageChoice::of_key("corners"),
            start: Start::Apart,
            ..DiveDraft::default()
        };
        let queue = saved_queue("1.28.0");
        assert_eq!(queue.jobs.len(), 2);
        for job in &queue.jobs {
            let text = &job.spec.fight_toml;
            let queued = FightFile::parse(text).expect("a 1.28.0 fight");
            let d = Draft {
                handicap: [1.0, 1.0],
                seed: Some(job.spec.seed),
                captions: caption_texts(&queued.captions),
                dive: kept.clone(),
                ..starting_draft()
            };
            let ff = fight_file(&d).expect("a boxing fight");
            assert_boxing(&ff);
            assert_eq!(ff.to_toml(), begun_today(text), "seed {}", job.spec.seed);
        }

        let bar = Draft {
            game: Game::BarFight,
            seed: Some(7),
            ..starting_draft()
        };
        let plain = fight_file(&bar).expect("a Bar Fight").to_toml();
        let with = fight_file(&Draft {
            dive: kept.clone(),
            ..bar.clone()
        })
        .expect("a Bar Fight");
        assert_eq!(with.to_toml(), plain);
        let table: toml::Table = plain.parse().expect("TOML");
        assert!(!table.contains_key("stage_dive"), "{plain}");
        let opened = draft_of(&with, &plain);
        assert_eq!((opened.game, opened.dive), (Game::BarFight, DiveDraft::default()));

        let back = fight_file(&Draft {
            game: Game::StageDive,
            dive: kept.clone(),
            ..bar
        })
        .expect("a Stage Dive");
        assert_eq!(draft_of(&back, &back.to_toml()).dive, kept);
    }
}
