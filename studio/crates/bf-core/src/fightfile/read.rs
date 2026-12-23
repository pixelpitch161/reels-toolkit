//! The fight-file reader: TOML text to a checked [`FightFile`], with one-line errors naming the field.

use super::*;

impl FightFile {
    /// Reads a fight file and checks every value (everything but the fighter names against the roster, which is
    /// [`FightFile::validate`]'s job; the retired fighters are refused here too). Whole numbers are accepted where a
    /// decimal is expected; unknown settings are refused, naming the setting.
    pub fn parse(text: &str) -> Result<FightFile, FightFileError> {
        let top: toml::Table = text.parse().map_err(|e: toml::de::Error| not_toml(text, &e))?;
        let format = match top.get("format") {
            None => {
                return Err(err(
                    "format",
                    format!("missing (a fight file starts with format = {FIGHT_FORMAT})"),
                ));
            }
            Some(v) => as_u64(v, "format")?,
        };
        if format == 0 {
            return Err(err("format", "0 is not a fight file format (they start at 1)"));
        }
        if format > u64::from(FIGHT_FORMAT) {
            return Err(err(
                "format",
                format!("this app reads fight files up to format {FIGHT_FORMAT} (this file is format {format})"),
            ));
        }
        // 1 or 2 here.
        let v = Version(format as u32);
        check_keys(&top, "", &TOP_KEYS, v)?;
        let fighters = str_list(required(&top, "", "fighters")?, "fighters")?;
        let handicap = match top.get("handicap") {
            Some(v) => f64_list(v, "handicap")?,
            None => vec![1.0; fighters.len()],
        };
        let mut pair_rules = BTreeMap::new();
        if let Some(v) = top.get("pair_rules") {
            for (k, v) in as_table(v, "pair_rules")? {
                let field = path("pair_rules", k);
                pair_rules.insert(k.clone(), to_value(v, &field, true)?);
            }
        }
        let game = match opt_str(&top, "", "game")? {
            None => Game::Boxing,
            Some(word) => Game::from_word(&word).ok_or_else(|| {
                err(
                    "game",
                    format!(
                        "must be one of {}, {}, {}, found {word:?}",
                        Game::Boxing.word(),
                        Game::BarFight.word(),
                        Game::StageDive.word()
                    ),
                )
            })?,
        };
        let ff = FightFile {
            // A format 1 file reads as the format 2 fight it is (and is written as format 2).
            format: FIGHT_FORMAT,
            app_version: as_str(required(&top, "", "app_version")?, "app_version")?.to_string(),
            game,
            bar: BarSettings::read(top.get("bar_fight"), game, v)?,
            dive: DiveSettings::read(top.get("stage_dive"), game, v)?,
            fighters,
            arena: opt_str(&top, "", "arena")?.unwrap_or_else(|| ARENAS[0].to_string()),
            handicap,
            dmg_scale: opt_f64(&top, "", "dmg_scale")?.unwrap_or(1.0),
            pair_rules,
            tempo_bpm: as_f64(required(&top, "", "tempo_bpm")?, "tempo_bpm")?,
            seed: opt_u64(&top, "", "seed")?,
            music: Music::read(as_table(required(&top, "", "music")?, "music")?, v)?,
            picture: PictureSeeds::read(top.get("picture"), v)?,
            captions: Captions::read(top.get("captions"), v)?,
            series_tag: opt_str(&top, "", "series_tag")?,
        };
        ff.check(None)?;
        Ok(ff)
    }
}

/// The format of the file being read (1 or 2): which settings it may hold.
#[derive(Clone, Copy)]
struct Version(u32);

/// The top-level keys, in the canonical order, each with the format it came in.
const TOP_KEYS: [(&str, u32); 16] = [
    ("format", 1),
    ("app_version", 1),
    ("game", 2),
    ("fighters", 1),
    ("arena", 1),
    ("handicap", 1),
    ("dmg_scale", 1),
    ("tempo_bpm", 1),
    ("seed", 1),
    ("series_tag", 1),
    ("bar_fight", 2),
    ("stage_dive", 2),
    ("pair_rules", 1),
    ("music", 1),
    ("picture", 1),
    ("captions", 1),
];

