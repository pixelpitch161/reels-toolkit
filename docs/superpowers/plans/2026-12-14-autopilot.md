# The autopilot (UR3) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. This plan runs **Native** (superpowers:executing-plans): the thread builds Phase 1 itself, five helper lanes build Phase 2 in parallel worktrees (Aedan asked for helpers wherever they speed the work up), the thread builds Phase 3, then one fresh review of the whole branch.

**Goal:** Add the autopilot (UR3) beside the desk: plan a run from the request list, find three different fights per pair in the background, pick them on a review wall with 1, 2 or 3, render at the run's time (now, when the PC is idle, or tonight), and leave a summary and posting days in To post. No uploads.

**Architecture:** The engine gains a finding lane (`engine/finder.rs`: the health check's handicap or a balance, then a search, for one pair at a time on half the threads), title cards for the run plan, wall takes that never replace each other or the desk's take, and opening a video with the PC's own player. The queue learns holds (a time, or the PC idle). The state learns the run (`state/autopilot.rs`), the wall (`state/review.rs`) and timing (`state/timing.rs`) as plain functions over `AppState`, tested without a window; the run is kept in `config/autopilot.toml`. The app gets three more preview players for the wall with the sound moving between them, and two Windows calls (idle time, keeping the PC awake). Two toolbar views, Autopilot and Review, draw it.

**Tech Stack:** Rust 1.99.1 (`studio/rust-toolchain.toml`), egui/eframe 0.37 on wgpu, egui_kittest UI tests and snapshots, serde (toml), chrono, windows-sys 0.61.2 (three more features: `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_SystemInformation`, `Win32_System_Power`).

**Spec:** `docs/studio/2026-12-14-autopilot-design.md`, the markdown copy of the Claude Doc https://claude.ai/artifact/9C6FRiaN762cfaS2UxckYr, approved by Aedan 2026-12-14 15:56Z ("Build it as written": no uploads). Its pictures: `/mnt/project-files/ballfight-studio/ui-review-2/design-ap/AP_1.jpg` to `AP_6.jpg` (plan, run plan, running, wall, summary, To post).

Paths are under `studio/crates/bf-app/` unless they start with `studio/` or `docs/`. Run every command from `studio/`. UI tests run under `xvfb-run -a -s "-screen 0 1600x1000x24"`; `UPDATE_SNAPSHOTS=true` rewrites the pictures that differ.

## Global Constraints

- Toolbar, left to right: Desk, Autopilot, Review (with the number of pairs waiting on the wall), Episodes, Settings; Update and the drawers' Requests R, To post P, Queue Q stay on the right as today.
- How far it may go (the trust dial): **Find fights, I pick** (the default), **Render the best**, **Ready to post**. Render the best picks the first fight of the pair's ranked list (the one the desk's cards list first). Ready to post also gives each video a posting day. With those two nothing waits on the wall.
- When the renders run: **Now**; **When the PC is idle**: after 10 minutes with no mouse or keys anywhere on the PC (a video rendering when you come back finishes, the next waits); **Tonight at 2:00 AM** (the time can be changed). Finding always starts at Start. Videos queued from the desk render at once, before any held run video.
- The usual run starts as: Find fights, I pick; Tonight at 2:00 AM; 3 pairs; Start by itself Off. "Save as my usual run" keeps the dial, When and the number ticked. Start by itself: **Off**, **When the PC is idle**, **Every night at 1:00 AM**; at most one self-started run a day.
- The plan lists the open requests (no video made for them yet) in the request list's order. The first 3 (the usual count) that are Fair come ticked; Uneven ones come unticked with their health line; Unchecked and Checking ones can be ticked; Can't make and Not in the app are listed with why and cannot be ticked; Other ideas are not listed. Any pair can be added by typing two fighters.
- House rules: **Arena** = one not used in the last 5 videos (Main Event when every arena was), never Original unless fixed; **Main Event mood** = one not used in the last 3 Main Event videos; **Theme** = the pair's best recommended theme not used by any video in the last 7 days, else its best recommended; **Tempo** = the bars whose tempo is nearest the theme's recommended tempo for the pair; **Intro** = Settings' intro card, with REMATCH on rematches when Settings' switch is on; **Captions** = the app's own; **Posting day** = one a day at 6 PM from today, skipping days that already have a video (another hour, or every other day, instead). Arena, mood and theme can each be fixed to one value. Among allowed arenas or moods the one used longest ago wins (never used first, list order on ties), and earlier pairs of the same run count as used. A rematch keeps the arena, mood and theme of the fight it rematches, as on the desk (US21).
- The run plan's arena, mood and theme cells are menus; a change applies to this run only unless saved to the rules. The plan can be changed until Start; from then on each pair's fight is fixed (its whole draft is kept in the run), and Settings' show choices apply as they stood at Start.
- Three most different fights: the best-ranked first, then the best whose story tags or winner differ from those already shown; M shows the next three by the same rule.
- Wall keys: 1, 2, 3 pick; Left, Right move the sound; M three more; H highlights or the whole fight; X skip the pair for now (it comes back after the others); Space pause all three. R, P, Q still open the drawers and Esc closes one. No key acts while a text field has the keyboard.
- The wall plays all three, muted except the one under the pointer (the first until the pointer moves). When the muted ones are late for more than a quarter of their frames for 2 s running, they show their three card frames instead (middle, last lead change, K.O.), 1.5 s each, until the next pair.
- Finding: one pair at a time on half the engine's threads, at least 1 (`engine::health::health_workers`). A pair's search stops at 60 fits or 8,192 seeds. Filters: `FilterSpec::default()` (K.O. 49 to 53 s, at least 2 lead changes); Make it anyway lowers that to 1 lead change and keeps the handicap found. A pair whose health row is this version's and fed the same way (`AppState::checked_start` gives numbers) starts from that handicap with no balance. Finding pauses while the desk balances, measures or searches; the request health check does not run while the run finds.
- The PC is kept awake (system sleep only; the screen may still turn off) while the run finds or has videos picked, queued or rendering; not while it only waits for your picks.
- The app never uploads or posts: it copies text and shows files.
- The run, the rules and the usual run are kept in `config/autopilot.toml`. A file that cannot be read starts empty with a notice. On reopening, a pair that was finding finds again (the search cache makes it quick) and the wall makes its takes again.
- Look: the existing `theme/` (neutral greys, IBM Plex, dense rows). Colour belongs to fighters only, never to a state. Sentence case, as `tests/ui/wording.rs` checks; new proper words join its `NAMES`.
- Requester handles in fixtures, tests and guide pictures are invented samples (`@sample_...`), never a real commenter's.
- Every arena: the run plan, its title cards and the wall work in every venue of `bf_core::fightfile::VENUES` and every mood of `VENUE_MOODS`.
- Never edit `projects/`, `reelkit/` or `series/`. GUITAR and SAX never appear as fighters.
- One PR from `claude/project-thread-tezmg1` into the build branch `claude/project-thread-h102zt`, merged once the Windows checks pass; not installed until Aedan asks. Gates before each commit: `cargo fmt -p bf-app --check`, `cargo clippy --release -p bf-app --all-targets` with no new warnings, and the tests of what changed. Snapshots are made in the cloud and re-made on Windows at the next install, as with the desk.

