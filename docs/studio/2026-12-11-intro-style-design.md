# Intro card style and readability: design (2026-12-11)

Status: approved by Aedan (2026-12-11 03:56Z, "Approve") and built. Picture only: no change to the fight, its timing or its sound.

## Why

Aedan, 2026-12-11 01:43Z: the opening "all goes by pretty fast and its hard to take in all the information across a
comment request, the fighters names and records, and then the text that appears above the arena". He asked for
ideas on readability and then on style.

What the app does today (Flute v Trombone, 132 bpm, a 104-letter comment): about 290 letters go by before FIGHT!
at 3.59 s. The comment is readable for 0.76 s (it appears 0.14 s into the card and VS covers it on beat 3), the
records are corner blocks for about 1 s, and each credit line above the ring lasts 0.37 to 0.90 s.

## What Aedan picked

Two idea pages, every idea a real clip from the app next to today:

- Readability, https://claude.ai/artifact/CSd8JneEqF5kMc6o3SkHjW. His words, 03:10Z: "IC1 IN3 IA5".
- Style on top of those, https://claude.ai/artifact/JNnjEJFahkLfJKRwb8oUYX (its first section, "Your picks
  together", shows all of them at once next to today, and in all 17 arenas). His words, 03:51Z:
  "IK2 IP1 IH1 IR2 IM2".

IH1 replaces IA5's soft band (the page said the two replace each other), so the build is
**IC1 IN3 IK2 IP1 IH1 IR2 IM2**:

- **IC1, the comment stays up.** The comment no longer shatters with the card. At the break it lifts out of the
  glass and rises to the top of the picture over 0.22 s, stays there through the whole count, and at FIGHT! + 0.2 s
  flies to the requester's sign in the crowd, fading over 0.3 s; the sign goes up in the crowd as it arrives. It takes the place of WHO WINS?,
  the two answers and the credit lines in the count. At 132 bpm the comment is now readable from 0.14 s to 3.8 s
  instead of 0.76 s (about 3.0 s at 164 bpm, 4.8 s at 104 bpm).
- **IN3, records in the HUD.** Each fighter's record sits in a chip beside its name in the HUD from the break to
  the end of the fight. The card keeps its record blocks.
- **IK2, shining names.** The two names and VS on the card are metal letters: pale at the top, the fighter's
  colour in the middle, a darker shade at the foot (VS in gold the same way), and a bright glint sweeps across
  them on every beat.
- **IP1, the comment as a chat comment.** A dark rounded card with a lighter edge: a round avatar with the
  handle's first letter in the colour of the requester's pick (gold with no pick), the handle in white, a red
  heart with how many asked, the comment in pale text, and MY PICK: NAME on a pill in that fighter's colour.
- **IH1, broadcast bar.** Behind what sits above the ring in the count, a crisp dark bar across the picture (84%
  ink) with a 4 px stripe at its top and foot, the left half in the first fighter's colour and the right half in
  the second's, and a thin light line along the top. It is sized to what is on it and comes and goes with it.
- **IR2, record colours.** On the HUD chips (dark chip, ink edge), wins in green, the dash in grey, losses in red.
- **IM2, beat bounce.** The names on the card, the comment and the HUD chips hop 3 px up on every beat and ease
  back over 0.16 s, until FIGHT!.

## The cases the clips don't show (my calls, Aedan can change any in a word)

- **A requester but no comment.** The card's "REQUESTED BY" plate gets the chat look (avatar, handle, heart,
  MY PICK pill, no comment text) and breaks with the card as today. In the count, today's WHO WINS?, the two
  answers and the credit lines stay, now on the broadcast bar.
- **Nobody asked.** In the count, WHO WINS?, the answers and COMMENT BEFORE FIGHT! sit on the broadcast bar.
  With the "WHO WINS?" switch off and nobody asked, nothing is above the ring and there is no bar.
- **Several requesters.** The comment card shows the first handle; the heart shows how many asked (the larger of
  "How many asked" and the number of handles), shown from 2 up. Every handle still gets its sign in the crowd, as
  today.
- **Where it flies.** To the first requester's sign as it stands on screen at that moment (the lab flew to a
  fixed spot, upper right). If that sign is off screen, it flies to the upper right as in the lab.
- **A fighter with no record yet.** Its HUD chip reads NEW in gold.
- **Records switched off.** No HUD chips (the bounce and colours have nothing to act on).
- **A long comment.** Wraps as today (up to three lines; big letters for up to two lines).

## Constraints

- Only fights with `picture.opening` and the bold look change. Every other fight, and every series episode, is
  byte-exact as before.
- No new fight-file keys and no new Settings switches: it rides the existing opening and the "Intro card"
  switches (Both names first, WHO WINS?, Records).
- Sound unchanged.
- The app's preview card is drawn by the same code, so it shows the new card with nothing new in the app.
- Every arena: all of it is drawn in the picture's top layer over the arena, so it is the same in every venue and
  mood. Checked before merging with `ballfight arenas` and the every-arena test; the clips page already showed
  the picks reading in all 17 arenas during the count and in the fight.
- Text keeps to the safe area (20,96)-(340,500), as today.

## Approaches

1. **Rework the lab into the real opening (recommended, my call).** Fold the picked parts into the opening code
   (`bold/opening.rs`, the card's word drawing, the HUD), drop the parts not picked and the lab's switch, and
   delete the lab file. One look, no new switches, the smallest code that does what the clips show.
2. **New opt-in look keys** (for example an `opening` entry "style" and a Settings switch). Lets the old look
   come back, but adds a switch nobody asked for and two looks to keep working in every arena.
3. **Keep the lab behind its test switch.** Not something the app can use; only good for trying ideas.

## What changes in the code (left to the builder within the above)

- `bf-picture`: the comment card and its pinned copy, the broadcast bar, the shining names, the HUD chips and the
  bounce move into the opening and HUD code. The lab file `bold/introlab.rs`, its `BF_INTROLAB` switch and every
  lab hook are removed, including the ones for ideas not picked (the held card and its sound change, the subtitle
  comment, records under the balls, the other looks).
- Tests: the opening tests that expect the bubble to break with the card and the credit lines during the count
  with a comment change to the new behaviour; new tests for the pinned comment's timing, the heart count and the
  no-comment and nobody-asked cases; the every-arena test and the byte-exact test for fights without `opening`
  stay green.

## Not in this

- No change to when the card breaks, the count, FIGHT! or the music.
- No change to the K.O. plate (CALLED IT / NOT TODAY) or the end caption.
- No install: it ships in the next version Aedan asks for.
