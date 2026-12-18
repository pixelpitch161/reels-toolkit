# Arenas: twelve venues and the new Main Event (design, 2026-12-09)

Short design. Brainstorm pages: round 1 https://claude.ai/artifact/NA5ibt9GxU4cqacdXCZp4Y (twelve venues AR1-AR12, how a
fight gets its arena AC1-AC4), round 2 https://claude.ai/artifact/NiaonaZcXVNUREgeoTd1Qs (Main Event try-outs). The try-outs
were drawn by throwaway lab code behind `BF_ARENA` (draft PR #68); this build replaces that switch with the real thing.

## Intent

Every fight today happens in the same purple arena. Aedan wants more places to fight, with a stronger, televised-title-fight
Main Event as the one every fight starts in. Engine 1's art style, no 3D models.

## Aedan's picks (his words)

- Round 1, 17:28Z: "AR1 AR2 AR3 AR4 AR5 AR6 AR7 AR8 AR9 AR10 AR11 AR12 AC2. Only change is don't have Ballfight or BF anywhere
  in the Main Event one. Just the names of the fighters in the led lights like you have."
- Round 2, 21:34Z: "MR1 MB1 MK1 MK2 MM1 MM2. For the color moods, could I have all of them as a variation option?"

## What gets built

1. **Twelve arenas**, each the look shown in its round 1 clip: Main Event, Concert Hall, Rock Festival, Neon Grid, Jazz Club,
   Fiesta Plaza, Barn Dance, Friday Night Lights, Colosseum, Warehouse Cage, Cathedral, Ice Rink, with their reactions
   (pyro, LED floor tiles, papel picado and confetti, swinging bulbs and so on).
2. **Main Event** is round 1's AR1 with no BALLFIGHT or BF anywhere (canvas print and corner logos gone, the LED boards scroll
   only the two names), plus the round 2 picks, always on in Main Event:
   - MR1 fighter corners: ropes, corner pads and apron stripe on each fighter's half in that fighter's colour.
   - MB1 the boards flash the hitter's colour on a special or heavy hit; at the K.O. they read "K.O. * NAME WINS" in the
     winner's colour.
   - MK1 each side of the stands wears and holds phones in its fighter's colour.
   - MK2 a storm of camera flashes on specials, heavy hits and the K.O.
   - MM1 cold-spark fountains from the four posts on every special, a longer burst at the K.O.
   - MM2 the K.O. confetti in the winner's colour and white with curling streamers (instead of gold).
3. **Main Event moods**, a variation option: Purple (default), Red hot (MP1), Ice blue (MP2), Black and gold (MP3), Classic
   boxing (MP4), each as in its round 2 clip.
4. **How a fight gets its arena (AC2)**: every new fight starts in Main Event, Purple. An **Arena** dropdown, with a **Mood**
   dropdown beside it while Main Event is chosen, picks another by hand.

## My calls (Aedan can change any in a word)

- Where the choice lives: in the fight file's picture section (`venue`, `venue_mood`), not in `arena` (which stays `ring`).
  The arena only changes the picture, so the search key, seeds and the fight itself stay the same whatever arena is picked.
- Old fight files with no `venue` keep today's arena, so posted episodes re-render as they were. It stays on the menu as
  **Original**, so an old file can be moved to a new arena, and a new one back.
- Where the dropdowns go: the Match-up step's bottom strip, a row "Arena" under "Theme".
- MR1 beats the moods where they overlap: in Black and gold and Classic boxing the ropes and corner pads are still the
  fighters' colours; the moods keep their canvas, posts, apron, stands, floor and light.
- The other eleven arenas get none of the round 2 picks (those are Main Event's); their own reactions stay as shown.
- Ring reacts (PR #55: posts shake, LED boards buckle on heavy blows, front rows duck, the final stretch) keeps working in
  every arena; where an arena has no LED boards, its barrier shakes instead of buckling.
- The intro VS card, the victory lap and the preview card are checked in each arena; the arena only changes what is behind
  them.

## Not in this build

Shuffle, follow-the-music and home rings (AC1, AC3, AC4); the round 2 try-outs not picked (MC1, MC2, MR2, ML1-ML3, MM3).

## Build and checks

Branch `claude/project-thread-pt3ysy` (the lab code is rewritten in place; PR #68 is retitled), merged into the build branch
when done, not installed. Checks: fight-file round trip and the old-file default, `no_std_maths`, fmt and clippy, a render
smoke test of one frame per arena and mood, and a glance at real clips of each.
