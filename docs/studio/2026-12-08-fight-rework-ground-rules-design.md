# Fight rework, ground rules: design (2026-12-08)

Status: waiting for Aedan's approval. Nothing here is built.

## Why

Aedan, 2026-12-08 15:16Z: "We are going to improve/rework each fighter one by one. The goal is to enhance the
fighters' character, fighting style, and action spectacle. Each fight should be much more exciting and action
packed, and each fighter should feel and look powerful. [...] Fighters should not just bounce around aimlessly,
they should all have intent with their movement that fits their fighting style and character. [...] Before
starting on the fighters, brainstorm general principles/global changes that might help fights be more action
packed, or help make the fighters better."

This document is that first step: the shared ground the 46 fighter reworks will stand on. The fighters themselves
come after it, one at a time, each with its own idea page and its own approval.

What the engine does today (`bf-sim/src/fight.rs`, `move_step`): every ball flies in a straight line at one shared
speed (`V` 2.6), and only a rope or a hit turns it. Nothing steers. Measured in real fights: a ball is heading
toward its enemy about a third of the time, 71% of hits are taps under 1.6 HP, and 30 of the 138 special moves
are a plain speed-up or shield.

## What Aedan picked

From the idea page https://claude.ai/artifact/KeKBbAqjexg6doMBCeRXwF (every clip a real render from a throwaway
test rig; source and rig in the project files under `ballfight-studio/global-principles/`). His words,
2026-12-08 16:22Z:

"GS2 GM1 GM2 GM3 GM4 GM5 GM7 GM8 GM11 GP1 GP2 GP3 GP4 GP5 GP6 GP7 GP9 GL1 GL3 GL6 GF2 GF3 GF4 GF5 GF6 GF7 GH1 GH2
GH4 GH5"

- **GS2, Footwork.** Fighters steer, sprint, slow down and stop. They touch the ropes when knocked there or when
  they mean to.
- **The moves a brain is made of:** GM1 hunt on its beat, GM2 keep its distance, GM3 circle, GM4 cut off, GM5 wind
  up and charge, GM7 walk them to the ropes, GM8 read the enemy, GM11 weight classes.
- **The shape of a fight:** GP1 exchanges, GP2 heavy hits send them flying, GP3 rope slams, GP4 follow-ups, GP5 the
  fight heats up, GP6 no dead air, GP7 specials get set up, GP9 every strength has a cost.