/// The `[music]` keys, in the canonical order, each with the format it came in.
const MUSIC_KEYS: [(&str, u32); 19] = [
    ("theme", 1),
    ("arrangement", 1),
    ("pinned", 2),
    ("key", 1),
    ("scale", 1),
    ("chords_intro", 1),
    ("chord_loop", 1),
    ("chords_tail", 2),
    ("music_seed", 1),
    ("melody_style", 2),
    ("band_level", 2),
    ("backing_hits", 2),
    ("roles", 1),
    ("lines", 1),
    ("solos", 1),
    ("title_hits", 1),
    ("mix", 2),
    ("theme_options", 2),
    ("tuning", 2),
];

/// The `[picture]` keys, in the canonical order, each with the format it came in.
const PICTURE_KEYS: [(&str, u32); 18] = [
    ("shard_seed", 1),
    ("fx_seed", 1),
    ("effects", 2),
    ("hit_fx", 2),
    ("designs", 2),
    ("venue", 2),
    ("venue_mood", 2),
    ("number_size", 2),
    ("title_balls", 2),
    ("middle", 2),
    ("opening", 2),
    ("requested_by", 2),
    ("request_comment", 2),
    ("request_pick", 2),
    ("request_count", 2),
    ("teams", 2),
    ("records", 2),
    ("title_lines", 2),
];

/// The `[picture]` keys that say something only beside `opening`.
const OPENING_KEYS: [&str; 6] = [
    "requested_by",
    "request_comment",
    "request_pick",
    "request_count",
    "teams",
    "records",
];

impl Opening {
    /// The opening's hooks of the `[picture]` table `t`: `None` without the `opening` key (any of the keys beside
    /// it is then an error).
    fn read(t: &toml::Table) -> Result<Option<Opening>, FightFileError> {
        let p = "picture";
        let Some(parts) = t.get("opening") else {
            if let Some(key) = OPENING_KEYS.iter().find(|k| t.contains_key(**k)) {
                return Err(err(path(p, key), "needs picture.opening beside it"));
            }
            return Ok(None);
        };
        let mut o = Opening::default();
        for part in str_list(parts, "picture.opening")? {
            match part.as_str() {
                "together" => o.together = true,
                "question" => o.question = true,
                other => {
                    return Err(err(
                        "picture.opening",
                        format!("must list only {}, found {other:?}", OPENING_PARTS.join(", ")),
                    ));
                }
            }
        }
        if let Some(v) = t.get("requested_by") {
            o.requested_by = str_list(v, "picture.requested_by")?;
        }
        o.comment = opt_str(t, p, "request_comment")?.unwrap_or_default();
        o.pick = opt_str(t, p, "request_pick")?;
        o.count = match opt_u64(t, p, "request_count")? {
            Some(n) => u32::try_from(n).map_err(|_| err("picture.request_count", "is too large"))?,
            None => 0,
        };
        if let Some(v) = t.get("teams") {
            let field = "picture.teams";
            o.teams = Some(
                <[String; 2]>::try_from(str_list(v, field)?)
                    .map_err(|_| err(field, "must be two texts, the left fighter's team first"))?,
            );
        }
        if let Some(v) = t.get("records") {
            let field = "picture.records";
            let shape = || err(field, "must be two records, each [wins, losses]");
            let rows = as_list(v, field)?;
            if rows.len() != 2 {
                return Err(shape());
            }
            let mut out = [[0u32; 2]; 2];
            for (rec, row) in out.iter_mut().zip(rows) {
                let nums = match row {
                    toml::Value::Array(a) if a.len() == 2 => a,
                    _ => return Err(shape()),
                };
                for (x, n) in rec.iter_mut().zip(nums) {
                    *x = n.as_integer().and_then(|i| u32::try_from(i).ok()).ok_or_else(shape)?;
                }
            }
            o.records = Some(out);
        }
        Ok(Some(o))
    }
}

