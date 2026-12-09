# Intro card hooks: requested by, the question, records and pips (design, 2026-12-09)

Aedan's picks from the intro card idea page (https://claude.ai/artifact/Kpps1MMgi4p5cDuuxcoeHe, the first section
shows this design moving): **R2 R3 R4 R5 R6 R7 Q1 Q3 T1 T3 O1.** Why: give a viewer a reason to stay past the first
four seconds and a reason to comment, credit the people who ask for fights ("the option for a requested by (user)
text" was the one thing asked for by name), and make the opening more eye catching.

Goals: the eleven picks read as one opening, not eleven stickers. Same length, same music, same seeds as today.
Not in this job: starting the fight sooner (O2), any new look for the panels (the L ideas), odds, champion tags.
It would be a failure if: the card became too crowded to read the two names, anything flashed white, the result was
given away, or a fight already made rendered differently.

## What gets built

Everything rides the bold card (`bf-picture/src/title/bold.rs`) and the bold ring. The opening keeps its clock: the
card owns bar 0 and breaks at the end of it, the countdown owns bar 1.

**The card, beat by beat**
1. Beat 1: both names slam and both balls fly in together, right about a tenth of a second after left (O1). If the
   fight has a requester with a comment, the comment pops up in the middle of the card as a speech bubble: the handle,
   the comment, and under it the requester's pick in that fighter's colour when one is set (R2, R5). With a requester
   but no comment the bubble is a plain "REQUESTED BY" plate with the handle.
2. Beat 2: one block per fighter slams into the card's two empty corners (upper right for the left fighter, lower
   left for the right fighter). Top to bottom: a header in the fighter's colour with its section ("TEAM WOODWIND"),
   the record ("RECORD 4-4"), and three rows of five pips: POWER, SPEED, REACH (Q3, T1, T3). The pips fill one by one.
3. Beat 3: VS slams where the bubble was, cracks the divider as today, and the bubble pops away.
4. Beat 4: the balls lunge and the card breaks like glass, as today. The blocks are part of the glass.
   REMATCH still takes the place of VS on a rematch.

**The countdown (3, 2, 1)**, above the ring, inside the safe zone, gone on FIGHT!:
- Line 1, large, gold: "WHO WINS?" (Q1).
- Line 2: the two sections as the two answers, each in its fighter's colour: "WOODWIND OR BRASS?" (Q3). When both
  fighters are in the same section it names the fighters instead: "FLUTE OR CLARINET?".
- Line 3, small plate: the credit, changing on each count (R3, R4, R5). Count 3: "REQUESTED BY @HANDLE". Count 2:
  "@HANDLE PICKS TROMBONE" when a pick is set, otherwise "AND @SECOND". Count 1: "+ 6 MORE ASKED FOR THIS" when more
  people asked than were named. Lines that do not apply are skipped and the one before stays up. With no requester
  line 3 reads "COMMENT BEFORE FIGHT!".

**During the fight:** the first handle is on a sign held up in the front row of the crowd from FIGHT! to the end
(R7). It bobs with the crowd and ducks when the front row ducks.

**At the K.O.:** under "X WINS!" a plate answers the pick: "CALLED IT, @HANDLE" (gold) or "NOT TODAY, @HANDLE" (R5).
The line that today reads "COMMENT THE NEXT MATCH-UP" becomes "WANT A FIGHT? / COMMENT YOUR MATCH-UP" (R6).

**In the app**
- Match-up screen, a "Request" row under the fighters: "Requested by" (one or more handles, commas between), "Their
  comment" (one line), "Their pick" (nobody, left fighter, right fighter), "How many asked" (a number, optional).
  All empty by default. Saved with the fight.
- Settings, an "Intro card" row with four switches, all on by default: "Both names first", "Who wins question",
  "Records", "Stat pips". "Both names first" off gives today's card exactly (left, VS, right, no blocks, no bubble):
  a request then shows from the countdown on (credit line, sign, K.O. answer).
- The Match-up screen's preview card shows the new card.
- Records are counted when a render starts, the way REMATCH is decided: wins and losses of that fighter over every
  fight ticked Uploaded in Matchups, this fight not counted. A fighter with none shows "NEW".
- The pips come from a table of three numbers (1 to 5) per fighter, measured with a new command-line tool
  (`ballfight tape`) from practice fights under the rework rules: POWER is damage per landed hit, SPEED is average
  speed, REACH is the average distance at which its hits land, each ranked against the roster and cut into five even
  groups. The table lives in bf-content and is re-measured when a fighter is reworked.

**The fight file** (the render draws only what the file says, so a saved fight always renders the same):
new optional `[picture]` keys, read only with the bold effects.
- `opening = ["together", "question"]`: which parts are on. Absent means today's card and countdown.
- `requested_by = ["@bandkid_22", "@tbone.tina"]`, `request_comment = "flute vs trombone!!"`,
  `request_pick = "TROMBONE"`, `request_count = 7`.
- `records = [[4, 4], [7, 2]]` and `tape = [[2, 5, 3], [5, 2, 4]]`, left then right, written by the app when the
  render starts. Either one absent leaves that part of the block out; both absent leaves the block as the team
  header alone when "question" is on, and no block otherwise.
The reworded K.O. line applies only when `opening` is present. A pick or a count without a handle is ignored.

**Sound:** the three title hits stay on beats 1, 2 and 3. Beat 1 is the left fighter's hit, beat 2 the right
fighter's (as the blocks land), beat 3 the VS crack. No new sounds.

## My calls
- VS moves from beat 2 to beat 3, on every new fight, so the order is the same with or without a request.
- Team, record and pips are one block per fighter, not three tags each.
- WHO WINS? and the section question are one question; the sections are the answers.
- The comment goes on the card and is short: it is fitted to the bubble's width and cut after about 24 letters.
  The app shows the handle and comment as they will be drawn; letters the video's lettering cannot draw are dropped.
- Handles longer than the plate or the sign are shrunk to fit, then cut.
- One sign only, for the first handle.
- The app already ends with a comment ask, so R6 rewords it and adds nothing.
- Records count uploaded fights only, the rule REMATCH uses.
- Which three stats (POWER, SPEED, REACH) and that they are measured, not typed in.
- No white flashes, nothing rises in pitch, nothing says who wins before the K.O.
- Fights already made, classic fights and every reference picture stay byte-exact: no `opening` key, no change.

## Approaches considered
- **The fight file carries everything and the render draws what it says (chosen).** Same pattern as REMATCH. A fight
  renders the same next month, and old files are untouched. Costs some plumbing in the app.
- The render reads the history and the stats itself. Less plumbing, but the same file would render differently after
  the next upload or re-measure, and the picture code has no business reading the app's history.
- Text burned onto the finished video in a pass after the render. No engine work, but the text could not break with
  the glass, sit in the crowd or follow the camera, which is most of what makes it eye catching.

For the layout: everything on the card was dropped (the card is whole for 1.6 to 2 s, about four words of reading);
a different subset of the picks on each video was dropped because each fight would lose parts Aedan asked for (the
Settings switches still allow it by hand). Chosen: split by reading time, short things on the card, sentences in the
countdown, the pay-off at the K.O.

## Left to the builder
- Exact sizes and positions in the real 360x640 frame, inside `SAFE` and off the button column, checked for the
  longest names, all five sections and a 24-letter handle.
- Where the request fields live in the draft and how they reach the fight file; the wording of the app's labels.
- How `ballfight tape` samples (pairs, seeds, forms) as long as it finishes in about a minute and is repeatable.
- Tests: only what changed. A fight with every part on, one with none (must match today byte for byte), a
  same-section fight, a fighter with no record.
