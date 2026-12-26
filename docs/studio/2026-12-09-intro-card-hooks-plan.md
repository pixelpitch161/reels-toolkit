# Intro Card Hooks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The bold opening shows who asked for the fight, a question to answer, and each fighter's team and record, all opt-in through new fight-file keys.

**Architecture:** The fight file carries everything (`[picture]` keys parsed into `PictureSeeds.opening: Option<Opening>`); the picture draws only what it says. One new picture module, `bf-picture/src/bold/opening.rs`, draws the card extras (inside the glass), the countdown header, the crowd sign and the K.O. answer. The app writes the request from the draft, and resolves parts, teams and records from Settings and history each time a render or a preview starts.

**Tech Stack:** Rust workspace `studio/` (bf-core, bf-picture, bf-sound, bf-content, bf-app with egui).

**Spec:** `docs/studio/2026-12-09-intro-card-hooks-design.md`

## Global Constraints

- A fight file without `picture.opening` renders byte for byte as before (classic and bold); the font table (`font.rs`) is not changed.
- Only with the bold effects (`ff.bold()`): `FightFile::opening()` is `None` otherwise.
- No white or full-screen flashes; nothing rises in pitch; nothing names the winner before the K.O.
- All new lettering inside `SAFE` (20, 96, 340, 500) and off the button column (`x >= 300` from `y >= 290`).
- Whole-pixel moves and hard edges on the card (pixel look).
- Windows only; tests: only what changed. Known Linux-only failures (sprite sines, title gradient, camera vectors, ndimage, title_optins, ffmpeg) are not regressions.
- Commits end with the two attribution lines of this session.

## Review Focus

- A handle with characters the font lacks (emoji, accents): dropped, never a panic, never an empty plate.
- A very long handle or comment: shrunk, then cut with `..`; nothing leaves the safe zone.
- `request_pick`, `request_count` or `request_comment` without `requested_by`: ignored when drawing.
- Same-section pairing: the question names the fighters; long names fall back to scale 1.
- A fighter with no uploaded fights: `NEW`, not `0-0`.
- A draft saved before this build (no `request` field) opens with an empty request.

---

### Task 1: Fight file keys (bf-core)

**Files:** Modify `crates/bf-core/src/fightfile/{mod.rs,read.rs,write.rs,tests.rs}`, `crates/bf-core/src/show.rs`; add `opening: None` to the `PictureSeeds` literals in `crates/bf-picture/tests/picture/title_optins.rs` and `crates/bf-picture/src/title/bold/tests.rs`.

**Interfaces (produces):**
```rust
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Opening {
    pub together: bool,              // "together" in picture.opening
    pub question: bool,              // "question"
    pub requested_by: Vec<String>,   // picture.requested_by
    pub comment: String,             // picture.request_comment ("" = none)
    pub pick: Option<String>,        // picture.request_pick, one of the fighters
    pub count: u32,                  // picture.request_count (0 = not given)
    pub teams: Option<[String; 2]>,  // picture.teams
    pub records: Option<[[u32; 2]; 2]>, // picture.records, [wins, losses] left then right
}
impl Opening { pub fn pick_side(&self, fighters: &[String]) -> Option<usize>; }
// PictureSeeds gains: pub opening: Option<Opening>
impl FightFile { pub fn opening(&self) -> Option<&Opening>; } // Some only when bold
```
Keys (format 2), in canonical order after `middle`: `opening`, `requested_by`, `request_comment`, `request_pick`, `request_count`, `teams`, `records`. `opening` is a list of the words `together`, `question` (any other word is an error). Any of the other six without `opening` is an error ("needs picture.opening"). `request_pick` must be one of the fighters. Written only when `opening` is `Some`; empty parts are not written.

`Show::new`: when `ff.opening()` is `Some`, `cap_comment` reads `["WANT A FIGHT?", "*COMMENT YOUR MATCH-UP*"]`.