/// The `[captions]` keys, each with the format it came in.
const CAPTION_KEYS: [(&str, u32); 4] = [("caption", 1), ("instagram", 1), ("tiktok", 1), ("shorts", 1)];

/// The `[bar_fight]` keys, in the canonical order, each with the format it came in.
const BAR_KEYS: [(&str, u32); 3] = [("balls", 2), ("cover", 2), ("mix", 2)];

impl BarSettings {
    /// The `[bar_fight]` table `v` of a fight of `game`: a setting left out is the default's. Only a Bar Fight may
    /// have the table.
    fn read(v: Option<&toml::Value>, game: Game, version: Version) -> Result<BarSettings, FightFileError> {
        let p = "bar_fight";
        let Some(v) = v else {
            return Ok(BarSettings::DEFAULT);
        };
        if game != Game::BarFight {
            return Err(err(
                p,
                "needs game = \"bar_fight\" beside it (only a Bar Fight has these settings)",
            ));
        }
        let t = as_table(v, p)?;
        check_keys(t, p, &BAR_KEYS, version)?;
        let d = BarSettings::DEFAULT;
        let balls = match t.get("balls") {
            None => d.balls,
            Some(toml::Value::Integer(i)) => u8::try_from(*i).map_err(|_| balls_outside(i))?,
            Some(other) => {
                return Err(err(
                    path(p, "balls"),
                    format!("must be a whole number, found {}", kind(other)),
                ));
            }
        };
        Ok(BarSettings {
            balls,
            cover: opt_f64(t, p, "cover")?.unwrap_or(d.cover),
            mix: opt_f64(t, p, "mix")?.unwrap_or(d.mix),
        })
    }
}

/// The `[stage_dive]` keys, in the canonical order, each with the format it came in.
const DIVE_KEYS: [(&str, u32); 9] = [
    ("kind", 2),
    ("sides", 2),
    ("stage", 2),
    ("name", 2),
    ("map", 2),
    ("start", 2),
    ("squares", 2),
    ("pace", 2),
    ("home", 2),
];

impl DiveSettings {
    /// The `[stage_dive]` table `v` of a fight of `game`: a setting left out is the default's. Only a Stage Dive may
    /// have the table.
    fn read(v: Option<&toml::Value>, game: Game, version: Version) -> Result<DiveSettings, FightFileError> {
        let p = "stage_dive";
        let d = DiveSettings::default();
        let Some(v) = v else {
            return Ok(d);
        };
        if game != Game::StageDive {
            return Err(err(
                p,
                "needs game = \"stage_dive\" beside it (only a Stage Dive has these settings)",
            ));
        }
        let t = as_table(v, p)?;
        check_keys(t, p, &DIVE_KEYS, version)?;
        let sides = match t.get("sides") {
            None => d.sides,
            Some(v) => as_list(v, "stage_dive.sides")?
                .iter()
                .enumerate()
                .map(|(i, side)| str_list(side, &format!("stage_dive.sides[{i}]")))
                .collect::<Result<_, _>>()?,
        };
        let map = match t.get("map") {
            None => d.map,
            Some(v) => str_list(v, "stage_dive.map")?,
        };
        let home = match t.get("home") {
            None => d.home,
            Some(v) => f64_list(v, "stage_dive.home")?,
        };
        let squares = match t.get("squares") {
            None => d.squares,
            Some(v) => {
                let mut out = Vec::new();
                for (i, sq) in as_list(v, "stage_dive.squares")?.iter().enumerate() {
                    let field = format!("stage_dive.squares[{i}]");
                    match sq {
                        toml::Value::Array(a) if a.len() == 2 => {
                            out.push([small(&a[0], &field)?, small(&a[1], &field)?]);
                        }
                        _ => return Err(err(field, "must be a square, [column, row]")),
                    }
                }
                out
            }
        };
        Ok(DiveSettings {
            kind: opt_str(t, p, "kind")?.unwrap_or(d.kind),
            sides,
            stage: opt_str(t, p, "stage")?.unwrap_or(d.stage),
            name: opt_str(t, p, "name")?.unwrap_or(d.name),
            map,
            start: opt_str(t, p, "start")?.unwrap_or(d.start),
            squares,
            pace: opt_f64(t, p, "pace")?.unwrap_or(d.pace),
            home,
        })
    }
}

