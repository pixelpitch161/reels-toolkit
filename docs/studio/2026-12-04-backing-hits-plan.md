# Backing hits implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Under Composed, the fighter without the tune plays quiet notes on its ordinary hits and light moments
(answers where the tune leaves room, re-strikes elsewhere), every ordinary own-turn hit gets a note, and the Music
screen gets a switch, a per-fighter level slider and a per-fighter note limit.

**Architecture:** The writer decides every added note after both parts are written: it picks at most one moment per
limit span, then writes an answer note or splits the held note into a re-strike, marking each added note with the
moment's exact time. The performer plays marked notes at the backing level plus the fighter's slider, skipping the
window floor. The fight file and the app carry the switch (`music.backing_hits`) and two new tuning numbers
(`hits`, `limit`).

**Tech Stack:** Rust, egui (bf-app), the composer in bf-content, fight files in bf-core.

**Spec:** `docs/studio/2026-12-04-backing-hits-design.md`

## Global Constraints

- Classic is untouched: `classic_golden` and the kit-parity tests stay byte-identical.
- The switch off (`music.backing_hits = false`) writes both parts exactly as today, O1 included. O1 belongs to the feature.
- Level of an added note: `BACKING` (-4 dB) + the fighter's `hits` tuning (-6 to +6, half dB), not clamped to the -5 floor.
- Note limit: one added note per `limit` sixteenths, `limit` in {8, 4, 2, 1}, default 2; "Every hit" is 1.
- Fight file: `backing_hits` written only when false; `hits` and `limit` written only when not 0 and not 2. Every earlier file keeps its bytes.
- Windows only; tests run in the cloud; only what changed is tested. Never edit projects/, reelkit/ or series/.

## Review Focus

1. A light moment and a hit in the same span: the hit wins (test in Task 2).
2. A moment inside the fighter's own special move or at/after the K.O.: nothing added (test in Task 2).
3. A pinned fighter or one without a sheet: no added notes (test in Task 2).
4. An old fight file with a `[music.tuning]` row of only `level`/`showy`/`busy`: reads with `hits = 0`, `limit = 2` (test in Task 1).
5. The switch off with a non-usual `hits`/`limit` tuning: no added notes, and the dropdown and slider shown greyed (test in Task 3).

---

### Task 1: Fight file

**Files:** Modify `studio/crates/bf-core/src/fightfile/{mod.rs,read.rs,write.rs,tests.rs}`

**Produces:** `Music::backing_hits: bool` (default true); `Tuning { level, showy, busy, hits: f64, limit: u8 }` with
a hand-written `Default` (`limit: 2`); consts `HITS_LEVEL: f64 = 6.0`, `HIT_LIMITS: [u8; 4] = [8, 4, 2, 1]`,
`HIT_LIMIT: u8 = 2`.

- [ ] Tests: `backing_hits_and_hit_tuning_round_trip` (a file with `backing_hits = false` and
  `X = { level = 0.0, showy = 0, busy = 0, hits = -2.5, limit = 4 }` reads and writes back the same bytes);
  `an_old_tuning_row_reads_with_the_usual_hits` (hits 0, limit 2, file bytes unchanged);
  `hits_and_limit_are_checked` (hits 6.5 and limit 3 are errors naming `music.tuning.X`).
- [ ] Implement: `backing_hits` key in `MUSIC_KEYS` after `band_level` (format 2); `hits`/`limit` keys in the tuning
  reader; writer prints `hits` and `limit` only when not usual, keeping today's row text when both are usual.
- [ ] `cargo test -p bf-core fightfile` passes; commit.

### Task 2: Composer

**Files:** Modify `studio/crates/bf-content/src/composer2/{writer.rs,performer.rs,mod.rs}`

**Consumes:** Task 1's `Tuning::hits`, `Tuning::limit`, `Music::backing_hits`.
**Produces:** `Brief::backing: [Option<u8>; 2]` (the limit span, `None` = off for that fighter);
`Note::tap: Option<f64>` (exact time of the moment an added note answers); `Take::hits_db: f64`.

