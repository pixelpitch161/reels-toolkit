# BASS SAX Fighter Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the BASS SAX fighter (Pinball: PAD BUMPERS, FLIPPERS, MULTIBALL, TILT) to BALLFIGHT Studio and merge it into the build branch, not installed.

**Architecture:** One new engine module holds the whole kit (weapon kind `bumpers` plus ability kinds `flippers`, `multiball`, `tilt`), mirroring OCTOBASS's `levers` module; its per-frame record `BUMPERS` is the only thing the look and the part read. One new fighter folder holds the look (classic and bold), part, voice, card and personality. Everything else is one-line wiring in the dispatch lists OCTOBASS touched.

**Tech Stack:** Rust 1.99.1 workspace in `studio/` (`bf-core`, `bf-sim`, `bf-content`, `bf-picture`, `bf-sound`, `bf-app`); model generator in Python on the owner's PC.

**Spec:** `docs/superpowers/specs/2026-12-02-bass-sax-fighter-design.md`. Template commits: `e68171f5` (OCTOBASS engine), `4069bea9` (OCTOBASS content), `61c2c0f2` (OCTOBASS bold).

## Global Constraints

- Engine crates use `bf_core::dmath` for sin, cos, atan2, exp, never the std ones. Nothing of this kind draws from the fight's generator, so a fight without a bass sax is unchanged.
- Existing kinds are not changed; never edit `projects/`, `reelkit/`, `series/` (`git status --short projects reelkit series` empty before every commit).
- In the cloud only `cargo fmt`, `cargo check` and `cargo clippy` run. Tests, `ballfight moves` and renders run on the owner's PC (Remote Control session in `F:\!Ai Stuff\InstrumentBattleMachine`, or `PC-Tests:` lines in the last commit message). Only the tests of what changed.
- Bold look: every bold drawing behind `if p.bold`; `bold.rs` takes numbers from `setup_as` through `bold::Nums`, never `p.cfg` or `p.view`; no bold keys in `cfg_summary`.
- Colour `color` (48, 64, 112), `dark` (24, 28, 84). Card text passes the card test's retired-name rule. Windows only. Do not install.
- Sibling fighters (OPHICLEIDE, BARITONE HORN) touch the same dispatch lists: on a merge conflict keep both lines and bump every count by hand (list in project memory `soprano-sax-fighter`).

## Review Focus

1. The enemy is held, airborne, anchored, swallowed, walking or stunned when it touches a bumper or a flipper: no pop and no heading change it cannot take; the fight goes on.
2. TILT ends early (the owner is knocked out, the fight ends, the enemy is knocked out mid-slide): the owner's `walking` is always released and the pads return to the number kept.
3. A copied move (EUPHONIUM copies FLIPPERS, MULTIBALL or TILT without owning the `bumpers` weapon): each ability keeps its own numbers and runs with no weapon and no pads.
4. Two BASS SAX fighters in one fight: state is per owner; a ball rolls over its own pads and pops off the other's.
5. No legal landing spot (ring full of pads, balls overlapping, zero-length directions): the toss is skipped, no loop spins, no NaN reaches a position.

Each is pinned by a unit test in Task 2 (`bf-sim/src/kinds/bumpers.rs`, `mod tests`).

---

### Task 1: Roster kinds and the roster entry (`bf-core`, data)

**Files:**
- Create: `studio/crates/bf-core/src/roster/kinds/bumpers.rs`, `studio/crates/bf-core/src/roster/abilities/{flippers,multiball,tilt}.rs`
- Modify: `bf-core/src/roster/kinds/mod.rs`, `bf-core/src/roster/abilities.rs`, `bf-core/src/roster/mod.rs` (every place `levers` / `FootPedal` appears in `e68171f5`), `bf-content/data/roster_new.json`