/// A small whole number, 0 to 255 (a stage side, a square's column or row).
fn small(v: &toml::Value, field: &str) -> Result<u8, FightFileError> {
    match v {
        toml::Value::Integer(i) => {
            u8::try_from(*i).map_err(|_| err(field, format!("must be a whole number from 0 to 255, found {i}")))
        }
        other => Err(err(field, format!("must be a whole number, found {}", kind(other)))),
    }
}

impl Music {
    fn read(t: &toml::Table, v: Version) -> Result<Music, FightFileError> {
        let p = "music";
        check_keys(t, p, &MUSIC_KEYS, v)?;
        let mut roles = BTreeMap::new();
        for (k, v) in opt_table(t, p, "roles")? {
            let field = path("music.roles", k);
            roles.insert(k.clone(), as_str(v, &field)?.to_string());
        }
        let mut lines = BTreeMap::new();
        for (k, v) in opt_table(t, p, "lines")? {
            let field = path("music.lines", k);
            let mut line = Vec::new();
            for (i, n) in as_list(v, &field)?.iter().enumerate() {
                let f = format!("{field}[{i}]");
                line.push(match n {
                    toml::Value::String(s) if s == REST => None,
                    toml::Value::Integer(m) => Some(midi(*m, &f)?),
                    other => {
                        return Err(err(
                            f,
                            format!("must be a MIDI note (0 to 127) or {REST:?}, found {}", kind(other)),
                        ));
                    }
                });
            }
            lines.insert(k.clone(), line);
        }
        let mut solos = BTreeMap::new();
        let format = v.0;
        for (k, v) in opt_table(t, p, "solos")? {
            let field = path("music.solos", k);
            let mut solo = Vec::new();
            for (i, n) in as_list(v, &field)?.iter().enumerate() {
                let f = format!("{field}[{i}]");
                let shape = || {
                    err(
                        f.clone(),
                        "must be [beat, note, beats] or, for a chord, [beat, [note, ...], beats]",
                    )
                };
                let triple = match n {
                    toml::Value::Array(a) if a.len() == 3 => a,
                    _ => return Err(shape()),
                };
                let beat = number(&triple[0]).ok_or_else(shape)?;
                let note = match &triple[1] {
                    toml::Value::Integer(m) => SoloNote::Note(midi(*m, &f)?),
                    // a chord (format 2): the kit's tuple of notes
                    toml::Value::Array(ns) => {
                        if format < 2 {
                            return Err(err(
                                f,
                                "a chord in a solo is not a setting of format 1 fight files (it came in format 2: a \
                                 file with it says format = 2)",
                            ));
                        }
                        let mut chord = Vec::new();
                        for (j, m) in ns.iter().enumerate() {
                            match m {
                                toml::Value::Integer(m) => match i32::try_from(*m) {
                                    Ok(n) if (0..=127).contains(&n) => chord.push(n),
                                    _ => {
                                        return Err(err(
                                            f,
                                            format!("note {} of the chord: {m} is not a MIDI note (0 to 127)", j + 1),
                                        ));
                                    }
                                },
                                _ => return Err(shape()),
                            }
                        }
                        SoloNote::Chord(chord)
                    }
                    _ => return Err(shape()),
                };
                let beats = number(&triple[2]).ok_or_else(shape)?;
                solo.push((beat, note, beats));
            }
            solos.insert(k.clone(), solo);
        }
        let mut title_hits = BTreeMap::new();
        for (k, v) in opt_table(t, p, "title_hits")? {
            let field = path("music.title_hits", k);
            let mut hits = Vec::new();
            for (i, n) in as_list(v, &field)?.iter().enumerate() {
                let f = format!("{field}[{i}]");
                hits.push(match n {
                    toml::Value::Integer(m) => midi(*m, &f)?,
                    other => return Err(err(f, format!("must be a MIDI note (0 to 127), found {}", kind(other)))),
                });
            }
            title_hits.insert(k.clone(), hits);
        }
        let mut mix = BTreeMap::new();
        for (k, v) in opt_table(t, p, "mix")? {
            let field = path("music.mix", k);
            let shape = || err(field.clone(), "must be [gain, reverb send]");
            let pair = match v {
                toml::Value::Array(a) if a.len() == 2 => a,
                _ => return Err(shape()),
            };
            let gain = number(&pair[0]).ok_or_else(shape)?;
            let send = number(&pair[1]).ok_or_else(shape)?;
            mix.insert(k.clone(), (gain, send));
        }
        let mut theme_options = BTreeMap::new();
        for (k, v) in opt_table(t, p, "theme_options")? {
            let field = path("music.theme_options", k);
            let value = match v {
                toml::Value::Boolean(b) => OptionValue::Bool(*b),
                toml::Value::Integer(i) => OptionValue::Int(*i),
                toml::Value::Float(x) => OptionValue::Float(*x),
                toml::Value::String(s) => OptionValue::Str(s.clone()),
                other => {
                    return Err(err(
                        field,
                        format!("must be true or false, a number or a text, found {}", kind(other)),
                    ));
                }
            };
            theme_options.insert(k.clone(), value);
        }
        let mut tuning = BTreeMap::new();
        for (k, v) in opt_table(t, p, "tuning")? {
            let field = path("music.tuning", k);
            let row = as_table(v, &field)?;
            if let Some(other) = row
                .keys()
                .find(|key| !["level", "showy", "busy", "hits", "limit"].contains(&key.as_str()))
            {
                return Err(err(
                    field,
                    format!("{other:?} is not a tuning (level, showy, busy, hits, limit)"),
                ));
            }
            let steps = |key: &str| match row.get(key) {
                None => Ok(0),
                Some(toml::Value::Integer(i)) => {
                    i32::try_from(*i).map_err(|_| err(field.clone(), format!("{key} = {i} is out of range")))
                }
                Some(other) => Err(err(
                    field.clone(),
                    format!("{key} must be a whole number, found {}", kind(other)),
                )),
            };
            let level_of = |key: &str| match row.get(key) {
                None => Ok(0.0),
                Some(v) => {
                    number(v).ok_or_else(|| err(field.clone(), format!("{key} must be a number, found {}", kind(v))))
                }
            };
            let limit = match row.get("limit") {
                None => crate::fightfile::HIT_LIMIT,
                Some(toml::Value::Integer(i)) => {
                    u8::try_from(*i).map_err(|_| err(field.clone(), format!("limit = {i} is out of range")))?
                }
                Some(other) => {
                    return Err(err(
                        field,
                        format!("limit must be a whole number, found {}", kind(other)),
                    ));
                }
            };
            tuning.insert(
                k.clone(),
                Tuning {
                    level: level_of("level")?,
                    showy: steps("showy")?,
                    busy: steps("busy")?,
                    hits: level_of("hits")?,
                    limit,
                },
            );
        }
        Ok(Music {
            theme: as_str(required(t, p, "theme")?, "music.theme")?.to_string(),
            arrangement: opt_str(t, p, "arrangement")?.unwrap_or_else(|| ARRANGEMENTS[0].to_string()),
            pinned: match t.get("pinned") {
                Some(v) => str_list(v, "music.pinned")?,
                None => Vec::new(),
            },
            key: as_str(required(t, p, "key")?, "music.key")?.to_string(),
            scale: opt_str(t, p, "scale")?.unwrap_or_else(|| "minor".to_string()),
            chords_intro: str_list(required(t, p, "chords_intro")?, "music.chords_intro")?,
            chord_loop: str_list(required(t, p, "chord_loop")?, "music.chord_loop")?,
            chords_tail: match t.get("chords_tail") {
                Some(v) => str_list(v, "music.chords_tail")?,
                None => Vec::new(),
            },
            music_seed: as_u64(required(t, p, "music_seed")?, "music.music_seed")?,
            melody_style: opt_str(t, p, "melody_style")?,
            band_level: opt_f64(t, p, "band_level")?,
            backing_hits: match t.get("backing_hits") {
                None => true,
                Some(toml::Value::Boolean(b)) => *b,
                Some(other) => {
                    return Err(err(
                        path(p, "backing_hits"),
                        format!("must be true or false, found {}", kind(other)),
                    ));
                }
            },
            roles,
            lines,
            solos,
            title_hits,
            mix,
            theme_options,
            tuning,
        })
    }
}