- [ ] Tests (fightfile/tests.rs): `the_opening_keys_round_trip` (parse a file with all seven keys, `to_toml`, parse again, equal; values as in the spec's example); `a_file_without_opening_writes_no_new_key` (to_toml of an existing fixture has none of the seven words); `request_keys_need_opening`; `an_unknown_opening_word_is_refused`; `a_pick_must_be_a_fighter`; `opening_is_none_without_bold`. show.rs: `an_opening_fight_ends_with_the_new_ask`.
- [ ] Implement; run `cargo test -p bf-core fightfile` and `cargo test -p bf-core show`; commit.

### Task 2: The drawing kit and the card (bf-picture)

**Files:** Create `crates/bf-picture/src/bold/opening.rs`; modify `bold/mod.rs` (`pub mod opening;`), `title/mod.rs`, `title/bold.rs`, `ring/mod.rs`, `crates/bf-content/src/picture.rs`.

**Interfaces (produces):**
```rust
pub struct OpeningFx { /* the Opening, the two names as drawn, the two colours, pick side */ }
impl OpeningFx {
    pub fn new(o: &Opening, names: &[String; 2], col: [[f64; 3]; 2]) -> OpeningFx;
    pub fn together(&self) -> bool;
    pub fn handle(&self) -> Option<&str>;          // first requester, cleaned
}
pub fn clean(text: &str, max: usize) -> String;   // upper case, only drawable characters, cut with ".."
pub fn mask(text: &str, scale: u32) -> Img<u8>;   // font::text_mask plus '@' and '_'
pub fn fit(text: &str, avail: i32, scales: &[u32]) -> (String, u32);
pub(crate) fn card_extras(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64, seed: u64, name_a_bottom: i32);
impl TitleCard { pub fn with_opening(self, fx: OpeningFx) -> TitleCard; } // call before into_bold
```
- `with_opening`: stores the fx; when `together`, sets the card's own `grid.title = [0, 2 * beat, 3.0 / 30.0]` (left name, VS, right name), so every slam, light, crack, ball and jolt follows.
- `bold_picture` calls `card_extras` after the sparks and before `zoom`, only while `t < g.t_doors.0` (so the extras are in the frozen glass and not in the end-of-video card).
- Blocks (only when together): 160 x up to 46 px, left fighter's at x 180..340 from `max(168, name_a_bottom + 6)`, right fighter's at x 20..180, y 388. Header strip in the fighter's colour, 22 px: `TEAM` at scale 1 then the team at scale 2, ink. Row 24 px, ink plate: `RECORD` scale 1, then `W-L` at scale 2 in gold, or `NEW` when both are 0. They slide in from their side over 0.12 s from beat 2 (`g.beat`), with a small burst of sparks.
- Bubble (only when together and a handle): centred on (180, 300), from 0.14 s to the VS slam (`g.title[1]`), dropping in 10 px over 3 frames; cream plate with ink outline, an avatar disc, the handle at scale 1, the comment at scale 2 up to 20 letters else scale 1 up to 40, and `MY PICK: NAME` in the picked fighter's dark colour. Without a comment: ink plate, gold edge, `REQUESTED BY` scale 1 gold over the handle at scale 2. At the VS slam it is gone, with a burst of cream sparks.
- `ring/mod.rs`: `PictureCtx.opening: Option<OpeningFx>` from `ff.opening()`; the card gets `with_opening` before `into_bold`. `bf-content/src/picture.rs` `title_preview` does the same.

- [ ] Tests (opening.rs): `clean_keeps_only_what_can_be_drawn` (`"@band_kid 😀é"` -> `"@BAND_KID"` trimmed); `clean_cuts_with_two_dots`; `fit_steps_down_then_cuts`; `mask_draws_at_and_underscore` (non-empty columns for `@` and `_`). title/bold/tests.rs: `a_card_without_opening_is_unchanged` (bytes of frame at 0.3 s equal with and without an all-off `with_opening`... i.e. `Opening::default()` draws nothing and moves nothing); `together_moves_vs_to_beat_three` (`word_state(beat + 0.01, 1)` is `None`, `word_state(0.11, 2)` is `Some`); `the_blocks_are_part_of_the_glass` (frozen picture differs from the one without records inside the block rect only).
- [ ] Implement; `cargo test -p bf-picture opening` and `-- bold`; render frames 5, 20, 35, 45, 52 of a test fight file and look; commit.

### Task 3: Countdown header, sign, K.O. answer (bf-picture)

**Files:** Modify `bold/opening.rs`, `ring/hud.rs` (`draw_ui`), `ring/mod.rs`.

**Interfaces:** `impl PictureCtx { pub(crate) fn opening_ui(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, card_closed: bool) }`, called in `draw_ui` after the captions.
- Header, from `t_doors.0 + 0.25` to `t_fight` (fading over the last 0.1 s), when `question`: `WHO WINS?` gold at scale 4, top at y 104 (scale 5 for its first two frames); under it an ink plate with `TEAMA OR TEAMB?` (teams, or the names when teams are absent or equal), each side in its fighter's tinted colour, scale 2 if it fits 312 px else 1. Credit plate under that (or at y 104 without the question), ink with a gold left edge, changing on the counts `g.count[0..3]`: `REQUESTED BY @A`; then `@A PICKS NAME` (edge in that fighter's colour) or `AND @B`; then `+ N MORE ASKED FOR THIS` where N = count minus the handles named; a line that does not apply keeps the one before. No requester and `question`: `COMMENT BEFORE FIGHT!`.
- Sign, from `t_fight + 0.15` to `t_glide`, hidden while the card is closed: a cream board with the first handle at scale 1 on a pole, above the head of one front-row person (rows 0 to 1) chosen once as the nearest on screen to (70, 190) at `t_fight`; it hops a pixel on the beat. Kept inside the safe zone.
- K.O. answer, from `t_ko + 1.7` to `t_ko + 3.55`, when a pick and a handle are set: plate at y 158, `CALLED IT, @A` (gold plate, ink text) when the pick won, else `NOT TODAY, @A` (pale plate), scale 2 if it fits 312 px else 1.
- Each plate is noted in the draw log (`Kind::Label`).