## Review Focus

1. Closing the app mid-run and opening it again: a pair that was finding finds again; a pair on the wall stays there and its takes are made again; held videos stay held (none starts at once, none is queued twice); the summary of an ended run is still there. Test: Task 5 `a_saved_run_comes_back_as_it_was`.
2. The desk and the run at once: a desk balance or search pauses finding and finding goes on after it; a desk video renders before held run videos; the health check waits while the run finds; a wall take never silences the desk's take, nor the reverse. Tests: Task 5 `desk_work_pauses_finding`, `the_health_check_waits_while_the_run_finds`; Task 6 `a_desk_video_renders_before_held_run_videos`; Task 4 `wall_takes_never_silence_the_desk_take`.
3. Time and idle edges: "Tonight" pressed after 2:00 AM means the next night; coming back during an idle render lets it finish and holds the next; a PC that cannot say when it is idle cannot choose When the PC is idle, and idle-held videos from an earlier run then render as Now. Tests: Task 1 `tonight_is_the_next_such_time`; Task 6 `coming_back_lets_the_rendering_video_finish`, `no_idle_reading_frees_idle_holds`.
4. A pair that fails during the run (the balance fails, no fight fits, a fighter left the roster, the request left the list): it goes to the summary with its reason, the run goes on with the next pair, and with Render the best or Ready to post nothing waits on the wall. Test: Task 5 `a_pair_with_no_fit_goes_to_the_summary_and_the_run_goes_on`.
5. Posting days against what is already planned: days that hold a video not yet uploaded are skipped, two videos of one run never share a day, and rendering the same fight again keeps its day. Tests: Task 1 `posting_days_skip_taken_days`; Task 5 `ready_to_post_gives_each_video_a_posting_day`.

---

## File Structure

New, under `src/`:

| File | Responsibility |
| --- | --- |
| `model/autopilot.rs` | trust dial, When, house rules, usual run, the run and its pairs' stages, plan rows, the house-rule picks, posting days, times in words |
| `store/autopilot.rs` | `config/autopilot.toml` |
| `engine/finder.rs` | `FindFights`, `PauseFinding`, `StopFinding`, `PlanCard` |
| `platform.rs` | the PC's idle time and keeping it awake (Windows calls; nothing elsewhere) |
| `state/autopilot.rs` | the plan, Start, the run's finding, picks into the queue, following jobs, the summary, self-start |
| `state/review.rs` | the wall: which pair, its three fights, their takes, sound, keys |
| `state/timing.rs` | releasing held videos, keeping awake, the idle reading |
| `preview/wall.rs` | three players for the wall and the "too slow" rule |
| `screens/autopilot.rs` | Autopilot: plan, run plan, house rules, running, summary |
| `screens/review.rs` | the review wall |
| `fixtures/autopilot.rs` | view models for the screens, tests and guide pictures (sample handles) |
| `tests/ui/autopilot.rs`, `tests/ui/review.rs` | screen tests and snapshots |

Changed: `model/{mod,story,draft,queue,history,take}.rs`, `seam/{mod,fake,sample}.rs`, `engine/{mod,takes,files}.rs`, `store/mod.rs`, `startup.rs`, `app.rs`, `state/{mod,events,health,queue_run}.rs`, `preview/player.rs`, `screens/{mod,desk,post,matchup,render}.rs`, `guide.rs`, `fixtures/{mod,drawers}.rs`, `Cargo.toml`, `tests/{compat,guide}.rs`, `tests/ui/{main,wording,post}.rs`, `tests/snapshots/*`, `packaging/guide/index.html` and its pictures, `docs/studio/HANDOFF.md`.

---

## Phase 1: groundwork (the thread, in order)

### Task 1: The run's data and the house rules

**Files:**
- Create: `src/model/autopilot.rs`
- Modify: `src/model/mod.rs` (`pub mod autopilot;`), `src/model/story.rs`, `src/model/draft.rs`, `src/screens/matchup.rs` (use the moved `nearest_bars`)