impl PictureSeeds {
    fn read(v: Option<&toml::Value>, version: Version) -> Result<PictureSeeds, FightFileError> {
        let p = "picture";
        let empty = toml::Table::new();
        let t = match v {
            Some(v) => as_table(v, p)?,
            None => &empty,
        };
        check_keys(t, p, &PICTURE_KEYS, version)?;
        let mut title_lines = BTreeMap::new();
        for (k, v) in opt_table(t, p, "title_lines")? {
            let field = path("picture.title_lines", k);
            let lines = str_list(v, &field)?;
            match <[String; 2]>::try_from(lines) {
                Ok([a, b]) => title_lines.insert(k.clone(), (a, b)),
                Err(_) => return Err(err(field, "must be two texts (the first line and the second)")),
            };
        }
        let title_balls = match t.get("title_balls") {
            None => None,
            Some(v) => {
                let field = "picture.title_balls";
                let shape = || err(field, "must be two balls, each [cx, cy, r]");
                let balls = as_list(v, field)?;
                if balls.len() != 2 {
                    return Err(shape());
                }
                let mut out = [[0.0; 3]; 2];
                for (ball, b) in out.iter_mut().zip(balls) {
                    let nums = match b {
                        toml::Value::Array(a) if a.len() == 3 => a,
                        _ => return Err(shape()),
                    };
                    for (x, n) in ball.iter_mut().zip(nums) {
                        *x = number(n).ok_or_else(shape)?;
                    }
                }
                Some(out)
            }
        };
        let middle = match t.get("middle") {
            None => None,
            Some(v) => {
                let field = "picture.middle";
                let shape = || {
                    err(
                        field,
                        format!("must be [word, {MIDDLE_DIVIDER:?}] or [word, an angle in degrees]"),
                    )
                };
                let pair = match v {
                    toml::Value::Array(a) if a.len() == 2 => a,
                    _ => return Err(shape()),
                };
                let word = match &pair[0] {
                    toml::Value::String(s) => s.clone(),
                    _ => return Err(shape()),
                };
                let turn = match &pair[1] {
                    toml::Value::String(s) if s == MIDDLE_DIVIDER => Middle::Divider,
                    n => Middle::Degrees(number(n).ok_or_else(shape)?),
                };
                Some((word, turn))
            }
        };
        let designs = match t.get("designs") {
            None => [0; 2],
            Some(v) => {
                let field = "picture.designs";
                let shape = || {
                    err(
                        field,
                        "must be two whole numbers, one for each fighter (0: no colour design)",
                    )
                };
                let list = as_list(v, field)?;
                let mut out = [0u32; 2];
                if list.len() != 2 {
                    return Err(shape());
                }
                for (d, n) in out.iter_mut().zip(list) {
                    *d = match n {
                        toml::Value::Integer(i) => u32::try_from(*i).map_err(|_| shape())?,
                        _ => return Err(shape()),
                    };
                }
                out
            }
        };
        Ok(PictureSeeds {
            designs,
            shard_seed: opt_u64(t, p, "shard_seed")?.unwrap_or(SHARD_SEED),
            fx_seed: opt_u64(t, p, "fx_seed")?,
            title_lines,
            title_balls,
            middle,
            effects: opt_str(t, p, "effects")?.unwrap_or_else(|| EFFECTS[0].to_string()),
            venue: opt_str(t, p, "venue")?.unwrap_or_else(|| VENUES[0].to_string()),
            venue_mood: opt_str(t, p, "venue_mood")?.unwrap_or_else(|| VENUE_MOODS[0].to_string()),
            number_size: opt_f64(t, p, "number_size")?.unwrap_or(1.0),
            hit_fx: match t.get("hit_fx") {
                None => true,
                Some(toml::Value::Boolean(b)) => *b,
                Some(other) => {
                    return Err(err(
                        path(p, "hit_fx"),
                        format!("must be true or false, found {}", kind(other)),
                    ));
                }
            },
            opening: Opening::read(t)?,
        })
    }
}

