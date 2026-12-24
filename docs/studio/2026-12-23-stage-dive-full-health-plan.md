# Stage Dive, full health: implementation plan

> **For agentic workers:** each task is one helper's brief. Work through its steps in order and commit after each. Read `Global constraints` and your own task completely before writing.

**Goal:** Stage Dive plays, shows, sounds and is made on the desk by the approved full health rules, on stages of any shape.

**Architecture:** The fight is a pure function: `bf_dive::play::run(&Setup) -> Match` gives the whole record (turns, every event with its beat, lights, health). Everything else reads that record. The picture first turns it into a cue sheet (the director), then draws it with the parts of the first version that Aedan likes: stage, light, fighters, strikes. The music writes one bar a turn from the same record. The desk makes a fight file; the dials, the judge and the search come from the engine crate.

**Tech stack:** Rust workspace `studio/` (edition 2024), own CPU renderer, own synthesiser, egui desk.

**Spec:** [2026-12-23-stage-dive-full-health-design.md](2026-12-23-stage-dive-full-health-design.md), with [stage-dive/moves.csv](stage-dive/moves.csv). For everything it doesn't change, [the first design](2026-12-17-stage-dive-design.md) still holds.

> **December 24, 2026:** all tasks are done. The moves they built were then replaced by a second set, all 196 of them (“I want to make sure each attack is unique and interesting”), and with them went the files of the first set, such as `signs.rs`, `arts.rs`, `props.rs` and `squares.rs`. How the game is built now stands in [HANDOFF.md](HANDOFF.md), “Stage Dive”.

## Global constraints

