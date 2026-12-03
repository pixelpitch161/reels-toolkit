# Composer 2, stage 1: the pilot — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** under the Composed arrangement, TRUMPET, CLARINET and TUBA play parts that the new composer writes for the
whole recorded fight (the fight map, the song plan, the writer, the performer, one player, the levels), the band plays
the middle section, kicks every heavy hit and hands the bass over phrase by phrase, with the general style guide and
the Jazz guide. It ends with a listening page of three fights, today against new, and waits for Aedan.

**Architecture:** the composer lives in `bf-content` (`composer2/`: it needs the roster, the personalities and the
theme families) and turns a recording into a `Written` score: per fighter a list of notes, each a Voice Engine 2
`Play` with a start time, a level and a kind, plus the heavy-hit times for the band and the bars where the band's own
bass plays. The score, the player and the level control live in `bf-sound` (`music/written.rs`, `music/player.rs`):
`MusicCtx::written` holds the score, `score()` calls the player once after the parts' own `play`, and the layered bed
reads the same score for its kicks and its bass. A converted fighter's `sound.rs` skips its hit-to-note code and its
solo when `ctx.writes(name)`; everything else it makes stays. The middle section is written into `ctx.harmony.chords`
before anything plays, so the band and every special-move sound follow it without knowing. Classic never sets
`MusicCtx::written` and reads none of this.

**Tech Stack:** Rust (bf-sound, bf-content, bf-harness). The throwaway sketch in
`/mnt/project-files/ballfight-studio/composition/tools/` (`sketch.py`) is the reference for the rules; nothing of it
is committed.

**Spec:** `docs/studio/2026-12-02-composer-2-design.md` (approved 2026-12-02 21:36Z). The techniques:
`docs/studio/voice-engine-2-playing.md`.

## Global Constraints

- `classic_golden` and every Classic test stay byte-identical; nothing on Classic's path reads the new code.
- The fight file's format does not change. `music_seed`, `melody_style`, `band_level`, `pinned`, `roles` keep their
  meaning (bass: the backing part is the bass line; melody: the first phrase; answer: nothing further).
- Deterministic: the same fight file, recording and app version give the same samples. No `HashMap` iteration, no
  clock, every draw from `music_seed`.
- Intensity never comes from pitch or loudness: the ramp (0 at FIGHT!, 1 at the K.O.) drives busyness and technique
  only. Each fighter's tune stays inside its idiom sheet's tune range for the whole fight.
- Levels: within one fighter's part the quietest and loudest written notes are at most 8 dB apart as heard; nothing
  more than 3 dB over that fighter's tune level, its special-move sounds on its own bus included.
- Heavy hits: 3 to 10 per fighter per fight, never two in one bar; the K.O. hit is always heavy.
- A fight with a pinned fighter or a fighter without an idiom sheet has no middle section; that fighter plays the
  1.10.0 way and the other part is written around its line. The drummer's kicks still happen.
- A check that fails corrects itself and carries on; no new check stops a render.
- Speed: a Composed build at most 25% slower than 1.10.0's for the same fight (`ballfight sound`, same machine).
- Tests in the cloud only, only what changed. The app is not installed. `projects/`, `reelkit/`, `series/` untouched.
- Claude cannot hear: every claim about the sound is a measurement, and the page says so.

## Review Focus

1. A written fighter against one that is not (pinned, not converted yet, or unpitched like DRUMS): no middle section,
   the written part avoids the other's actual line, an empty line is no clash. Test in Task 7.
2. A fighter that lands few or no hits (a one-sided fight): the first phrase goes to the other, heavy hits fall back
   to special-move hits then to its hardest ones, a fighter with no hit at all has none and still gets phrases.
   Test in Task 1 and Task 2.
3. A very short fight (the K.O. inside the first four bars): phrases are cut at the K.O., no middle section, the ramp
   does not divide by zero. Test in Task 2.
4. A fight that ends without a K.O. (`reference/fights/flute_vs_trombone/no_ko.bfrec`): the parts end where the show
   says the fight ends and there is no K.O. sound. Test in Task 1.
5. A key or scale the middle recipe cannot spell, or a chord loop of 4 against 8: every chord the plan writes parses
   (`parse_chord`) or the middle section is left out. Test in Task 2.