**Produces:** `BumpersCfg { style, name, every, air16, ahead, gap, r, dmg, kick, aim, cool, chain_t, chain_k, chain_max, chain_min, n0, n_max }` (all `f64` but the two strings), `WeaponCfg::Bumpers`, `AbilityKind::{Flippers, Multiball, Tilt}`. Ability keys: flippers `dur_beats, inset, len, sweep, drain, dmg, knock, every_bars`; multiball `gap16, fan, speed, boost, speed_max, dur_beats, dmg, knock, cool, r, every_bars`; tilt `tele_beats, dur_beats, lane0, lane_end, zig, slide, pads, pad_r, dmg, kick, chain_k, chain_t, tilt_chain_max, slam_dmg, stun_beats`.

- [ ] Write the four roster modules after `kinds/levers.rs` and `abilities/foot_pedal.rs` (same `PORTED`, `REQUIRED`, `ALLOWED`, `parse`, `check`, `ball_start`, `main16` shape; `main16` is `round(4 * every)`).
- [ ] Wire them in; bump `NEW_WEAPON_KINDS` and `NEW_ABILITY_KINDS` lengths.
- [ ] Add the `BASS SAX` entry to `roster_new.json` with the spec's starting numbers, `view` [0, 20, 0], `corner` "blue", `pp` "BASS SAX", `register` [32, 58], `idiom` "honk".
- [ ] `cargo check -p bf-core --all-targets`; commit.

### Task 2: The engine module (`bf-sim`)

**Files:**
- Create: `studio/crates/bf-sim/src/kinds/bumpers.rs`, `studio/crates/bf-sim/tests/bass_sax_fights.rs` (after `octobass_fights.rs`)
- Modify: `bf-sim/src/kinds/mod.rs`, `fight.rs` (`pub bumpers: kinds::bumpers::State`), `abilities/mod.rs` (`start_flippers`, `start_multiball`, `start_tilt`), `record.rs` (`snap.BUMPERS`, `KindSnap` count), `schedule.rs` (setup, counter `n16bs`, step), `tests/sockets.rs` and `tests/sockets_order.txt` (frame count +1)

**Produces:** events and hit kinds exactly as the spec names them; record key `BUMPERS`, one list of rows per frame, each row `[owner, type, a, b, x0, z0, x1, z1]` (owner and type integers):

| type | what | a | b | x0, z0 | x1, z1 |
| --- | --- | --- | --- | --- | --- |
| 0 | pad on the floor | radius | seconds since its last pop (9 when never) | place | id, sleeping 0/1 |
| 1 | pad in the air | flight share 0..1 | radius | where it is now | where it lands |
| 2 | flipper lever | angle now (radians) | length | hinge | rest angle, share of the move left |
| 3 | pearl | radius | speed over its start speed | place | velocity |
| 4 | tilt | phase (0 wind-up, 1 tipping) | share of the phase done | downhill unit vector | the owner's place |

- [ ] Write the module: `State`, `is`, `live`, `setup`, `tick`, `step`, `record_keys`, `snap`, the three `start_*`. Pops use `Fight::damage` then `Fight::knock`; drain and slide turn the enemy's `v` toward a direction by at most `rate * dt` radians a step and never change its length; the planted owner is `walking` from `tilt_start` to the slam.
- [ ] Unit tests in the module for Review Focus 1 to 5 and for: a touch pops once and sleeps `cool`; pop n of a chain does `dmg * (1 + chain_k * (n - 1))` capped at `chain_max`; a chain of `chain_min` grows the number kept by one, never past `n_max`; the oldest pad closes when one more than kept lands; a pearl stays inside the ropes for its whole life; TILT's lane holds `pads` pads between the enemy and the farthest corner.
- [ ] `bass_sax_fights.rs`: BASS SAX against TUBA, VIOLIN, SNARE DRUM and TARGET DUMMY, 10 seeds each, every fight ends, no NaN, at least half end in a K.O.; print the win count.
- [ ] `cargo check -p bf-sim --all-targets`, `cargo clippy -p bf-sim --all-targets -- -D warnings`; commit.

### Task 3: The fighter folder without its look (`bf-content`)

**Files:**
- Create: `studio/crates/bf-content/src/fighters/bass_sax/{mod,state,card,personality,voice,sound}.rs`, a placeholder `bf-content/data/models/BASS SAX.json` (replaced in Task 6)
- Modify: `fighters/mod.rs`, `fighters/shared/panels.rs` (`pub fn bass_sax`), `cards.rs` (Woodwinds), `composer.rs`, `fit.rs`, `personality.rs`, `registry.rs` (`PORTED`), `starter.rs` (BASS SAX v TUBA, theme `hot_jazz`), `docs/ballfight/RULES.md` (colour row)

