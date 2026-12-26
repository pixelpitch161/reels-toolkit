# Seed finder: more fits, found faster (design)

Date: 2026-12-03. Asked for by Aedan ("find far more fight seeds and faster"). Ideas page with the measurements:
https://claude.ai/artifact/FJb5GFDyD8koMod1pp7t7N. **Picked: A1, B1, C2.** Not picked: A2 (one lead change), A3
(wider K.O. window), A4 ("nearly" group), C1 (keep shortlists across updates), C3 (idle search), C4 (cloud farm).

## Why

Only 0.8% of fights fit the beat sheet (279 of 36,000: 2,000 seeds for each of the 18 files in `studio/fights`, build
branch at Studio 1.12.0). The worst match-ups get 1 fit in 2,000 seeds, so a full shortlist takes about 400,000
fights. Two causes are not about the fights at all:

- The beat sheet counts move names with the old 4 s gap shared by both fighters (`bf_core::show::captions`,
  `CAP_GAP`). Since 1.9.0 (PR #21) the bold look names every first use of a move on that fighter's side banner,
  so the search throws away fights whose names all show on screen.
- 29% of a fight's time goes on `bf_sim::abilities::has`: "does fighter k have a move of kind X?", asked for every
  kind on every step. It grows with every fighter added. Allocations made each step take about 17% more.

## Goals

- More fitting seeds for every match-up (measured: 6.4x with A1, 3x to 72x per match-up).
- Faster fights: at least 1.5x fights a second on `ballfight bench --only fights`, against 1.12.0 on the same machine.
- Shortlists that can hold far more than 200 fits.

## Non-goals and anti-goals

- **No fight changes.** Every recording stays identical, bit for bit, for every seed. A1 changes only which fights
  count as fitting; B1 changes only how fast the same fight is computed. Any change to a recording is a bug.
- The other windows stay: K.O. 49 to 53 s, 2 lead changes, winner at 30 HP or less, longest gap 4 s, 5 names.
- The classic look keeps its rule (names 4 s apart), so the kit parity tests are untouched.
- Not done here: keeping shortlists across app updates (C1 was not picked; an update still searches from seed 1).

## A1: count every move banner

- `bf_core::show` gets a public form of the existing bold rule (`try_captions_by(events, gap, each = true)`), for
  example `captions_for(events, gap, bold)`.
- `BeatSheet` gets a field saying how names are counted (every first use, or the classic 4 s gap). The classic
  `BeatSheet::series(fighters)` stays as it is; a new constructor (for example `BeatSheet::for_fight(fighters,
  bold)`) sets the bold rule when the fight file's look is bold (`FightFile::bold()`).
- `story_at` builds `Story::caps` with that rule. The score's name terms (+1.5 for each name past 5, and each name's
  distance from its target time) use the same list, so ranking follows what the video shows.
- Every caller that has a fight file uses the new constructor: the app's search, takes, balance and preview bench;
  the CLI's `search`, `story`, `bench`, `balance` and `check`; `bf-export` checks and job; `bf-harness`. So the
  search, the Seeds screen, Auto-balance's fit rate and the render's beat-sheet note always agree.
- Old shortlist caches: the new app version does not read them (they are kept per app version), so nothing mixes
  the two rules.
- Tests: a score test with the bold rule; a story test where two names 2 s apart count as 2 (bold) and 1 (classic);
  kit parity tests unchanged and still passing.

## B1: engine speed pass

- Rule: no number in a fight may change. Proof: the `bf-sim` self-replay hashes and parity tests pass unchanged,
  and `ballfight search --max 2000 --json` gives the same output before and after on three fight files
  (`cello_vs_contrabass`, `flute_vs_clarinet`, `piano_vs_organ`).
- Step 1: each fighter's move kinds are worked out once when the fight is set up, and `has` reads that table
  (measured: a discriminant compare alone gave 1,684 to 2,230 fights a second on 4 cloud cores, same results).
  `schedule.rs`'s `has` stops building an `AbilityKind` by value on each call.
- Step 2: cut the allocations made on every step (the `which()` lists in `schedule.rs` first, then whatever the
  profile shows next), keeping the events the story reads exactly as they are.
- Measured with `ballfight bench --only fights` before and after, in the cloud. Target 1.5x or more; the builder
  stops at the first change that would need a fight to differ.

## C2: no 200 cap

- New setting, **Stop the search at**: 200, 1,000 (default), 5,000, or No limit. Saved in `config/settings.toml`
  as a new key with no format bump, the way `encode` was added; a missing or unknown value reads as 1,000. Shown on
  the Settings screen beside the threads setting.
- The engine's `FITS` constant becomes that setting, read when a search starts. Stop still works as today. The
  200 best fights that do not fit are still kept.
- The cache check (`sound()`) no longer bounds the fits by 200; a cache holding more fits than the current setting
  is used whole and the search ends as full.
- With thousands of rows, the engine sends the list at most four times a second while searching (and always once
  at the end), so the Seeds screen stays smooth. The screen already lays out only the rows in view.
- Tests: settings read and write the new key; a search stops at the setting's count; a cache with more than 200
  fits is accepted.

## Order and testing

A1, then B1, then C2, on branch `claude/project-thread-08ymtx` off the build branch, draft PR into the build
branch. Testing in the cloud only (this thread's machine and GitHub's), only what changed: `bf-core`, `bf-story`,
`bf-sim` tests, the parts of `bf-app` the change touches, plus the before/after search comparison and bench for
B1. Merge into the build branch when green. No install unless Aedan asks.

## Left to the builder

Names of the new constructor, field and setting key; how the list sends are spaced; which allocations go in step 2.
The scratch tool that made the measurements is in `/mnt/project-files/ballfight-studio/seed-finder/seedscan.rs`.