- **Power:** GL1 1000 HP (his own idea, 15:24Z: "a lot of attacks just do 1 or 2 damage (or less, which then
  rounds to 1 even though it doesn't do 1 damage)"), GL3 tells, GL6 attacks aim properly.
- **The standard every reworked fighter meets:** GF2 it makes its own hits, GF3 a loop you can read, GF4 you would
  know it by how it moves, GF5 no plain speed-ups or shields, GF6 a weak spot, GF7 on the music.
- **How we work:** GH1 new fights only, GH2 starter brains for everyone first, GH4 fighter pages in the real app,
  GH5 re-balance after every fighter.

Left out, so not built: GS1, GS3, GM6 own the middle, GM9 off the ropes, GM10 slip out, GP8 finish with the big
move, GL2 body language, GL4 fewer bigger hits, GL5 level-ups change the fighter, GF1, GF8, GH3, GH6.

In the same message, two standing asks for the fighter stage:

- "I want each brainstorm to be very detailed with lots of attack ideas and to have the visuals, mechanics, and
  behaviors of each be extremely polished."
- "I'd also like the special attacks to all actually play noise/notes, which is something that was lost with some
  attacks in the recent composer update."

Earlier decisions that still hold: every fighter's style is fully hand-made (2026-12-04 23:45Z), and many attacks
get reworked to fit the style (23:46Z).

## Goals

- Every fighter moves with a purpose a viewer can read, and the purpose fits its weapon.
- A fight is a string of short exchanges across the whole ring that gets faster toward the K.O.
- A big hit looks big: the victim flies, the ropes hurt, the numbers read.
- All 46 fighters think from the first release, so no fight pairs a thinking fighter with an aimless one.
- The shared parts are built once and are solid enough that a fighter rework is only that fighter's own work.

## Non-goals

- No fighter gets its hand-made style or new attacks here. Starter brains are plain on purpose.
- No new hit effects (the hit-impact set of 2026-12-05 stays as it is) and no body language (GL2 was left out).
- No change to the music system. Dashes and charges start on the beat grid, and rope slams count as hits, so the
  composer needs nothing new.
- No install. Aedan asks for those.

## Anti-goals

- An old fight, seed or recording that plays differently.
- The stronger fighter pinning the other in a corner (what brains without pacing did in my tests: 56 HP in 6 s).
- A match-up where one fighter cannot touch the other (a fast keep-away Piccolo against a slow hunting Tuba: 0
  hits in 50 s).
- 46 fighters that all move alike, or movement that looks like twitching.
- A tell that lies: a ring or aim line for an attack that then does something else.

## Constraints

- **Old fights replay exactly.** Everything is behind a switch that only new fights carry. With the switch absent
  the engine takes today's code path untouched, so the Python parity tests and every golden recording stay as
  they are.
- **Deterministic.** A brain reads only the fight's own state and its seeded generator, on the fixed step, with
  the engine's own maths (`dmath`), so a fight is the same on the PC and in the cloud.
- Engine 1's look, drawn as Bold-look effects like everything since 1.9.0. Windows only. Never touch `projects/`,
  `reelkit/` or `series/`. GUITAR and SAX stay retired.

## Approaches

**A. One shared footwork and pacing layer; each fighter's brain is its own hand-written file made from shared
blocks (chosen).** The engine gains a movement model, the pacing rules and a kit of moves (the GM blocks). A
fighter's brain is a small Rust file that decides which block runs when, with its own numbers and, after its
rework, its own unique move. Pacing rules and tells work the same for everyone, so any fighter can read any
other. This is the only way that gives both "hand-made per fighter" and "feels like one game".

**B. Each weapon steers its own ball, no shared layer.** Nothing to design up front, but 46 separate steering
codes, the pacing rules (exchanges, slams, heat) would be written 46 times, and a fighter could not read another's
tells in a common way. Rejected.

**C. Brains as a table of numbers in the roster, run by one generic brain.** Quick, and it is how the starter
brains are made here (inside A). As the final form it cannot hold a move nobody else has (GF4), and Aedan chose
fully hand-made styles. Rejected as the end state.

Aedan hands the how to me, so A is my call.

## The design

### 1. The switch (GH1)

- A fight file gains `rework = 1` and `forms = [n, n]` (one entry per fighter). Absent means today's fight. The
  Studio writes them into every new fight, as it writes the Bold look. A recording carries `rework` and `forms` in
  its `rules`, listed only when set, as `swat_cobras` is.
- A fighter's form: `0` today's fighter (only without `rework`), `1` its starter brain with today's attacks, `2`
  and up its reworked self. A new fight takes each fighter's newest form. A fight made while the Tuba was a
  starter keeps `forms` saying so and replays that way after the Tuba's rework ships.
- A form is frozen once it merges. A later change to a shipped fighter is a new form number.

### 2. Footwork (GS2) and weight classes (GM11)

Under `rework`, `move_step` no longer pushes a ball along its heading. Each step:

1. The fighter's brain returns a **want**: a direction and a speed from stop to sprint.
2. The engine eases the ball's real velocity toward the want, limited by that fighter's **top speed**,
   **acceleration** and **turn rate**. No instant turns, so movement reads as weight, not twitching.
3. While a fighter is **staggered** from a hit (see GP2) it has no control: it flies along the knock and bounces
   off the ropes as balls do today.
4. In control, a fighter stops at a rope instead of bouncing, unless its brain means to use it.
5. A bump between the two balls shares the push by **weight**, so a heavy fighter ploughs through a light one.

Every fighter has four body numbers: top speed, acceleration, turn rate and weight. Starters use three classes
(light, middle, heavy: weight 1, 2, 4, top speed about +15%, 0, -15% around today's `V`), set by the size of the
real instrument. A rework sets its fighter's own numbers.

Whatever drives a ball itself today keeps doing so and the brain waits: walking, struts, dives, swans, anchors,
holds, stuns, rewinds. Fighters that stand still by design (the hoppers and walkers: BASSOON, TIMPANI, CONTRABASS,
SOUSAPHONE, BASS SAX, BASS DRUM while rolling) keep that mechanic as starters, and their starter brain chooses
where the hop, walk or roll goes.

### 3. What a brain can see and ask

- **Its own weapon**: when it next strikes, from what range it lands, whether it is loaded or recovering. Each of
  the 45 weapon kinds answers these three questions (small, per kind).
- **Tells**: every announced attack publishes one record: who, a shape on the floor (line, circle or cone), when
  it starts and when it lands. One record feeds three things: the picture draws it (GL3), the enemy's brain may
  dodge it (GM8), and the banner timing uses it (GP7). A tell is published only by the code that then really
  attacks there, so it cannot lie.
- **The fight**: both positions and velocities, HP, levels, the beat clock, the exchange state (GP1), heat (GP5).

### 4. The kit of moves

Shared, tested blocks a brain picks from. Each takes the fighter's own numbers.

- **GM1 Hunt on its beat**: close in just before the weapon fires, strike, peel away while it reloads.
- **GM2 Keep its distance**: hold the range the weapon likes, back off and slide sideways when pressed.
- **GM3 Circle**: orbit the enemy at the weapon's length.
- **GM4 Cut off**: go to where the enemy is going, rope bounces included.
- **GM5 Wind up and charge**: plant for a beat, aim, cross the ring in one dash. Publishes a tell. Starts on the
  beat grid (GF7).
- **GM7 Walk them to the ropes**: stay on the centre side and press, so hits push the enemy toward a rope, a
  corner or the fighter's own traps.
- **GM8 Read the enemy**: when a tell covers the fighter and there is time, step out of it, then return to the
  plan. Each fighter has a reaction time and a miss chance, so dodges are not perfect. A staggered or winding-up
  fighter cannot dodge.

Not in the kit: GM6, GM9, GM10. Without GM10 a fighter hit against the ropes has no reflex of its own, so corner
pile-ups are held off by GP1 and by the throw-back in GP3. If the stage 1 measurements still show pile-ups, that
goes back to Aedan as a finding. It is not added quietly.

### 5. The shape of a fight

Rules in the engine, the same for everyone. Starting values come from the test rig and get tuned in the build.

- **GP1 Exchanges.** After a heavy hit lands, the attacker must back off for two beats (one follow-up allowed, see
  GP4) and both fighters reset. A hit is heavy when its attack has a strong knock or it takes 4% of full HP or
  more.
- **GP2 Heavy hits send them flying.** A heavy hit throws its victim about twice as far as today and staggers it
  until it stops skidding. Taps move a victim as they do today.
- **GP3 Rope slams.** A staggered fighter that reaches a rope fast takes about 30 of 1000 HP more, credited to
  the attacker as a hit of kind `rope_slam`, and is thrown back toward the middle. Once per knock and never twice
  within 0.9 s. The picture marks it on the rope. Target after tuning: two to six slams a fight.
- **GP4 Follow-ups.** While its victim is flying from a heavy hit, the attacker may sprint after it for one more
  strike. Then the GP1 break applies.
- **GP5 The fight heats up.** Each level-up makes a fighter about 12% quicker and shortens how long it backs off.
  Under a quarter of its HP it stops backing off. The last seconds are the fastest of the fight.
- **GP6 No dead air.** Two bars with no hit from either side: both brains drop their plan and commit to a charge.
- **GP7 Specials get set up.** A special no longer fires the instant it unlocks. Its brain first moves to where it
  will land, within a deadline of two bars, then fires on the beat. If the deadline passes it fires anyway. The
  name banner goes up when the wind-up starts, with the tell.
- **GP9 Every strength has a cost.** Built into the starters: a shooter slows to about 60% while it fires, a heavy
  swing leaves one beat of recovery, a charge cannot turn. A rework must name its fighter's cost.

### 6. 1000 HP (GL1)

Under `rework` every number a person sees is times ten: the HP bars, the HP tag on the ball, hit numbers, combo
totals, and the Studio's own figures for these fights. My call: the engine keeps counting in today's units
underneath, because the music's reading of hit sizes, the hit-effect thresholds and old recordings all use them,
and the screen is identical either way.

Rounding: a number is rounded to the nearest whole. A lone hit never shows less than 1. Ticks smaller than 1
(a drain under a low handicap) only appear in their run total, which is rounded from the true sum, so nothing on
screen claims damage that did not happen.

Brains make fights much shorter before balancing (TRUMPET v TROMBONE over 16 seeds: K.O. at 28 s today, 14 to
17 s with brains, the same 35 or so hits). Auto-balance already aims every fight at a K.O. near 50 s by scaling
both fighters' damage, so it will settle on lower damage and a full-length fight then holds about twice the hits
and exchanges. That is the reason 1000 HP is needed, not just nicer: single hits would otherwise read as 0 or 1.

### 7. Tells (GL3) and aim (GL6)

- **Tells**, drawn from the tell records in the Bold look: a gold ring fills round the attacker during the
  wind-up, a dotted line or outline shows where the attack will land, brackets close on the target, and the launch
  gets a burst. Drawn for every charge and every set-up special from the first release.
- **Aim**: a reworked attack aims fully at where the enemy will be. Starters keep today's aim, because today's
  attacks were tuned around it. Misses then come from the enemy getting out of the way.

### 8. Starter brains (GH2)

All 46 fighters get form 1 in one release: today's attacks, a body class, and a starter plan made from the kit by
a table (which block when, at what range, with what cost). Plain, but never aimless. Every starter must land hits
on the standing target dummy and must not be shut out by any other starter, checked by the tools in stage 4.

### 9. The standard and the process for each fighter rework

Not built here. Recorded so every later thread works to it.

Each rework's idea page (GH4): real clips from the real app, against the target dummy and one rival, today beside
the idea. Per Aedan: very detailed, many attack ideas, and the visuals, mechanics and behaviour of each polished
before he sees them. The nine sketch pages of 2026-12-05 (Tuba to Cello) are redone this way.

A rework is finished when its fighter:

1. beats a target that stands still (GF2);
2. has a loop of set up, strike, reset that reads within five seconds (GF3);
3. can be told apart by movement alone, with one move nobody else has (GF4);
4. has no plain speed-up or shield left (GF5);
5. has a named moment when it is open, which enemy brains go for (GF6);
6. starts its attacks, dashes and charges on the beat, with moves named after real playing techniques (GF7);
7. plays a sound or notes of its own on every special move, under Composed as well (Aedan, 2026-12-08);
8. aims fully (GL6) and names its cost (GP9);
9. wins between 35% and 65% against the other 45 at even handicaps, tuned before it merges (GH5).

Order: TUBA first (Aedan, 2026-12-04: "Tuba is the most boring fighter"), then the worst measured.

## Build stages

1. **Engine.** The switch and forms, footwork, body numbers, stagger, the brain interface, tells as data, the kit,
   the pacing rules. Tests as below.
2. **Starters.** The three weapon questions for all 45 kinds, the starter table for all 46 fighters, set-up for
   today's specials.
3. **Picture and Studio.** Numbers times ten, tells, the slam mark, banner timing. New Studio fights carry the
   switch. Auto-balance and the seed finder are unchanged: they simply fight the new rules.
4. **Tools.** The still-target check and the all-pairs table for every starter, the clip maker for fighter pages,
   and a sound check that lists every special move with no sound of its own under Composed. That list is reported
   to Aedan; each fighter's silent moves are fixed in its own rework, where the moves are being redesigned anyway.
5. Merge into the build branch. Then the Tuba page.

## Tests

Only what changed, per the standing rule.

- Old fights: the parity and golden tests pass untouched; one test proves a fight file without `rework` gives the
  same recording hash as before this work.
- Determinism: the same new-rules fight twice gives one hash; three fights give the same hash in the cloud and on
  the PC.
- Each kit block and each pacing rule: a small scripted fight with the expected events (`tell`, `dash`, `dodge`,
  `rope_slam`).
- Measured over 200 seeds for six pairs, reported with the build: time more than half a ring apart, longest wait
  for a hit, time spent in corners, slams per fight, K.O. time before and after auto-balance.
- New golden recordings for three new-rules fights.

## Left to the builder

- Every starting value above, tuned against the measurements.
- The starter table itself and each fighter's body class.
- Module layout (suggested: `bf-sim/src/footwork.rs` and `bf-sim/src/brain/` with `blocks.rs`, `pacing.rs`,
  `tells.rs`, `starter.rs`, and later one file per reworked fighter).
- The exact drawing of tells and the slam mark, within the Bold look's existing helpers.
- The test rig in the project files is a reference for behaviour only. None of its code is kept.