---

## File structure

| File | Holds |
| --- | --- |
| `bf-sound/src/music/written.rs` | `Written`, `WrittenPart`, `WrittenNote`, `NoteKind`; `MusicCtx::writes` |
| `bf-sound/src/music/player.rs` | `play_written`, `play_solo`, technique level matching, the bus leveller |
| `bf-sound/src/music/layers.rs` | kicks on heavy hits, the bass by phrase |
| `bf-sound/src/score.rs` | the two calls to the player (never under Classic) |
| `bf-content/src/composer2/mod.rs` | `write_score`: the five steps in order |
| `bf-content/src/composer2/fight_map.rs` | `FightMap`: hits, grades, light moments, special moves, the K.O. |
| `bf-content/src/composer2/guide.rs` | `Guide`, `GENERAL`, `JAZZ`, `guide_of(theme)` |
| `bf-content/src/composer2/plan.rs` | `SongPlan`: the ramp, the phrases, the middle section |
| `bf-content/src/composer2/idiom.rs` | `Idiom`, the sheets of TRUMPET, CLARINET, TUBA, `sheet(name)` |
| `bf-content/src/composer2/writer.rs` | `Note`, `write_parts` |
| `bf-content/src/composer2/performer.rs` | `perform`: written notes to played notes |
| `bf-content/src/soundtrack.rs` | `compose_into` calls `composer2::write_score` |
| `bf-content/src/fighters/{trumpet,clarinet,tuba}/sound.rs` | hit notes and solo skipped when written |
| `bf-harness/tests/composer2.rs` | the build-level tests on real fights |

### Task 1: The fight map

**Files:** create `composer2/mod.rs`, `composer2/fight_map.rs`; modify `bf-content/src/lib.rs` (`pub mod composer2`).

**Interfaces — Produces:**

```rust
pub enum Grade { Plain, Strong, Heavy }
pub struct Hit { pub t: f64, pub s16: i64, pub damage: f64, pub special: bool, pub grade: Grade, pub ko: bool }
pub struct Moment { pub t: f64, pub s16: i64 }                       // a light moment
pub struct Move { pub t: f64, pub s16: i64, pub name: String, pub secs: f64 }
pub struct FightMap { pub t_fight: f64, pub t_end: f64, pub ko: bool, pub fight16: i64, pub end16: i64,
                      pub hits: [Vec<Hit>; 2], pub lights: [Vec<Moment>; 2], pub moves: [Vec<Move>; 2] }
pub struct Reads { pub plain_hits: &'static [&'static str], pub lights: &'static [&'static str],
                   pub moves: &'static [(&'static str, f64)] }      // per fighter kind; `Reads::ANY` for a fighter without a sheet
impl FightMap {
    pub fn read(rec: &Recording, show: &Show, reads: [&Reads; 2]) -> FightMap;
    pub fn first(&self) -> Option<usize>;                            // who lands the first hit
    pub fn hits_in(&self, k: usize, a16: i64, b16: i64) -> &[Hit];
}
```

- [ ] Tests (unit, on hand-made events): a hit's `s16` is its nearest sixteenth; strong is over 1.2 times the
  fighter's median damage; heavy picks: at most 10, at least 3 when the fighter has 3 hits, one per bar (the hardest
  of the bar), the K.O. hit heavy and `ko`; a fighter whose hits are all alike gets its special-move hits; a fighter
  with no hits has none; events after the K.O. are left out; a `no_ko` show gives `ko == false` and no `ko` hit.
- [ ] Test (fixture): `episode("trumpet_vs_clarinet")` gives a fixed count of hits, heavy hits, moves and the K.O.
  sixteenth per fighter (the numbers written into the test from the first run, then frozen).
- [ ] Implement. Heavy rule: candidates are hits at or over 1.25 times the median, hardest first; fewer than 3
  candidates: the special-move hits; still fewer: the hardest three. One per bar, cap 10, the K.O. hit added.
- [ ] `cargo test -p bf-content composer2::fight_map`, commit.

### Task 2: The style guides and the song plan

**Files:** create `composer2/guide.rs`, `composer2/plan.rs`.

**Interfaces — Consumes:** `FightMap`. **Produces:**

