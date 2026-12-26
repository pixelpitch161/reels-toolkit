# The new Main Event, "The entrance" (ME5): design (2026-12-23)

Status: approved by Aedan 2026-12-23 21:53Z ("Approve and build"). Plan: 2026-12-23-main-event-entrance-plan.md. Aedan's copy, with the picture of the new places: https://claude.ai/artifact/DEdNiZwfBEGcFqGUuXh7pH

## Why

Aedan, 2026-12-23: "I'm not a huge fan of the different arenas for boxing. I'd like to improve the Main Stage arena and
it's variations", then "the whole of Boxing (intro card, arena, hud, etc)", then "just do another round but stick to an
improvement/refinement of today's Main Event arena". From the six refinements on
https://claude.ai/artifact/FtnMZv18JJogi1ARi9L2Rf (ME1-ME6) the pick is **ME5**, all six moods.

Goal: the Main Event (`picture.venue = "main_event"`) draws ME5 from card to loop, in six moods, for every pair of fighters.
Not a goal: the original arena, the other eleven venues, Bar Fight, Stage Dive, the fight itself, its timing, its sound.
A failure even if it works: health that can't be read, a fighter's effects lost in the hall, white flashes, the result
given away early, BALLFIGHT or BF written in the arena, a zoom on the beat, Stage Dive's flat LED wall.

## What is drawn

| Moment | What happens |
| --- | --- |
| Card (to 3 beats + 0.10 s) | each slanted half is that fighter's tunnel in their own card pattern; slab name, ball, team, record, VS; words on today's beats; `cover_frame` as today |
| Card opens (to bar 1) | no shatter: the card folds up into the two entrances (`door_offset` 0 while it covers the frame) |
| Walk in (bar 1 on) | balls roll down the ramps with a light tail and hop onto their spots within about 1.3 beats; `hides_fighters` until then |
| Count, FIGHT! | thick letters drop into the ring and stand; same times as today; FIGHT! fires the fountains |
| Health | two signs over the entrances (y 96-160): name, record chip, HP number, bar with trailing part, three specials |
| Fight | banners, ramps, ring sides and corner flags in each fighter's pattern; the leader's half brighter; under 250 HP that side's lamps breathe slowly |
| Special | the move's name on a cloth from that fighter's sign, their fountains, light down their ramp |
| K.O. | K.O. stands in the ring; the loser's half goes out |
| Winner | the whole hall in the winner's colour, new banners, streamers, one huge cloth with the name |
| Question, loop | WANT A FIGHT? on the same cloth; balls roll back, the entrances grow into the card |

Moods (`VENUE_MOODS`): purple, red_hot, ice_blue, black_gold, classic_boxing, and new **winter_gala** ("Winter gala"),
last in the list. A mood is one table entry (hall ramp, metal, canvas and its print, lights, banner cut, crowd clothes, what it
holds, fountain kind, what falls, boards, posts, letters) plus one entrance drawing.

## Today's features and where they go

One spot under the ring (x 13-302, y 434-500) for everything about the request: the pinned comment stays there from the
card through the count, then flies to the requester's sign at FIGHT! + 0.2 s; WHO WINS?, the answers and the credit lines when there is no
comment; CALLED IT / NOT TODAY after the K.O. Unchanged: request signs in the crowd, records green/red, beat bounce,
shining card names, REMATCH and series tag, crowd laugh, bow and wave, camera flashes, bar crack and break-up, number size.

## Better than the clip

- Damage numbers stay below the signs; the signs are drawn after the effects and after every dimming.
- Flatter signs, and a brighter frame and floor on the visible part of the tunnel.
- Plain patterns (EUPHONIUM, DRUMS): banner trim and a large sewn silhouette of the instrument.
- Two specials at once: each cloth on its own side, the second set of fountains smaller.
- A lower limit for the losing half's light, so crowd and banners always show.

## Calls (Claude's; Aedan can change any)

1. Today's Main Event is replaced; saved fights in it get the new look when rendered again.
2. Only the Main Event gets the new card, signs, count and cloth.
3. The camera is still (pitch 50, dist 27.5, sy 312; today it drifts round 58/27.5/288); shake and a look's tip stay.
4. New fights still start in the Main Event, purple.
5. The half's light follows the HP on screen only.
6. Merge into the build branch when done, videos to Aedan, install only when asked.

## Approaches

- **Draw it in `bf-picture` from the fighters' own card patterns (chosen).** Every pair, every later fighter; the most work.
- Ship painted pictures from the look lab: quick, but a set per pair and mood.
- Change today's venue piece by piece: less work, but today's camera and card leave no room for ramps and signs.

## For the builder

- The reference is the lab's code and stills: `/mnt/project-files/ballfight-studio/boxing-look/round2/work/out/ME5/`
  (`look.py`, `arena.py`, `show.py`, `card.py`, `styles.py`, `moods.py`), judged by eye, not to the pixel. The lab's engine
  hook (`plates.patch`) is never merged.
- A new module under `bf-picture/src/ring/` owns the hall. Layers that do not move (bowl, ramps, gates, signs, card halves)
  are painted once per picture and shared by all threads; only what moves is drawn per frame. Everything is a function
  of time and seed (`bf_core::dmath`), and moves on the 1/30 s look clock at 60 fps.
- Kept hooks: `foe_hud`, `foe_bar_off`, `hud_name`, `hud_alias`, `hud_colour`, `word_gap`, `count_letter`, `wins_colour`,
  `bold_banner*`, `title_*`, `crowd_*`, `tip`, `venue_floor`, `floor_paint`, `canvas_albedo`, `dark_floor`. The signs hand out the
  same `Hud` boxes as today's bars.
- The desk: the Mood row, the Autopilot's mood column and the arena previews read `VENUE_MOODS`; add the name to `MOOD_NAMES`
  and re-make the snapshots that show the row on Windows.
- Speed: a frame at most about 1.3 times today's Main Event (measured 89 ms mean, one thread, cloud machine).

## Checks before the merge

- Sheets of all 60 fighters on both sides: card, sign, banner, ramp, ring side, winner cloth, long names.
- `ballfight arenas <file> --roster` in the six moods, then `cargo test --release -p bf-cli --test every_arena`.
- Original arena and the other eleven venues byte-identical (`ballfight frame` against the build branch).
- No white flash, text in the safe area, last frame joins the first, 30 and 60 fps, frame time.
