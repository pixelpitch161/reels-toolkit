# The desk (UI round 2 picks) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. This plan runs **Native** (superpowers:executing-plans): the thread builds every task itself, then one review of the whole branch.

**Goal:** Replace BALLFIGHT Studio's five-step shell with the desk (UR1): a recipe of six one-line sections, the video, the fights as cards and the story timeline on one screen, with Requests and To post drawers (UR2.1, UR2.7), Episodes in place of Matchups and Library, and the picked ideas US1 US2 US3 US4 US6 US11 US12 US15 US21 US23 UM4 UM5 UM8 UF1 UF24 built into it, with one Uploaded tick per video.

**Architecture:** The engine, the fight files and everything a render writes stay as they are. Four new kinds of background work join the seams: card frames, arena previews and the health lane go on the engine seam (`seam::Command`/`Event`), the requests fetch on the upkeep seam (`seam::upkeep`, through the app's update copy). The state learns desk, request, health and post logic as plain functions over `AppState`/`ViewModel`, tested without a window. The desk's screens are built beside today's shell first, each tested on its own; one task then switches the app over and retires the step screens' full-screen entry points, whose widgets the recipe sections and More panels reuse.

**Tech Stack:** Rust 1.99.1 (`studio/rust-toolchain.toml`), egui/eframe on wgpu, egui_kittest UI tests and snapshots, serde (toml, serde_json), git through `update::git::GitSource`.

**Spec:** `docs/studio/2026-12-13-desk-design.md` (the markdown copy of the approved Claude Doc https://claude.ai/artifact/U5g4zDpQ5SLPwaD13TPaEk). The desk at each of the seven steps is drawn on the round 2 page https://claude.ai/artifact/2M6ybgyqnKqXNTueD4RGT9 (UR1.1 to UR1.7); the drawers, the post panel and Episodes are the doc's pictures (also `/mnt/project-files/ballfight-studio/ui-review-2/design/`).

Paths are under `studio/crates/bf-app/` unless they start with `studio/` or `docs/`. Run every command from `studio/`.

## Global Constraints

- One Uploaded tick per video: the history row's `uploaded`, shown in To post and in Episodes. No tick per platform anywhere.
- Health words: **Fair** = at the best handicap each side wins 40 to 60% of 3,000 test fights (`BalanceStats::in_range`); **Uneven** = one side wins more than 60%; **Can't make** = no test fight fits (fit rate 0), with the reason in words; **Not in the app** = a name the roster does not know.
- Health checks run in the background, one pair at a time, on half the cores (at least 1), only while nothing balances, searches, renders or plays; each pair once per app version; kept in `config/health.toml`.
- Requests come from `requests.json` on the branch `ballfight-requests` of the update copy's `origin`, fetched at start, every 30 minutes and on Refresh; the last good copy is `config/requests.json`. Git follows `update/git.rs`'s rules: only the app's own marked copy, https or ssh, no prompt, no hook.
- Keys: R Requests, P To post, Q Queue, N next request, H Highlights, F Theatre, S star, Enter = use the selected fight or start the selected request, Ctrl+Enter = add to queue, Esc = close the drawer (then leave Theatre). No letter key acts while a text field has the keyboard. Typing a fighter's name changes a corner only while Fighters is open.
- Story tags: **Comeback** = the winner was 120 shown HP or more behind; **Photo finish** = won with 10 shown HP or less; **Back and forth** = 4 lead changes or more; **Last-second swing** = the last lead change 3 s or less before the K.O.
- Highlights: each first special [t − 0.3, t + 1.2], each lead change [t − 1.0, t + 0.8], the last 3 s [K.O. − 3, K.O.]; spans whose gap is 0.4 s or less are joined. Seed 890 of Flute vs Tuba gives 6 moments, 17.3 s.
- Card frames: the middle of the fight (halfway from the first hit to the K.O.), the last lead change, the K.O.
- Ribbons: full at the biggest lead among the pair's first 20 fits, fixed for the pair from then on, on a square-root scale; the timeline's Who leads lane uses the same scale. Before 20 fits: today's 42 engine HP.
- Layout at 1440 × 900: toolbar 40, status bar 24, recipe 330 wide from toolbar to status bar, stage column 440 wide with the video at 338 × 600, the right panel the rest, the timeline 180 tall under the stage and the right panel; drawers 810 wide over the right panel with a scrim from the recipe's edge. At 1280 × 800 (the smallest window, `tests/ui/common.rs` `MIN`) every control stays reachable.
- Look: the existing `theme/` (neutral greys, IBM Plex, dense rows). Colour belongs to fighters only, never to a state; the inverted fill is the only accent.
- Arena, mood, intro switches, captions and request fields never start balance or search; the fighters, bars and handicap do (today's `FightKey`).
- Fights, sound, pictures and the files a render writes do not change. Card frames and arena previews are drawn by the same `Picture` as the render, in every venue of `bf_core::fightfile::VENUES` and every mood of `VENUE_MOODS`.
- The app never posts anywhere: it copies text and shows files.
- Requester handles in fixtures, tests and guide pictures are invented samples, labelled as samples; never a real commenter's handle.
- Never edit `projects/`, `reelkit/` or `series/`. GUITAR and SAX never appear as fighters.
- One PR from `claude/project-thread-tezmg1` into the build branch `claude/project-thread-h102zt`, merged once it all works; not installed until asked. Gates before each commit: `cargo fmt --check`, `cargo clippy -p bf-app --all-targets -- -D warnings`, and the tests of what changed. UI tests and snapshots run on the PC (Remote Control, `F:\!Ai Stuff\InstrumentBattleMachine`), where the snapshots were made; state and engine tests run wherever is faster.

## Review Focus

1. A letter typed into a text field (Requests search, Episodes search, captions, request fields, the fighter finder) types the letter and never opens a drawer, stars a card or toggles Highlights. Test: Task 8 `letter_keys_type_into_a_focused_field`.
2. No network, no git, a developer build (not installed) or a failing fetch: the drawer keeps the last good copy, says when it was fetched and why the refresh failed, and says it once, not every 30 minutes. Test: Task 6 `a_failed_fetch_keeps_the_last_copy_and_says_so_once`.
3. A `requests.json` the app did not expect (an unknown field, an unknown kind, a row with no fight, "french horn VS trombone", "Bari Sax v. Tuba", a name the roster lacks): good rows load, a bad row is skipped and counted, unknown names make the row Not in the app. Test: Task 6 `odd_rows_load_leniently`.
4. Health work against foreground work: starting a balance, a search, a render or playback stops a running health check within a fight or two, the pair goes back to the front, and a late answer for a pair that left the list or for another app version is dropped. Tests: Task 7 `foreground_work_stops_the_health_check`, `a_late_health_answer_is_dropped`.
5. The one tick seen from three places: ticking Uploaded in the post panel shows in Episodes and makes the request Done; unticking in Episodes puts the video back in To post and the request back to Made; rendering the same fight again keeps one row and its tick. Test: Task 15 `one_tick_everywhere` (Task 5 pins the re-render, Task 13 the post panel's half).

---

## File Structure

New, under `src/`:

| File | Responsibility |
| --- | --- |
| `model/desk.rs` | `RecipeRow`, `Drawer`, `RightPanel`, `DeskView` (what the desk shows open) |
| `model/requests.rs` | `requests.json` format, `RequestRow`, fight-name matching, request states |
| `model/health.rs` | `Health`, `judge`, the reason and line words, `HealthRow`, `HealthBook` |
| `model/episodes.rs` | `EpisodeRow`, joining history rows with video folders, Episodes filters |
| `engine/frames.rs` | `CardFrames`, `ArenaPreviews`, `StopPictures` |
| `engine/health.rs` | `CheckHealth`, `StopHealth` |
| `store/requests.rs`, `store/health.rs` | the last good request list; the health book |
| `state/desk.rs` | desk actions: rows, drawers, panels, Theatre, Highlights, stars, tag filter, Escape |
| `state/pictures.rs` | which card frames and previews to ask for, and the cache |
| `state/health.rs` | the health queue and when it may run |
| `state/requests.rs` | fetch timing, starting a request, Made/Done, next request |
| `state/post.rs` | To post list, copy and show-file actions, replies |
| `screens/desk.rs` | the desk frame: regions, toolbar, keys, drawer frame and scrim |
| `screens/recipe.rs` | the six recipe sections |
| `screens/cards.rs`, `screens/more.rs` | the fight cards; the More panels |
| `screens/requests.rs`, `screens/post.rs`, `screens/queue_drawer.rs` | the three drawers |
| `screens/episodes.rs` | Episodes |
| `fixtures/desk.rs`, `fixtures/requests.rs` | view models and the sample request list (sample handles) |

Changed: `app.rs`, `model/{mod,story,history,queue,library,draft,balance,take}.rs`, `engine/{mod,search,files}.rs`, `seam/{mod,fake,sample,upkeep}.rs`, `update/git.rs`, `update/worker.rs`, `state/{mod,fight,events,seeds,queue_run}.rs`, `store/{mod,library}.rs`, `screens/{shell,timeline,stage,balance,seeds,music,render,matchup}.rs`, `widgets/ribbon.rs`, `theme/tokens.rs`, `guide.rs`, `wording.rs`, `tests/ui/*`, `tests/snapshots/*`. Retired at the switch (Task 16): the step bar, the bout bar, the five step screens' `show` entry points, `screens/matchups.rs` and `screens/library.rs` (their row and delete code moves into `screens/episodes.rs`).

---

## Phase 1: engine and data

### Task 1: Balance and search start when both corners are filled (US3)

**Files:**
- Modify: `src/state/fight.rs`, `src/state/events.rs`, `src/state/mod.rs` (`go`)
- Test: `src/state/tests.rs`

**Interfaces:**
- Produces: `AppState::refeed(&mut self, fx: &mut Vec<Effect>)` (the body of today's `settle`); `AppState::kick(&mut self, fx: &mut Vec<Effect>)`; `settle` becomes `refeed` then `kick`. `AppState::adopt_numbers(&mut self, stats: BalanceStats, fx: &mut Vec<Effect>)`: numbers for the current generation from elsewhere (Task 6), then `kick`. A flag `AppState.fighters_known: bool`, false when the fighters change, true when this generation's `FightInfo` arrives with no problem.

- [ ] **Step 1: Write the failing tests** in `src/state/tests.rs`, with the file's helpers (`app`, `fight_info`, a `sent(&fx, |c| ..)` filter):
  - `both_corners_start_the_balance`: roster and `FightInfo` for the starting draft (even handicap) → exactly one `Command::AutoBalance` for `s.generation`, no `StartSearch`.
  - `an_uneven_handicap_is_measured`: an opened draft with handicap `[0.42, 0.56]` → one `Command::Measure`, no `AutoBalance`.
  - `numbers_start_the_search`: `Event::Balanced { gen, handicap: [0.42, 0.56], stats }` → one `StartSearch` for the new generation and no `Measure`.
  - `a_stopped_balance_searches_with_the_handicap_it_has`: `Action::StopBalance` → `StopBalance` then `StartSearch`.
  - `a_failed_balance_starts_nothing_more`: `Event::BalanceFailed` → neither `StartSearch` nor `AutoBalance`.
  - `show_caption_and_request_changes_start_nothing`: `SetVenue("concert_hall")`, `SetVenueMood("red_hot")`, `SetCaption(..)`, `SetRequestBy("@sample_kid")` → no `AutoBalance`, `Measure`, `StopBalance`, `StartSearch` or `StopSearch`.
  - `nothing_starts_before_the_fighters_are_described`: roster alone → no `AutoBalance`.
- [ ] **Step 2: Run them to see them fail:** `cargo test --release -p bf-app --lib -- state::tests::` → the seven new tests FAIL.
- [ ] **Step 3: Implement.** `kick` does nothing unless `can_ask()` and `fighters_known`; with no numbers, nothing running, not measuring and not stopped it auto-balances an even handicap `[1.0, 1.0]` and measures any other; with numbers, or after the owner stopped the balance, and an `Idle` shortlist it calls `start_search`; after `BalanceFailed` it starts nothing in that generation. `Event::Balanced` sets the handicap, calls `refeed`, then `numbers`, then `kick` (never a `Measure` of its own result). `go()` no longer calls `open_balance` or `start_search`; `begin_generation` no longer restarts the search on Seeds. `FightInfo` for the current generation sets `fighters_known` and calls `kick`.
- [ ] **Step 4: Fix the existing tests** that opened Balance or Seeds to start work (`grep -n "Step::Balance\|Step::Seeds" src/state/tests.rs src/state/queue_run_tests.rs`): work now starts with the fighters.
- [ ] **Step 5: Run** `cargo test --release -p bf-app --lib -- state::` → PASS.
- [ ] **Step 6: Commit** `git commit -m "Start balance and search as soon as both corners are filled (US3)"`.

### Task 2: Story tags, highlight moments, card times and the ribbon scale (US12, UM5, UM4, US6)

**Files:**
- Modify: `src/model/story.rs`, `src/engine/search.rs` (`story_view`), `src/seam/sample.rs`, the fixtures that build a `StoryView`, `src/widgets/ribbon.rs`, `src/state/seeds.rs`, `src/state/mod.rs` (`ViewModel.ribbon`)
- Test: `src/model/story.rs` (unit), `src/widgets/ribbon.rs` (unit), `src/state/tests.rs`

**Interfaces:**
- `StoryView` gains `pub hp_x: f64` (the fight file's `hp_shown()`, set in `story_view`) and `pub lc_t: Vec<f32>` (the engine's `Story::lc_t`, seconds of the video).
- `pub enum StoryTag { Comeback, PhotoFinish, BackAndForth, LastSecondSwing }`, `StoryTag::words(self) -> &'static str` = "Comeback", "Photo finish", "Back and forth", "Last-second swing".
- `pub fn tags(s: &StoryView) -> Vec<StoryTag>` (in the enum's order); `pub fn deficit(s: &StoryView) -> f64` (the winner's biggest deficit in shown HP: winner 0 → `max(0, -min(lead)) × hp_x`, winner 1 → `max(0, max(lead)) × hp_x`, no winner → 0); `pub fn highlights(s: &StoryView) -> Vec<(f32, f32)>` (sorted, joined, clamped to `[0, t_ko]`, empty without a K.O.); `pub fn card_times(s: &StoryView) -> Option<[f32; 3]>` (None without a K.O.; the middle uses the first `lead` sample as the first hit, or `t_ko / 2` when `lead` is empty; the last lead change is `lc_t.last()`, or `0.75 × t_ko` when there is none).
- In `widgets/ribbon.rs`: `pub struct RibbonScale { pub full: f32 }`, `RibbonScale::DEFAULT` = `FULL_LEAD` (42.0), `RibbonScale::from_fits(fits: &[StoryView]) -> Option<RibbonScale>` (None for fewer than 20 fits, else the biggest `|lead|` over every fit given), `RibbonScale::fill(&self, lead: f32) -> f32` = sign × √(min(|lead| / full, 1)). Every ribbon drawing function takes a `RibbonScale` where it read `FULL_LEAD`.
- `ViewModel.ribbon: RibbonScale`: set once, from the fits of the first shortlist that holds 20 or more, kept for the pair, back to `DEFAULT` when the fighters change.

- [ ] **Step 1: Write the failing tests.**
  - `seed_890s_tags`: winner `Some(0)`, `winner_hp` 4.0, `lead_changes` 4, `lc_t` [21.2, 31.85, 37.35, 47.1], `t_ko` 50.8, `hp_x` 10.0, lowest lead −9.8 → `tags == [PhotoFinish, BackAndForth]`, `deficit` ≈ 98.0.
  - `a_comeback_needs_120_shown_hp`: lowest lead −11.9 → no `Comeback`; −12.0 → `Comeback`.
  - `last_second_swing_is_three_seconds`: last `lc_t` at `t_ko − 3.0` → swing; at `t_ko − 3.01` → none.
  - `seed_890s_highlights`: firsts at 8.53, 10.77, 21.53, 22.88, 38.58, 39.03, the `lc_t` and K.O. above → exactly (8.23, 9.73), (10.47, 11.97), (20.2, 24.08), (30.85, 32.65), (36.35, 40.23), (46.1, 50.8), within 0.001; total ≈ 17.26.
  - `no_ko_no_highlights_and_no_card_times`.
  - `card_times_are_middle_last_change_and_ko`: first lead sample at 8.53 → [29.665, 47.1, 50.8].
  - `the_scale_waits_for_twenty_fits` (19 fits → None; 20 → `full` = the biggest `|lead|`), `fill_is_a_square_root` (`full` 16: `fill(4.0)` = 0.5, `fill(-16.0)` = −1.0, `fill(40.0)` = 1.0).
  - state: `the_ribbon_scale_is_fixed_at_twenty_fits` (a later list with a bigger lead keeps it), `new_fighters_reset_the_ribbon_scale`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- story ribbon state::tests::` → the new tests FAIL to compile or FAIL.
- [ ] **Step 3: Implement** the fields, functions and scale above; update `story_view_maps_a_candidate` and every `StoryView { .. }` literal (`grep -rn "StoryView {" src tests`).
- [ ] **Step 4: Run** the same command → PASS.
- [ ] **Step 5: Commit** `"Story tags, highlight moments, card times and the pair's ribbon scale"`.

### Task 3: The player plays the highlight moments (UM5)

**Files:**
- Modify: `src/model/take.rs`, `src/preview/player.rs`, `src/state/mod.rs`
- Test: `src/preview/player.rs`, `src/state/tests.rs`

**Interfaces:**
- Consumes: `story::highlights` (Task 2).
- Produces: `TransportAction::Highlights(Option<Vec<(f32, f32)>>)`: `Some(spans)` plays only those spans in order, the sound following each jump, wrapping to the first span after the last while on; `None` plays the whole video on from the playhead. `TransportView.highlights: bool`. `Action::ToggleHighlights` (state) sends it with the loaded take's moments; a new take turns it off.

- [ ] **Step 1: Write the failing tests** (player tests use the file's `faked()`, `load`, `act` helpers): `highlights_play_only_the_moments` (spans (1.0, 2.0) and (5.0, 6.0) at 30 fps: once past 2.0 s the next frame shown is ≥ 150, and no frame in 61..150 is ever shown), `highlights_wrap_while_on` (after 6.0 s the playhead is back at frame 30), `highlights_off_plays_on_from_the_playhead`; state: `toggling_highlights_sends_the_takes_moments`, `a_new_take_turns_highlights_off`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- player:: state::tests::` → FAIL.
- [ ] **Step 3: Implement** in `Player::transport` and `tick`: the spans as frame ranges; at the end of a span seek to the next start (the same path as `ScrubTo` then play).
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Play only the highlight moments (UM5)"`.

### Task 4: Card frames and arena previews (UM4, US15)

**Files:**
- Create: `src/engine/frames.rs`, `src/state/pictures.rs`
- Modify: `src/seam/mod.rs`, `src/engine/mod.rs` (`route` and the module list in its header), `src/seam/fake.rs`, `src/state/mod.rs`, `src/state/events.rs`
- Test: `src/engine/frames.rs`, `src/state/tests.rs`

**Interfaces:**
- Consumes: `story::card_times` (Task 2).
- Produces:
  - `Command::CardFrames { gen: Gen, draft: Draft, seed: u64, times: [f32; 3] }` → `Event::CardFrames { gen, seed, frames: Vec<Frame> }` (three frames, 120 × 214, scaled from the 360 × 640 frame at `round(t × fps)`), or `Event::CardFramesFailed { gen, seed }` (no K.O., a fight that breaks off).
  - `Command::ArenaPreviews { gen: Gen, draft: Draft, seed: u64 }` → one `Event::ArenaPreview { gen, venue: String, mood: Option<String>, frame: Frame }` for each of the 13 `VENUES` (the Main Event in the draft's mood) and each other Main Event mood (17 in all), 180 × 320, at the frame of 20.0 s.
  - `Command::StopPictures`: cancels both.
  - One worker lane for both, newest request first; requests for an older generation are dropped before they start.
  - `ViewModel.pictures: PictureCache { gen: Gen, cards: BTreeMap<u64, CardPics>, arenas: BTreeMap<(String, Option<String>), Frame> }`, `enum CardPics { Asked, Ready(Vec<Frame>), Failed }`.
  - `Action::CardsShown(Vec<u64>)`: the cards panel pushes the seeds on screen each frame; the state asks only for seeds not asked yet in this generation. `Action::PreviewsWanted` (the Show section pushes it while open, Task 9) asks for the previews once per generation, with the selected seed, else the first fit, else the first of seeds 1 to 20 that makes a show.
  - The sample engine (`seam/fake.rs`) answers both with plain frames of the real sizes.

- [ ] **Step 1: Write the failing tests.** Engine (real, as `engine/takes.rs`'s tests build a draft): `card_frames_are_three_small_frames` (3 frames, 120 × 214, not one flat colour), `arena_previews_cover_every_venue_and_mood` (17 events, distinct `(venue, mood)`, `original` among them), `an_older_generation_is_dropped`. State: `only_cards_on_screen_are_asked_for`, `a_card_is_asked_for_once`, `a_new_generation_forgets_the_pictures` (and sends `StopPictures`), `previews_are_asked_for_once_per_generation`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- frames state::tests::` → FAIL.
- [ ] **Step 3: Implement** `engine/frames.rs` on `Ctx::spawn` with a cancel flag, as `engine/takes.rs` makes a picture (`convert::fight_file`, `bf_sim::run` with recording, `Show::new`, `bf_content::build_picture`, `Picture::frame_reported`); a frame the render would refuse (hull errors) is skipped, never shown. Add both commands to `every_command_is_taken_and_the_engine_keeps_answering`.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Card frames and arena previews on the engine seam"`.

### Task 5: History rows remember the video

**Files:**
- Modify: `src/model/history.rs`, `src/model/queue.rs` (`JobSpec`), `src/model/draft.rs` (`Request.fight`), `src/state/queue_run.rs`, the state code that builds a `JobSpec` (`grep -rn "JobSpec {" src/state`)
- Test: `src/model/history.rs`, `src/state/queue_run_tests.rs`, `tests/compat.rs`

**Interfaces:**
- `FightRecord` gains `#[serde(default, skip_serializing_if = "Option::is_none")] pub video: Option<VideoFacts>`; `pub struct VideoFacts { pub venue: String, pub mood: Option<String>, pub folder: Option<PathBuf>, pub winner_hp: Option<f64>, pub t_ko: Option<f64>, pub lead_changes: Option<u32>, pub tags: Vec<String>, pub request: Option<RequestLink> }`; `pub struct RequestLink { pub fight: String, pub handles: Vec<String>, pub people: u32, pub comment: String }`. Theme, tempo and handicap stay in `details`.
- `JobSpec` gains `#[serde(default)] pub facts: Option<VideoFacts>`, filled when queued from the draft, the take's story and the started request (folder empty until done).
- `History::set_video(&mut self, id: u64, facts: VideoFacts) -> bool`; on `JobUpdate::Done { folder, .. }` the row gets its facts with the folder.
- The draft's `Request` gains `#[serde(default)] pub fight: Option<String>`: the request row it came from (Task 6 sets it); `facts.request` is made from it, with the handles, `count` and comment.

- [ ] **Step 1: Write the failing tests:** `a_finished_job_records_its_video`, `old_rows_load_without_a_video`, `the_same_fight_again_keeps_one_row_and_its_tick` (record, tick, record again with new facts → one row, still uploaded, facts updated).
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- history queue_run` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same, and `cargo test --release -p bf-app --test compat` (every frozen version's files still load) → PASS.
- [ ] **Step 5: Commit** `"Keep each video's arena, story, folder and request in the history"`.

### Task 6: Requests: the file, the fetch and starting one (UF1)

**Files:**
- Create: `src/model/requests.rs`, `src/store/requests.rs`, `src/state/requests.rs`, `src/fixtures/requests.rs` (a sample `requests.json`: the 11 Dec sheet's top fights, kinds, counts and dates, with invented handles and words)
- Modify: `src/update/git.rs`, `src/update/worker.rs` (`Request::FetchRequests`), `src/seam/upkeep.rs`, `src/state/mod.rs`, `src/state/upkeep.rs` (`poll_upkeep`), `src/store/mod.rs` (`Paths::requests()` = `config/requests.json`), `src/app.rs`
- Test: `src/model/requests.rs`, `src/update/git.rs`, `src/state/tests.rs`

**The file** (the spreadsheet update writes it; unknown fields are ignored):

```json
{
  "format": 1,
  "updated": "2026-12-13T03:00:00Z",
  "requests": [
    {
      "fight": "Flute vs Tuba",
      "kind": "Rematch",
      "people": 3,
      "asks": [{ "platform": "YT", "handle": "@sample_one", "said": "the whole comment", "pick": "Tuba" }],
      "last_asked": "2026-11-08",
      "example": "the sheet's example comment",
      "notes": ""
    }
  ]
}
```

`kind` is "New", "Rematch", "Not in app yet" or "Other idea" (anything else reads as New); `platform` is "YT", "IG" or "TT"; `pick` is optional, a fighter as `fight` names it.

**Interfaces:**
- `pub struct RequestRow { pub fight: String, pub kind: RequestKind, pub pair: Pair, pub people: u32, pub asks: Vec<Ask>, pub last_asked: String, pub example: String, pub notes: String }`, `pub enum Pair { Fighters([String; 2]), Missing(String) }` (the first name the roster lacks), `pub struct Ask { pub platform: String, pub handle: String, pub said: String, pub pick: Option<usize> }`, `pub enum RequestKind { New, Rematch, NotInApp, OtherIdea }`.
- `pub fn parse_requests(json: &str, roster: &Roster) -> Result<(Vec<RequestRow>, usize), String>` (the rows and how many were skipped; Err only when the text is not that JSON at all, as a sentence); `pub fn split_fight(fight: &str) -> Option<(String, String)>` (splits on "vs", "vs.", "v" or "v." between spaces, any case); `pub fn roster_name(name: &str, roster: &Roster) -> Option<String>` (a roster entry's `display` or `name`, any case, spaces and hyphens alike: "french horn" → HORN). Rows keep the file's order (the sheet's).
- `pub enum RequestState { Open, Made { fight_id: u64 }, Done { fight_id: u64 } }`, `pub fn state_of(row: &RequestRow, history: &History) -> RequestState`: Made when a history row's `video.request.fight` (Task 5) equals the row's `fight` in any case, Done when that row is uploaded.
- Upkeep (`seam/upkeep.rs`): the trait gains `fn fetch_requests(&mut self)` (queues, never waits) and `fn requests(&self) -> Option<(u64, Result<String, String>)>` (a count that rises with each answer, and the JSON or why not). `SampleUpkeep` answers with `fixtures::requests::SAMPLE` (tests can give it any result); the live upkeep sends `Request::FetchRequests` to the update worker.
- `GitSource::fetch_requests(&self, cancel: &AtomicBool) -> Result<String, String>`: `own_copy()`, the copy's lock, `git fetch --no-tags origin +refs/heads/ballfight-requests:refs/ballfight/requests` (2 minutes at most), then `git show refs/ballfight/requests:requests.json`. No branch → "The request list is not on GitHub yet. It appears after the next spreadsheet update."
- `store::requests::{load_requests(path) -> Option<(String, u64)>, save_requests(path, json: &str) -> io::Result<()>}` (the text and when it was saved); `Effect::SaveRequests(String)`.
- `ViewModel.requests: RequestsView { rows: Vec<RequestRow>, fetched: Option<u64>, problem: Option<String>, skipped: usize, filter: RequestFilter, search: String, selected: Option<usize> }`, `pub enum RequestFilter { CanMake, NotInApp, OtherIdeas, Done }`.
- `AppState::poll_requests(&mut self, now: u64)` from `poll_upkeep`: fetches at start, every `REFRESH_EVERY` = 1,800 s, and on `Action::RefreshRequests`; a good answer replaces the rows and is saved; a failure keeps the rows and sets `problem`, with a notice only when the words differ from the last.
- `AppState::request_draft(&self, pair: &[String; 2]) -> Draft`: the draft starting that pair makes (`start_pair`'s rules), also used by Task 7's health check, so a checked handicap is the one the desk uses.
- `Action::StartRequest(usize)`: the draft from `request_draft`; `request.fight` = the row's `fight`; `request.by` = every handle joined by ", "; `request.comment` = the example (else the first ask's words); `request.pick` = the example's pick as a side; `request.count` = `people`; then the rematch rule (Task 9). `Action::NextRequest`: the first Open request, in list order, whose pair is in the roster (Task 7 also skips Can't make).

- [ ] **Step 1: Write the failing tests:** `a_sheet_row_becomes_a_request`, `names_match_shown_or_roster_names_in_any_case` ("french horn", "FRENCH HORN" and "Horn" → HORN), `odd_rows_load_leniently` (Review Focus 3: an unknown field; kind "Remix" → New; a row with no `fight` skipped and counted; "Bari Sax v. Tuba" splits; "Marimba vs Vibraphone" → `Missing("Vibraphone")`), `text_that_is_not_the_list_is_a_sentence`; git, with the local test repositories `update/git.rs` already makes: `requests_come_from_their_branch`, `a_missing_branch_says_so`, `a_working_clone_is_refused_for_requests_too`; state: `requests_are_fetched_at_start_and_every_30_minutes`, `a_failed_fetch_keeps_the_last_copy_and_says_so_once` (Review Focus 2), `starting_a_request_fills_the_draft`, `made_and_done_follow_the_history`, `next_request_skips_made_and_missing_pairs`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- requests git:: state::tests::` → FAIL.
- [ ] **Step 3: Implement** as above. In `seam/upkeep.rs`, keep the tripwire test `only_main_reaches_the_real_upkeep` passing (no new name that reaches the live upkeep outside `main.rs`).
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Fight requests from the request branch, with Made and Done (UF1)"`.

### Task 7: The health lane (UF24)

**Files:**
- Create: `src/engine/health.rs`, `src/model/health.rs`, `src/store/health.rs`, `src/state/health.rs`
- Modify: `src/seam/mod.rs`, `src/engine/mod.rs`, `src/seam/fake.rs`, `src/model/balance.rs` (serde on `BalanceStats`), `src/state/mod.rs` (`Effect::SaveHealth`, `ViewModel.health`), `src/store/mod.rs` (`Paths::health()` = `config/health.toml`), `src/app.rs` (load at start, carry out `SaveHealth`)
- Test: `src/model/health.rs`, `src/store/health.rs`, `src/state/tests.rs`

**Interfaces:**
- Consumes: `RequestsView.rows`, `Pair`, `request_draft`, `Action::StartRequest`, `Action::NextRequest` (Task 6); `adopt_numbers` (Task 1).
- Produces:
  - `Command::CheckHealth { pair: [String; 2], draft: Draft }` → `Event::Health { pair, handicap: [f64; 2], stats: BalanceStats }`, `Event::HealthFailed { pair, text }` or `Event::HealthStopped { pair }`; `Command::StopHealth`. The engine runs the same auto-balance as `engine/balance.rs` on `health_workers(ctx.workers())` = `max(1, workers / 2)` threads with its own cancel flag, never touching a foreground balance.
  - `pub enum Health { Unchecked, Checking, Fair { left_share: f64 }, Uneven { side: usize, share: f64 }, CantMake { reason: String }, NotInApp { name: String } }`; `pub fn judge(stats: &BalanceStats) -> Health`; `pub fn reason(stats: &BalanceStats) -> String`, the first that applies: no-K.O. share ≥ 0.25 → "{n}% of test fights end with no K.O."; mean lead changes below 2 → "Test fights average {x:.1} lead changes; the story needs 2."; else "No test fight ends between 49 and 53 s."; `pub fn line(h: &Health, names: [&str; 2]) -> String` → "Fair · Flute 47% / Tuba 53%", "Uneven · French Horn wins 63%", "Can't make · 41% of test fights end with no K.O.", "Not in the app · Vibraphone", "Checking", "Not checked yet".
  - `pub struct HealthRow { pub pair: [String; 2], pub version: String, pub handicap: [f64; 2], pub stats: BalanceStats, pub failed: Option<String>, pub checked: u64 }` (`failed` holds the words of a check that could not finish; such a row is Can't make with those words), `pub struct HealthBook { pub rows: Vec<HealthRow> }` with `get(&self, pair: &[String; 2], version: &str) -> Option<&HealthRow>` and `put(&mut self, row: HealthRow)` (one row per pair).
  - `pub fn health_of(row: &RequestRow, book: &HealthBook, running: Option<&[String; 2]>, version: &str) -> Health`: Not in the app for a missing name, Checking while its pair runs, `judge` of this version's row, else Unchecked.
  - `store::health::{load_health(path) -> (HealthBook, Option<Notice>), save_health(path, &HealthBook) -> io::Result<()>}`; `Effect::SaveHealth(HealthBook)`.
  - `StartRequest` with a health row for this version takes its handicap and calls `adopt_numbers(stats)`, so the search starts at once; `NextRequest` skips Can't make.
  - `AppState::health_tick(&mut self, fx: &mut Vec<Effect>)`, called where `settle` is and from `player_view` when playing changes: while nothing is busy (no balance running or measuring, the shortlist not `Searching`, no job rendering, not playing) and no check runs, it sends `CheckHealth` for the first request in list order whose pair is in the roster and has no row for `env!("CARGO_PKG_VERSION")`; when work starts while a check runs, it sends `StopHealth`. `Health` → `put` and `SaveHealth`; `HealthStopped` → the pair goes back to the front; `HealthFailed` → a Can't make row with the words as its reason; an answer for a pair no longer listed, or that arrives after the version changed, is dropped.
  - `ViewModel.health: HealthView { book: HealthBook, running: Option<[String; 2]>, done: usize, total: usize }` (the toolbar and status bar show "Checking request health 3 of 75").

- [ ] **Step 1: Write the failing tests:** `judge_splits_fair_uneven_and_cant_make` (win share 0.47 → Fair; 0.63 → Uneven side 0 at 0.63; 0.26 → Uneven side 1 at 0.74; fit rate 0 → Can't make), `reasons_read_plainly` (no-K.O. 0.41 → "41% of test fights end with no K.O."), `health_round_trips`, `an_unreadable_health_file_is_a_notice_and_an_empty_book`, `health_checks_wait_for_quiet`, `foreground_work_stops_the_health_check` (Review Focus 4: a balance, a search, a job and playback each send `StopHealth`; `HealthStopped` puts the pair first), `a_late_health_answer_is_dropped`, `each_pair_is_checked_once_per_version` (a "1.25.0" row is checked again under "1.26.0"), `health_workers_are_half_and_at_least_one`, `a_checked_request_goes_straight_to_the_search` (a row for this version → `StartSearch`, no `AutoBalance`), `next_request_skips_cant_make`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --lib -- health state::tests::` → FAIL.
- [ ] **Step 3: Implement** as above.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Check each request's health in the background (UF24)"`.

---

## Phase 2: the desk, built beside today's shell

Each screen here is a function `show(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>)` (plus what it lays out), tested in `tests/ui/` with `common::widget_harness` on `fixtures::desk` view models, while the app still runs the step shell. Task 16 switches the app over.

### Task 8: The desk frame, toolbar and keys (UR1)

**Files:**
- Create: `src/model/desk.rs`, `src/state/desk.rs`, `src/screens/desk.rs`, `src/fixtures/desk.rs`, `tests/ui/desk.rs`
- Modify: `src/state/mod.rs` (actions, `ViewModel.desk`), `src/theme/tokens.rs`, `src/screens/mod.rs`, `tests/ui/main.rs`

**Interfaces:**
- `pub enum RecipeRow { Request, Fighters, Show, Balance, Music, Caption }` (that order), `pub enum Drawer { Requests, ToPost, Queue }`, `pub enum RightPanel { Cards, Roster { side: usize }, More(RecipeRow) }`.
- `pub struct DeskView { pub open: Option<RecipeRow>, pub drawer: Option<Drawer>, pub right: RightPanel, pub theatre: bool, pub stars: BTreeSet<u64>, pub tag: Option<StoryTag>, pub starred_only: bool, pub find: String }`, in `ViewModel.desk`; stars and the tag filter are forgotten when the fighters change.
- Actions: `OpenRow(Option<RecipeRow>)` (one open at a time), `OpenDrawer(Drawer)` (toggles), `CloseDrawer`, `More(RecipeRow)`, `BackToFights`, `Theatre(bool)`, `ToggleHighlights` (Task 3; the flag is the transport's), `Star(u64)`, `StarSelected`, `TagFilter(Option<StoryTag>)`, `StarredOnly(bool)`, `Escape` (closes the drawer, else leaves Theatre, else closes More).
- `screens::desk::show(ui, vm, picture: Option<&TextureHandle>, out) -> DeskLayout`, `pub struct DeskLayout { pub toolbar: Rect, pub recipe: Rect, pub stage: Rect, pub right: Rect, pub timeline: Rect, pub status: Rect, pub drawer: Option<Rect> }`; `screens::desk::keys(ctx: &Context, vm: &ViewModel, out: &mut Vec<Action>)`.
- Tokens: `RECIPE_W = 330.0`, `STAGE_COL_W = 440.0`, `DESK_TIMELINE_H = 180.0`, `DRAWER_W = 810.0`, `RECIPE_ROW_H = 38.0`.
- Toolbar: left the tabs "Desk", "Episodes", "Settings"; right the buttons "Requests {n}" (R; the open requests whose pair is in the app), "To post {n}" (P; Task 13's `to_post` count), "Queue {n}" (Q; jobs waiting or rendering) with their key caps, and what runs in the background in one muted line ("Balancing", "Searching 612 checked · 41 fit", "Checking request health 3 of 75"). Before the switch the tabs push today's `Go` actions.
- Status bar: today's status words on the left; on the right what the background checks are doing ("Request health: 12 of 75 checked").
- Keys: as Global Constraints. Letters only when `!ctx.wants_keyboard_input()`; Esc and Ctrl+Enter also from a field. Enter with the Requests drawer open starts its selected request; otherwise it uses the selected fight.

- [ ] **Step 1: Write the failing tests** in `tests/ui/desk.rs` (hold `common::gpu()` first): `the_desk_has_the_reference_measurements` (1440 × 900: toolbar 40 tall, recipe x 0 to 330 from y 40 to 876, stage x 330 to 770, right x 770 to 1440, timeline 180 tall ending at y 876, status 24), `the_desk_at_the_smallest_window` (1280 × 800: the same recipe and stage widths, the right panel at least 500 wide), `the_toolbar_names`, `letter_keys_open_drawers_and_esc_closes`, `letter_keys_type_into_a_focused_field` (Review Focus 1: focus the Requests search, type "rpqhfsn" → the field holds it, the drawer is still Requests, nothing starred, Highlights off, no request started), `f_and_esc_toggle_theatre`; state: `escape_closes_the_drawer_then_theatre_then_more`, `one_row_open_at_a_time`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- desk::` and `cargo test --release -p bf-app --lib -- state::tests::` → FAIL.
- [ ] **Step 3: Implement** the frame with egui panels in this order: toolbar top, status bottom, recipe left (full height between them), timeline bottom, stage left, right panel central; the drawer as an `Area` over the right panel (x from `right.max.x − DRAWER_W`) with a scrim over the stage, right panel and timeline. Regions other than the frame draw placeholders until Tasks 9 to 15 fill them.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"The desk frame, toolbar and keys (UR1)"`.

### Task 9: The recipe sections (US4, US15, US21, US23, US2)

**Files:**
- Create: `src/screens/recipe.rs`, `tests/ui/recipe.rs`
- Modify: `src/screens/matchup.rs`, `src/screens/balance.rs`, `src/screens/music.rs`, `src/screens/render.rs` (make the pieces the recipe needs `pub(crate)` functions), `src/model/draft.rs`, `src/state/mod.rs`, `src/state/fight.rs`, `src/state/tests.rs`

**Interfaces:**
- Consumes: `DeskView`, `Health`, `PictureCache`, `RequestsView`, `story::*`.
- A closed row is one line: chevron, name (76 wide), and its summary right-aligned and cut with "…": Request "@a, @b +3 · 5 asked" (or "Nobody"), Fighters "Flute vs Tuba", Show "Main Event · Purple · REMATCH", Balance the health line or "Balancing 12 of 29", Music "{theme} · {bpm} bpm", Caption "3 captions ready" or "Captions edited".
- Opened: **Request**: who asked, each ask as "@handle (YT): words" (clicking one puts its words in the opening), pick and count, all still editable as today. **Fighters**: the two corners, Swap, and a find field: typing filters the roster in the right panel (`RightPanel::Roster { side }`, matches on shown name, then roster name, then section) and Enter puts the first match in the corner being changed (US4). **Show**: the arena as pictures of this pair (`PictureCache.arenas`, grey boxes while drawn), the Main Event's moods as pictures, the intro switches, REMATCH, damage-number size and frame rate for this video. **Balance**: the health line and the win split; More opens the full controls. **Music**: theme (moved here from Match-up: the one place it is set), tempo, Re-roll and the levels-check line; More opens fine tuning. **Caption**: the three captions, each with Copy (US2); More opens the output folder, file name and encoding. "Add to queue" with its Ctrl+Enter cap sits at the recipe's foot.
- Per-video show choices: `Draft` gains `#[serde(default)] pub show: Option<ShowChoices>`, `pub struct ShowChoices { pub rematch_text: bool, pub intro: IntroCard, pub number_size: u32, pub frame_rate: FrameRate }`; `ViewModel::show_choices(&self) -> ShowChoices` = the draft's, else Settings' (the defaults); the take, the title card and the job read it instead of Settings. Changing one never starts new work.
- Rematch (US21): when the pair has an uploaded fight (`History::has_uploaded`), starting it (a request, or the fighters) takes the last uploaded fight's arena, mood (`video`) and theme (`details`), REMATCH on, and Show reads "Last time: {winner} won, in {arena}".
- A pair that will not work (US23): when the health is Uneven or Can't make, or a finished search found no fit, one line under Fighters says so with two buttons: "Make it anyway" (`filters.show_outside = true`) and "Also accept 1 lead change" (`filters.min_lead_changes = 1`).

- [ ] **Step 1: Write the failing tests:** `each_row_opens_alone`, `closed_rows_say_what_is_chosen`, `typing_a_name_finds_a_fighter` ("tub" with the right corner open → TUBA listed first; Enter puts it in the right corner), `the_arena_pictures_pick_the_arena`, `a_rematch_keeps_the_last_arena_and_theme` (state), `an_uneven_pair_offers_two_ways_out`, `copy_puts_the_caption_on_the_clipboard` (the frame's platform output carries the caption text), `show_choices_are_per_video_with_settings_as_defaults` (state), `the_recipe_fits_the_smallest_window` (every control reachable at 1280 × 800 with the Request row open on 40 asks and a 600-character comment).
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- recipe::` and `cargo test --release -p bf-app --lib -- state::tests::` → FAIL.
- [ ] **Step 3: Implement**, reusing the step screens' widgets rather than copying them.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"The recipe: request, fighters, show, balance, music and caption"`.

### Task 10: The right panel: fight cards and More (UM4, US12, US6)

**Files:**
- Create: `src/screens/cards.rs`, `src/screens/more.rs`, `tests/ui/cards.rs`
- Modify: `src/screens/seeds.rs` (filters as a reusable piece), `src/screens/balance.rs`, `src/screens/music.rs`, `src/screens/render.rs`

**Interfaces:**
- Consumes: `Shortlist`, `PictureCache`, `RibbonScale`, `DeskView`, `story::tags`.
- Cards: a header "Fights" with "{fits} fit of {checked} checked" and the chips "All {n}", "Comeback {n}", "Photo finish {n}", "Back and forth {n}", "Last-second {n}", "Starred {n}"; two columns when the panel is 640 wide or more, else one. A card: its three frames (grey while drawn, none when they failed), "{Winner} wins by {hp} HP · K.O. {m:ss.s}", its tags, its ribbon on the pair's scale, and a star. Click selects it (its take loads, as today's `SelectSeed`); Enter uses it (`UseSeed`); S stars the selected card. The panel pushes `CardsShown` with the seeds on screen. While balancing: "Balancing, then the search starts". Fights outside the beat sheet show under their own heading when `show_outside` is on.
- More: `RightPanel::More(row)` shows that row's full controls with "Back to fights" at the top: Balance (handicap fields, Measure, series handicap, full numbers), Seeds filters (winner, K.O. window, lead changes, ability, outside fights) under Fighters' More, Music (arrangement, chord loop, parts, tunings, pins), Caption (folder, file name, encoding).

- [ ] **Step 1: Write the failing tests:** `cards_show_frames_tags_and_ribbon`, `tag_chips_filter_the_cards`, `s_stars_the_selected_card_and_starred_filters`, `enter_uses_the_selected_fight`, `only_cards_on_screen_ask_for_frames`, `more_opens_the_full_balance_controls`, `one_column_in_a_narrow_panel`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- cards::` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Fight cards with frames, story tags and the pair's ribbon"`.

### Task 11: The timeline and Theatre (UM5, US6)

**Files:**
- Modify: `src/screens/timeline.rs`, `src/screens/stage.rs`, `src/model/take.rs`, `src/preview/player.rs`, `src/engine/takes.rs`
- Test: `tests/ui/timeline.rs`, `src/preview/player.rs`, `src/engine/takes.rs`

**Interfaces:**
- `timeline::show` takes `desk: bool` until the switch. On the desk the transport row holds play, time, "Highlights" (H), "Theatre" (F), "Loop", "Safe zone"; with Highlights on it says "Highlights: {n} moments, {s} s of {ko} s". The lanes: Highlights (the moments as bars), the left fighter's moves, Who leads (the ribbon on `vm.ribbon`), the right fighter's moves. While the Music row is open the music lanes of today's Music screen follow, and the timeline grows to `DESK_TIMELINE_MUSIC_H = 300.0`.
- Theatre: the stage takes the window between the toolbar and the timeline; F or Esc leaves.
- A music lane heard alone: clicking a lane's name plays only that lane, clicking it again plays the mix. `AudioTake` gains `stems: Vec<(String, Arc<[[f32; 2]]>)>` (keyed by lane name), kept for the newest take only (a kept older take drops them, as the f64 master is dropped today); `TransportAction::Solo(Option<String>)` switches the sound at the playhead; a new take ends the solo.

- [ ] **Step 1: Write the failing tests:** `the_highlights_lane_matches_the_moments`, `music_open_shows_the_lanes`, `theatre_fills_the_window`, `a_soloed_lane_plays_its_stem` (player, fake audio: the samples started are the stem's), `kept_takes_drop_their_stems` (engine/takes.rs); update `timeline_story` to the desk's lanes.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- timeline::` and `cargo test --release -p bf-app --lib -- player:: takes::` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same commands → PASS (refresh `timeline_story.png` on the PC with `UPDATE_SNAPSHOTS=1`).
- [ ] **Step 5: Commit** `"Timeline: Highlights, Theatre, the pair's lead scale and music lanes"`.

---

## Phase 3: drawers and Episodes

### Task 12: The Requests drawer (UR2.1, UF1, UF24)

**Files:**
- Create: `src/screens/requests.rs`, `tests/ui/requests.rs`
- Modify: `src/state/requests.rs` (filters, search, selection, drag)

**Interfaces:**
- Consumes: `RequestsView`, `HealthView`, `state_of`, `Health::line`.
- Header: "Requests", "Updated {time ago}", Refresh, and the problem line when there is one. Filters: "Can make {n}", "Not in the app yet {n}", "Other ideas {n}", "Done {n}"; a search by fighter or handle (`Action::RequestSearch(String)`).
- A row: the pair as fighter chips in their colours, New or Rematch, "{n} asked · last {date}", the health line; Made rows say Made; Done rows show only under Done. The selected row opens: each ask as "@handle (YT): words" with the pick, the rematch line, and "Make this video" with its Enter cap. Dragging a row onto the desk starts it as well.

- [ ] **Step 1: Write the failing tests:** `requests_list_most_asked_first_with_health`, `filters_and_search`, `enter_starts_the_selected_request`, `a_long_comment_wraps_at_the_smallest_window`, `done_requests_leave_the_list`, `the_problem_line_shows_the_last_copys_age`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- requests::` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"The Requests drawer with each request's health"`.

### Task 13: The To post drawer and the post panel (UR2.7, UM8, US2, US11)

**Files:**
- Create: `src/screens/post.rs`, `src/state/post.rs`, `tests/ui/post.rs`
- Modify: `src/engine/files.rs` (`Command::RevealFile`), `src/seam/mod.rs`, `src/seam/fake.rs`, `src/store/library.rs` and `src/model/library.rs` (post texts from each video's fight file)

**Interfaces:**
- `Command::RevealFile { path: PathBuf }`: Explorer with the file selected (`explorer.exe /select,"<file>"` through the module's `desktop` functions); only a file that is there, else a `Problem` in words.
- `LibraryEntry` gains `post: Option<PostTexts>`, `pub struct PostTexts { pub youtube_title: String, pub youtube_description: String, pub instagram: String, pub tiktok: String }`, read by the scan from the folder's fight file: YouTube = `shorts[0]` and `shorts[1]` with `shorts[2]` under it; Instagram = the caption, a blank line, the Instagram tags (exactly `caption.txt`); TikTok = the caption, a blank line, the TikTok tags.
- `pub fn to_post(history: &History, library: &[LibraryEntry]) -> Vec<u64>`: rows with a folder on disk and `uploaded == false`, newest first.
- The panel: the cover, then YouTube ("Copy title", "Copy description": YouTube takes them in two boxes, so its row has two copies; my call within the design), Instagram ("Copy caption"), TikTok ("Copy caption"), each with "Show file" (every Copy also shows the file); one "Uploaded" tick (`SetUploaded`); "Tell the people who asked": one line per handle, "@handle your Flute vs Tuba rematch is up!" (a New request: "… fight is up!"), each with "Copy reply"; "Next request" with its N cap.

- [ ] **Step 1: Write the failing tests:** `to_post_lists_unticked_videos_newest_first`, `copy_caption_copies_and_shows_the_file`, `ticking_uploaded_takes_it_off_to_post_and_makes_the_request_done`, `replies_name_each_handle`, `the_post_texts_come_from_the_fight_file`, `reveal_file_only_shows_a_file_that_is_there`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- post::` and `cargo test --release -p bf-app --lib -- post library files::` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"To post: copy each caption, one Uploaded tick, replies and next request"`.

### Task 14: The Queue drawer

**Files:**
- Create: `src/screens/queue_drawer.rs`, `tests/ui/queue_drawer.rs`
- Modify: `src/screens/render.rs` (the queue list and its controls as a reusable piece)

**Interfaces:** the render queue as today (jobs, progress, check lines, pause and resume, cancel, open folder), in the drawer; the check lines wrap instead of ending in "…" (US1).

- [ ] **Step 1: Write the failing tests:** `q_opens_the_queue_with_its_controls`, `check_lines_wrap`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- queue_drawer::` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"The Queue drawer"`.

### Task 15: Episodes (in place of Matchups and Library)

**Files:**
- Create: `src/model/episodes.rs`, `src/screens/episodes.rs`, `tests/ui/episodes.rs`
- Modify: `src/state/history.rs` (selection, filters, delete as today), `src/state/mod.rs`

**Interfaces:**
- `pub struct EpisodeRow { pub id: Option<u64>, pub fighters: [String; 2], pub title: String, pub winner: Option<String>, pub winner_hp: Option<f64>, pub seed: Option<u64>, pub venue: Option<String>, pub theme: Option<String>, pub made: u64, pub asked: Option<u32>, pub uploaded: bool, pub folder: Option<PathBuf> }`; `pub fn episodes(history: &History, library: &[LibraryEntry]) -> Vec<EpisodeRow>`: history rows newest first; a row with no `video.folder` takes a Library folder of the same title and seed; a folder no row claims becomes a row with `id: None` (ticking it records it with `History::record_with` from its fight file).
- `pub enum EpisodeFilter { All, NotUploaded, AskedFor, ThisWeek }` (This week = made in the last 7 days); search by fighter, seed or handle.
- Columns: cover, pair, winner and HP left, seed, arena · theme, made, asked, Uploaded. Double-click or Enter reopens the fight on the desk; right-click gives Rematch, Post (opens To post on it), Show file, Delete (today's question; then the row, and the folder as the Library's Delete does). Side panel: story (winner, K.O., lead changes, tags), show (arena, mood, theme, REMATCH), who asked, the folder.

- [ ] **Step 1: Write the failing tests:** `episodes_join_history_and_folders`, `one_tick_everywhere` (Review Focus 5: tick in the post panel → off To post, ticked in Episodes, request Done; untick in Episodes → back in To post, request Made), `not_uploaded_filter`, `asked_for_and_this_week`, `search_finds_a_fighter_seed_or_handle`, `the_27_old_episodes_stay`, `delete_asks_then_removes_the_row_and_folder`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- episodes::` and `cargo test --release -p bf-app --lib -- episodes` → FAIL.
- [ ] **Step 3: Implement**, moving the row and delete code from `screens/matchups.rs` and `screens/library.rs`.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Episodes: every fight made, one Uploaded tick, Not uploaded filter"`.

---

## Phase 4: the switch, words, guide and merge

### Task 16: Switch the app to the desk

**Files:**
- Modify: `src/model/mod.rs` (`View`), `src/app.rs`, `src/screens/shell.rs`, `src/state/mod.rs` (`go`, `ViewModel.step` goes), `src/fixtures/*.rs`
- Delete: the step screens' `show` entry points and their full-screen tests and snapshots (`matchup_*`, `balance_*`, `seeds_*`, `music_*`, `render_*`, `library_*`, `matchups_*`, `shell_1440x900`, `real_matchup_1440x900`), `screens/matchups.rs`, `screens/library.rs`
- Test: `tests/ui/flows.rs`, `tests/ui/shell.rs`, `tests/ui/small_window.rs`, `tests/ui/real.rs`, `tests/ui/smoke.rs`, `tests/ui/wording.rs`

**Interfaces:** `pub enum View { Desk, Episodes, Settings }`; `app.rs`'s `panels` draws `screens::desk::show` for `View::Desk`, `screens::episodes::show` and `screens::settings::show` under the same toolbar and status bar; `ShellLayout` becomes `DeskLayout`; the step keys 1 to 5 and the bout bar go.

- [ ] **Step 1: Port the tests:** flows drive the desk (pick a request, a card, add to queue, post, tick); `every_control_fits_the_smallest_window` covers the desk with each row open, each drawer, Episodes and Settings; the real-roster check of fighter and theme counts moves to the Fighters roster; new snapshots `desk_1440x900`, `desk_1280x800`, `desk_music_1440x900`, `requests_1440x900`, `post_1440x900`, `queue_1440x900`, `episodes_1440x900`, `episodes_1280x800`, `real_desk_1440x900`.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui` on the PC → FAIL where the old shell is expected.
- [ ] **Step 3: Implement** the switch.
- [ ] **Step 4: Run** on the PC with `UPDATE_SNAPSHOTS=1` for the new snapshots, look at each new PNG, then again without it → PASS.
- [ ] **Step 5: Commit** `"Switch the app to the desk"`.

### Task 17: The words (US1) and the guide

**Files:**
- Modify: `src/screens/render.rs` (the header at today's line 88), `src/screens/more.rs` (Balance's series-handicap line on its own row, clear of the numbers box), `src/wording.rs`, `src/guide.rs`
- Test: `tests/ui/wording.rs`, `tests/guide.rs`

**Interfaces:** the header says "The checks fix what they find and say so here." (never that a failed check stops a video); the guide is rewritten for the desk (making a video in the seven steps, the drawers, Episodes, the keys card) with new pictures from `--guide-pictures`, the requester handles in them samples.

- [ ] **Step 1: Write the failing tests:** `no_words_say_a_check_stops_a_video` (no screen or guide text contains "stops that video"), `the_series_line_sits_clear_of_the_numbers`, the guide's section names.
- [ ] **Step 2: Run** `cargo test --release -p bf-app --test ui -- wording::` and `--test guide` → FAIL.
- [ ] **Step 3: Implement**, then make the guide pictures on the PC (`ballfight-studio --guide-pictures <dir> --data-dir <temp>`) and look at them.
- [ ] **Step 4: Run** the same commands → PASS.
- [ ] **Step 5: Commit** `"Words for the checks, and the guide for the desk (US1)"`.

### Task 18: Check the whole branch and merge

- [ ] **Step 1:** On the PC: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo test --release -p bf-app`, `cargo test --release -p bf-app --test compat`. Rerun alone any of the five update/search tests HANDOFF names as slow under load before calling it a failure.
- [ ] **Step 2:** Start the real app on the PC once, make one video from a request through to the Uploaded tick, and look at each screen at 1440 × 900 and 1280 × 800.
- [ ] **Step 3:** One review of the whole branch (superpowers:requesting-code-review), fixing what it finds.
- [ ] **Step 4:** Push `claude/project-thread-tezmg1`, open the draft PR into `claude/project-thread-h102zt` (description ends with the session's attribution lines), mark it ready and merge it. Do not install.
- [ ] **Step 5:** Offer the spreadsheet update's change on a skill card (`propose_skills`, edits to `fight-request-sheet-update`'s SKILL.md): after the sheet is rewritten, write the Requests tab to `requests.json` in the format of Task 6 and push it alone to the branch `ballfight-requests` (the first run makes the branch). Until Aedan saves it and runs an update, the drawer says the list is not on GitHub yet.
- [ ] **Step 6:** Note the merge, the PR and what Aedan sees at the next install in project memory (`/channel_private/ui-redesigns-round2.md`, and the RULES install line when it is installed).