```rust
pub struct Guide { pub name: &'static str, pub phrase_bars: usize,
    pub cells: [&'static [&'static [u8]]; 3],        // the tune's rhythm patterns per busyness level: note starts, in 16ths of a bar
    pub closes: &'static [&'static [u8]],            // the rhythms of a phrase's last bar
    pub bass: [&'static [(u8, i8)]; 3],              // the bass line per level: (16th, chord step: 0 root, 2 third, 4 fifth, 7 octave, -1 approach)
    pub middle_minor: [(i32, &'static str); 8], pub middle_major: [(i32, &'static str); 8],   // semitones over the key, chord quality
    pub grace: bool, pub turns: bool, pub left_out: &'static [Technique] }
pub static GENERAL: Guide; pub static JAZZ: Guide;
pub fn guide_of(theme: &str) -> &'static Guide;      // Family::Jazz -> JAZZ, the rest GENERAL

pub struct Phrase { pub bar: usize, pub bars: usize, pub tune: usize }
pub struct Middle { pub bar: usize, pub chords: Vec<String> }
pub struct SongPlan { pub fight_bar: usize, pub end_bar: usize, pub end16: i64, pub phrases: Vec<Phrase>, pub middle: Option<Middle> }
impl SongPlan {
    pub fn new(map: &FightMap, harmony: &Harmony, guide: &Guide, first: usize, middle: bool) -> SongPlan;
    pub fn ramp(&self, s16: f64) -> f64;             // 0 at FIGHT!, 1 at the end, clamped
    pub fn level(&self, s16: f64) -> usize;          // busyness 0, 1, 2: thirds of the ramp
    pub fn tune(&self, bar: usize) -> Option<usize>; // who has the tune in that bar
    pub fn phrase_at(&self, bar: usize) -> Option<&Phrase>;
}
```

- [ ] Tests: the ramp is 0 at `fight16`, 1 at `end16`; phrases alternate, `guide.phrase_bars` each, the first is
  `first`'s, the last is cut at the end bar; D minor with the general guide gives the middle
  `Gm Gm Dm Dm Bb7 Bb7 A7 A7`; it is 8 bars (4 under 24 fight bars: every other chord), starts on the loop boundary
  nearest the midpoint when one lies in 40% to 70%, else the nearest half-loop point, ends 4 bars or more before the
  end bar, else is `None`; `middle == false` gives `None`; a 3-bar fight has phrases and no middle; every middle
  chord of every key in `NOTE_PC` with sharps and flats and every scale in `SCALES` parses.
- [ ] Implement. Chord roots are spelled with the flats the kit's chord names use (`C Db D Eb E F Gb G Ab A Bb B`).
- [ ] `cargo test -p bf-content composer2::guide composer2::plan`, commit.

### Task 3: The idiom sheets

**Files:** create `composer2/idiom.rs`.

**Produces:**

```rust
pub enum Fits { Joined, LongBacking, Backing, LongTune, Peak, PhraseEnd, PhraseStart, Short, AnyTune }
pub enum Way { Slur, Swell, Tongue(Technique), Mute(Mute), Tech(Technique), Scoop(f64), Fall(f64), Doit(f64), Vibrato(f64) }
pub struct Use { pub way: Way, pub on: Fits }
pub enum Backing { Held, BassLine }
pub struct Idiom { pub name: &'static str, pub tune: (i32, i32), pub top: i32, pub centre: i32,
    pub backing: Backing, pub back: (i32, i32), pub fastest: f64 /* seconds a note */, pub breath: Option<f64> /* bars */,
    pub light: &'static [Use], pub middle: &'static [Use], pub heavy: &'static [Use],
    pub heavy_hit: &'static [Way], pub reads: Reads,
    pub moves_only: &'static [(&'static str, &'static str)] /* technique, why */ }
pub fn sheet(name: &str) -> Option<&'static Idiom>;   // TRUMPET, CLARINET, TUBA
pub fn ways_named(i: &Idiom) -> Vec<String>;          // every technique the sheet places or marks, by the playing doc's names
```

- [ ] Test: for each of the three, every technique `voice-engine-2-playing.md` lists for its family (the list copied
  into the test) is in `ways_named`; `tune.1 <= top`; `centre` and `back` lie inside the voice's register; a tune
  range never reaches into the top octave of a piercing instrument (`composed_parts::part_note`).
