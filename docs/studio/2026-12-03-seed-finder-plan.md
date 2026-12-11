# Seed finder implementation plan

**Goal:** more fitting seeds (A1), faster fights (B1), no 200-fit cap (C2), as in
`docs/studio/2026-12-03-seed-finder-design.md` (approved by Aedan 2026-12-03 17:47Z).

**Execution:** native, in the design's thread (Aedan's standing rule: once a design is approved, build without
waiting). Cloud tests only, only what changed.

## Global constraints

- No recording changes for any seed, ever (B1 is speed only; A1 and C2 never touch `bf-sim`).
- Classic look keeps the 4 s name rule; `BeatSheet::series` keeps its meaning (kit parity).
- Engine crates use `bf_core::dmath`, never std maths (`no_std_maths`).

## Review focus

1. A bold fight file read by every caller (CLI, export checks, harness, app) gets the bold sheet: one helper, no
   caller left on `series` when it has a fight file.
2. A cached shortlist with more fits than the current stop setting: used whole, search ends as full.
3. A settings file without the new key, or with a bad value: reads as 1,000.
4. "No limit" search: the list is still sent (throttled) and Stop still ends it.
5. B1: an `Unsupported` ability kind still matches only itself (no fighter has one, but `has` must not say yes).

### Task 1: A1 — names counted as the look shows them

- `bf-core/src/show.rs`: `pub fn captions_for(events: &[Event], gap: f64, each: bool) -> Vec<(f64, usize, String)>`
  (panics like `captions`).
- `bf-story/src/score.rs`: `BeatSheet.every_name: bool` (false in `series`); `BeatSheet::for_fight(fighters,
  bold: bool) -> BeatSheet`.
- `bf-story/src/story.rs`: `story_at` uses `captions_for(ev, sheet.cap_gap, sheet.every_name)`.
- Every caller with a fight file switches to `for_fight(.., ff.bold())`.
- Tests: `bold_sheet_counts_every_first_use` (two names 2 s apart: 2 with bold, 1 classic); existing tests pass.

### Task 2: B1 — engine speed pass

- `Fight` keeps each ball's three ability-kind discriminants, worked out once in `Fight::new`; `abilities::has`
  compares against them; `schedule.rs` `has` takes `&AbilityKind`.
- Remove per-step allocations the profile shows (first `which()`), events unchanged.
- Proof: `bf-sim` tests (self-replay hashes, parity), and `ballfight search --max 2000 --json` byte-identical
  before/after on `cello_vs_contrabass`, `flute_vs_clarinet`, `piano_vs_organ`; `bench --only fights` before/after.

### Task 3: C2 — "Stop the search at"

- `model::Settings.search_stop: SearchStop` (200, 1,000 default, 5,000, no limit); settings file key
  `search_stop` (`"200"`, `"1000"`, `"5000"`, `"none"`), no format bump; unknown or missing reads as 1,000.
- Settings screen row beside threads.
- Engine search: the stop count from the setting at `StartSearch`; `sound()` no longer bounds fits by 200; lists
  sent at most every 250 ms while running, always at the end.
- Tests: settings round trip and default; a search stops at a small setting; a cache with 201 fits is sound.