- [ ] Tests in writer.rs: `backing_hits_answer_or_restrike_every_spared_moment` (with the limit 2, every ordinary hit
  and light moment in backing bars outside moves and before the K.O. either starts an added note or falls in a span
  that already has one; no answer starts within a sixteenth of a tune note; no added note grinds);
  `the_note_limit_holds_for_every_setting` (8, 4, 2, 1: at most one added note per span);
  `a_hit_beats_a_light_moment_in_one_span`; `switched_off_the_parts_are_todays` (parts equal to `backing: [None; 2]`
  with O1 off); `every_ordinary_own_turn_hit_gets_a_note` (outside the closing breath and moves);
  `a_bass_line_only_restrikes_and_a_drum_ghosts`.
- [ ] Implement `Writer::backing_hits(&mut self, k: usize)` (called in `write_parts` after `write()`, before
  `make_room`): moments = Plain hits + `lights_in`; one per span (hit first, then the harder); answer when the other
  fighter's tune starts no note within one sixteenth and the backing is `Held`, `Chords` or `Arp` (chord note in the
  upper half of `sheet.back`, stepping from the last answer, through `clear`; a held note it lands in stops and resumes
  when at least 3 sixteenths remain); otherwise a re-strike that splits the held note (`Held`, `Chords` keep `with`,
  `BassLine`), needing at least one sixteenth sounded; `Groove`: a ghost stroke on `kit.tick` at strength 0.3. O1: in
  `rhythm`, a landed hit is pushed regardless of `ROOM` when the fighter's `backing` is on.
- [ ] Implement in performer: a note with `tap` plays at `tap` time as `NoteKind::Restrike` (split notes) or its own
  kind (answers, ghosts), strength `STRENGTHS[0]`, no accent push, `db = BACKING + take.hits_db` with no floor clamp.
- [ ] `write_score` fills `backing` from `ff.music.backing_hits` and the tunings; a pinned or unsheeted fighter gets `None`.
- [ ] `cargo test -p bf-content composer2` and the bf-harness composer2 suites; update counts that moved; commit.

### Task 3: Music screen

**Files:** Modify `studio/crates/bf-app/src/{model/draft.rs,state/mod.rs,state/fight.rs,engine/convert.rs,screens/music.rs}`,
`studio/crates/bf-app/tests/ui/music.rs`, `studio/crates/bf-app/src/state/tests.rs`

**Consumes:** Task 1. **Produces:** `Draft::backing_hits: Option<bool>` (None = the file's own);
`FighterTuning { .., hits: f64, limit: u8 }` (serde defaults 0 and 2); `Action::SetBackingHits(bool)`;
`Action::SetTuning { side, level, showy, busy, hits, limit }`.

- [ ] Tests: state `set_tuning_keeps_hits_and_limit_in_range` (hits 7 -> 6, 3.3 -> 3.5; limit 3 -> 2);
  ui `the_backing_hits_switch_and_tuning` (switch named "Backing hits" under Band on Composed, on by default, pushes
  `SetBackingHits(false)`; a written fighter shows a "Backing hits" slider and a "Backing hit limit" dropdown with
  "1 per half note", "1 per quarter note", "1 per eighth note", "Every hit", the third chosen; both disabled while
  the switch is off).
- [ ] Implement the draft, action, convert (both ways) and screen pieces; the tuning hint line gains a sentence.
- [ ] `cargo test -p bf-app --test ui music` and the state tests pass; commit.

### Task 4: Words, speed, listening page, merge

- [ ] Guide Music section and `docs/studio/HANDOFF.md`: the switch, the slider and the limit.
- [ ] Speed: the three idea-sheet fights, `ballfight sound` before and after; within +25% of 1.10.0.
- [ ] Listening page: before/after on the three fights plus a bass-line, a drum and an arpeggio fighter backing; the
  bare-click check.
- [ ] PR #41 ready, merged into the build branch.