- [ ] Implement the three sheets (brass: mutes light, shake and falls middle, growl and flutter heavy; clarinet:
  subtone and soft tongue light, scoops and falls middle, growl, flutter and slap heavy; tuba: `Backing::BassLine`).
- [ ] `cargo test -p bf-content composer2::idiom`, commit.

### Task 4: The writer

**Files:** create `composer2/writer.rs`.

**Consumes:** `FightMap`, `SongPlan`, `Guide`, `Idiom`, `Personality`, `Harmony`. **Produces:**

```rust
pub enum Kind { Tune, Backing, Bass }
pub struct Note { pub s: i64, pub len: i64, pub midi: i32, pub kind: Kind, pub hit: Option<Grade>, pub damage: f64,
                  pub first: bool /* of its phrase */, pub last: bool /* of its phrase */, pub peak: bool }
pub struct Line<'a>(pub &'a dyn Fn(i64) -> Option<i32>);   // what a fighter the composer does not write sounds on a 16th
pub struct Brief<'a> { pub map: &'a FightMap, pub plan: &'a SongPlan, pub harmony: &'a Harmony, pub guide: &'a Guide,
    pub sheets: [Option<&'a Idiom>; 2], pub people: [Option<&'a Personality>; 2], pub lines: [Option<Line<'a>>; 2],
    pub bass: Option<usize>, pub lean: Style, pub seed: u64 }
pub fn write_parts(b: &Brief) -> [Vec<Note>; 2];           // empty for a fighter without a sheet
pub fn write_solo(b: &Brief, k: usize, from16: i64, bars: usize) -> Vec<Note>;
```

- [ ] Tests on `episode("trumpet_vs_clarinet")`, seeds 1 to 5, and a hand-made short fight: the same brief gives the
  same parts; no two notes in a row share a pitch; every note inside `sheet.tune` (backing inside `sheet.back`); notes
  of one fighter never overlap; no two notes of the two parts a semitone apart (mod 12) overlap for more than a 16th;
  a wind's part has a rest of an 8th or more at least every `breath` bars; nothing sounds while the fighter's own
  special-move sound plays; the share of the tune holder's hits that land on a note start is over a floor (set from
  the first run, at least 0.70); the last quarter of the fight has more tune notes per bar than the first; a tuba in
  the bass role plays `Kind::Bass` in the other's phrases and `Kind::Tune` in its own; the written part of a fighter
  facing a `Line` never clashes with it.
- [ ] Implement, in the sketch's order: per bar pick the rhythm cell of the ramp's level that meets the most hit
  weight (hit weight damage over median, a light moment a quarter), then move a note a 16th from a hit onto it and
  give a spare hit a note; lay the personality's motif shape on the cell; chord notes on beats 1 and 3; the closing
  bar walks to a chord note and rests; leaps over 8 semitones fold an octave; tritones and sevenths step aside; the
  backing part; the clash pass; the no-repeat pass last.
- [ ] `cargo test -p bf-content composer2::writer`, commit.

### Task 5: The score and the performer

**Files:** create `bf-sound/src/music/written.rs`; modify `bf-sound/src/music/mod.rs` (the module, the field
`pub written: Option<Written>`, `None` in `MusicCtx::new`); create `composer2/performer.rs`.

**Produces (bf-sound):**

```rust
pub enum NoteKind { Tune, Backing, Bass, Heavy, Restrike, Ko, Solo }
pub struct WrittenNote { pub t: f64, pub play: Play, pub cap: f64, pub db: f64 /* over the tune level */, pub kind: NoteKind }
pub struct WrittenPart { pub notes: Vec<WrittenNote>, pub solo: Vec<WrittenNote> }
pub struct Written { pub parts: BTreeMap<String, WrittenPart>, pub kicks: Vec<f64>, pub band_bass: Vec<bool> /* by bar; empty: as `hand_bass` says */ }
impl MusicCtx<'_> { pub fn writes(&self, name: &str) -> bool; }
```

**Produces (performer):**