**Consumes:** the events and `BUMPERS` rows of Task 2.
**Produces:** `state::{pops(ev, k) -> Vec<(t, chain, x, z)>, tosses, lands, flips, pearl_bounces, tilts(ev, k, t_end) -> Vec<(t0, t_tip, t_slam)>}`; `BassSaxVoice`, `BassSaxSound`, `CARD`, `PERSONALITY`.

- [ ] Voice: BARI SAX's synth a fourth lower with a darker tilt, more breath and a slower attack; register (32, 58).
- [ ] Part (`sound.rs`, after OCTOBASS's): key clack on a toss, thunk on landing, slap-tongue pop per pop one scale step higher per chain number, lever clack per flip and a short honk on a bat, pearl ticks and bumper dings, one long growling honk bending down across a TILT, cut by a thud at the slam.
- [ ] Card, personality (three motifs of the spec), panel (rows of round pads, brass rings on midnight blue), wiring, colour row.
- [ ] `cargo check -p bf-content --all-targets`; commit.

### Task 4: The look, classic and bold

**Files:** Create `fighters/bass_sax/look.rs` and `bold.rs` (after OCTOBASS's and `docs/studio/bold-effects.md`).

- [ ] Classic: the model as the ball; pads, levers, pearls and the tilt shading drawn plainly from `BUMPERS`; knock-out shards.
- [ ] Bold: the spec's Look section, move by move, with `bold::Nums::of(cfg)` set in `setup_as`; `bold_status` reports the TILT stun; `bold_hit_size` grows with the chain number.
- [ ] `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt`; commit and push.

### Task 5: Dev fights and counts

**Files:** Create `studio/fights/dev/bass_sax_vs_target_dummy.toml`, `bold_bass_sax.toml`, `bold_bass_sax_low.toml` (after the OCTOBASS ones). Modify every fighter count the SOPRANO SAX notes list (KindSnap, PORTED, SCORE, fit FIGHTERS, composer ALL, sockets setup/frame, cards Woodwinds, the app's "N fighters").

- [ ] Write the files, bump the counts to the number on the build branch plus one; `cargo check --workspace --all-targets`; commit and push.

### Task 6: On the owner's PC (one Remote Control session, own worktree `.wt\bass-sax`)

- [ ] Model: look up at least five photos of a B flat bass saxophone, note shape and proportions in `studio/reference/models/bass_sax/NOTES.md`, write `studio/scripts/models/bass_sax_model.py`, generate `bf-content/data/models/BASS SAX.json`, compare renders with the photos and correct once.
- [ ] `cargo test --release -p bf-sim --lib bumpers`, `--test bass_sax_fights`, `--test sockets`, `--test all_pairings` (once more with `ALL_PAIRINGS_SEEDS=40`), `cargo test --release -p bf-content bass_sax`, plus the registry, personality and card tests.
- [ ] Lenient balance: adjust the roster numbers until BASS SAX wins between a quarter and three quarters of the quick fights and a full TILT lands 12 to 15 HP; write the final numbers into the spec.
- [ ] `ballfight moves fights/dev/bold_bass_sax.toml` and `_low`: look at the sheets of all four moves, fix what does not read (eye test, one pass). Render `bass_sax_vs_target_dummy.toml` once and copy the video and three frames to the project files.
- [ ] Commit, push, run `clean-builds.ps1` report (deleting needs the owner's own approval in the thread).

### Task 7: Merge

- [ ] Merge the build branch into this branch, resolve the dispatch-list conflicts with the siblings, bump counts, `cargo check --workspace --all-targets`, push with `PC-Tests:` lines for `bass_sax_fights`, `sockets`, `all_pairings` and `-p bf-content`.
- [ ] When the PC tests pass, merge PR #31 into `claude/project-thread-h102zt`. Tell the Voice Engine 2 thread that BASS SAX joins the reeds, update project memory, tell Aedan. No install.