impl Captions {
    fn read(v: Option<&toml::Value>, version: Version) -> Result<Captions, FightFileError> {
        let p = "captions";
        let empty = toml::Table::new();
        let t = match v {
            Some(v) => as_table(v, p)?,
            None => &empty,
        };
        check_keys(t, p, &CAPTION_KEYS, version)?;
        Ok(Captions {
            caption: opt_str(t, p, "caption")?.unwrap_or_default(),
            instagram: opt_str(t, p, "instagram")?.unwrap_or_default(),
            tiktok: opt_str(t, p, "tiktok")?.unwrap_or_default(),
            shorts: match t.get("shorts") {
                Some(v) => str_list(v, "captions.shorts")?,
                None => Vec::new(),
            },
        })
    }
}

/// One line for text the TOML reader refuses: the line it stopped on, and its message.
fn not_toml(text: &str, e: &toml::de::Error) -> FightFileError {
    let msg = e.message().split_whitespace().collect::<Vec<_>>().join(" ");
    match e.span() {
        Some(span) => {
            let upto = span.start.min(text.len());
            let line = 1 + text.as_bytes()[..upto].iter().filter(|&&b| b == b'\n').count();
            err(format!("line {line}"), format!("not TOML: {msg}"))
        }
        None => err("fight file", format!("not TOML: {msg}")),
    }
}

