# Bar Fight, the better version: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** Bar Fight looks at least as good as Stage Dive, every fighter's four attacks are entertaining to watch, and the
rules, the camera, the screen, the sound and the app carry that.

**Architecture:** The rules (`bf-barfight`) stay a pure function of the seed and write a richer record. The picture
(`bf-picture/src/page`) draws that record: a bar at closing time round the page of music, balls that are glasses on
mats, one shared blow, one camera solver, a new screen. Each fighter's attacks are one file in `bf-shows`. The band
(`bf-sound`, `bf-content/src/composer2`) plays what the record says was struck.

**Tech stack:** Rust 1.99.1, the workspace in `studio/`. No new dependencies.

**Spec:** the review of 2026-12-23, twelve reports, r01 to r13, in
`/mnt/project-files/ballfight-studio/battle-styles/shots-design/build/review/reports/` (working copy:
`/home/claude/bf/.superpowers/sdd/2026-12-23-bar-fight-review/`), read with the rulings below. The approved design
(`docs/studio/2026-12-17-bar-fight-design.md`) still holds where neither says otherwise.

## Global constraints

- Aedan, 2026-12-23: "it is significantly weaker visually than Stage Dive. Also, the fighters attacks seem to be uninspired
  and bland" and "For the fighters attacks, take inspiration from their attacks in Boxing where possible. If they seem
  bland in boxing (since some fighters still haven't been reworked), don't limit to trying to stick to their boxing
  attacks. Every fighter should be entertaining to watch".
- His earlier picks stand: his own page and HUD, no copy of Boxing's; straight-down follow cam, no zoom bounce on the beat;
  one warm lamp, shadows close to the fighters; balls never move from their places (a jolt springs back).
- Boxing and Stage Dive must not change by a byte. `studio/crates/bf-picture/src/boxlook/` is never edited.
- Every frame stays a pure function of its number, every match of its seed.
- Frame budget (R81): mean at most 2.0 and slowest at most 3.0 times Boxing's mean frame.
- 360 by 640, safe zone x 20 to 340, y 96 to 500; the phone's buttons at x 300 to 360, y 290 to 640.
- No white full frames; the page's mean luma never jumps by more than 20 L* in 4 frames, LIGHTS OUT excepted.
- No alcohol words, nobody drinks; no real brand, person or song. Never a face, lips or white gloves on a note head.
- Gold belongs to the K.O. and the winner. Red belongs to danger and friendly fire.
- The Voice is shown as MIC.

## Rulings (where the reports disagree or leave it open)

The full list, with why, is in the ledger (`.superpowers/sdd/2026-12-23-bar-fight-better-plan/progress.md`), R99 on.

- **The place** is r01's bar as a soda bar, on r08's page (every prop at half r01's size in units). **The balls** are r02's:
  drink = HP, cream mats with a measuring band. **One lamp:** r01's light, edge, knee and moments; r02's size (screen pixels)
  and way (to the shooter, then with the shot). **The screen** is r10's `14_in_the_bar.png` by its table 3.11.
- **First hit at 2.03 s:** Bar Fight's own lead-in of 0 bars. Bar 1 is turn 1's aim bar, with the card torn away in it.
- **K.O. window** 48.5 to 53.5 s, Bar Fight only. LV2 at 0:08, louder at 0:34 and 0:42, two charges a special.
- r07's reaches on r08's places. "Pop one, shoot again" is built as a constant that is off; "mates join in" and printed
  signs are not built.
- The camera stays on its own side until a4 in a shield turn.
- Ten fighters are being reworked in Boxing now (`/mnt/project-files/ballfight-studio/fighter-reworks-dec23/claims/`). Their
  shows follow the new worlds and are drawn last.

## Review focus

1. One ball a side: a turn with one target, no mates, a match of few turns must not look empty or break the camera.
2. Four a side at the shortest and longest tempo (76 and 176 bpm): mats, numbers and names must not cover each other.
3. Two sides of the same or nearly the same colour, a near-white and a near-black side.
4. A special that a copycat fires (Synth, Turntables, Euphonium): it must be drawn, lit and heard as what it is.
5. A saved fight from before this change: it opens, plays and says nothing wrong.

## Wave 1

All tasks of a wave run side by side, each in its own worktree and branch, and join on `bar-fight/next`.

### Task 1: Rules (`rules`)
**Files:** `studio/crates/bf-barfight/**` (not `cues.rs`), `studio/crates/bf-story/src/bar.rs`, `studio/crates/bf-core/src/turns.rs`,
`docs/studio/bar-fight/{attacks,specials}.csv`, `studio/data/power.json`.
**Spec:** r07 3.2 to 3.12, 3.14, 3.16, 3.17; r12 on doubles and copied specials; r10 3.12 step 6.
**Produces:** `Hit.full: f64`, `Hit.kind: HitKind`, `Turn.forecast: Option<[f64; 2]>`, `Turn.loud: u8`; `read.rs` with
`Match::fired(k)`, `Match::fires_attack(k)`, `Match::blows(k)`; the lead-in of 0 bars.
**Done when:** r07 3.16's table holds.

### Task 2: The place and its light (`place`)
**Files:** `page/{mood,lit,paper,relief}.rs`, new `page/place/`, new `page/lamp.rs`; the layers it adds in `page/world.rs`.
**Spec:** r01 3.1 to 3.8, 3.11 (a), (b), (d); r02 3.2 and 3.5 on the spot; r08 3.10; r12 on the lights' end.
**Done when:** r01 3.11's checks on stills hold and the budget holds.

### Task 3: Balls and the blow (`balls`)
**Files:** `page/{balls,shatter,bites,shots,looks}.rs`, `page/specials.rs` without its banner, `page/strike/**`, new `page/mat.rs`.
**Spec:** r02 3.3 to 3.11; r12's `pose`; r10 3.12 step 5 (signs for states).
**Done when:** r02 3.11's nine points are in.

### Task 4: The screen (`screen`)
**Files:** `page/{hud,skin,cards}.rs`, new `page/{ring,slip}.rs`, `bf-barfight/src/time.rs` `opening`.
**Spec:** r10 3.0 to 3.12.
**Done when:** r10 3.12's column "done when" holds for steps 1 to 4.

### Task 5: The camera (`camera`)
**Files:** `page/camera.rs`, `page/preview.rs`, `drawn_r` in `page/balls.rs`, `bf-cli`'s and `bf-shows`' views.
**Spec:** r08 3.3 to 3.8 and 3.11, on the page already cut.
**Done when:** r08 3.11's numbers hold over 100 matches.

### Task 6: The sound, steps 1 and 2 (`sound`)
**Files:** `bf-sound/src/music/**`, `bf-sound/src/polish/mod.rs`, `bf-content/src/{bar_soundtrack.rs,composer2/**}`, new
`bf-barfight/src/cues.rs`, `bf-export/src/{bar_job.rs,checks/**}`.
**Spec:** r09 3.1 to 3.7.
**Done when:** r09 3.5's checks hold on three matches.

### Tasks 7 to 14: The first sixteen shows
**Files:** `bf-shows/src/fighters/<name>.rs`, one file each.
**Spec:** the fighter's section in r03 to r06, its Boxing moves, `docs/studio/bar-fight/shows.md`.

| Task | Wave 1 | Wave 2 |
| --- | --- | --- |
| 7 (`s1`) | HORN, BASS TRUMPET | EUPHONIUM, OPHICLEIDE, BARITONE HORN |
| 8 (`s2`) | CORNET, SOUSAPHONE | FLUGELHORN, MELLOPHONE, TROMBONE |
| 9 (`s3`) | FLUTE, ENGLISH HORN | OBOE, BASSOON, PICCOLO, CONTRABASSOON |
| 10 (`s4`) | VOICE, CLARINET | BASS CLARINET, CONTRABASS CLARINET, BAGPIPES |
| 11 (`s5`) | ALTO SAX, BASS SAX | SOPRANO SAX, SOPRILLO SAX, SUB-CONTRABASS SAX, BARI SAX, TENOR SAX |
| 12 (`s6`) | VIOLIN, CONTRABASS | VIOLA, OCTOBASS, CELLO, HARP |
| 13 (`s7`) | ELECTRIC, PIANO | BASS GUITAR, ORGAN, SYNTH, UKULELE, ACOUSTIC |
| 14 (`s8`) | DRUMS, TURNTABLES | SNARE DRUM, MARIMBA, ACCORDION, BASS DRUM, TIMPANI |

**Done when:** `show NAME --check` finds nothing, and each attack is what its file's head says to somebody who sees its strip once.

## Wave 2

The other shows; the rules' second half (states, brain, loudness) if wave 1 left it; the hands, the winner and the K.O. in the
bar (r01 3.9); the 200 strikes (r09 appendix A); a review of every wave 1 task and its fixes.

## Wave 3

The app (r11 A to H), shells for one and two a side (r07 3.12), the frame budget, the docs, HANDOFF, the design's tables.

## Wave 4

A second critical review by fresh agents, its fixes, three videos, the report to Aedan. No merge before his okay.