- Boxing and Bar Fight stay exactly as they are: no change to their pixels, sound, files or screens.
- Same seed, same fight, same picture, on Linux and Windows: random draws only from `bf_core::rng::Generator`, transcendentals only through `bf_core::dmath`.
- Video: 61 s, drawn at 360 x 640, delivered three times as big, 30 or 60 fps. Words and panels stay inside the safe zone the first version checks (`check_dive`'s zone check). Loudness -14 LUFS, a fighter stands 3 dB over the band on its turn.
- The show time of everything is a beat of the record: steps on the beats before the big beat, the hit on it. Clock times (0:12, 0:24, 0:49 to 0:53) are seconds.
- Names: "Stage Dive", "STAGE DIVE", "#stagedive". Shown words are short and plain, no em dashes. No word popups over the stage, no crowd sounds. The camera never moves to the beat. Only the fighter whose turn it is shows its aim. At the end the winner is alone on the stage: nobody dives, no loser comes back up.
- The Mic and the ten newest fighters have no moves here: they are greyed out, never a crash.
- Gates for each crate touched: `cargo fmt --check`, `cargo-look clippy -p <crate> --all-targets -- -D warnings`, its tests.

## Review focus

1. A stage of the user's own at the limits (10 x 5, 8 x 12, one square wide ends, a bridge at the edge): drawn, walked and shown whole, no crash.
2. Free For All of 6 and 4 v 4: tokens, health bars and numbers don't cover each other; the search still finds fights.
3. Fast songs (157, 173 bpm): a turn is 1.4 s; steps, hits and names still read.
4. Fights where somebody goes out by fire at its own turn's start, or two go out at once: tokens, music, crowd and the end stay right.
5. An old Stage Dive fight file (from the first version, never merged) or one with a deleted stage: refused in plain words.

## Files

| Part | New | Changed | Gone at the end |
| --- | --- | --- | --- |
| Engine `bf-dive` | clock, stage, kit, lineup, setup, record, play, moves, brain, dial, judge, tuning | | crate `bf-stagedive` |
| Stories `bf-story` | `stage_dive.rs` | | `dive.rs` |
| Picture `bf-picture/src/dive` | `cue.rs`, `director.rs`, `arts.rs`, `signs.rs`, `props.rs`, `squares.rs`, `numbers.rs` | `geo.rs`, `festival.rs`, `floor.rs`, `camera.rs`, `hud.rs`, `cards.rs`, `banner.rs`, `mod.rs` and the rest | |
| Music `bf-content` | | `composer2/dive.rs`, `dive_soundtrack.rs` | |
| Making `bf-content`, `bf-export`, `bf-cli` | | `dive_picture.rs`, `dive_job.rs`, `checks/dive.rs`, `cmd/*` | |
| Desk `bf-app` | `widgets/stage_paint.rs`, `model/stages.rs` | `model/draft.rs`, `screens/match_sheet.rs`, `state/match_sheet.rs`, `engine/dive/*`, `model/{requests,autopilot,story}.rs`, `screens/cards.rs`, `widgets/{stage_map,turn_strip}.rs` | |

---

### Task 1: The engine (done)

`bf_dive::{clock, kit, lineup, play, record, setup, stage, tuning}`; `play::run` plays the 360 recorded fights of the test game event for event.

### Task 2: Dials, judge, numbers, stories

Brief: `/home/claude/lab/briefs/engine2.md`. Produces:

- `bf_dive::dial::{Dials, Form, dial, form, trouble, Trouble}`, `Setup::with_dials(pace, &home)`, `bf_dive::judge::{Verdict, judge}`
- `bf_dive::tuning::{even, pace, likes}`, `What::Clear { sq }`
- `bf_story::stage_dive::{Sheet, story, facts, marks}`

---

### Task 3: The stage of any shape, the signs, the camera

**Worktree** `/home/claude/wt/stage`, branch `sd-stage`. You own in `bf-picture/src/dive`: `geo.rs`, `festival.rs`, `people.rs`, `sheet.rs`, `floor.rs`, `camera.rs`, new `signs.rs`, `props.rs`, `squares.rs`, and `crate::boxlook` where the stage needs it. Touch the others as little as you can: Task 4 changes their imports, Task 5 rewrites `hud.rs`, `cards.rs`, `banner.rs`, `victory.rs`.

**The look is settled.** The reference is a throwaway patch in `/home/claude/wt/l3b` (branch sd-mech, uncommitted: `git -C /home/claude/wt/l3b diff`, and the untracked `studio/crates/bf-picture/src/dive/lab.rs`). Aedan saw its films and said the visuals are very good. Make the same picture with proper code: no global, no "(lab)", no strings where a type can stand. Its player still runs: `/home/claude/wt/l3b/studio/target/look/examples/dive_lab` with scenes written by `/home/claude/lab/{kit,shape,pf}.py` and `/home/claude/lab/kits/{kitscene,signs2}.py` (contact sheets of every sign and floor thing); use it for pictures to compare with.

**Step 1, a stage from a map.** `Geo::of(map: &bf_dive::stage::StageMap) -> Geo` beside `Geo::new(n)` (the whole square, until the old engine goes). Take the patch's `on`, `is_bridge`, `slabs`, `lips`, `edges`, `off`, `depth`, `find_whole`, and what festival, people, sheet, lines and powers do with them: islands with their own lips, rims and footlights, planks for bridges, the crowd in the gaps and round the islands, hidden by what stands before it.
  The set (LED wall, truss, speakers) has the stage in its middle and is at least as wide as the shape: the films used widths of 8 for twin islands, stepping stones, catwalk and S-bend, 7 for one bridge and four corners, 6 for pit, club and the plain 6 x 6. Give `Geo` that padding itself (`venue`), from the shape alone, so that places given in the map's own squares come out right everywhere (`tc` takes map squares). All 13 stages of `bf_dive::stage::READY` and `PLAIN`, and the largest own ones (10 x 5, 8 x 12), must look right: compare with `/home/claude/lab/pf.py`'s stills for the twelve shapes.
**Step 2, the extras.** The types are in `cue.rs` (`Extras`, `Thing`, `Kind`, `Cell`, `Spot`, `Jump`, `Carry`, `Keys`), already in your tree; change them where the drawing needs it, and commit that early because the director (Task 4) fills them.
  Draw all of them as `lab.rs` does (`thing`, `cell_on`, the beams, jumps, carries, sizes, `amid`): signs on balls in `signs.rs`, what stands and lies on the floor in `props.rs`, lit squares in `squares.rs`. `Ice` is new: a clear block of ice round the ball (the old powers' "root" art is a start). `Hobble` must not look like `Clamp`: the first is a loose teal loop open at the back, the second a closed steel ring with bolts.
  `DivePicture` gets a field `extras: Extras` (empty by default) that its frame draws; fighters on jumps and in the crowd's hands go the ways of `Extras` (the patch's `How::Free`, `away`, `crowd.lab`).
  `floor.rs`: walls, wet squares and holes come from `Extras` with their exact times (rise, stand, sink; crack, gape, close); the old falls, stickies, teetering and per-turn floor go. Two holes or walls side by side must look right on every shape, a hole in a bridge too.
**Step 3, the camera.** `camera.rs` for the new record: `cam_plan(m: &bf_dive::record::Match, geo: &Geo) -> Vec<CamKey>`. Keep `CamKey`, `cam_at`, `picture_time` (the hit stop) and `Shakes`, fed by the new record; throw away what the old rules needed. Design section 6: it fits the whole stage, whatever its shape; it leans toward the fighter that is moving, a bit closer on big stages so nobody looks tiny (on the big field a ball should be no smaller than on the plain 7 x 7's whole view), always keeps the mover, whom it hits and what flies between them in view, and pulls back for hits on the whole stage; it pushes in when somebody lands in the crowd and closes in on the winner after the last knock-out.
  It is calm: one gentle move a turn at most, slow in and slow out, never a jump, never a bounce on the beat, never lower than keeps the front row's feet over the phone app's words (the first version's checks say where). At 173 bpm it may hold still for two turns rather than hurry. Keep the hit stop only for knock-outs and LV3/LOW hits, and it must not move any later beat (as today).
  The whole match is planned at once, so look ahead: the camera is already there when the hit lands.
**Tests:** every ready stage draws without a panic, with everybody's start square on screen inside the safe zone at the whole view; `cam_plan` over `bf_dive::play::run` fights of every kind and stage: mover and victims are on screen at every hit, the speed limit holds, no key at a beat after beat; `Keys`; a still per kind of thing is not empty.
**Look at your pictures**: contact sheets of all 13 stages, all signs (at 1x and as they are at 360 x 640), all things; put them in `/home/claude/lab/out/stage/`. If one looks worse than the lab's, it isn't done.

---

### Task 4: The cue sheet and the director

**Worktree** `/home/claude/wt/cues`, branch `sd-cues`. You own in `bf-picture/src/dive`: `cue.rs` (the acts), new `director.rs`, `arts.rs`, and `mod.rs`, `fighters.rs`, `powers.rs`, `crowd.rs`, `places.rs`, `lines.rs`, `feats.rs`, `rounds.rs`, `shapes.rs`, `specials.rs`, `sweeps.rs`, `waves.rs`, `push.rs`, `fans.rs`. Task 3 owns geo, festival, people, sheet, floor, camera and the drawing of `Extras`; Task 5 owns hud, cards, banner, victory. In their files only change imports, and expect their version to win.

**What this is:** the first version's picture reads the old record (`bf_stagedive::record::Match`: turns with `Moved`, `Swapped`, `Stuck` and so on). In the page films a script turned each new fight into such turns plus extra things, and that is the look Aedan approved. So the old record's shape stays as the picture's own cue sheet, and the script becomes Rust.

**Step 1.** In `cue.rs`, beside `Extras`: the picture's own copy of the old record types it really uses (`Act` for the old `Turn`, `Did` for the old `power::What`, `Moved`, `MoveEnd`; times in seconds), on `bf_dive`'s `Sq`, `Dir`, `Kind`, `Clock`, without the old rules' words (rounds, unlocks, falls into holes, stickies, teetering, friendly outs); `Cues { acts, extras, .. }` with what the modules need (who is still standing when, the last knock-out, the winner).
  `arts.rs`: which art each fighter's ability and three specials use (the old `kit.rs`: `Shape`, `Form`, `Own`, `RowRule`, `tuned`), one row a roster key, without the old rules' numbers. Then no picture module imports `bf_stagedive` any more. `bf_stagedive::special names == bf_dive kit names`, so the special's art is found by fighter and slot.
**Step 2.** `director.rs`: `pub fn direct(m: &bf_dive::record::Match, geo: &Geo) -> Cues`, a port of `/home/claude/lab/kits/fightscene.py` with what it uses from `/home/claude/lab/{kit,shape,fromsim}.py` and `to_match` in `/home/claude/wt/l3b/studio/crates/bf-picture/src/dive/lab.rs`. That script worked from the test game's log; the record now says more, so use it: `Off` ends signs, `Boom`/`Gone` end what was set up (match them by `by` and `what`, the first open one), `Lay`/`Wall`/`Hole` have `until`, `What::Clear` ends floor things early, `Row` has its direction, `Copy` says whose special IDENTITY CRISIS plays (its art and name).
  The lists in the script (`GUARD`, `STICK`, `DROP`, `THROW`, `WAVE`) say how each move is staged; keep them as properties of the art row. Read `/home/claude/lab/kits/kitscene.py` too: it holds the special cases of single moves that were found while filming all 196 (what hides what, which strikes start early, what goes the crowd's way).
  Freeze shows as `Ice` until its fighter's `Skip`, then `Stars`. `Slow` is `Hobble`, `Stuck` and `Dug` are `Clamp`. All 49 fighters by all four moves must be staged by something that shows what the move does: compare with `docs/studio/stage-dive/moves.csv`.
  A turn is one bar, so the next fighter sets off while the last hits still land: acts overlap. Nothing may be cut short or jump because of that. Knocked out: the last hit throws it over the edge into the crowd (`gap_for`), where it is carried and stays.
**Step 3.** `DivePicture::new(m: Arc<bf_dive::record::Match>, art: DiveArt, balls: Vec<BallArt>)` on `direct`. Merge `sd-stage` when its Steps 1 and 2 are in (look with `git log sd-stage`), later `sd-stage` again and `sd-bar`, and make the whole frame work: stage, extras, camera, top bar, numbers, cards. If a part isn't there yet, leave its place clearly marked and say so.
  Then switch `bf-content/src/dive_picture.rs` and the CLI's `frame` for Stage Dive (`bf-cli/src/cmd/frame.rs`) to `bf_dive`, so that `ballfight frame <fight.toml> --seed .. ` draws the new game; fights come from `Setup::from_fight_file` and `play::run`. Other commands stay for Task 8.
**Tests:** `direct` over a few hundred `play::run` fights of all kinds, stages and tempos: every strike lands on its beat; every fighter ends every turn where the record has it; nothing of a fighter that is out is drawn except its flight and the crowd carrying it; every `On` has its thing and it ends with the sign; every plant's thing ends. One real fight of each of the six in `bf-dive/tests/matches` drawn at a few moments without a panic.
**Look at your pictures**: film the first 20 s of a one on one, a 3 v 3 and a Free For All (frames to JPEG, `ffmpeg`) into `/home/claude/lab/out/cues/` and compare strips of frames with the page's films (`/mnt/project-files/ballfight-studio/battle-styles/stage-dive-mechanics/page4/f1.mp4`, `f3.mp4`, and the 196 move clips in `page4/k`).

---

### Task 5: The top bar, health, numbers, names and cards

**Worktree** `/home/claude/wt/bar`, branch `sd-bar`. You own in `bf-picture/src/dive`: `hud.rs`, `cards.rs`, `banner.rs`, `victory.rs`, new `numbers.rs`; `led.rs` where the wall's words need it. Leave the other modules alone except for the few lines in `mod.rs` that call yours.

**Until the director is there** (Task 4 works on it at the same time) `DivePicture` still takes the old engine's match. Give it one more argument, the new record, and make the old one from it with a small stand-in that only knows who stands where (one turn each, steps, no strikes; look at `to_match` in `/home/claude/wt/l3b/studio/crates/bf-picture/src/dive/lab.rs`). That is enough to see your parts on a real stage. The six recorded fights in `studio/crates/bf-dive/tests/matches/*.json` and `bf_dive::play::run` give you matches. Your modules must take only the new record, the names, colours and positions, so that they fit Task 4's picture without the stand-in.

**The first version's looks stay**; the reference for what is new is `/home/claude/wt/l3b/studio/crates/bf-picture/src/dive/lab.rs` (`health`, `pops`) and the page films (`/mnt/project-files/ballfight-studio/battle-styles/stage-dive-mechanics/page4/f1.mp4`, `f3.mp4`). Design section 6.

1. **Top bar** (`hud.rs`): a token for every fighter, its LV2, LV3 and LOW by `Match::lights` (lit when ready, dark when used), red at 300 health and less, dark and crossed out when out. No rounds, no old clocks. The fighter whose turn it is stands out. Four dots count the beats of a turn: the walk beats and then the big one. One on one shows two big tokens with their health as a bar; up to 4 v 4 and six fighters must stay readable at phone size.
2. **Health bar over every ball** and **damage numbers** (`numbers.rs`): the bar in the side's ring colour, what was just lost stays white for a moment, red and blinking under 300. Numbers pop where the hit lands (white; fire and burning orange, poison green, healing green with a plus), bigger for bigger hits, never on top of each other; hits of one attack on the same fighter within a beat may add up into one number that counts up. No words, only numbers.
   Count health from `dmg` and `amount` in time order, not from the `hp` in each event (they can cross by a few hundredths of a beat). The bar never covers another fighter's face: move it when two stand one behind the other.
3. **Names** (`banner.rs`): a special's name on the LED wall and on the side banner, from the moment its turn starts to after its hit (IDENTITY CRISIS: its own name, then the one it copies). At one bar a turn two names never overlap: the next one waits for its own turn's start, and an ability shows no name. On a narrow or deep stage the wall may be small or out of the picture: then the banner carries it.
4. **Cards** (`cards.rs`, `victory.rs`): bar 1's line-up card for one on one, teams up to 4 a side (any mix) and Free For All; everyone flies to its square; no round cards. At the end K.O. on the gold wall, the winners up close (only those still standing), the team photo and the stats card with numbers that fit the game: damage dealt, biggest hit with the move's name, knock-outs, specials, health left. One on one names the winner, teams the side. If nobody wins, the first version's way of ending stays.
   For the stats take what you need from the record yourself in one function with one clear type; `bf_story::stage_dive::facts` (Task 2) will hold the same numbers later.
**Tests:** what is lit, dark, red and out on the bar at a list of moments of the six matches agrees with the record; names never overlap in time over a few hundred fights at 94, 118 and 173 bpm; numbers don't overlap each other in 4 v 4; everything drawn is inside the safe zone (the log's boxes, as the first version checks); every kind of card draws for every kind of fight.
**Look at your pictures** at 360 x 640 and at phone size, for one on one, 3 v 3, 4 v 4, and Free For All of 6; put them in `/home/claude/lab/out/bar/`.

---

### Task 6: The music

**Worktree** `/home/claude/wt/music`, branch `sd-music`. You own `bf-content/src/composer2/dive.rs`, `bf-content/src/dive_soundtrack.rs` and its tests, and in `bf-sound/src/music/` what only Stage Dive uses.

**Goal:** the soundtrack of a `bf_dive::record::Match`, one bar a turn. Design section 7. The first version's sound (band, themes, voices, levels, the falling note, the tape stop, two bars of victory, the loop) stays; its turns were two bars long with a coin, rounds and stings, and that goes. `lab_soundtrack` in `/home/claude/wt/l3b/studio/crates/bf-content/src/dive_soundtrack.rs` is the quick version the page films used.

1. `DiveSound::of(&bf_dive::record::Match)`: turn n hits on beat 4(n + 1); its fighter's steps are on the beats before (`What::Move` with `How::Step`; faster ones on half beats and less), its hits and follow-ups are the `Hurt`s by it (`Cause::Hit` and `Flam`), its things that go off later are the `Boom`s. Missed turns have no bar. Knocked out: `What::Out`.
2. Only the fighter whose turn it is plays the tune: a short note on each step, leading to the note that lands with its hit, and its attack's follow-up hits (two flames, a drum roll, fourteen shells) sound as notes of the tune too, on the beat grid, without turning into a machine gun: at most what the instrument can play, never higher for more excitement. A fighter that stands still plays a pickup into its hit. A turn without a hit has a short, softer answer. Two bars never sound the same by accident, and the theme's tune stays recognisable over the turns: carry it on from turn to turn, whoever plays it.
3. An LV2, LV3 or LOW stops the band while the fighter walks, and the band crashes back in on the hit. LV3 and LOW hit hardest.
4. Going out: one falling note of its own. Two at once: both.
5. The last few turns before the K.O. get the cooler riffs and techniques, not more notes and not higher ones.
6. The last knock-out can come a little before or after the big beat (follow-up hits): the tape stop starts at it. Then two bars of victory by the winning side's instruments still standing, then the loop. The song's length is 61 s at every tempo.
7. The line-up card's bar as in the first version (each fighter a note, the opener first), without the coin's second meaning: a Free For All's fighters in turn order.
8. Levels: -14 LUFS, a fighter 3 dB over the band on its turns, every theme. The first version's checks for that stay.
**Tests:** note times of steps and hits against the record for the six matches in `studio/crates/bf-dive/tests/matches` and for `play::run` fights at 94, 118, 142 and 173 bpm; the band's stops; who plays when; no note above the instrument's or the first version's ceiling; loudness and balance on two whole soundtracks. Callers in bf-export, bf-cli and bf-app are switched in Task 8: they needn't compile on your branch, but list every signature you change.
**Listen with numbers:** you can't hear it, so look at onsets, loudness over time and the fighter's level bar by bar for a one on one, a 3 v 3 and a Free For All, in three different themes, and write the WAVs to `/home/claude/lab/out/music/`.

---

### Task 7: The desk

**Worktree** `/home/claude/wt/desk`, branch `sd-desk`. You own `bf-app` (nobody else touches it now). It doesn't compile at your base: the fight file's `[stage_dive]` section has its new form (`bf_core::fightfile::dive`), the desk still speaks the old one.

**Goal:** design section 8 and section 3's "Your own stages". Look at the first version's screens first (`screens/match_sheet.rs`, `state/match_sheet.rs`, `model/draft.rs`, `widgets/stage_map.rs`, their tests and snapshots) and keep their style: one row on the desk, everything else in the sheet.

1. **The draft** (`model/draft.rs`): `DiveDraft { kind: bf_dive::lineup::Kind, sides / players, stage: a ready key, "plain" or an own stage by name with its map, start, squares, pace, home }`, to and from the fight file without losing anything. One on one, Teams (2 to 4 a side, the same number on both, any mix; a button puts one instrument on every spot), Free For All (3 to 6). Changing the kind or the stage keeps what still fits. Fighters without moves here stay greyed out with their reason.
2. **The match row and sheet:** the row's line reads like "Teams 3 v 3 · The big field · likes Euphonium" (`bf_dive::tuning::likes`, arriving on branch `sd-engine`; until it is there keep it behind one function). The sheet: kind of fight, fighters, stage, a big map where anyone can be dragged to another square of floor, the starts Line, Wall, Arrow, dice (teams and one on one), Apart (Free For All).
3. **The stage menu:** small pictures of the thirteen ready stages with their names and one line each, then the user's own stages (rename, delete, use), with the builder and Surprise me next to it.
4. **The stage builder** (`widgets/stage_paint.rs`): the working model is the idea page's builder, `/home/claude/lab/page2/builder.js` (rules) with `/home/claude/lab/page2/` (page). Paint floor, bridge or gap with a mirror; plus and minus for islands, width, depth, gaps and bridges; Surprise me rolls a stage that is the same for both sides. Limits and words from `bf_dive::stage` (`StageMap::check`, `StageError`); say what is wrong while painting, and offer the page's "link up" fix. Save under a name (`model/stages.rs`, kept with the app's other saved things). The rolling itself is pure code with a seed (`bf_core::rng::Generator`), with tests: 500 rolls all fit, are mirrored, in one piece, and differ.
   "Surprise me for every new fight" is a switch in the stage menu.
5. **Requests** (`model/requests.rs`): a comment can name a stage ("Tuba vs Flute on the twin islands"), a Free For All and teams ("3 v 3"). The stages' words live in one table with a few everyday spellings.
6. **Autopilot** (`model/autopilot.rs`, `screens/autopilot.rs`): a row's Stage Dive settings are the kind of fight and the stage: "any" rolls a ready shape that fits the fighters, never the same one twice in a row; a certain ready one; or one of the user's own.
7. **Cards, timeline, tags** (`screens/cards.rs`, `model/story.rs`, `widgets/turn_strip.rs`): the timeline shows turns of one bar with who hit whom and how hard, who went out and when a special came; no rounds. The new tags' words are in the design.
8. **The engine side** (`engine/dive/*`, `engine/fill.rs`, `seam/*`), when `sd-engine` has them (merge that branch into yours; look with `git log sd-engine`): fights by `Setup::from_fight_file` and `play::run`; Auto-balance is `bf_dive::dial::dial` (under a second: run it by itself whenever fighters, stage, start or tempo change, and save pace and home in the draft); Find fights judges with `bf_dive::judge` and `bf_story::stage_dive`; the desk says `trouble` in plain words ("This stage is too small for a 4 v 4"). Preview frames, the soundtrack and the render job come from Tasks 4, 6 and 8: leave those calls where they are, and if the types no longer fit put one clearly marked stand-in there and list it.
**Tests:** as the first version has them (drafts, sheet, requests, autopilot, UI snapshots where they run on Linux), plus: every ready stage and an own one survive save and load; drag to a gap is refused; switching kinds keeps fighters; the greyed-out fighters. Remove tests of the old rules.
**Look at your screens**: the snapshot pictures of the row, the sheet, the stage menu and the builder, light on words, nothing cut off at the smallest window size.

---

### Task 8: Making the video, the checks and the command line (after 2 to 6)

`bf-content/src/dive_picture.rs`, `bf-content/src/moves.rs`, `bf-export/src/dive_job.rs`, `bf-export/src/checks/dive.rs`, `bf-cli/src/cmd/{check,dive,balance,hash,render,search,sim,sound,story}.rs`, `bf-cli/tests/e2e.rs` on `bf_dive`. New checks: every step and hit is drawn and heard on its beat; the last knock-out lands in the window; everybody's token agrees with the record at the end. Each check fixes itself or is left out, none stops a render. Sample fights `studio/fights/dive/*.toml` with captions that fit the new game, one a kind.

### Task 9: The old rules go (after 7 and 8)

Delete `bf-stagedive`, `bf-story/src/dive.rs`, their tests, tools and CI lines; rename nothing that is in a file format. Docs: `docs/studio/HANDOFF.md`, the first design gets a line that says what replaced it.

### Task 10: Real videos

One on one, 3 v 3, 4 v 4, Free For All of 6, on five different stages, three tempos and themes, 60 fps, looked at from start to end (strips of frames, every special once), then on the PC: tests, a render, the desk by hand. Then Aedan sees them.