/// A word for what a TOML value is, for messages.
fn kind(v: &toml::Value) -> &'static str {
    match v {
        toml::Value::String(_) => "a text",
        toml::Value::Integer(_) => "a whole number",
        toml::Value::Float(_) => "a decimal",
        toml::Value::Boolean(_) => "true or false",
        toml::Value::Datetime(_) => "a date",
        toml::Value::Array(_) => "a list",
        toml::Value::Table(_) => "a table",
    }
}

/// A value as an error names it, on one line: a number, true or false, or a text as written; any other value by its
/// kind ("a table").
fn found(v: &toml::Value) -> String {
    match v {
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(x) => format!("{x:?}"),
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::String(s) => format!("{s:?}"),
        other => kind(other).to_string(),
    }
}

/// Every key of `t` is one of `allowed` and came in the file's format or before it. A key of an old episode's
/// timeline ([`OLD_TIMELINE`]) is refused with its own reason and the value found.
fn check_keys(t: &toml::Table, prefix: &str, allowed: &[(&str, u32)], v: Version) -> Result<(), FightFileError> {
    for (k, value) in t {
        match allowed.iter().find(|(name, _)| name == k) {
            None => {
                let field = path(prefix, k);
                if let Some((_, why)) = OLD_TIMELINE.iter().find(|(old, _)| *old == field) {
                    return Err(err(field, format!("{why} (found {})", found(value))));
                }
                return Err(err(field, "unknown setting (check the spelling)"));
            }
            Some(&(_, since)) if since > v.0 => {
                return Err(err(
                    path(prefix, k),
                    format!(
                        "not a setting of format {} fight files (it came in format {since}: a file with it says \
                         format = {since})",
                        v.0
                    ),
                ));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn required<'a>(t: &'a toml::Table, prefix: &str, key: &str) -> Result<&'a toml::Value, FightFileError> {
    t.get(key).ok_or_else(|| err(path(prefix, key), "missing"))
}

fn as_str<'a>(v: &'a toml::Value, field: &str) -> Result<&'a str, FightFileError> {
    match v {
        toml::Value::String(s) => Ok(s),
        other => Err(err(field, format!("must be a text, found {}", kind(other)))),
    }
}