```rust
pub struct Clock<'a> { pub s16: f64, pub swung: &'a dyn Fn(f64) -> f64 }   // 16th -> seconds, with the theme's swing
pub fn perform(notes: &[Note], k: usize, map: &FightMap, plan: &SongPlan, sheet: &Idiom, guide: &Guide, clock: &Clock) -> Vec<WrittenNote>;
pub const STRENGTHS: [f64; 4] = [0.6, 0.75, 0.9, 1.0];
pub const DB: ...;   // Backing -4, Bass -3, Tune 0, a strong hit's push +1.5, a heavy hit and the K.O. +3, a re-strike -1
```

- [ ] Tests: the share of notes carrying a showy technique (`Tech`, a scoop, a fall, a shake) is 0 in the first
  tenth of the fight, rises from the first third to the last, and is at most 0.35 in the last third; no two showy
  notes in a row; every heavy hit of the fighter has a `Heavy` (or `Ko`) note at the hit's exact time, with the
  sheet's heavy-hit ways; every tune note that starts on a strong hit has `db > 0` and an accent; a held backing note
  with an own strong hit inside it is split there and the second part is a `Restrike` at the hit's exact time; the K.O.
  hit gives the winner one `Ko` note, the last of its part; every `vel` is one of `STRENGTHS`, every `db` within
  -5 to +3; a slurred note's `slur_from` is the pitch of the note before, whose `tie` is set; a technique in
  `guide.left_out` is never used.
- [ ] Implement.
- [ ] `cargo test -p bf-content composer2::performer`, `cargo test -p bf-sound written`, commit.

### Task 6: The player and the levels

**Files:** create `bf-sound/src/music/player.rs`; modify `bf-sound/src/score.rs`.

**Produces:**

```rust
pub fn play_written(ctx: &MusicCtx, sounds: [&dyn Sound; 2], mix: &mut Mix) -> Played;   // every written part onto its fighter's bus
pub fn play_solo(ctx: &MusicCtx, winner: &dyn Sound, mix: &mut Mix) -> Played;            // the winner's written solo onto the solo bus
pub fn level_buses(ctx: &MusicCtx, sounds: [&dyn Sound; 2], mix: &mut Mix);               // the safety net, FIGHT! to the K.O.
pub fn way_level(ctx: &MusicCtx, name: &str, play: &Play) -> Result<f64, MusicError>;     // the factor that brings a note played this way to the plain note's level
pub const TUNE_GAIN: f64;   // a written tune note's place on its bus before the bus gain
```

- [ ] Tests (bf-sound testkit, a toy voice and where needed the real TRUMPET through `bf-content` in Task 7): a part
  plays the same twice; the player is not called under Classic (a Classic `score()` with `written == None` is the
  same mix as before, which `classic_golden` holds); a one-voice fighter's note ends the one before it; a note
  inside a sousaphone-style line override's span is replaced by the override's notes; a note while `DET` is set is
  detuned; `way_level` of a plain note is 1 and of a note 12 dB quieter is about 4; `level_buses` leaves a bus under
  the threshold untouched and brings a burst 9 dB over the bus's usual level to within 3 dB.
- [ ] Implement. `way_level`: once per (voice, technique, mute, strength), the note in the middle of the register,
  0.3 s, measured as `level2` measures, against the plain note of `STRENGTHS[1]`; cached in the build's state. A
  note's gain: `TUNE_GAIN * way_level * 10^(db/20)`. Tone: the part's own `colour` at the note's time, its level
  factor left aside. The leveller: 400 ms blocks every 50 ms, the usual level the median of the sounding blocks,
  anything over usual + 3 dB turned down to it with a 150 ms attack and a 600 ms release.
- [ ] `score()`: after the parts' `play_with` loop `play_written`; after `shared_events` `level_buses`; after the
  winner's `solo` `play_solo`; each only when `ctx.written.is_some()`.
- [ ] `cargo test -p bf-sound player score`, commit.

### Task 7: Into the build

**Files:** modify `bf-content/src/soundtrack.rs` (`compose_into`), `composer2/mod.rs`,
`fighters/trumpet/sound.rs`, `fighters/clarinet/sound.rs`, `fighters/tuba/sound.rs`; create
`bf-harness/tests/composer2.rs`.