- [ ] Tests (ring/tests.rs or opening.rs): `credit_lines_follow_the_counts` (pure function `credit_line(o, names, pick, step) -> Option<String>` for steps 0..3 with and without pick, second handle, count); `the_question_names_the_fighters_in_one_section`; `nothing_is_drawn_without_opening` (frame bytes of the compat fight equal before and after, at a countdown frame and a K.O. frame, via the existing golden tests staying green).
- [ ] Implement; render countdown, fight and K.O. frames and look; commit.

### Task 4: Sound order (bf-sound)

**Files:** Modify `crates/bf-sound/src/score.rs`.
- When `ctx.ff.opening().is_some_and(|o| o.together)`: `a.title_blast` at t1, `b.title_blast` at t2, `bed.vs` at t3. The band hits stay at t1, t2, t3.
- [ ] Verify `ballfight sound` on a fight without opening is byte-equal before and after (hash the .wav); build one with opening; commit.

### Task 5: The app (bf-app)

**Files:** Modify `model/draft.rs` (`Request`), `model/mod.rs` (`IntroCard` settings), `model/history.rs` (`record`), `store/settings.rs`, `seam/mod.rs` (`DescribeFight.intro`, actions), `engine/convert.rs` (`build`, `draft_of`, `apply_intro`), `engine/content.rs` (`describe_as`), `engine/mod.rs`, `state/{fight.rs,queue_run.rs,history.rs,mod.rs}`, `screens/{matchup.rs,settings.rs}`, and the struct literals the compiler names.

**Interfaces:**
```rust
// model/draft.rs
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Request { pub by: String, pub comment: String, pub pick: Option<usize>, pub count: Option<u32> }
// Draft gains: #[serde(default)] pub request: Request
// model/mod.rs
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntroCard { pub together: bool, pub question: bool, pub records: bool } // Default: all true
// Settings gains: pub intro: IntroCard   (settings keys intro_together, intro_question, intro_records; missing = on)
// model/history.rs
pub fn record(&self, fighter: &str, not: (&[String; 2], Option<u64>, Option<&FightDetails>)) -> [u32; 2]; // uploaded fights with a known winner
// seam
#[derive(Clone, Debug, PartialEq, Default)]
pub struct IntroPlan { pub together: bool, pub question: bool, pub records: Option<[[u32; 2]; 2]> }
// engine/convert.rs
pub fn apply_intro(ff: &mut FightFile, plan: &IntroPlan); // only when ff.picture.opening is Some: parts, teams (bf_content::section), records
```
- `build`: a fight not opened from a file (and with no series tag) gets `picture.opening = Some(..)` with the draft's request; one opened from a file keeps its opening or lack of one, with the draft's request written into it when it has one. Handles are split on commas and spaces.
- `draft_of`: reads the request back from the file's opening.
- `job_fight_toml`: after the REMATCH step, `apply_intro` with the plan from Settings and history (this fight not counted).
- Preview: `DescribeFight` carries the plan; the card is redrawn when the request, the switches or an Uploaded tick change.
- Match-up screen: a "Request" row in the bottom strip: "Requested by" text box (hint "@handle, @handle"), "Their comment" text box, "Their pick" (Nobody / left name / right name), "How many asked" number. Actions `SetRequestBy(String)`, `SetRequestComment(String)`, `SetRequestPick(Option<usize>)`, `SetRequestCount(Option<u32>)`.
- Settings: row "Intro card" with three switches and one line of help each. Action `SetIntroCard(IntroCard)`.

- [ ] Tests: history `a_record_counts_uploaded_fights_with_a_winner`; convert `a_new_fight_carries_the_request`, `an_old_file_keeps_todays_card`, `the_request_reopens_from_the_file`, `apply_intro_fills_teams_and_records`; settings store round trip with a missing key = on; draft `a_draft_without_request_opens_empty` (serde).
- [ ] Implement; `cargo test -p bf-app` for the touched modules; commit.

### Task 6: Check and document

- [ ] Render the first 5 s and the K.O. of a requested fight to a clip (frames + ffmpeg) and stills of: no request, same section, long handle, no pick.
- [ ] `ballfight check` on the opening fight; frames of a fight without opening equal the build branch's.
- [ ] Add a section "The opening's hooks" to `docs/studio/bold-effects.md`; update the PR body; merge into the build branch.