**Interfaces:**
- Produces, in `model::autopilot` (every type `Clone, Debug, PartialEq, Serialize, Deserialize`; every field added after this task gets `#[serde(default)]`):
  - `enum Trust { FindIPick, RenderBest, ReadyToPost }`, `Trust::ALL`, `fn words(self) -> &'static str`.
  - `enum When { Now, Idle, Tonight { hour: u8, minute: u8 } }`, `const When::TONIGHT` (2:00), `fn words(&self) -> String`.
  - `enum SelfStart { Off, WhenIdle, Nightly }`, `SelfStart::ALL`, `fn words(self) -> &'static str`.
  - `enum Rule { Auto, Fixed(String) }`; `struct PostRule { hour: u8, every: u8 }` (default 18, 1); `struct HouseRules { arena: Rule, mood: Rule, theme: Rule, post: PostRule }` (default all `Auto`).
  - `struct UsualRun { trust: Trust, when: When, count: usize, self_start: SelfStart }` (default `FindIPick`, `When::TONIGHT`, 3, `Off`).
  - `struct PairShow { venue: String, mood: String, theme: String, bars: u32, rematch: bool }`.
  - `enum Stage { Waiting, Balancing { done: u32, total: u32 }, Searching { fits: u32, checked: u64 }, OnWall, Skipped, Picked { seed: u64 }, Queued { job: JobId }, Rendering { job: JobId }, Done { job: JobId, folder: PathBuf }, NoFit { reason: String }, Failed { reason: String } }`.
  - `struct RunPair { fighters: [String; 2], request: Option<RequestLink>, show: PairShow, uneven: Option<(usize, f64)>, stage: Stage, handicap: Option<[f64; 2]>, one_lead_change: bool, draft: Option<Draft>, order: Vec<u64>, shown: usize, post_day: Option<NaiveDate>, fixed: Vec<String> }` (`draft`: the pair's whole fight, fixed at Start, with the handicap and captions the finding gives; `order`: the pair's fit seeds, wall order; `shown`: where the wall's three start in it; `fixed`: what the render checks fixed, in their words).
  - `struct Run { id: u64, trust: Trust, when: When, hold_at: Option<u64>, started: u64, pairs: Vec<RunPair> }`; `enum Phase { Finding, OnYou, Rendering, Ended }`; `fn Run::phase(&self) -> Phase` (Finding while any pair is Waiting, Balancing or Searching; else Rendering while any is Picked, Queued or Rendering; else Ended when any is Done or all are Done, NoFit or Failed; else OnYou); `fn Run::waiting(&self) -> usize` (OnWall + Skipped); `fn Run::keeps_awake(&self) -> bool` (Finding or Rendering).
  - `struct AutopilotBook { rules: HouseRules, usual: UsualRun, run: Option<Run>, next_run: u64, self_started: Option<NaiveDate> }` (default `next_run` 1).
  - `struct PlanRow { index: usize, fight: String, fighters: Option<[String; 2]>, health: Health, tickable: bool, why: Option<String> }`; `fn plan_rows(rows: &[RequestRow], history: &History, health: impl Fn(&RequestRow) -> Health) -> Vec<PlanRow>`; `fn first_ticked(rows: &[PlanRow], count: usize) -> Vec<String>` (the fights of the first `count` Fair rows).
  - `fn pick_venue(rule: &Rule, recent: &[String]) -> String`; `fn pick_mood(rule: &Rule, recent: &[String]) -> String`; `fn pick_theme(rule: &Rule, recommended: &[String], offered: &[String], used: &[String]) -> Option<String>`. `recent` is newest first (this run's earlier pairs, then the history's videos); `used` holds the themes used since 7 days ago and this run's earlier pairs'.
  - `fn recent_venues(history: &History) -> Vec<String>`, `fn recent_moods(history: &History) -> Vec<String>` (Main Event videos only), `fn themes_since(history: &History, since: u64) -> Vec<String>`.
  - `fn post_days(taken: &BTreeSet<NaiveDate>, now: NaiveDateTime, rule: PostRule, count: usize) -> Vec<NaiveDate>`; `fn post_words(day: NaiveDate, hour: u8, today: NaiveDate) -> String`; `fn clock_words(hour: u8, minute: u8) -> String`; `fn next_time(now: NaiveDateTime, hour: u8, minute: u8) -> NaiveDateTime`.
- Produces, elsewhere: `model::story::different_order(rows: &[StoryView]) -> Vec<u64>`; `model::draft::nearest_bars(draft: &Draft, range: (u32, u32), bpm: f64) -> u32` (moved from `screens/matchup.rs`, same rule).

- [ ] **Step 1: Write the failing tests** in `model/autopilot.rs` (and `model/story.rs` for the order):
  - `the_usual_run_starts_as_the_design_says`: the defaults above, field by field.
  - `words_are_the_designs`: `Trust` words "Find fights, I pick", "Render the best", "Ready to post"; `When` words "Now", "When the PC is idle", "Tonight at 2:00 AM", and `Tonight { hour: 23, minute: 30 }` "Tonight at 11:30 PM"; `SelfStart` words "Off", "When the PC is idle", "Every night at 1:00 AM"; `clock_words(0, 5)` "12:05 AM", `clock_words(12, 0)` "12:00 PM".
  - `the_arena_is_one_not_used_in_the_last_five`: `recent` empty → `VENUES[1]` (Main Event, the first never used); `recent` = `VENUES[1..6]` newest first → `VENUES[6]` (the first never used, in list order); `recent` = `VENUES[1..13]` newest first → `VENUES[12]` (allowed, and used longest ago); `VENUES[0]` (Original) never comes from Auto; `Rule::Fixed` of a venue word returns it, of an unknown word falls back to Auto. (Main Event as the fallback when every arena was used in the last 5 cannot happen with 12 arenas; the code keeps it for a shorter list.)
  - `the_mood_skips_the_last_three_main_event_moods`: `recent` = moods 0, 1, 2 → mood 3; `recent` = moods 3, 0, 1, 2 (newest first) → mood 4 (never used); fixed mood returned as it is.
  - `the_theme_is_the_best_recommended_not_used_this_week`: recommended `["a","b","c"]`, used `["a"]` → `"b"`; used all three → `"a"`; `Fixed("x")` with `"x"` offered → `"x"`; `Fixed("x")` not offered → Auto's answer; nothing recommended → the first offered; nothing offered → `None`.
  - `posting_days_skip_taken_days`: now 2026-12-14 09:00, rule (18, 1), taken {2026-12-15}, count 3 → [14, 16, 17]; now 2026-12-14 19:00 (past 6 PM), taken {} → [15, 16, 17]; rule (18, 2), now 09:00 → [14, 16, 18].
  - `post_words_name_the_day`: today 2026-12-14 (a Monday), hour 18: day 14 → "Post today, 6 PM"; 15 → "Post tomorrow, 6 PM"; 17 → "Post Thu 17, 6 PM"; 13 → "Was due Sun 13"; hour 9 → "... 9 AM", hour 12 → "... 12 PM".
  - `tonight_is_the_next_such_time`: now 2026-12-14 21:12 → 2026-12-15 02:00; now 2026-12-15 01:30 → 2026-12-15 02:00; now 2026-12-15 02:00 → 2026-12-16 02:00.
  - `plan_rows_tick_the_top_fair_requests`: eight sample rows (sample handles): Fair A, Uneven B (left wins 63%), Fair C, Can't make D, Not in the app E, Fair F, Fair G with a history video made for it, Other idea H → rows A B C D E F in that order; `first_ticked(rows, 3)` = A C F; B tickable with why = `health::line` of its health; D and E not tickable, why = their reason words; G and H absent.
  - `the_phase_follows_the_pairs`: Waiting + OnWall → Finding; OnWall + Queued → Rendering; OnWall + Done → Ended; OnWall alone → OnYou; NoFit + Failed → Ended; `keeps_awake` true only for Finding and Rendering.
  - `different_order_puts_three_different_stories_first` (in `story.rs`): five ranked stories A (left wins, Comeback), B (left, Comeback), C (right, Comeback), D (left, Photo finish), E (left, no tag) → seeds A C D B E.
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib model::autopilot model::story` — Expected: compile errors for the missing items.
- [ ] **Step 3: Implement** the types and functions above. Posting days: from `now`'s day (the next day when `now` is at or past the hour), step `every` days, skip taken days. `different_order`: groups of three; each group takes the best remaining, then the best remaining whose `(winner, tags)` differs from every one already in the group, else the best remaining.
- [ ] **Step 4: Run them and watch them pass;** then `cargo test --release -p bf-app --lib` (17 known cloud-only failures, no new one).
- [ ] **Step 5: Commit** "Autopilot: the run's data and the house rules".

### Task 2: The groundwork every lane builds on

Adds every new name the lanes share, with routing and stubs, so the five lanes of Phase 2 work in separate files.

**Files:**
- Modify: `src/model/mod.rs` (`View::Autopilot`, `View::Review`), `src/model/queue.rs` (`Hold`, `JobSpec.hold`), `src/model/history.rs` (`VideoFacts.run`, `VideoFacts.post_day`, and `Default` for `VideoFacts`), `src/model/take.rs` (`PlayerCmd::Mute(bool)`, ignored by the player until Task 7), `src/seam/mod.rs`, `src/engine/mod.rs`, `src/seam/fake.rs`, `src/state/mod.rs`, `src/state/events.rs`, `src/app.rs`, `src/screens/desk.rs`, `src/lib.rs`, every construction site of `JobSpec`, `VideoFacts` and `Command::Enqueue`
- Create: `src/state/autopilot.rs`, `src/state/review.rs`, `src/state/timing.rs`, `src/platform.rs` (stubs)

**Interfaces:**
- Produces:
  - `enum Hold { At(u64), Idle }`; `JobSpec.hold: Option<Hold>` and `VideoFacts.run: Option<u64>`, `VideoFacts.post_day: Option<NaiveDate>`, each `#[serde(default, skip_serializing_if = "Option::is_none")]`.
  - Commands: `Enqueue { draft, out_root, facts, hold: Option<Hold> }` (the engine copies `hold` into the spec); `FindFights { run: u64, pair: usize, draft: Draft, balance: bool, filters: FilterSpec }`; `PauseFinding(bool)`; `StopFinding`; `PlanCard { key: u64, draft: Draft, rematch: bool, intro: IntroPlan }`; `WallTakes { takes: Vec<WallTake> }` with `struct WallTake { take: TakeId, draft: Draft, rematch: bool, intro: IntroPlan, number_size: f64 }`; `OpenFile { path: PathBuf }`.
  - Events: `FindProgress { run: u64, pair: usize, step: FindStep, done: u64, total: u64 }` (`enum FindStep { Balance, Search }`; Search: `done` fits, `total` seeds checked); `Found { run, pair, handicap: [f64; 2], stats: Option<BalanceStats>, fits: Vec<StoryView>, checked: u64, captions: CaptionTexts }`; `FindFailed { run, pair, text: String }`; `FindStopped { run, pair }`; `PlanCard { key: u64, frame: Option<Frame> }`. Wall takes answer with the existing `TakePicture`, `TakeSound`, `TakeFailed`.
  - Engine routing: the four finder commands to `finder::handle`, `WallTakes` to `takes::handle`, `OpenFile` to `files::handle` (stubs that answer nothing until Tasks 4 and 5).
  - `ViewModel.autopilot: state::autopilot::AutopilotView { book: AutopilotBook, plan: PlanView, cards: BTreeMap<u64, Frame>, idle_known: bool }`; `PlanView { rows: Vec<PlanRow>, ticked: BTreeSet<String>, added: Vec<[String; 2]>, trust: Trust, when: When, shows: Vec<PairShow>, edited: BTreeSet<CellKind>, editing_rules: bool }`.
  - `ViewModel.review: state::review::ReviewView { pair: Option<usize>, slots: Vec<WallSlot>, heard: usize, highlights: bool, paused: bool, stills: bool }`; `WallSlot { seed: u64, take: TakeId, story: Option<StoryView>, problem: Option<String> }`.
  - `Action::Autopilot(AutopilotAction)`: `Tick { fight: String, on: bool }`, `AddPair([String; 2])`, `RemovePair(usize)`, `SetTrust(Trust)`, `SetWhen(When)`, `SetCell { pair: usize, cell: Cell }` (`enum Cell { Arena(String), Mood(String), Theme(String) }`, `enum CellKind { Arena, Mood, Theme }`), `SaveCell(CellKind)`, `SetRule { kind: CellKind, rule: Rule }`, `SetPostRule(PostRule)`, `EditRules(bool)`, `SaveUsual`, `SetSelfStart(SelfStart)`, `Start`, `Stop`, `Anyway(usize)`, `PlayVideo(usize)`, `ShowVideo(usize)`, `PlanNext`.
  - `Action::Wall(WallAction)`: `Pick(usize)`, `Listen(usize)`, `ListenStep(i32)`, `More`, `Highlights`, `Skip`, `PauseAll`, `Stills`.
  - `Effect::SaveAutopilot(AutopilotBook)`, `Effect::KeepAwake(bool)`, `Effect::Wall(WallCmd)` with `enum WallCmd { Load { slot: usize, take: TakeId, frames: Arc<dyn FrameSource>, moments: Option<Vec<(f32, f32)>> }, Sound { slot: usize, take: TakeId, audio: AudioTake }, Listen(Option<usize>), Pause(bool), Moments { slot: usize, moments: Option<Vec<(f32, f32)>> }, Stills { slot: usize, times: [f32; 3] }, Clear }`.
  - Stubs (bodies come in Phase 2): `AppState::{autopilot_action, autopilot_event, autopilot_pick(&mut self, pair: usize, story: StoryView, fx), finding(&self) -> bool, new_run_draft(&self, fighters: &[String; 2], request: Option<&RequestRow>, show: &PairShow) -> Draft, set_autopilot_book(&mut self, book)}`; `AppState::{wall_action, wall_event(&mut self, event: Event, fx) -> Option<Event>, wall_owns(&self, take: TakeId) -> bool}`; `AppState::{timing_tick, set_idle(&mut self, idle: Idle), idle_seconds(&self) -> Option<u64>}` with `struct Idle(Arc<dyn Fn() -> Option<u64> + Send + Sync>)`, `Idle::system()`, `Idle::fixed(Option<u64>)`; `platform::{idle_seconds() -> Option<u64>, keep_awake(on: bool)}`.
  - `state::mod`: `dispatch` routes the two new actions; `on_event` offers every take event to `wall_event` first and the finder events and `PlanCard` to `autopilot_event`; `go` handles the two new views; `poll_upkeep`'s tail calls `timing_tick` after `health_tick`.
  - `app.rs`: `SaveAutopilot` goes to the writer (Task 3), `KeepAwake` to `platform::keep_awake`, `Wall` is dropped until Task 7; `desk.rs`: the toolbar's Autopilot and Review buttons (Review with its count, `Run::waiting`), and the two views draw a placeholder line in the workspace until Task 8.

- [ ] **Step 1: Write the failing tests:** `state/tests.rs` `the_new_views_open_from_the_toolbar_actions` (`Go(View::Autopilot)` and `Go(View::Review)` set `vm.view`, start no work, and `Go(View::Review)` with no run leaves `review.pair` `None`); `engine/mod.rs`'s every-command test gains the six new commands (none panics the coordinator); `model/queue.rs` `a_held_job_round_trips` (a `JobSpec` with `Hold::At(1_765_800_000)` through TOML and back is equal; one with no hold writes no `hold` key); `tests/compat.rs`: every saved queue and history from 0.1.0 to 1.25.0 still reads, every hold `None`, every `run` and `post_day` `None`.
- [ ] **Step 2: Run them and watch them fail** (compile errors). `cargo test --release -p bf-app --lib state::tests::the_new_views engine model::queue` and `cargo test --release -p bf-app --test compat`.
- [ ] **Step 3: Implement** the names, routing and stubs above. The stubs do nothing and answer nothing.
- [ ] **Step 4: Run** the lib tests, `--test compat`, `--test ui` (the toolbar snapshots `desk_1440x900`, `desk_1280x800` and others that show the toolbar change: re-make them with `UPDATE_SNAPSHOTS=true` and look at each), clippy and fmt. Expected: the known cloud-only failures only.
- [ ] **Step 5: Commit** "Autopilot: groundwork (views, actions, commands, holds, stubs)".

---

## Phase 2: five helper lanes in parallel

Each lane works in its own worktree (`/home/claude/wt/ap-<lane>`, branch `ap-lane-<lane>`, local only, never pushed) from the Task 2 commit, writes its rulings to `/home/claude/wt/ap-<lane>-notes.md`, keeps to its files, and runs only its own tests plus `cargo test --release -p bf-app --lib` before handing back. The thread merges the lanes in the order engine, run, timing, wall, screens, fixing conflicts, and runs the whole suite after each merge.

### Task 3 (lane engine): The saved file, the finding lane, plan cards, opening a video

**Files:**
- Create: `src/store/autopilot.rs`, `src/engine/finder.rs`
- Modify: `src/store/mod.rs` (`Paths::autopilot()` = `config/autopilot.toml`, `Writer::autopilot`), `src/startup.rs` (`Boot.autopilot`, its notice), `src/app.rs` (`state.set_autopilot_book(boot.autopilot)`, the writer arm), `src/engine/mod.rs`, `src/engine/files.rs` (`OpenFile`), `src/seam/fake.rs`, `src/seam/sample.rs`

**Interfaces:**
- Consumes: Task 2's commands and events; `engine::balance::{fight_of, under, stats_view, failed}`; `engine::search::{story_view, filters, search_key, CHUNK}`; `store::shortlist_cache::{load_shortlist, save_shortlist}`; `engine::health::health_workers`; the title card code `describe` uses (`rematch_card(&convert::with_intro(&ff, intro), rematch)`).
- Produces: `store::autopilot::{load_autopilot(path: &Path) -> (AutopilotBook, Option<Notice>), save_autopilot(path: &Path, book: &AutopilotBook) -> io::Result<()>, UNREADABLE}`; `engine::finder::{handle, WANT_FITS = 60, FIND_SEEDS = 8_192}`.

Finder behaviour: one find at a time; a newer `FindFights` stops the older one, which answers `FindStopped`. With `balance` the auto-balance runs first from the draft's handicap (progress as `FindProgress { step: Balance }`), else the draft's handicap stands and `stats` is `None`. The search then runs `bf_story::search` a chunk at a time from the cached shortlist of the same key (as the desk's search resumes) until `WANT_FITS` rows pass the filters or `FIND_SEEDS` seeds are checked, sending `FindProgress { step: Search, done: fits, total: checked }` after each chunk, and saves the shortlist cache when it ends. `Found.fits` = the rows the desk's list would show with these filters and `show_outside: false`, best first. `PauseFinding(true)` cancels a running balance (it runs again from the start when resumed) and holds the search before its next chunk; `PauseFinding(false)` lets it go on. `StopFinding` ends it (`FindStopped`). A draft that is no fight answers `FindFailed` in words. `Found.captions` are the app's own for the pair (`convert::caption_texts(&bf_content::draft_captions(left, right))`, as `DescribeFight` writes them). `PlanCard` answers on its own thread with the title card, `None` when the draft is no fight. `OpenFile` opens the file with the PC's own program, the way `RevealFile` starts Explorer; a missing file is `Event::Problem` in words. The sample engine: `FindFights` sends three `FindProgress` and `Found` with the sample shortlist's fitting rows and the handicap ×2.00, ×0.40; `PlanCard` the sample VS card; `WallTakes` answers each take as `LoadTake` does; `OpenFile` nothing.

- [ ] **Step 1: Write the failing tests:**
  - store: `the_autopilot_book_round_trips` (rules with a fixed arena, the usual run Ready to post, a run of three pairs in Waiting, Queued and Done, `post_day` set; save then load is equal); `no_file_is_an_empty_book_and_no_notice`; `an_unreadable_book_starts_empty_with_a_notice` (`UNREADABLE`).
  - finder, on the real engine (`engine::test_engine`, `crate::engine::tests::posted_draft`): `a_find_with_a_handicap_skips_the_balance` (FLUTE v TROMBONE, `balance: false`, handicap [0.45, 1.0]: no `FindProgress { step: Balance }`; `Found` has that handicap, `stats` `None`, every row fits with a K.O. in 49 to 53 s and 2 lead changes or more, rows in the order the desk ranks them, at most 60); `a_find_balances_first` (`balance: true`: the first progress is Balance; `StopFinding` then answers `FindStopped` within 10 s); `a_paused_find_waits` (`PauseFinding(true)` right after the first Search progress: no event for 2 s; `PauseFinding(false)`: `Found` arrives); `a_find_saves_the_search_cache` (after `Found`, `load_shortlist` for the draft's key holds its fit seeds); `a_find_of_no_fight_fails_in_words` (handicap [0, 1]: `FindFailed` ending "each fighter's handicap must be a number above 0."); `a_plan_card_is_the_title_card` (360 x 640, in the venue `VENUES[5]`).
  - files: `open_file_of_a_missing_video_says_so` (`Event::Problem`).
  - sample engine: `the_sample_engine_finds_and_cards` (the answers above).
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib store::autopilot engine::finder engine::files seam::fake`
- [ ] **Step 3: Implement** to the behaviour above (the health lane, `engine/health.rs`, is the pattern for the thread, the cancel flag and the answers).
- [ ] **Step 4: Run them and watch them pass;** then the lib tests.
- [ ] **Step 5: Commit** "Autopilot: saved file, finding lane, plan cards, opening a video".

### Task 4 (lane engine, after Task 3): Wall takes

**Files:**
- Modify: `src/engine/takes.rs`

**Interfaces:**
- Consumes: `Command::WallTakes`, `WallTake` (Task 2).
- Produces: `takes::KEEP_WALL = 6`; answers `TakePicture`, `TakeSound`, `TakeFailed` with the wall's take ids.

Behaviour: the set is what the wall wants now, made in its order (the pair shown first, then the next pair). A wall take in progress that the newest set no longer holds is silenced before its next stage, as a replaced desk take is. Wall takes and desk takes never silence each other; they share the one-soundtrack turn. Finished wall takes are kept apart from the desk's (the last `KEEP_WALL`, keyed by fight file text), so a take wanted again answers at once.

- [ ] **Step 1: Write the failing tests** on the real engine: `wall_takes_never_silence_the_desk_take` (`LoadTake` 1, then `WallTakes` [2, 3] on other seeds: `TakePicture` and `TakeSound` arrive for 1, 2 and 3); `a_desk_take_never_silences_wall_takes` (`WallTakes` [2, 3], then `LoadTake` 4: pictures and sounds for 2, 3 and 4); `a_newer_wall_set_drops_what_it_no_longer_wants` (`WallTakes` [2, 3] then at once [4]: 4's picture and sound arrive, and nothing for 3 arrives after 4's picture); `a_kept_wall_take_answers_at_once` (take 2 finished; `WallTakes` [5] with 2's draft: 5's picture and sound within 1 s).
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib engine::takes::tests::wall`
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and watch them pass;** then `engine::takes` whole (the two known load-sensitive takes tests may need a rerun) and the lib tests.
- [ ] **Step 5: Commit** "Autopilot: wall takes".

### Task 5 (lane run): The run in the state

**Files:**
- Modify: `src/state/autopilot.rs`, `src/state/health.rs` (the check waits while the run finds), `src/state/requests.rs` (share the request fields `start_request` fills: `fn request_of(row: &RequestRow) -> Request`)
- Test: `src/state/autopilot_tests.rs` (`#[cfg(test)] mod autopilot_tests;` in `state/mod.rs`)

**Interfaces:**
- Consumes: Task 1's model; Task 2's names; `request_draft` (which applies `rematch_look`), `checked_start`, `intro_plan`, `nearest_bars`, `Roster::{recommended, recommended_bpm, themes_for}`, `health_of`, `state_of`, `self.clock`, `self.idle_seconds()` (Task 6 fills it), the sample request list (`fixtures::requests`) and sample roster.
- Produces: the stubs' bodies; `new_run_draft` = `request_draft(fighters)` with the pair's theme, bars, chord loop 0, venue, mood and request fields, and Settings' show choices frozen into `show` as they stand (`ShowChoices::of`, REMATCH kept for a rematch); `autopilot_pick(pair, story, fx)` (Task 7 calls it); `finding()`.

Behaviour, in short: the plan's rows refresh whenever the request list, the health book or the history changes; ticking follows `first_ticked` until the owner ticks; each ticked or added pair gets a `PairShow` from the house rules (earlier pairs counting as used) unless its cell was set by hand. The run plan can be changed until Start, and is fixed from then on. Start makes the `Run` (each pair's `draft` = `new_run_draft`; `id` = `next_run`, then +1; `hold_at` from When: `Now` none, `Idle` `Hold::Idle`, `Tonight` the next such local time), saves the book, stops a running health check, and sends `FindFights` for the first Waiting pair (no balance when `checked_start` gives numbers). Each answer moves the pair on: `Found` writes its handicap and captions into the pair's draft; with rows → `order = different_order(rows)`, then OnWall (Find fights, I pick) or a pick of `rows[0]` (the other two); `Found` with none → NoFit with the reason words of `model::health::reason` style ("No fight fits: ..."); `FindFailed` → Failed; then the next Waiting pair. A desk balance, measurement or search pauses finding (`PauseFinding(true)` once) and lets it go on when it ends. A pick enqueues the pair's draft with the seed, `VideoFacts` from the story (venue, mood, winner HP, K.O., lead changes, tags, request link, `run`, `post_day`) and the run's hold; `Enqueued` whose facts carry the run and the pick's seed and fighters gives the pair its job; `Job` updates move it to Rendering, Done (with `fixed` from the job's step notes) or Failed. Ready to post gives post days in pick order (`post_days` with the taken days = the post days of history rows not uploaded and of this run's pairs). Make it anyway sends the pair back to Waiting with `one_lead_change` and no balance. Stop sends `StopFinding`; pairs not yet found become Failed "Stopped before its fights were found.". PlanNext clears an Ended run. Self-start: no run, the usual run's Start by itself not Off, not yet today, and either the PC idle 600 s (When the PC is idle) or the local time between 1:00 and 6:00 AM (Every night at 1:00 AM): the plan's first ticked rows with the usual count, the usual dial and When, and Start; nothing to tick still marks the day. `set_autopilot_book` on start: Balancing and Searching pairs go back to Waiting and finding starts again; nothing else is resent.

- [ ] **Step 1: Write the failing tests** (sample roster, sample request list with sample handles, a fixed clock):
  - `the_plan_ticks_the_top_three_fair_requests`
  - `the_run_plan_fills_each_pair_from_the_house_rules` (three pairs get three different arenas, none of the last 5 history videos'; the theme is the first recommended not used this week; the bars are `nearest_bars` of the recommended tempo; a rematch pair keeps its last arena, mood and theme)
  - `a_cell_change_is_for_this_run_unless_saved` (`SetCell` changes only that pair; `SaveCell(Arena)` makes `rules.arena` `Fixed` and saves)
  - `start_finds_one_pair_at_a_time` (one `FindFights` for pair 0 with `balance: true` and `FilterSpec::default()`; `Found` → `FindFights` for pair 1; each change saves the book)
  - `a_checked_pair_starts_without_a_balance`
  - `desk_work_pauses_finding` and `the_health_check_waits_while_the_run_finds`
  - `find_i_pick_puts_the_pair_on_the_wall` (stage OnWall, `order` = `different_order` of the rows)
  - `render_the_best_queues_the_first_fight` (`Enqueue` with `rows[0]`'s seed, the plan's show, the request fields, `facts.run`, the hold of When)
  - `ready_to_post_gives_each_video_a_posting_day` (three pairs: today, tomorrow, and the day after a day already holding a To post video; `facts.post_day` matches)
  - `a_pick_joins_the_queue_with_the_plan_and_the_request` and `the_pair_follows_its_job`
  - `a_pair_with_no_fit_goes_to_the_summary_and_the_run_goes_on` (also: `FindFailed`, and a pair whose fighter the roster lost)
  - `make_it_anyway_finds_again_with_one_lead_change`
  - `stop_ends_the_finding`
  - `a_saved_run_comes_back_as_it_was`
  - `the_usual_run_starts_itself_once_a_day`
  - `a_typed_pair_joins_the_run`
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib state::autopilot_tests state::health`
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and watch them pass;** then the lib tests.
- [ ] **Step 5: Commit** "Autopilot: the run".

### Task 6 (lane timing): Holds, idle time and keeping the PC awake

**Files:**
- Modify: `src/model/queue.rs`, `src/state/queue_run.rs`, `src/state/timing.rs`, `src/platform.rs`, `Cargo.toml` (the three windows-sys features), `src/app.rs` (`Idle::system()`, `KeepAwake`, a repaint every 15 s while a held video or a self-start waits), `src/screens/render.rs` (a held row's words)

**Interfaces:**
- Produces: `Queue::next_to_run_at(&self, now: u64, idle: bool) -> Option<JobId>` (the first waiting job with no hold, a passed time, or `Idle` while idle; `next_to_run` keeps its meaning for the unheld); `model::queue::hold_words(hold: &Hold) -> String` ("Waits for 2:00 AM", "Waits until the PC is idle"); `state::timing::IDLE_AFTER = 600`; `AppState::timing_tick` (starts a released video through `save_and_run_next`, sends `KeepAwake` when `Run::keeps_awake` changes, sets `vm.autopilot.idle_known`); `AutopilotView::waiting_for_time(&self, queue: &Queue) -> bool` for the repaint.
- Windows: `platform::idle_seconds` from `GetLastInputInfo` and `GetTickCount` (wrapping difference, in seconds); `keep_awake(true)` = `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)`, `keep_awake(false)` = `SetThreadExecutionState(ES_CONTINUOUS)`, called on the interface thread. Elsewhere `None` and nothing.

- [ ] **Step 1: Write the failing tests:** `held_jobs_wait_and_free_jobs_go_first`; `idle_holds_wait_for_ten_quiet_minutes` (599 s none, 600 s it); `a_desk_video_renders_before_held_run_videos` (state: a run video held for tonight, then `AddToQueue` → `RunJob` for the desk's job); `tonight_starts_the_held_videos` (the clock passes the hold → `RunJob`); `coming_back_lets_the_rendering_video_finish` (no `CancelJob` when idle drops; the next idle-held video waits); `no_idle_reading_frees_idle_holds` (`Idle::fixed(None)`: an idle-held video runs, `idle_known` false); `the_pc_stays_awake_while_the_run_works` (`KeepAwake(true)` on Start, `false` when the run reaches OnYou or Ended, `true` again on a restored finding run); `hold_words_say_what_it_waits_for`.
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib model::queue state::timing state::queue_run`
- [ ] **Step 3: Implement.** The Windows bodies compile only on Windows: GitHub's Windows build and clippy check them; their effect is checked at the install.
- [ ] **Step 4: Run them and watch them pass;** then the lib tests and `--test ui render`.
- [ ] **Step 5: Commit** "Autopilot: holds, idle time and keeping the PC awake".

### Task 7 (lane wall): The review wall's state and players

**Files:**
- Modify: `src/state/review.rs`, `src/state/mod.rs` (`go` for Review and away from it), `src/preview/player.rs` (`Mute`), `src/app.rs` (the wall's players and textures, `Effect::Wall`, the stills rule), `src/screens/desk.rs` (`keys` on Review; `show` takes the wall's three textures)
- Create: `src/preview/wall.rs`
- Test: `src/state/review_tests.rs`

**Interfaces:**
- Consumes: `Run`, `RunPair.{draft, order, shown}` (a wall take is the pair's draft with the slot's seed), `autopilot_pick` (Task 5; the stub until then), `intro_plan`, `number_scale`, `story::{highlights, card_times}`, the take counter the desk's takes use (wall ids never meet desk ids).
- Produces: `preview::wall::{WallPlayers, too_slow(window: &[(u64, u64)]) -> bool}` (`(shown, late)` per second, newest last: true when the last 2 seconds each had more than a quarter late); `desk::show(.., stage: Option<&TextureHandle>, wall: [Option<&TextureHandle>; 3], ..)` (lane screens' `review::show` takes `wall`).

Behaviour: Review shows the first OnWall pair in run order, else the first Skipped. Its slots are `order[shown..shown + 3]`. Showing a pair (or M) sends `WallTakes` with its three and the next pair's first three, each with a new take id; the wall's pictures and sounds load into their slots (`WallCmd::Load` with the highlights when on, `WallCmd::Sound`). The heard slot is 0 for a new pair; `Listen` and `ListenStep` (wrapping) move it. H sends `Moments` for each slot; Space pauses all; X skips (the pair comes back after the others); 1, 2, 3 call `autopilot_pick` with that slot's story and bring the next pair. `Stills` (pushed by the app when `too_slow`) shows the muted slots' card frames. Leaving Review pauses the wall and silences it; opening it pauses a playing desk preview. `Mute(true)` stops a player's sound and keeps its time on the wall clock; `Mute(false)` starts the sound at the playhead. The app makes the three players on the first wall effect, each with `(workers / 3).max(1)` threads and its own sound output.

- [ ] **Step 1: Write the failing tests:** `the_wall_shows_the_first_pair_waiting`; `takes_load_into_their_slots` (and a desk take is not taken by the wall); `the_sound_follows_the_pointer`; `a_pick_queues_and_brings_the_next_pair`; `more_shows_the_next_three` (none left: nothing happens); `skip_brings_the_pair_back_after_the_others`; `space_and_h_reach_all_three`; `leaving_review_pauses_the_wall`; `opening_review_pauses_the_desk_preview`; `stills_show_the_card_frames`; player: `a_muted_player_keeps_time_without_sound`, `unmuting_starts_the_sound_at_the_playhead`; `too_slow_needs_two_seconds_of_late_frames`; keys: `wall_keys_act_only_on_review` (1, 2, 3, Left, Right, M, H, X, Space; none while a text field has the keyboard; R still opens Requests).
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --lib state::review_tests preview screens::desk`
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and watch them pass;** then the lib tests and `--test ui desk`.
- [ ] **Step 5: Commit** "Autopilot: the review wall's state and players".

### Task 8 (lane screens): Autopilot, the wall and posting days on screen

**Files:**
- Create: `src/screens/autopilot.rs`, `src/screens/review.rs`, `src/fixtures/autopilot.rs`, `tests/ui/autopilot.rs`, `tests/ui/review.rs`
- Modify: `src/screens/mod.rs`, `src/screens/desk.rs` (the toolbar and the two workspaces), `src/screens/post.rs` (the posting day line), `src/fixtures/{mod,drawers}.rs`, `tests/ui/{main,wording,post}.rs`, `tests/snapshots/*`

**Interfaces:**
- Consumes: Task 2's view models and actions; Task 1's words; `Run::phase`; `health::line`; the ribbon widget (`widgets::ribbon`) for lead curves; `fixtures::drawers::NOW` for every time word.
- Produces: `screens::autopilot::show(ui, vm, out)`; `screens::review::show(ui, vm, wall: [Option<&TextureHandle>; 3], out)`; fixtures `fixtures::autopilot::{plan, running, summary, wall}() -> ViewModel`.

What each screen holds (pictures AP_1 to AP_6): **Plan**: the request rows (box, fight, people asking, health words), Add a pair (two fighter fields), the trust dial (three segments with the table's "What is left for you" line), When (three choices, the time, Idle disabled with "This PC does not say when it is idle" when `idle_known` is false), Save as my usual run, Start by itself, Start; under it the run plan: one row per pair with its title card, arena, mood, theme (menus), tempo and intro, "Save to the rules" beside a changed column, Edit rules (the house rules table with Auto and fixed choices, and the posting hour and every other day). **Running**: one row per pair with its four steps (Balance, Search with fits found, Stories, Ready to watch) or its later stage, the run's When and hold words, Review with its count, Stop the run. **Summary**: each video (title, winner and story words, what the checks fixed, Play, Show file, its posting day), Things for you (reason, Make it anyway, "Still on the wall" with Review), Requests answered (Made or posted), the next run (Start by itself's words or "Plan the next run"). **Wall**: the pair, its health and the share an uneven pair was made at, three tiles (video, winner, HP left, tags, lead changes, K.O., lead curve, "Pick 1" to "Pick 3", the heard tile marked), the key strip, the next pair's state. **To post**: under each video with a posting day, its `post_words`.

- [ ] **Step 1: Write the failing tests:** `the_toolbar_has_autopilot_and_review` (order and counts; clicks push `Go`); `the_plan_ticks_and_starts`; `an_uneven_request_says_why_and_a_cant_make_has_no_box`; `the_run_plan_cells_are_menus`; `the_rules_editor_sets_rules`; `idle_is_disabled_when_the_pc_cannot_say`; `running_shows_each_pairs_steps`; `the_summary_lists_videos_things_and_requests`; `the_wall_draws_three_fights` (hovering tile 2 pushes `Listen(1)`; the buttons push their actions); `to_post_shows_posting_days`; `start_is_reachable_at_1280x800`; snapshots `autopilot_plan_1440x900`, `autopilot_running_1440x900`, `autopilot_summary_1440x900`, `review_1440x900`, `autopilot_plan_1280x800`, and `post_drawer_810x836` re-made; the wording test over every new fixture.
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --test ui autopilot review post wording` (under xvfb-run)
- [ ] **Step 3: Implement**, then make the snapshots with `UPDATE_SNAPSHOTS=true` and look at each picture against AP_1 to AP_6.
- [ ] **Step 4: Run them and watch them pass;** then the lib tests and the whole UI suite.
- [ ] **Step 5: Commit** "Autopilot: the screens".

---

## Phase 3: words, guide, checks (the thread)

### Task 9: The guide and the handoff notes

**Files:**
- Modify: `src/guide.rs` (three more pictures from the fixtures, as To post and Episodes are taken: `autopilot.png`, `review.png`, `summary.png`), `packaging/guide/index.html` (a section "The autopilot": plan and start, the wall's keys, when it renders, the summary, posting days), `packaging/guide/pictures/*` (cloud stand-ins, re-taken on Windows at the install), `tests/guide.rs`, `docs/studio/HANDOFF.md` ("## The autopilot (Dec 14)": the views, the run's file, the finding lane, wall takes, holds, the Windows calls, the tests and what waits for the install)

- [ ] **Step 1: Write the failing tests:** `tests/guide.rs` expects the three pictures, each used once, and each quoted label to be a word the app shows.
- [ ] **Step 2: Run them and watch them fail.** `cargo test --release -p bf-app --test guide`
- [ ] **Step 3: Write** the section and the notes; take the pictures with `--guide-pictures` under xvfb-run and look at each.
- [ ] **Step 4: Run** `--test guide` and the wording test: pass.
- [ ] **Step 5: Commit** "Autopilot: guide section and handoff notes".

### Task 10: Whole-branch checks, review and merge

- [ ] **Step 1:** In the cloud: `cargo fmt -p bf-app --check`; `cargo clippy --release -p bf-app --all-targets` (no new warnings); `cargo test --release -p bf-app --lib` (the 17 known cloud-only failures only); `--test ui` under xvfb-run (`settings_matches` skipped); `--test guide`; `--test compat` (the 1 known failure only).
- [ ] **Step 2:** Review package from the branch's start (77c7b676) to HEAD; three fresh reviewers (Opus, medium effort) on separate parts: engine and store; state and timing; wall, screens and guide. Re-grade by effect; Critical and Important fixed in one pass, each with a test that failed first; Minor ledgered.
- [ ] **Step 3:** Push `claude/project-thread-tezmg1`; open the draft PR into `claude/project-thread-h102zt` with the rulings, the deferred minors and what waits for the install (Windows snapshots and guide pictures, one real run with Tonight and When the PC is idle, the keep-awake and idle calls on the PC); subscribe to its activity.
- [ ] **Step 4:** When the Windows jobs pass: mark it ready, merge it, update memory (`autopilot-build`), clean the worktrees, tell Aedan.