/// A number: a whole number becomes the nearest `f64` (exact up to 2^53).
fn number(v: &toml::Value) -> Option<f64> {
    match v {
        toml::Value::Float(x) => Some(*x),
        toml::Value::Integer(i) => Some(*i as f64),
        _ => None,
    }
}

fn as_f64(v: &toml::Value, field: &str) -> Result<f64, FightFileError> {
    number(v).ok_or_else(|| err(field, format!("must be a number, found {}", kind(v))))
}

fn as_u64(v: &toml::Value, field: &str) -> Result<u64, FightFileError> {
    match v {
        toml::Value::Integer(i) => {
            u64::try_from(*i).map_err(|_| err(field, format!("must be a whole number from 0 up, found {i}")))
        }
        other => Err(err(field, format!("must be a whole number, found {}", kind(other)))),
    }
}

fn as_list<'a>(v: &'a toml::Value, field: &str) -> Result<&'a [toml::Value], FightFileError> {
    match v {
        toml::Value::Array(a) => Ok(a.as_slice()),
        other => Err(err(field, format!("must be a list, found {}", kind(other)))),
    }
}

fn as_table<'a>(v: &'a toml::Value, field: &str) -> Result<&'a toml::Table, FightFileError> {
    match v {
        toml::Value::Table(t) => Ok(t),
        other => Err(err(field, format!("must be a table, found {}", kind(other)))),
    }
}

fn str_list(v: &toml::Value, field: &str) -> Result<Vec<String>, FightFileError> {
    as_list(v, field)?
        .iter()
        .enumerate()
        .map(|(i, s)| as_str(s, &format!("{field}[{i}]")).map(str::to_string))
        .collect()
}

fn f64_list(v: &toml::Value, field: &str) -> Result<Vec<f64>, FightFileError> {
    as_list(v, field)?
        .iter()
        .enumerate()
        .map(|(i, x)| as_f64(x, &format!("{field}[{i}]")))
        .collect()
}

fn opt_str(t: &toml::Table, prefix: &str, key: &str) -> Result<Option<String>, FightFileError> {
    t.get(key)
        .map(|v| as_str(v, &path(prefix, key)).map(str::to_string))
        .transpose()
}

fn opt_f64(t: &toml::Table, prefix: &str, key: &str) -> Result<Option<f64>, FightFileError> {
    t.get(key).map(|v| as_f64(v, &path(prefix, key))).transpose()
}

fn opt_u64(t: &toml::Table, prefix: &str, key: &str) -> Result<Option<u64>, FightFileError> {
    t.get(key).map(|v| as_u64(v, &path(prefix, key))).transpose()
}

/// A sub-table that may be left out (its entries, sorted by name).
fn opt_table<'a>(
    t: &'a toml::Table,
    prefix: &str,
    key: &str,
) -> Result<Vec<(&'a String, &'a toml::Value)>, FightFileError> {
    match t.get(key) {
        Some(v) => Ok(as_table(v, &path(prefix, key))?.iter().collect()),
        None => Ok(Vec::new()),
    }
}

/// A pair-rule value: true or false, a number, a text, or a list of those.
fn to_value(v: &toml::Value, field: &str, top: bool) -> Result<Value, FightFileError> {
    Ok(match v {
        toml::Value::Boolean(b) => Value::Bool(*b),
        toml::Value::Integer(i) => Value::Int(*i),
        toml::Value::Float(x) => Value::Float(*x),
        toml::Value::String(s) => Value::Str(s.clone()),
        toml::Value::Array(a) => Value::List(
            a.iter()
                .enumerate()
                .map(|(i, x)| to_value(x, &format!("{field}[{i}]"), false))
                .collect::<Result<_, _>>()?,
        ),
        other => {
            let what = if top {
                "true or false, a number, a text or a list"
            } else {
                "true or false, a number or a text"
            };
            return Err(err(field, format!("must be {what}, found {}", kind(other))));
        }
    })
}

fn midi(m: i64, field: &str) -> Result<i32, FightFileError> {
    let n = i32::try_from(m).map_err(|_| err(field, format!("{m} is not a MIDI note (0 to 127)")))?;
    check_midi(n, field)?;
    Ok(n)
}