**Produces:** `pub fn write_score(theme: &Theme, ctx: &mut MusicCtx, signal: &StorySignal) -> Result<(), ContentError>`:
for each fighter not pinned and with a sheet, no 1.10.0 line is composed; the map, the plan (the middle only when
both are written), the parts, the performance; the middle's chords written into `ctx.harmony.chords`;
`ctx.written = Some(..)`; a `ComposedPart` of each written fighter's tune (8 a bar) and solo, so a special-move sound
that reads the line (`line_at`, `hold_line`) reads the written tune.

- [ ] In the three `sound.rs`: the ordinary notes (trumpet: the punch notes, their octave and the ta-ka grace;
  clarinet: `jumps`; tuba: the oom and the pah) and `solo` are skipped when `ctx.writes(name)`; the hiss, the thump,
  the stun's boing, every special-move sound, the title blast, the count-in, the fall-apart, the stinger, the
  reassemble and the last bar stay.
- [ ] Tests (`composer2.rs`): a Composed TRUMPET against CLARINET builds, `ctx.written` holds both parts, the master
  is finite and passes `checks::levels`; built twice it is the same samples; with TRUMPET pinned the trumpet's notes
  are 1.10.0's (`ctx.played("TRUMPET")` as on a 1.10.0 build, the numbers frozen from the baseline binary's
  `--played`), there is no middle section and the clarinet is still written; FLUTE against TROMBONE is unchanged
  (`composed_build` passes untouched); TRUMPET against DRUMS builds (Review Focus 1); a Classic build has
  `written == None`.
- [ ] `cargo test -p bf-harness --test composer2 --test composed_build --test classic_golden`, commit.

### Task 8: The band

**Files:** modify `bf-sound/src/music/layers.rs`.

- [ ] Tests (layers' testkit): with `written.band_bass` set, the bass layer sounds in exactly the bars marked true
  and no other fight bar; with it empty, `hand_bass` decides as before; a kick time inside a fight bar adds a kick
  and a choked crash at that exact time on a kit, a clap on a percussion-only band and the chord on a band with
  neither; a kick at or after the K.O. adds nothing. (`composer2.rs`): the band's bars inside the middle section play
  the middle's chords (the bass stem's pitch classes are the chord's); a fight with the tuba in the bass role has the
  band's bass in exactly the tuba's tune bars; every heavy hit before the K.O. has a kick within a millisecond.
- [ ] Implement: `play_bar` reads `ctx.written` for the bar's kicks and the bass; `write_score` fills `kicks` (both
  fighters' heavy hits, the K.O. hit left out) and `band_bass` (true where the bass-role fighter has the tune).
- [ ] `cargo test -p bf-sound layers`, `cargo test -p bf-harness --test composer2`, commit.

### Task 9: Measure and settle

- [ ] A harness tool `bf-harness/examples/written_report.rs` (committed): for a fight file and recording, the
  per-note heard levels of each written part (the note alone, 120 Hz high-pass, RMS over its first 0.3 s), the window
  (loudest less quietest) and the most over the tune level; hits on a note start; notes per bar by quarter; technique
  share by third; the build's seconds.
- [ ] Run it on the three review fights (TRUMPET v CLARINET hot_jazz, TRUMPET v TUBA big_band_swing with the tuba on
  bass, CLARINET v TUBA boogie_shuffle). Bring the levels inside the window by the tables (`DB`, `way_level`), not by
  the leveller. Freeze the floors and caps into the tests of Tasks 4 to 6 and a levels test in `composer2.rs`
  (window at most 8 dB, at most +3 dB).
- [ ] Speed: `ballfight sound` of each review fight, 1.10.0's binary against this branch's, three runs each, the
  median. Over 25%: narrow `STRENGTHS` and the bend shapes, then measure again.
- [ ] Run the suites that cover a converted fighter under Composed and the band suites (`composed_build`, `bands`,
  `engine2_built`, `real_voices`, `melodies`, `fighter_trumpet`, `fighter_clarinet`, `fighter_tuba`,
  `classic_golden`); update what the new music changes, nothing else. Commit, push, update the pull request.

### Task 10: The listening page

- [ ] Render the three fights with 1.10.0's binary and this branch's, the same loudness, FIGHT! to just past the
  K.O.; the measured numbers of Task 9 beside each pair; a line that the clips were checked by measurement only.
- [ ] Publish the page, post it to Aedan, and wait for his review. Nothing of stage 2 starts before it.
