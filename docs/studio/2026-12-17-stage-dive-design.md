# Stage Dive: the whole design

> **Replaced on 2026-12-23** by [2026-12-23-stage-dive-full-health-design.md](2026-12-23-stage-dive-full-health-design.md): a full health fight instead of pushing each other off the edge. This page still holds for what that one does not change (the desk's flow, the festival, the cards).

> Exported 2026-12-17 from the Claude Doc https://claude.ai/artifact/4mXG3h4kR2XjERxNAgfRtw (the source of truth). Approved in advance by Aedan (2026-12-17 07:32Z): "Once the design is written, approve it and build in this thread". Appendix A is the doc's Powers tab and Appendix B its Specials tab; both tables are also CSV files in docs/studio/stage-dive/.

Dec 17, 2026 · @Aedan

Stage Dive is a turn-based third game for BALLFIGHT Studio: fighters stand on a square concert stage in front of an LED wall and take two-bar turns to walk up and push each other with their own attacks. Pushed off the front or a side, a fighter dives into the crowd and is out. The last side on the stage wins, and the search times that last dive to land between 0:49 and 0:53 of a 61-second video. It was designed as Island (PW4) from Aedan’s picks on a base page and nine phase pages. Aedan approved it in advance (“Once the design is written, approve it and build in this thread”), so it is built in the same thread.

Codes in brackets are the picks each rule comes from. “Claude’s call” marks what Claude decided where the picks left a gap; section 10 lists them all. Every fighter’s push is in the Powers tab and all 147 specials are in the Specials tab.

## 1. What it is, and why

Stage Dive is a third game in BALLFIGHT Studio, next to boxing and Bar Fight: fighters on a square stage take two-bar turns to push each other into the crowd.

- **Matches:** four kinds, chosen on the desk when making a battle: one on one, best of three; squads of one instrument, 2 to 4 a side; mixed pairs, two instruments a side; and a Free For All of 3 to 6, everyone for themselves.
- **The stage:** a square of squares in front of an LED wall, with the crowd in front and at both sides. The wall stops a fighter at the back; off the front or a side is a stage dive, and that fighter is out.
- **Turns:** a turn is exactly two bars. The mover walks up to two squares, winds up and pushes, and the push (or the dive it causes) lands on the one of bar 2.
- **Powers:** every fighter pushes with its own attack from today’s fights, with its own strength, reach and look, and fires its own three specials.
- **The video:** the camera leans toward the play and pushes in on every catch. The music is written turn by turn: only the mover plays, its tune walks with its steps, and the score follows the match.
- **The end:** the last dive is the K.O. The search times it to land between 0:49 and 0:53 of a 61-second video, and the video ends on the winners standing on the stage.

**Why.** Aedan asked for battle styles beyond boxing, then for modes built on each fighter’s own powers (round 3: PW1 and PW4 picked), then for turn-based ones (round 4). For the base PW4 he picked the stage dive look and kept his Shots music: “a turn is two bars” and “the score follows the match” (PL6, PM2, PM4). He asked for “a thorough step-by-step brainstorm of each phase of design”, which became nine phase pages. Stage Dive gives the channel a game where every push is in time with the music, the danger is easy to read (who stands on the edge), and the results start arguments: close fights and stomps both (LC4, and his Bar Fight note that stomps “create viewer arguments and rematch demands”).

**What success looks like**

- From the desk, a request becomes a checked 61 s Stage Dive video as easily as a boxing one, and autopilot makes Stage Dive videos for the rows switched to it.
- Any of the 49 fighters can play in all four kinds of match, with its own push and its own three specials.
- Every push and every dive lands on the beat grid, the K.O. lands between 0:49 and 0:53, and the video loops cleanly.
- Fight cards range from close finishes to stomps, and the tags make either easy to find.
- Boxing and Bar Fight are untouched.

This is the base game. Stage Dive’s own arenas, more stage shapes and its variations (PW4a, b, d, g and h) come later, made for this mode.

## 2. Goals, non-goals, anti-goals

This build is the whole base game for every fighter, every kind of match and every theme; arenas, other stage shapes and props wait for later.

**Goals**

- The match rules of section 5, for all 49 fighters, in all four kinds of match, at all 62 themes.
- The video of section 6: the camera and everything on screen, on Stage Dive’s own stage.
- The music of section 7, written by the app’s own composer and voices.
- The desk, balance, search, fight cards, timeline, autopilot plan and Episodes of section 8.

**Non-goals (not in this build)**

- Stage Dive arenas and variations: PW4a, b, d, g and h, later and made for this mode (JV2, and his JB1 note that a future island arena may set its own back edge).
- Stage shapes other than the square. The Shape menu ships with Square only; more shapes, such as his two islands, come later (his JS1 note).
- Props on the stage: floor monitors, a drum riser, mic stands (no JO pick: the floor is clean).
- Edge saves of any kind: hanging on, a teammate’s catch, the crowd throwing a fighter back, a brace at the edge (no DE pick).
- Autopilot choosing the game by itself (WS1: Aedan chooses each video’s game).
- Posting anywhere (the app never posts, as today).

**Anti-goals (a failure even if it works)**

- Word popups over the stage: no SO CLOSE!, STAGE DIVE!, OOPS!, CLANG! or attack names. Aedan, verbatim: “I don’t want the “so close” or “crowd surf” kind of text popups”.
- Crowd sounds of any kind, the K.O. roar included. Aedan, verbatim: “I don’t want any crowd sounds”.
- Anything after the K.O. but the winners on the stage: no dive into the crowd, no lift for the loser. Aedan, verbatim: “For the winner, it should just show the winner on stage. No diving or bringing the loser back up.”
- The camera bouncing in and out to the beat (his Shots camera note).
- Higher notes for intensity (his standing music rule).
- Whole-screen flashes.
- Only close finishes: stomps are wanted too (LC4).
- A fighter shown on the line-up card that never pushes (FT3).
- Dressing the stage in boxing’s venues (JV2).
- Any change to boxing or Bar Fight fights, videos or the desk while their Mode is chosen.

## 3. Constraints

Stage Dive lives in the same app and keeps every rule a boxing video keeps today.

- The same Windows app, crates, desk, queue, To post, Episodes, autopilot and release path as today.
- Deterministic: a fight plays the same from its seed in the search, the preview and the render. The coin toss, the dice for start squares, the brains’ choices, a Free For All’s turn order and the camera all come from the seed.
- The same video: 61 s, 1080 by 1920, 30 or 60 fps, loop-clean, inside the safe zone. Every render check passes or is fixed by the render’s own fixes; no check stops a render (the standing rule).
- The music system’s rules: Composer 2 writes the fighters’ parts from their idiom sheets and the theme family’s style guide; each fighter stands polish::OVER\_BAND (3 dB) over the band; videos at -14 LUFS; never higher notes for intensity.
- The every-arena rule (studio/CLAUDE.md) binds boxing. Stage Dive has one look of its own (JV2) and is outside it; when Stage Dive arenas come, they get a rule of their own.

## 4. Approaches

Stage Dive is built as its own game inside the Studio, reusing everything around the fight; this is Claude’s call, since Aedan left the how to Claude.

How the design was settled: a base page with four looks and music ideas (picked PL6 stage dive, with PM2 a turn is two bars and PM4 the score follows the match), then nine phase pages with one animated sketch per idea, each phase built on the picks before it. Aedan picked on every page; his notes are quoted where they matter.

**A. Its own game inside the Studio (chosen).** A new turn-based match engine on a grid, next to the boxing engine, and its own scene in the renderer (the stage, the crowd, the pushes, the camera and the on-screen parts). The shared parts learn the third game: the desk, balance, the search and story, the composer and mix, the render job and its checks, the queue, autopilot, To post and Episodes. Bar Fight needs much of the same (the Mode row, the two-bar turn grid, the line-up card, the turn strip, music written turn by turn); what both games need is built once and shared. Bar Fight is being built now, so Stage Dive builds its own engine first, touching no shared files, and widens Bar Fight’s shared parts for more fighters, mixed sides and a Free For All once Bar Fight has merged, checking that boxing and Bar Fight videos come out unchanged (Claude’s call). Boxing stays as it is.

**B. Stage Dive on top of the boxing engine (rejected).** The boxing engine is a continuous fight of two balls in a ring at 120 steps a second, decided by hit points. Stage Dive has squares, turns, walking, pushes, teams and no hit points, so almost none of the ring’s rules would be used, and every change would risk boxing.

**C. A separate tool (rejected).** It would lose the desk, requests, autopilot, the render queue and posting.

## 5. The match

Fighters stand on a square stage and take two-bar turns to walk and push; a side is out when its last fighter has dived into the crowd.

### 5.1 Kinds of match (DM1, DM3, DM4, Free For All, JT2, JF4)

You choose the kind of match when you make a battle (Aedan’s phase 1 note: “Can be selected when making the battle”), on the desk’s setup sheet (section 8.2).

- **One on one, best of three (DM1).** One fighter a side. Push the other off to win the round; the first to win two rounds wins the fight.
- **Squads (DM3, JT2).** One instrument a side, 2 to 4 of it, 3 by default: three Flutes against three Euphoniums. Both sides have the same number unless Balance gives the weaker side one more (BL2, section 8.4).
- **Mixed pairs (DM4).** Two different instruments a side, such as Flute and Clarinet against Tuba and Trumpet. The request’s two fighters lead the sides, and the desk sets their partners (XF1, section 8.3).
- **Free For All (Aedan’s own addition in phase 1, JF4).** 3 to 6 fighters, 4 by default, each for itself; the last one on the stage wins. Two of them are the request’s pair and the desk sets the rest (XF1). Each has its own ring colour.

A fighter that goes off is out for the match (in one on one, for the round). There are no hit points and no lives. Squads and mixed pairs end when a side has nobody left on the stage; a Free For All ends when one fighter is left. The dive that ends the fight is the K.O. (DF1, section 5.9).

### 5.2 The stage (JZ4, JS1, JB1, JV2)

- **Size follows the head count (JZ4):** 2 fighters on 5 by 5; 3 or 4 on 6 by 6 (squads of 2, mixed pairs, a Free For All of 3 or 4); 5 to 8 on 7 by 7 (squads of 3 or 4, a Free For All of 5 or 6). A squad of 4 against 3 after Balance’s extra fighter counts as 7. The setup sheet’s − and + change the size “for experimentation” (Aedan’s JZ4 note), from 5 by 5 to 8 by 8 (Claude’s call); Auto goes back to the head count.
- **Square (JS1).** The setup sheet has a Shape menu with Square in it, so more shapes can join it later.
- **The LED wall stops you (JB1).** The back edge is the LED wall: a fighter pushed into it stops on the back row, and the wall flashes. The front and both sides are open to the crowd: a fighter pushed past them dives in and is out.
- **A clean floor:** no props (no JO pick).
- **One look of its own (JV2):** the sunset festival stage from the phase 2 page, the same in every fight: the stage in front of the LED wall, a speaker stack at each side, the crowd below. Stage Dive arenas come later and may set their own back edge (his JB1 note).
- **Sides:** side A starts in the left half and side B in the right half, as in the top bar. Side A’s speaker stack is on the left and side B’s on the right; the fallen are carried there (section 6.1).

### 5.3 Start squares (JP1, SQ1 to SQ3, MT2)

- **Mirrored halves (JP1):** each side starts in its own half, in the same shape mirrored, so neither starts closer to an edge.
- **Formations** (Aedan’s JP1 note: “presets for formations and a randomize option”): **Line** (each side in a line down its own half, one square in from its own edge: SQ1), **Wall** (both sides right up at the middle, face to face across one empty column: SQ2) and **Arrow** (one out front in the middle, the rest behind it on the wings: SQ3). With 2 or 4 a side the same shapes have fewer or more fighters. On a 6 by 6 or 8 by 8 stage there is no middle column, so Wall leaves the middle two columns empty (Claude’s call).
- **The dice:** each fighter goes on a random square of its own half, never on an edge square, mirrored for the other side (Claude’s call, shown on the phase 9 page).
- **Free For All:** Ring (spaced evenly round the stage, one square in from the edges) and the dice (random squares, never on an edge and never next to each other) (Claude’s call, shown on the phase 9 page).
- **By hand:** you can drag any fighter to another square on the setup sheet’s big map (MT2, section 8.2).
- **Defaults:** Line, and Ring for a Free For All (Claude’s call). When Balance gives one side an extra fighter (BL2), it takes the next square of that side’s shape (Claude’s call).
- Every fight Find fights turns up starts from the squares set on the desk (MT3, the search trying starts, was not picked). Autopilot rolls the dice for each of its videos. In one on one each round starts from the same squares.

### 5.4 Turns and time (PM2, DT2, DW2, IS1, TM1)

A turn is exactly two bars at the video’s tempo (PM2, DT2). Music first: every step, push and dive is on the beat grid (phase 8).

- **The beat plan of a turn.** The mover’s wind-up starts in the last two beats of the turn before. In bar 1 it walks, one square a beat, on beats 2 and 3, then pushes. A push that only moves fighters lands on the one of bar 2. A push that sends someone off is struck on beat 4 of bar 1, so the dive lands in the crowd on the one of bar 2. The rest of bar 2 plays out what the push did, and its last two beats are the next mover’s wind-up. (The phase 1 page walked on beats 1 and 2; phase 8 moved the steps to 2 and 3 so the music leads.)
- **More than one landing.** A special’s further pushes, and a dive caused by one of them, land on later beats or half beats of bar 2. A sticky lands at the start of a turn instead: it pops on the one that starts its owner’s side’s next turn. A cracked square gives way on the next turn’s landing, the one of its bar 2, after that turn’s mover has walked (section 5.6).
- **Who moves (DW2).** The side’s team brain picks whichever of its fighters has the best move this turn. In a squad they are the same instrument, so it is the one in the best spot; a fighter left in a great spot can go twice in a row.
- **Order of the sides.** Squads and mixed pairs alternate, side by side. In a Free For All the seed draws a fixed turn order before the fight (Claude’s call); a fighter that is out is skipped.
- **Who opens (IS1).** The seed tosses a coin for the first turn (in one on one, for round 1). In a best of three, whoever lost the last round starts the next (the IS1 sketch).
- **Any tempo (TM1).** Every theme plays at its own tempo, up to 172 bpm, so a turn lasts 480 / bpm seconds: 5.1 s at 94 bpm, 4.0 s at 120, 3.4 s at 140, 3.0 s at 160 and 2.8 s at 172.
- **The timeline.** Bar 1 of the video is the line-up card (section 6.2). Turn 1 starts at bar 2, so its push lands on the one of bar 3, and turn n’s lands 2n bars in. The K.O. lands between 0:49 and 0:53 (DF1): on turn 10 at 94 bpm, up to turn 18 or 19 at 173 bpm (section 9).
- **Why a coin toss.** The video’s tempo is snapped to a whole number of bars in 61 s (24 to 44 bars, as for boxing), so the tempo sets which turn lands in the window, and at most tempos only one does (two at 37, 42 and 44 bars). Squads and mixed pairs alternate, so with a fixed opener the tempo alone would decide which side can land the K.O. With the coin toss either side can win at every tempo, and Balance’s test fights are fair to both.
- **25 bars.** At 25 bars (about 98 bpm) no turn lands in the window: the landings fall at 0:48.8 and 0:53.7. For Stage Dive the desk moves such a theme to the nearest bar count that has one, 24 or 26 bars, about 4 bpm away (Claude’s call, as for Bar Fight).
- **Quiet turns.** When nobody is in reach after walking, the mover still pushes on the one, at nobody. Quiet turns may come one after another (no quiet-turn rule).
- **After the K.O.** The winners’ close-up and two bars of victory, then the music runs back into the opening groove and the picture back to the line-up card, so the 61 s video loops.

### 5.5 Walking and pushing (DS2, DK2, IK1, IH2, DY1, AM1)

- **Walking (DS2).** The mover may walk up to two squares before it pushes. A step goes to a free square next to it, straight or diagonal, never onto a fighter, a hole or a wall and never off the stage (Claude’s call). The Bassoon tiptoes up to three (its row). A rooted fighter cannot walk (section 5.8).
- **Pushing.** Then it pushes with its own power (section 5.6) from where it stands. Pushes never miss (AM1, from his Shots answers): whoever the power reaches is pushed.
- **How far (KF2, DK2, IK1, IH2).** Each power sends its own number of squares (Sends, in the Powers tab). Size changes it: a light target goes 1 square further and a heavy one 1 less, never under 1 (IH2: always at least 1 square). Sizes come from the real instrument: 13 light, 19 medium, 17 heavy (section 9). Size changes every push and pull that sends a fighter a number of squares, specials’ pushes and Throw included; Spin and Swap ignore size (Claude’s call).
- **Directions.** A push goes along one of the four straight lines from the pusher, unless its shape says otherwise: Stomp, Lob, Spin and the specials’ big ring push outward in all eight directions, a Fan adds the two diagonals, the Bass Guitar flicks on the diagonals only, and the Flute’s cobra can turn one corner (Claude’s call, as in the sketches).
- **The slide.** A pushed fighter slides square by square. It stops short of a wall and short of another fighter, who is not moved: nobody shoves a row along. At the LED wall it stops on the back row. Past the front or a side edge, or onto a hole, it is out. Fighters moved by the same push slide together and do not stop each other; a sweep that moves several in a line (a wave, a line) moves the farthest first. Each wet square it slides over adds 1 square, 3 at most (Slick). (The phase sketches’ rules engine, written down as Claude’s call where the pages did not say.)
- **Friendly fire (DY1).** Powers push anyone in their way, teammates included.
- **No edge saves (no DE pick).** Over the edge is a stage dive, out. A fighter that stops on a front or side edge square is teetering: it stays in, but one more push will do. The back row by the LED wall is not an edge.
- **More than one out.** One push can send several fighters off; their dives land together.

### 5.6 Powers (KS2, KP1 to KP6, KM1 to KM4, KG1 to KG3, KL1, KF2, KR3, KA2)

- **Every fighter’s own attack (KS2):** each fighter pushes with its attack from today’s fights, with its own strength (KF2), its own reach (KR3) and its own look (KA2). Aedan: “the idea of each fighter having it’s own shape/way of attacking is good”. The Powers tab lists all 49 with shape, squares sent, reach and what each does on the stage, and says what each shape does. Aedan kept the table as drawn.
- **Fourteen shapes,** every one on the phase 3 page but Spotlight: Shove, Stomp, Pierce, Lob, Fan and Chain (KP1 to KP6), Hook, Throw, Swap and Spin (KM1 to KM4), Crack, Wall and Slick (KG1 to KG3) and Sticky (KL1).
- **The two Spotlight rows** became other shapes (Claude’s call, kept through phase 4): the Alto Sax’s spotlight solo is a Sticky that pops 2, and the Oboe’s Tuning A a Chain whose last one goes 2.
- **What stays on the stage.** A cracked square gives way on the next turn’s landing (the one of its bar 2, as in the phase 3 sketch), and whoever still stands on it drops through and is out, so a fighter on it escapes only by moving that turn; holes stay to the end of the fight (in one on one, of the round). A wall stands for two turns: four bars from the one it goes up on. Wet squares stay to the end of the fight (of the round). A sticky pops at the start of its owner’s side’s next turn; if its fighter is out by then, nothing happens.
- **“Its next turn”** in a row means its side’s next turn (Claude’s call): the Bass Clarinet’s endpin holds until its side moves again, and the Viola has rested when it was not its side’s mover on the side’s last turn.

**Swap and Wall also shove 1 (Claude’s call, from the builder check).** As drawn, Swap (Clarinet, English Horn) and Wall (Bass Sax, Harp, Piano) can never send anyone off, so until their specials unlock these five could not win, and the Clarinet could never win a one on one (its only special that pushes is its LOW, once a match). Each keeps its own move and adds a shove of 1: a swap bumps the fighter it traded with 1 square on, away from the swapper, and a wall going up shoves whoever stands next to it 1 square away. Size applies as to any push. For a fighter whose own move is not a push (Swap, Wall, Crack, Spin), a special’s “2 pushes” or “3 pushes” is its own move done twice or three times, each with its shove where it has one.

**Fighters added later (Claude’s call).** A fighter with no Stage Dive row is not offered in Stage Dive: it is greyed on the desk and the setup sheet, and autopilot and the auto fills skip it. Claude proposes each new fighter’s row (size, shape, squares sent, reach and its three special forms) with that fighter’s own design pages; the Voice, being designed now, gets its row that way.

### 5.7 The team brain and balance (IA4, IB3, IF1, IP1, IT1)

- **One smart brain for the whole side** (his Shots brain note, carried over in phase 4’s blue box): each turn the side weighs every move it can make (which fighter, where it walks, which push or special) and takes the one worth most: the most enemies put out, finishing one that stands on an edge square, or setting up a teammate (or itself) for a better push next turn. Teammates plan together.
- **Guards the team (IB3):** when a teammate is about to be pushed off, saving it can come first, by walking it in from the edge, hooking it back or guarding.
- **Through a friend only when it pays (FR2):** the brain takes a push that also moves a teammate only when the enemy loses more.
- **Free For All (IF1):** each fighter takes the push worth most for itself, the same rule as a team; when two are equal it goes for the leader, the one that has put out the most so far.
- **No tells (IA4):** while a fighter aims, the viewer sees only its own wind-up (its ring fills): no target ring, no landing ghost, no thinking lines and no attack name.
- **Same all fight (IP1):** no clock games. The search keeps the seeds whose last dive lands in the window.
- **From the seed:** the same seed always makes the same choices, and the seed breaks ties.
- **Balance (IT1, BL2):** every fighter is tuned in Stage Dive test fights to win about half its fights. Tuning changes each fighter’s own numbers (how far it sends, how far it reaches, how many taps); sizes stay true to the instrument. There is no handicap; section 8.4 says what happens when a pair isn’t fair.

### 5.8 Specials (DP1, XS1 to XS7, XL1, XG1, XZ2, XV1 to XV3)

- **Their own three:** every fighter keeps its LV2, LV3 and low special (LOW) from today, each turned into a move on the stage. The Specials tab lists all 147 with their forms, says what each form does, and gives the 18 with a rule of their own. Aedan kept the table as drawn.
- **The forms:** all seven new ones (XS1 to XS7: several pushes, big ring, line, wave, every enemy and swarm, drop, giant), the phase 3 shapes grown big (big fan, chain, sticky, wall), and guard, freeze and trick.
- **Unlocks on the clock (DP1):** LV2 at 0:12 and LV3 at 0:24, for everyone. LOW: in squads and mixed pairs once the side is down a fighter; in one on one for the loser of the last round, and in a Free For All for the last two (XL1). LOW sends everyone 1 square further than the same form would at LV2 or LV3.
- **Who holds them:** a squad shares one set; in mixed pairs and Free For All each fighter has its own.
- **Recharge like today (SU4):** LV2 and LV3 come back two of the side’s own turns after they fire. LOW fires once a match (Claude’s reading, as for Bar Fight). In one on one the clock and the recharges run on through the rounds, and a LOW once lit stays lit until it fires (Claude’s call).
- **When:** the mover fires one when the team brain judges it the best moment, and friendly fire applies. A special takes the same two bars and lands on the one; several pushes land from the one, a beat or half a beat apart.
- **Guard (XG1):** the fighter braces and still pushes on the same turn; nothing moves it until its side moves again. Three guards cover the whole side (Tuba, Harp, Organ).
- **Freeze (XZ2):** the fighter it hits is rooted: on its next turn it can push from where it stands but cannot walk.
- **Tricks** are not chosen while they have nothing to work on (Claude’s call, as for Bar Fight); the Euphonium’s copy has its own fallback.
- **In a Free For All** (Claude’s call): “every enemy” is every other fighter, “the whole side” is the fighter itself, and “the other side’s last turn” is the turn just before.
- **Standing out (XV1 to XV3):** the special’s name takes over the LED wall, it leaves a mark on the floor that stays to the end (a picture only: it changes nothing in play), and the crowd goes wild (in the picture only: there are no crowd sounds). The side banner names it as in today’s fights (N4).
- **A name clash:** the Tenor Sax’s low special is called STAGE DIVE, like the game. It keeps its name (Claude’s call).

### 5.9 Rounds and the K.O. (DM1, DF1, IS1, RN2, RB2)

- **The K.O.** is the last dive: when a squad or a mixed pair has nobody left, when one fighter of a Free For All is left, and in one on one the dive that gives a fighter its second round. Fights end only by K.O. (DF1), and the search keeps fights whose K.O. lands between 0:49 and 0:53 (section 8.4).
- **Between rounds (RN2, RB2).** The turn after a round’s last dive is the round card: the stage dims under a card with ROUND 2 (or 3) and the score, the round winner plays a short sting under it, and both fighters are back on their start squares when it lifts. It lasts exactly one turn, two bars, so every push stays on the grid (Claude’s call). Then the loser of that round starts (IS1).
- **A clean stage each round** (Claude’s call): holes, walls, wet squares, stickies, guards and rooted fighters from the round before are cleared; the specials’ marks stay.

## 6. The video

The camera leans toward each turn and pushes in on each catch without ever bouncing to the beat, and no words pop up over the stage.

### 6.1 The camera (phase 6: VW2, VE1, VD2, VC3 and Aedan’s note; CI1, CI2, CR1, CS4 and CB1 carried from Shots)

- **Lean toward the play (VW2):** while a fighter walks and winds up, the camera drifts a little toward it (about 1.13 times, part of the way over), then settles back to the whole stage after the push.
- **On the one (CI1, CI2):** the camera punches in a touch on the first push of each turn, and the picture freezes for a sixteenth note. The music never stops for it.
- **After the push (CR1):** the camera stays with the push and the dive until the next mover winds up.
- **Teeter close-up (VE1):** when a fighter stops on an edge square, the camera pushes in on it (about 1.4 times) for about two beats, then eases back before the next turn.
- **Push in on the catch (VD2):** as a fighter lands in the crowd, the camera pushes in on the hands catching it (about 1.35 times), then glides back as the next side winds up. The K.O. dive goes to the winners’ close-up instead.
- **Back to its own side (VC3):** the crowd carries the fallen fighter to its own side of the stage, under its side’s speaker stack, and it watches the rest from there. In a Free For All it goes to the nearer speaker stack (Claude’s call).
- **Specials (CS4)** are filmed to fit their form: the camera pulls back for big rings, lines, waves and every-enemy specials, and follows several pushes in turn.
- **The K.O.:** the camera closes in on the winners on the stage, about 2 times, the one time it goes past 1.4 times. No slow motion and no replay, no cut into the crowd, no lift for the loser and no winners’ dive. Aedan, verbatim: “For the winner, it should just show the winner on stage. No diving or bringing the loser back up.”
- **How it moves (CB1):** smooth glides. Nothing zooms in and out with the beat (his Shots note: “The camera should not bounce in and out to the beat like in the examples”); the beat shows in the music, the beat dots, the lights and the LED wall.
- **Camera rules:** every move starts on the beat grid; the zoom stays between the whole stage and about 1.4 times (the K.O. close-up aside); there is no mini-map, since the whole stage fits; the camera plays from the seed.

### 6.2 On screen (phase 7: VS1, TB2, RN2, KO1, KO2, WN2; VS2, TU1, CO2, PO1 and PO2 carried from Shots)

- **No word popups at all** (Aedan’s phase 6 note, read with his Shots call-out picks): no SO CLOSE!, STAGE DIVE!, OOPS!, CLANG!, attack names or landing words over the stage. What happens shows in the picture and the music. Specials keep their side banner and their LED wall takeover.
- **The line-up card (VS2):** both sides with VS and a coin flip that shows who starts (IS1); STAGE DIVE is stamped on it (NM3). In a Free For All it shows every fighter in the drawn turn order instead of the coin (Claude’s call). This card, with everyone on it, is the video’s cover frame.
- **Fly from the card (VS1):** the card fades, and each fighter lifts off it and flies in a quick arc to its start square, landing on the one that starts turn 1.
- **The top bar (TB2):** a token for every fighter. The mover’s token is edged white. A token turns red and shakes while its fighter stands on an edge square. The LV2, LV3 and LOW pills sit under each side, or under each fighter in mixed pairs and Free For All. A Free For All has one row with every fighter’s token, and one on one has round dots beside each name.
- **Beat dots (TU1):** eight dots count a turn’s two bars; the fifth, the one, is red. No name tags or why tags.
- **Friendly fire (CO2):** the teammate’s ring and the push flash red.
- **Going out (PO1, PO2):** its token shatters and leaves an empty socket, and a skid mark stays on the edge where it went over.
- **The LED wall** flashes where a fighter is pushed into it (JB1) and carries each special’s name (XV1).
- **The K.O. (KO1, KO2):** the LED wall goes gold and flashes K.O. as the last fighter lands in the crowd, and holds until the winners’ close-up, when it names them. The losing side’s half of the top bar cracks off and falls away, while K.O. stays in gold. In a Free For All the whole row breaks off but the winner’s token (Claude’s call). No pyro and no confetti (KO3 not picked).
- **Between rounds (RN2):** the round card (section 5.9).
- **The winner (WN2):** a team photo plate under the winners’ close-up: each winner, the pushes it landed and the fighters it put out, and a star on the one that put out the most.
- **On-screen rules:** no whole-screen flashes; everything stays inside the phone’s safe area; the request hooks carry over (the pinned comment on the card, CALLED IT / NOT TODAY and the end ask), and the requester’s sign is held up in the crowd as in boxing’s arenas (Claude’s call).

## 7. The music (phase 8, with PM2 and PM4)

The music comes first: every turn is two bars, only the mover plays, its tune walks with its steps, and the score follows the match from the opening bar to the tape stop.

- **Music first.** Every step, push and dive is on the beat grid (section 5.4): steps on beats 2 and 3, the push or the dive on the one of bar 2.
- **Who plays (PT1):** only the mover plays its tune on its turn; its teammates and the other side are quiet, and the band keeps the groove. In mixed pairs and Free For All it is the mover’s own instrument. Turns alternate, so the tunes trade like call and answer (PM2).
- **The tune walks too (ST3):** the mover’s tune puts a short note on each step, walking up or down the scale to the note that lands with the push on the one.
- **The wind-up (AR1, AR2 on specials):** the band plays on through a normal wind-up and walk. A special’s first bar is stop time instead: hi-hat only, and the band crashes back in on the one.
- **A push:** one plain kick and snare on the one, whatever it does; friendly fire sounds like any push.
- **Going out (DV2, with the rest and glass carried from Shots):** the band takes a one-beat rest, a glass ring sounds, and the falling fighter’s own instrument plays one note from the push on beat 4, bent down an octave into the landing on the one.
- **Specials (MT2):** a fanfare that the whole side plays together (the one time teammates are heard; in a Free For All the fighter alone), with the band on each push. A low sting marks the moment a side’s LOW unlocks.
- **The last turns (MT4 with Aedan’s note):** in the last three turns before the K.O. window the music does not get busier; the mover plays its coolest riffs and special techniques. Aedan, verbatim: “MT4 but not necessarily busier, just cooler riffs or special techniques”. The drums stay as they are (Claude’s reading, as for Bar Fight).
- **Between rounds (RB2):** the round winner plays a short sting, three notes on beats 3 and 4, under the round card.
- **The K.O. (KT1):** a tape stop in the music only; the picture keeps its speed for the winners’ close-up.
- **After the K.O. (VT2):** two bars of victory played by the whole winning side together, then straight back into the opening groove so the video loops.
- **The opening bar (OP1):** under the line-up card each fighter plays one note, VS falls on beat 3, the coin lands on beat 4, and the fighters fly to their squares on the next one.
- **No crowd sounds.** Aedan, verbatim: “I don’t want any crowd sounds”. No claps, cheers, oohs or K.O. roar: the crowd is seen, not heard.
- **Sound effects (FX1):** music only, no stage sounds.
- **Music rules:** the tempo comes from the desk and the number of turns follows from it; never higher notes for more intensity (each fighter stays in the middle of its own range); levels as today (each fighter 3 dB over the band, the video at -14 LUFS, nothing jumping out over the music around it); the desk’s theme picks the band’s style, as today.
- **Not picked, so not built:** the drummer playing the steps (ST2), the band falling with the diver (DV3), stop time between rounds (RB3), any crowd sound (CR1 to CR3), each side being half the band (PM5), a splash on the beat (PM6) and the edge holding the chord (PM7).

## 8. The desk and the video (phase 9)

Stage Dive is chosen on the Mode row, set up on one sheet with a big map of the stage, and from there balance, search, fight cards, autopilot and Episodes work as they do for boxing.

### 8.1 Where you choose Stage Dive (MD1)

- The Mode row at the top of the desk recipe (his Bar Fight answer) gets a third choice: Boxing, Bar Fight, Stage Dive. The phase 9 page showed it as Island; the app shows the name Stage Dive everywhere, and Island was only the working name (Claude’s call, as for Bar Fight).
- Everything under it follows the switch: the Match row (8.2) appears in place of Show (Stage Dive has one look), and Balance and Find fights run again for the game chosen. Flipping back finds the other game’s fights again.

### 8.2 Setting up the match (MT2)

One Match row in the recipe sums the match up, for example “Squads 3 v 3 · 7 × 7 · Arrow, moved”. Clicking it opens a setup sheet over the desk:

- **Kind:** 1 v 1, Squads, Pairs, Free for all.
- **How many:** a stepper for each side of a squad (2 to 4), or Players for a Free For All (3 to 6).
- **Who:** the places for mixed pairs and Free For All (section 8.3).
- **Stage:** Auto, with − and + (5 × 5 to 8 × 8), and **Shape:** Square ▾.
- **Start:** Line, Wall, Arrow and the dice (a Free For All has Ring and the dice).
- **A big map of the stage,** with the LED wall at the top and the crowd below, where you drag any fighter square to square; the row then adds “moved”.
- **The fairness line** (“Fair · Flutes 48%”) checks again with test fights after each change, from the squares as set.
- **Done.** Find fights runs again when the sheet closes (Claude’s call).

### 8.3 Who fills the extra places (XF1, with XF2 and XF3 as options)

- A request names two fighters, but mixed pairs need four and a Free For All 3 to 6. Each empty place says Add, and Aedan picks the fighter (XF1).
- Two auto options fill them instead (Aedan: “XF1, with XF2 and XF3 as options”). **Auto: fairest** gives each place whichever fighter makes the fight fairest in test fights, and a lock keeps a place set by hand (XF2). **Auto: same family** has each requested fighter bring a partner from its own family, whichever of them is fairest; in a Free For All the others come one from each other family (XF3).
- Autopilot has no one to pick, so its videos use an auto option: Same family, unless the row’s match chip says Fairest (Claude’s call).
- A comment that names three or more fighters asks for a Free For All, and one that names two teams (“flute and violin vs tuba and trumpet”) asks for mixed pairs; the places it names are filled from it (Claude’s call, shown on the phase 9 page). Today such comments land in the request sheet’s Other idea rows, and the app reads only “A vs B”; the app learns to read them, and any change the request-sheet update needs is proposed to Aedan as an edit to his skill (Claude’s call).
- Whatever fills the places, Balance tests the result.

### 8.4 Balance, search and what every fight must have (BL2, LC4, FT3, FT5, DF1)

- **Balance** runs test fights of the match as set: kind, sides, stage and start squares. Fair is every side winning at least 30% of them; in a Free For All every fighter at least six tenths of an even share: 15% with four (section 9). (As built, Dec 23, Claude’s call. The design first said 40 to 60%, as boxing does. Boxing turns a handicap up until a pair is even; here every fighter keeps its own numbers (IT1), and with that band only 29 of 100 squads of three, and 2 of 100 one on ones, could be made.)
- **No handicap.** Each fighter keeps its own numbers in every fight (IT1), so there is nothing to turn up. When a side of a squad wins under 40%, it gets one more fighter and Balance tests again (BL2): 26% for three Piccolos against three Tubas becomes 47%, Fair, with four Piccolos. Claude’s calls: one step only, and the better of the two matches is played; if neither is fair the pair can’t be made; a side already at four can’t grow, so the other side loses one instead; the stage follows the new head count.
- **One on one and mixed pairs** that aren’t fair work like BL1: Can’t make as Stage Dive, and the request waits in the queue for boxing or Bar Fight. In mixed pairs, other partners or an auto option may make it fair.
- **A Free For All** that isn’t fair can’t be made until its places change (Claude’s call).
- **Find fights** works as today: it searches seeds and keeps the fights that fit Stage Dive’s beat sheet. The seed sets everything else, the coin toss included.

**Stage Dive’s beat sheet.** A fight is kept only when:

- the K.O. lands between 0:49 and 0:53 (DF1);
- every fighter pushes at least once, and a fighter that goes out has pushed before it does (FT3; in one on one, over the whole match);
- each side fires its LV2 and its LV3 at least once (FT5). Claude’s calls: in one on one each fighter over the match; in mixed pairs each side, by either fighter; in a Free For All, LV2 and LV3 each fired at least once by someone;
- it is close or a stomp (LC4). The lead is the side with more fighters on the stage. Close: the lead changes hands at least once, or the winners end with one fighter left. A stomp: the winners keep everyone. The fights in between are thrown out. Aedan, on Bar Fight, verbatim: “The best stories for a fight have close finishes, but I don’t want to be limited to just choosing close finishes. Stomps where one fighter or team wins by a large margin also create viewer arguments and rematch demands, which helps engagement”.

Where the lead rule bites (Claude’s reading): with two a side the winners end with one or two, so every fight passes; one on one ends 2-1 or 2-0, so every match passes; it sorts squads of three and four. A Free For All has no lead and no lead rule (Claude’s call).

No close-finish rule and no quiet-turn rule. Today’s story score adds points for a close finish (bf-story score(): (max\_winner\_hp - winner\_hp) / 3); Stage Dive’s ranking has no such term, so stomps are kept and ranked fairly (Claude’s call, as for Bar Fight).

### 8.5 Fight cards, tags and the timeline (LN2)

- **Fight cards** stay as today: three frames, the words, the tags and the tag chips that filter them.
- **Story tags.** Today’s four count fighters instead of health:
  - Comeback: the winners were behind (fewer on the stage) at some point; in one on one, they lost round 1.
  - Photo finish, which takes in his Last ball standing: the winners end with one fighter left; in one on one, a 2-1.
  - Back and forth: the lead changes hands again and again (today it takes four changes; the count for fighters is the builder’s, section 11).
  - Last-second swing: the last lead change comes 3 s or less before the K.O., as today.
- **Stage Dive adds:**
  - Double dive: one push sends two fighters off.
  - Friendly fire: a push sends a teammate off.
  - Stomp (Claude’s call): the winners keep everyone; in one on one, a 2-0.
  - Hanging on (Claude’s call): a fighter left teetering on an edge square comes back to put someone out.
- Through the hole has no Stage Dive version: the floor is clean. A Free For All can earn only Double dive and Hanging on, since it has no lead and no teammates (Claude’s call).
- **The fight in one line (LN2):** each card’s line and the timeline’s Story lane show a turn strip: a block per turn in the mover’s colour, ▼ for each dive, ★ for each special, and the K.O. turn in gold.
- **Highlights** (H) jump to every dive, every special and the K.O. turn.

### 8.6 Which videos are Stage Dive (WS1, AP4)

- Every video is Boxing until Aedan says otherwise: the Mode row on the desk, and a game switch on each row of an autopilot plan (his Bar Fight answer).
- A row flipped to Stage Dive gets a match chip that starts on the pair’s fairest kind of match, each kind tested; clicking the chip opens a menu with each kind’s health, the unfair ones greyed out, to choose another (AP4).
- Autopilot videos use the chip’s match with the stage on Auto, the dice rolled and the extra places filled by an auto option (8.3).
- Autopilot does not move a pair to Stage Dive by itself, even when boxing can’t make it (WS1).

### 8.7 The name (NM3)

- The game is called STAGE DIVE, stamped on the line-up card.
- Captions (Claude’s call, following Bar Fight’s): the title reads “Flute vs Euphonium STAGE DIVE” (mixed pairs “Flute + Clarinet vs Tuba + Trumpet”, a Free For All every fighter joined by vs), the description and captions ask “comment the next stage dive”, and the tags add #stagedive.

### 8.8 The rest stays as today

- The video: 61 seconds, 1080 by 1920, 30 or 60 fps, the loop and the safe zone, the same captions apart from the name, To post and the one Uploaded tick. The cover frame is the line-up card.
- Episodes shows the game and the match in the Mode column (Stage Dive · Squads 3 v 3), with a filter. A rematch is the same pair in the same game and kind of match. A request counts as done once its pair is made in any game.

## 9. Numbers

A fight lasts 10 to 19 turns, set by the video’s bar count; the K.O. comes on the first turn whose landing falls at 0:49 or later.

| Video bars in 61 s | Tempo (bpm) | A turn (2 bars) | Turn that lands the K.O. | Whose turn that is (squads, mixed pairs) |
| --- | --- | --- | --- | --- |
| 24 | 94 | 5.1 s | 10 | the side that did not open |
| 25 | 98 | 4.9 s | none: moved to 24 or 26 bars | – |
| 26 to 27 | 102 to 106 | 4.7 to 4.5 s | 11 | the side that opened |
| 28 to 29 | 110 to 114 | 4.4 to 4.2 s | 12 | the side that did not open |
| 30 to 32 | 118 to 126 | 4.1 to 3.8 s | 13 | the side that opened |
| 33 to 34 | 130 to 134 | 3.7 to 3.6 s | 14 | the side that did not open |
| 35 to 36 | 138 to 142 | 3.5 to 3.4 s | 15 | the side that opened |
| 37 | 146 | 3.3 s | 15 or 16 | either side |
| 38 to 39 | 150 to 153 | 3.2 to 3.1 s | 16 | the side that did not open |
| 40 to 41 | 157 to 161 | 3.1 to 3.0 s | 17 | the side that opened |
| 42 | 165 | 2.9 s | 17 or 18 | either side |
| 43 | 169 | 2.8 s | 18 | the side that did not open |
| 44 | 173 | 2.8 s | 18 or 19 | either side |

Worked out with the line-up card on bar 1, turn 1 starting on bar 2, and turn n’s landing 2n bars in; the video’s tempo is the theme’s tempo snapped to a whole number of bars in 61 s, as for boxing. The turns count every two-bar slot, a one on one’s round cards included. In one on one, whose turn it is also depends on who lost each round; in a Free For All, on the drawn order.

| Fighters on the stage | Stage |
| --- | --- |
| 2 (one on one) | 5 by 5 |
| 3 or 4 (squads of 2, mixed pairs, a Free For All of 3 or 4) | 6 by 6 |
| 5 to 8 (squads of 3 or 4, a Free For All of 5 or 6) | 7 by 7 |
| Set by hand | 5 by 5 to 8 by 8 |

| Size | How far a push sends it | Fighters |
| --- | --- | --- |
| Light (13) | 1 square further | Clarinet, Cornet, English Horn, Flugelhorn, Flute, Oboe, Piccolo, Soprano Sax, Soprillo Sax, Trumpet, Ukulele, Viola, Violin |
| Medium (19) | as sent | Accordion, Acoustic, Alto Sax, Bagpipes, Baritone Horn, Bass Clarinet, Bass Guitar, Bass Trumpet, Bassoon, Electric, Euphonium, French Horn, Mellophone, Ophicleide, Snare Drum, Synth, Tenor Sax, Trombone, Turntables |
| Heavy (17) | 1 square less, never under 1 | Bari Sax, Bass Drum, Bass Sax, Cello, Contrabass, Contrabass Clarinet, Contrabassoon, Drums, Harp, Marimba, Octobass, Organ, Piano, Sousaphone, Sub-contrabass Sax, Timpani, Tuba |

- **Clock:** LV2 unlocks at 0:12 and LV3 at 0:24; LOW as in section 5.8; LV2 and LV3 recharge two of the side’s own turns after firing; the K.O. between 0:49 and 0:53; the video is 61 s.
- **Walls and cracks:** a wall stands for two turns (four bars); a cracked square gives way one turn (two bars) after the crack; wet squares add 1 each, 3 at most.
- **Camera:** the lean about 1.13 times; the teeter close-up about 1.4 times for about two beats; the catch about 1.35 times; the zoom between the whole stage and about 1.4 times; the K.O. close-up about 2 times (2.1 in the sketches); the hit stop a sixteenth note.
- **Balance:** Fair is 30% of the wins or more for every side in test fights. A Free For All is fair when every fighter has six tenths of an even share or more: 20% with three, 15% with four, 12% with five, 10% with six. A squad side under 40% gets one more fighter; the better of the two matches is played.
- **The beat sheet in the stand-in model** (the phase 9 page’s, three Flutes against three Euphoniums): of 6,000 seeds, 367 landed the K.O. in the window, 91 of those also passed FT3 and FT5, and 62 of the 91 passed LC4 (one lead change alone would have kept 32, two lead changes 5). The real engine’s numbers will differ; they show the rules leave the search plenty to choose from.

## 10. Calls Claude made (please check these)

These rules were Claude’s calls where the picks left a gap; each is also marked where it sits above.

**The game and the stage**

- The app calls the game Stage Dive everywhere (Mode row, Episodes, autopilot plan, captions with #stagedive); Island was the working name.
- Stage Dive is built as its own game inside the Studio, and what it needs in common with Bar Fight is built once and shared (section 4).
- The stage size by hand goes from 5 by 5 to 8 by 8.
- Start squares: the dice puts each fighter on a random square of its own half, never on an edge, mirrored; a Free For All has Ring and the dice (never on an edge, never next to each other); Wall leaves the middle two columns empty on an even stage; Line is the default (Ring in a Free For All); an extra fighter from Balance takes the next square of its side’s shape.

**Turns and rules**

- A Free For All’s turn order is drawn by the seed.
- At 25 bars the desk moves the theme to 24 or 26 bars, so a turn can land in the K.O. window.
- A one on one’s round card lasts exactly one turn, and each round starts on a clean stage.
- A step can go straight or diagonal, never onto a fighter, a hole or a wall, and never off the stage.
- Size changes every push, specials’ pushes and Throw included; Spin and Swap ignore it.
- Pushes go along the four straight lines unless the shape says otherwise (Stomp, Lob, Spin and big rings outward in eight, Fan with diagonals, Bass Guitar diagonals only, the Flute’s cobra round one corner).
- A pushed fighter stops short of another fighter and doesn’t move it; fighters moved by one push slide together; a sweep moves the farthest first.
- “Its next turn” in a row means its side’s next turn.

**Specials**

- LOW fires once a match; in one on one, a LOW once lit stays lit until it fires.
- A trick isn’t chosen while it has nothing to work on.
- In a Free For All, “every enemy” is every other fighter, “the whole side” is the fighter itself, and “the other side’s last turn” is the turn just before.
- The Tenor Sax’s low special keeps its name, STAGE DIVE.

**The video and the music**

- In a Free For All the fallen go to the nearer speaker stack; the line-up card shows the drawn turn order in place of the coin; at the K.O. the whole top row breaks off but the winner’s token.
- The requester’s sign is held up in the crowd, as in boxing’s arenas.
- In the last three turns the drums stay as they are; only the mover’s riffs get cooler. The victory is played by the whole winning side together.

**The desk**

- Find fights runs again when the setup sheet closes.
- Autopilot fills extra places with Same family unless the row’s match chip says Fairest.
- A comment naming three or more fighters asks for a Free For All; one naming two teams asks for mixed pairs.
- Fair is 30% of the wins or more for every side, not boxing’s 40% (Dec 23, section 8.4): with no handicap, too few pairs could be made.
- Balance’s extra fighter is one step only; a side already at four can’t grow, so the other side loses one; an unfair Free For All waits until its places change.
- FT5 in one on one counts each fighter over the match, in mixed pairs each side by either fighter, and in a Free For All LV2 and LV3 each fired once by someone.
- A Free For All has no lead rule.
- No close-finish points in the ranking, so stomps rank fairly.
- The Stomp and Hanging on tags; a Free For All earns only Double dive and Hanging on.
- Captions: “Flute vs Euphonium STAGE DIVE”, “comment the next stage dive”, #stagedive.

**From the builder check**

- Stage Dive builds its own engine first and widens Bar Fight’s shared parts once Bar Fight has merged (section 4).
- Swap and Wall also shove 1, and for a fighter whose own move is not a push, a special’s “2 pushes” or “3 pushes” is its own move done again (section 5.6).
- A fighter with no Stage Dive row is not offered in Stage Dive; Claude proposes each new fighter’s row with its design (section 5.6).
- The app reads requests that name three or more fighters or two teams; a change to the request-sheet update is proposed to Aedan (section 8.3).

## 11. Left to the builder

How the code is laid out, how things are drawn and the tuning numbers are the builder’s to settle within the rules above.

- How the engine is laid out (a new module or crate beside bf-sim, sharing the two-bar turn grid with Bar Fight), what a Stage Dive recording holds, and how the story, search, composer, picture and export read it.
- How the stage, the crowd, the fighters, each power’s look and the specials are drawn; the camera’s easing; the line-up card’s timing within its bar; the exact squares of each formation for each stage size and head count.
- Each fighter’s numbers (squares sent, reach, taps), tuned in Stage Dive test fights to about half wins (IT1). The Powers tab’s numbers are the starting point.
- The team brain’s scoring and how far ahead it looks, within one brain per side that plans together and plays from the seed.
- The exact thresholds of the tags, so each marks about as many fights in Stage Dive as it does in boxing (Back and forth’s count of lead changes above all).
- How the composer writes a turn (the walking notes, the push, the rest and the fall, the fanfares, the stop time, the round sting, the line-up notes) inside Composer 2’s sheets and guides.
- New render checks Stage Dive needs (every push and dive on the beat grid, the K.O. in the window), next to the shared ones.
- The desk’s layout details, within the Ball Studio look; the plan’s stages and tests.

## The pages this design comes from

All 49 powers are in the Powers tab and all 147 specials in the Specials tab; both tables are also CSV files in the design folder (below).

- [Base PW4 page: looks PL5 to PL8, music PM5 to PM7](https://claude.ai/artifact/Vsqw8cqh5HE6dME8u1UAvx)
- [Phase 1, the game](https://claude.ai/artifact/ABGMsCHGNGnVKfLxoj6Ktj)
- [Phase 2, the stage and the teams](https://claude.ai/artifact/CKBfC7uLD1jkT2KNfv1F9R)
- [Phase 3, the powers](https://claude.ai/artifact/W5bN1GWiPiHm9rtjZzusU7)
- [Phase 4, brains and balance](https://claude.ai/artifact/MmZfyM5eE77z35oyaY2GrT)
- [Phase 5, specials](https://claude.ai/artifact/GtLLW9xWVNyT7cg9d1XRXv)
- [Phase 6, the camera and the dive](https://claude.ai/artifact/Mk7yTgVCS6GU2gAb88JQAL)
- [Phase 7, on screen](https://claude.ai/artifact/1z1zwbme8oxc3e9amtDGmX)
- [Phase 8, sound and music](https://claude.ai/artifact/Ag5MxjjmDaDCWjEBGLwX8r)
- [Phase 9, the desk and the video](https://claude.ai/artifact/HWCTfX5V4cGmUzs7MUXcGL)
- [Bar Fight: the whole design](https://claude.ai/artifact/VdCRTUgiNyKHWEC766k1py), the sister game whose answers several Stage Dive rules carry over

The sketches behind each page are in the project files under ballfight-studio/battle-styles/island-design/, folders phase1 to phase9, each with a README. They show every rule above in motion and are a reference, not code to port. The design folder there holds stage-dive-powers.csv and stage-dive-specials.csv.

# Appendix A: Powers

Every fighter pushes with its own attack from today’s fights (KS2), with its own strength (KF2), its own reach (KR3) and its own look (KA2). Fourteen shapes are used: every shape on the phase 3 page except Spotlight.

Sends is how many squares a push moves its target before size changes it: a light target goes 1 further, a heavy one 1 less, and never under 1 (DK2, IH2). Reach is how far the power reaches from where the fighter stands after walking. Size comes from the real instrument (IK1).

## The shapes

- Shove: the first fighter in a straight line goes straight away.
- Stomp: everyone round it goes outward, friends too.
- Pierce: everyone in the line goes, up to its reach; walls stop it.
- Lob: lands over heads on a square up to its reach away, and the eight round it go outward.
- Fan: three lines at once, straight ahead and the two diagonals.
- Chain: jumps along a touching row; the last one flies.
- Hook: pulls the first fighter in a line toward it, which can also pull a teammate back off an edge square.
- Throw: picks up a neighbour and throws it over its own head.
- Swap: trades places with a fighter up to its reach away, then bumps it 1 square on, away from the swapper.
- Spin: the eight squares round it turn a notch, whatever their size.
- Crack: cracks squares; on the next turn’s one they fall in, and whoever stands there drops through and is out. Holes stay.
- Wall: a wall on two or three squares for two turns; pushes stop at it, and whoever stands next to it as it goes up is shoved 1 square away.
- Slick: wets squares; a pushed fighter slides 1 further for each wet square it crosses, at most 3.
- Sticky: sticks to a fighter and pops it at the start of the owner’s next turn.

Two rows differ from the phase 3 page because Spotlight was not picked (Claude’s call): the Alto Sax’s spotlight solo became Sticky and the Oboe’s Tuning A a Chain.

## All 49

| Family | Fighter | Size | Today’s attack | Shape | Sends (squares) | Reach (squares) | On the stage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Brass | Trumpet | Light | Valve combo | Shove | 1 + 1 + 1 | 4 | Three quick taps; each hits whoever is first in line by then. |
| Brass | Cornet | Light | Plunger mute | Sticky | 2 | 4 | The plunger sticks and pops at the start of the Cornet’s next turn. |
| Brass | Flugelhorn | Light | Wingbeat | Fan | 1 | 2 | A soft gust down three lines. |
| Brass | Bass Trumpet | Medium | Hammer throw | Shove | 2 | 5 | The longest throw; the hammer comes back to its hand. |
| Brass | Mellophone | Medium | Slapback | Shove | 2 | line | The echo can slap back off the LED wall and hit from behind. |
| Brass | French Horn | Medium | Flamethrower | Pierce | 1 each | 3 | The flame rolls through everyone in front. |
| Low brass | Trombone | Medium | Slide lance | Pierce | 1 each | 4 | The slide runs everyone in the line through. |
| Low brass | Tuba | Heavy | The bell | Stomp | 1 | next to it | Everyone round it, friends too. |
| Low brass | Euphonium | Medium | Bell mortar | Lob | 1 | 4 | Lands over heads and blows the eight round it out. |
| Low brass | Baritone Horn | Medium | Triad | Fan | 1 | 3 | A chord: three lines at once. |
| Low brass | Sousaphone | Heavy | Drill set | Crack | – | 3 | Drills the square under the first one in the line. |
| Low brass | Ophicleide | Medium | Keyed serpent | Hook | 2 | 4 | The serpent coils round and drags them in. |
| Woodwinds | Flute | Light | Crystal cobra | Shove | 2 | 4 | The cobra can turn one corner to reach someone. |
| Woodwinds | Piccolo | Light | Piercing note | Shove | 1 | line | Tiny, but it reaches the whole line. |
| Woodwinds | Clarinet | Light | Twelfth jump | Swap | 1 | 3 | Jumps a twelfth, trades places and bumps the other 1 square on. |
| Woodwinds | Bass Clarinet | Medium | Endpin anchor | Shove | 1 | next to it | Plants its endpin: nothing moves it until its next turn. |
| Woodwinds | Contrabass Clarinet | Heavy | Foghorn | Pierce | 1 each | line | The foghorn rolls down the whole row. |
| Woodwinds | Oboe | Light | Tuning A | Chain | 2 | 3 | The A passes along a touching row like an orchestra tuning; the last one goes 2. |
| Woodwinds | English Horn | Light | The swan | Swap | 1 | 4 | Glides over, trades places and bumps the other 1 square on. |
| Woodwinds | Bassoon | Medium | Tiptoe | Shove | 1 | next to it | Tiptoes 3 squares before it shoves, not 2. |
| Woodwinds | Contrabassoon | Heavy | U-bend | Hook | 2 | 3 | The U-bend hooks them back toward it. |
| Woodwinds | Bagpipes | Medium | Bag inflate | Stomp | 1 | next to it | The bag swells and shoves everyone round it. |
| Saxes | Soprano Sax | Light | Hornet swarm | Fan | 1 | 3 | Three hornets, three lines. |
| Saxes | Alto Sax | Medium | Spotlight solo | Sticky | 2 | 3 | The afterglow sticks and pops 2 at the start of the Alto Sax’s next turn. |
| Saxes | Tenor Sax | Medium | Crowd pleaser | Lob | 1 | 4 | Plays to the crowd, and they bat a beach ball onto the stage. |
| Saxes | Bari Sax | Heavy | Wrecking ball | Shove | 3 | next to it | A heavy swing, next to it only. |
| Saxes | Bass Sax | Heavy | Pad bumpers | Wall | 1 | 2 | Pad bumpers on 2 squares for 2 turns; whoever is next to them as they go up is shoved 1. |
| Saxes | Soprillo Sax | Light | Run rings (live wire) | Spin | – | round it | Runs rings: the 8 squares round it turn a notch. |
| Saxes | Sub-contrabass Sax | Heavy | 26 Hertz (lacquer) | Stomp | 1 | 2 squares | The low hum shakes everyone within 2 squares. |
| Strings | Violin | Light | Bow blade | Fan | 1 | 2 | The bow sweeps the three squares in front. |
| Strings | Viola | Light | Counting rests | Shove | 1, or 3 after a rest | 3 | If it didn’t push last turn, it shoves 3. |
| Strings | Cello | Heavy | The embrace | Throw | 2 | next to it | Hugs a neighbour and throws it over its head. |
| Strings | Contrabass | Heavy | Walking bass | Shove | 1 | next to it | Walks on: pushes everything in front along as it steps. |
| Strings | Octobass | Heavy | Lever punch | Shove | 3 | next to it | The biggest punch. |
| Strings | Harp | Heavy | The strings | Wall | 1 | 3 | Strings across 3 squares for 2 turns; whoever is next to them as they go up is shoved 1. |
| Plucked | Ukulele | Light | Surf’s up | Slick | 1 | 4 | The wave wets 4 squares; each wet square adds 1 to a push. |
| Plucked | Acoustic | Medium | Six-string rake | Pierce | 1 each | 2 | The strum rakes the two squares in front. |
| Plucked | Electric | Medium | Lightning riff | Chain | 2 | 3 | Jumps through a touching row; the last one flies. |
| Plucked | Bass Guitar | Medium | Pick toss | Shove | 2 | 3 | Flicks on the diagonals only. |
| Percussion | Drums | Heavy | Drumhead rings | Lob | 1 | 3 | The rings land and ripple out. |
| Percussion | Snare Drum | Medium | Paradiddle | Shove | 1 + 1 | 3 | Two quick taps. |
| Percussion | Bass Drum | Heavy | Steamroller | Shove | 2 | 3 | Rolls into the first one it meets. |
| Percussion | Timpani | Heavy | Two kettles | Crack | – | 3 | Cracks two squares at once. |
| Percussion | Marimba | Heavy | Mallet run | Crack | – | 4 | A mallet run cracks one square far away. |
| Keys and electronic | Piano | Heavy | Piano roll | Wall | 1 | 2 | A wall of 3 keys for 2 turns; whoever is next to it as it goes up is shoved 1. |
| Keys and electronic | Organ | Heavy | The pipes | Lob | 1 | 4 | A pipe blasts up through the floor where it points. |
| Keys and electronic | Accordion | Medium | Bellows bite | Hook | 2 | 4 | The bellows suck them in. |
| Keys and electronic | Synth | Medium | Patch cables | Chain | 1 | 3 | The cable carries the push through a touching row. |
| Keys and electronic | Turntables | Medium | The ring is the record | Spin | – | round it | The 8 squares round it turn a notch. |

# Appendix B: Specials

Every fighter keeps its three specials from today, LV2, LV3 and its low special (LOW), each turned into a move on the stage. Eighteen have a rule of their own, in the last column.

## The forms

- 2 pushes, 3 pushes, many pushes (XS1): its own push two or three times, or four pushes of 1, a beat or half a beat apart from the one. For a fighter whose own move is not a push (Swap, Wall, Crack, Spin), it is that move two or three times, each with its shove where it has one.
- Big ring (XS2): lands up to 4 squares away; everyone within 2 squares of it goes 1, outward, friends too.
- Line (XS3): both ways along its row or column, edge to edge and through walls; everyone in it goes 1.
- Wave (XS4): everyone in front of it slides 1 toward the far edge, friends too.
- Every enemy and swarm (XS5): every fighter on the other side goes 1, straight away from it; a swarm does the same to the three enemies nearest to it.
- Drop (XS6): marks a square while it aims; on the one, the fighter there goes 3 and the ones next to it 1.
- Giant (XS7): one push at one fighter, with its own strength plus 2.
- Big fan (KP5): five lines in a half circle, 1 each.
- Chain (KP6): jumps along a touching row; the last one flies 3.
- Sticky (KL1): sticks to a fighter and pops it 3 at the start of its side’s next turn.
- Guard (XG1): the fighter braces and still pushes on the same turn; nothing moves it until its side moves again. Three of them guard the whole side.
- Freeze (XZ2): the fighter it hits is rooted: on its next turn it can push from where it stands but cannot walk.
- Wall (KG2): a wall of 3 squares for 2 turns.
- Trick: a rule of its own, in the table.

LOW sends everyone 1 square further than the same form would at LV2 or LV3.

## All 147

| Family | Fighter | Slot | Special | Form | Its own rule |
| --- | --- | --- | --- | --- | --- |
| Brass | Trumpet | LV2 | FANFARE | Big ring |  |
| Brass | Trumpet | LV3 | DOUBLE TONGUE | 2 pushes |  |
| Brass | Trumpet | LOW | HIGH C | Line |  |
| Brass | Cornet | LV2 | WA-WA | Guard |  |
| Brass | Cornet | LV3 | DERBY HAT | Sticky |  |
| Brass | Cornet | LOW | STOP-TIME | Freeze | Freezes every fighter on the other side. |
| Brass | Flugelhorn | LV2 | FLANKING CALL | 2 pushes |  |
| Brass | Flugelhorn | LV3 | FEATHER SHOWER | Big fan |  |
| Brass | Flugelhorn | LOW | TAKE WING | Giant |  |
| Brass | Bass Trumpet | LV2 | VALKYRIE RIDE | Swarm |  |
| Brass | Bass Trumpet | LV3 | SHIELD CHARGE | Giant | Goes through walls. |
| Brass | Bass Trumpet | LOW | SPLITTING THE ANVIL | Every enemy |  |
| Brass | Mellophone | LV2 | HORNS UP | 3 pushes |  |
| Brass | Mellophone | LV3 | PRESS BOX | Big fan |  |
| Brass | Mellophone | LOW | STADIUM ECHO | Wave |  |
| Brass | French Horn | LV2 | STOPPED HORN | Guard |  |
| Brass | French Horn | LV3 | HORN RIP | 2 pushes |  |
| Brass | French Horn | LOW | FLASHOVER | Wave |  |
| Low brass | Trombone | LV2 | SAD TROMBONE | Big ring | The fighters it hits push 1 less on their next turn. |
| Low brass | Trombone | LV3 | POWER SLIDE | 2 pushes |  |
| Low brass | Trombone | LOW | PEDAL TONE | Drop |  |
| Low brass | Tuba | LV2 | OOMPAH | 2 pushes |  |
| Low brass | Tuba | LV3 | BRASS WALL | Guard | Guards the whole side, not just the Tuba. |
| Low brass | Tuba | LOW | SUBSONIC | Every enemy |  |
| Low brass | Euphonium | LV2 | MARCHING ORDERS | 3 pushes |  |
| Low brass | Euphonium | LV3 | IDENTITY CRISIS | Trick | Copies the last special the other side fired (its own push twice if there is none yet). |
| Low brass | Euphonium | LOW | NOT A TUBA | Big fan |  |
| Low brass | Baritone Horn | LV2 | INVERSION | 3 pushes |  |
| Low brass | Baritone Horn | LV3 | SUSPENSION | Sticky |  |
| Low brass | Baritone Horn | LOW | NOT A EUPHONIUM | Giant |  |
| Low brass | Sousaphone | LV2 | HORN FLASH | Big fan |  |
| Low brass | Sousaphone | LV3 | DOUBLE TIME | 2 pushes |  |
| Low brass | Sousaphone | LOW | COMPANY FRONT | Wave |  |
| Low brass | Ophicleide | LV2 | SHED SKIN | Guard | A decoy skin takes the next push, and the Ophicleide slips 1 square aside. |
| Low brass | Ophicleide | LV3 | CONSTRICT | Sticky |  |
| Low brass | Ophicleide | LOW | THE SERPENT | Swarm |  |
| Woodwinds | Flute | LV2 | FLUTTER TONGUE | 2 pushes |  |
| Woodwinds | Flute | LV3 | SNAKE DANCE | Swarm |  |
| Woodwinds | Flute | LOW | PICCOLO | Wave |  |
| Woodwinds | Piccolo | LV2 | TRILL | 3 pushes |  |
| Woodwinds | Piccolo | LV3 | OVER THE BAND | Line |  |
| Woodwinds | Piccolo | LOW | GLASS SHATTER | Big fan |  |
| Woodwinds | Clarinet | LV2 | SQUEAK | Freeze |  |
| Woodwinds | Clarinet | LV3 | CLARION | 2 pushes |  |
| Woodwinds | Clarinet | LOW | RHAPSODY | Chain |  |
| Woodwinds | Bass Clarinet | LV2 | SLAP TONGUE | Giant |  |
| Woodwinds | Bass Clarinet | LV3 | MULTIPHONICS | 2 pushes |  |
| Woodwinds | Bass Clarinet | LOW | LIGHTS OUT | Trick | The stage goes dark for a beat, and a push of 3 finds the enemy worth most, anywhere on the stage. |
| Woodwinds | Contrabass Clarinet | LV2 | FOG BANK | Wall | A wall of fog across the stage in front of its side, for 2 turns. |
| Woodwinds | Contrabass Clarinet | LV3 | MOTORBOAT | 3 pushes |  |
| Woodwinds | Contrabass Clarinet | LOW | SHIP’S HORN | Line |  |
| Woodwinds | Oboe | LV2 | DOUBLE REED | 2 pushes |  |
| Woodwinds | Oboe | LV3 | ENDLESS NOTE | Line |  |
| Woodwinds | Oboe | LOW | ILL WIND | Wave | The fighters it moves push 1 less on their next turn. |
| Woodwinds | English Horn | LV2 | RIVER OF TUONELA | Wave |  |
| Woodwinds | English Horn | LV3 | STILL WATER | Sticky |  |
| Woodwinds | English Horn | LOW | NEITHER ENGLISH NOR A HORN | Drop |  |
| Woodwinds | Bassoon | LV2 | STACCATO | 3 pushes |  |
| Woodwinds | Bassoon | LV3 | BOCAL HOOK | Freeze |  |
| Woodwinds | Bassoon | LOW | MOUNTAIN KING | Many pushes |  |
| Woodwinds | Contrabassoon | LV2 | WATER KEY | Big fan |  |
| Woodwinds | Contrabassoon | LV3 | HOT PIPES | 2 pushes |  |
| Woodwinds | Contrabassoon | LOW | FIVE AND A HALF METRES | Line |  |
| Woodwinds | Bagpipes | LV2 | WAR CRY | Big ring |  |
| Woodwinds | Bagpipes | LV3 | HIGHLAND FLING | 2 pushes |  |
| Woodwinds | Bagpipes | LOW | BAG BURST | Wave |  |
| Saxes | Soprano Sax | LV2 | KICK THE HIVE | Swarm |  |
| Saxes | Soprano Sax | LV3 | BUZZ OFF | Sticky |  |
| Saxes | Soprano Sax | LOW | QUEEN | Giant |  |
| Saxes | Alto Sax | LV2 | CONSTELLATION | Chain |  |
| Saxes | Alto Sax | LV3 | SATELLITE | Sticky |  |
| Saxes | Alto Sax | LOW | LAST DANCE | Every enemy |  |
| Saxes | Tenor Sax | LV2 | WALK THE BAR | 3 pushes |  |
| Saxes | Tenor Sax | LV3 | SUBTONE | 2 pushes |  |
| Saxes | Tenor Sax | LOW | STAGE DIVE | Drop | The Tenor Sax leaps up and lands on the marked square itself. |
| Saxes | Bari Sax | LV2 | GROWL | Big ring |  |
| Saxes | Bari Sax | LV3 | SKANK | 2 pushes |  |
| Saxes | Bari Sax | LOW | CABLE SNAP | Drop |  |
| Saxes | Bass Sax | LV2 | FLIPPERS | Guard | Bounces the next push back at the pusher instead of bracing. |
| Saxes | Bass Sax | LV3 | MULTIBALL | Swarm |  |
| Saxes | Bass Sax | LOW | TILT | Every enemy |  |
| Saxes | Soprillo Sax | LV2 | YOUR OWN SIZE | Trick | The fighter it hits counts as light for the rest of the fight. |
| Saxes | Soprillo Sax | LV3 | SMALL WORLD | Big ring |  |
| Saxes | Soprillo Sax | LOW | 33 CENTIMETRES | Trick | A tiny push of 2 that nothing stops: it goes through walls and guards. |
| Saxes | Sub-contrabass Sax | LV2 | 13 METRES | Line |  |
| Saxes | Sub-contrabass Sax | LV3 | WORLD RECORD | Giant |  |
| Saxes | Sub-contrabass Sax | LOW | 164 YEARS | Sticky |  |
| Strings | Violin | LV2 | PIZZICATO | Big fan |  |
| Strings | Violin | LV3 | TREMOLO | 3 pushes |  |
| Strings | Violin | LOW | SCREECH | Wave |  |
| Strings | Viola | LV2 | DOUBLE STOP | 2 pushes |  |
| Strings | Viola | LV3 | MELODY AT LAST | Many pushes |  |
| Strings | Viola | LOW | VIOLA JOKE | Drop |  |
| Strings | Cello | LV2 | VIBRATO | Sticky |  |
| Strings | Cello | LV3 | PRELUDE | Many pushes |  |
| Strings | Cello | LOW | SWAN SONG | Drop |  |
| Strings | Contrabass | LV2 | SLAP BASS | Big ring |  |
| Strings | Contrabass | LV3 | DOUBLE TIME | 2 pushes |  |
| Strings | Contrabass | LOW | THE ELEPHANT | Wave |  |
| Strings | Octobass | LV2 | FOOT PEDAL | Freeze |  |
| Strings | Octobass | LV3 | SEVEN LEVERS | Big fan |  |
| Strings | Octobass | LOW | BELOW HEARING | Giant |  |
| Strings | Harp | LV2 | PLUCK | Big fan |  |
| Strings | Harp | LV3 | ANGEL WINGS | Guard | Guards the whole side, not just the Harp. |
| Strings | Harp | LOW | 47 STRINGS | Wave |  |
| Plucked | Ukulele | LV2 | CHUNK | Big ring |  |
| Plucked | Ukulele | LV3 | SPEED STRUM | 2 pushes |  |
| Plucked | Ukulele | LOW | UKE-NADO | Wave |  |
| Plucked | Acoustic | LV2 | CAPO | 2 pushes |  |
| Plucked | Acoustic | LV3 | FINGERPICK | Big fan |  |
| Plucked | Acoustic | LOW | BIG STRUM | Wave |  |
| Plucked | Electric | LV2 | DISTORTION | Chain |  |
| Plucked | Electric | LV3 | TAPPING | Many pushes |  |
| Plucked | Electric | LOW | GUITAR SMASH | Big ring |  |
| Plucked | Bass Guitar | LV2 | FRET SLIDE | Line |  |
| Plucked | Bass Guitar | LV3 | HEADSTOCK SWING | Big fan |  |
| Plucked | Bass Guitar | LOW | SLINGSHOT | Giant |  |
| Percussion | Drums | LV2 | DRUM ROLL | 3 pushes |  |
| Percussion | Drums | LV3 | CRASH CYMBAL | Guard |  |
| Percussion | Drums | LOW | DOUBLE KICK | Drop | Two drops, on the one and on two. |
| Percussion | Snare Drum | LV2 | FLAM | 2 pushes |  |
| Percussion | Snare Drum | LV3 | RIMSHOT | Freeze |  |
| Percussion | Snare Drum | LOW | BUZZ ROLL | Big ring |  |
| Percussion | Bass Drum | LV2 | HEARTBEAT | 2 pushes |  |
| Percussion | Bass Drum | LV3 | DRUM ROLL | Wave |  |
| Percussion | Bass Drum | LOW | 1812 OVERTURE | Drop | Three marked squares and three drops, on the one, two and three. |
| Percussion | Timpani | LV2 | PEDAL SLIDE | Big ring |  |
| Percussion | Timpani | LV3 | CROSS-STICKING | 2 pushes |  |
| Percussion | Timpani | LOW | FULL SET | Every enemy |  |
| Percussion | Marimba | LV2 | TREMOLO | 3 pushes |  |
| Percussion | Marimba | LV3 | DEAD STROKE | Freeze |  |
| Percussion | Marimba | LOW | FIVE OCTAVES | Big fan |  |
| Keys and electronic | Piano | LV2 | SUSTAIN | Sticky |  |
| Keys and electronic | Piano | LV3 | GLISSANDO | Big fan |  |
| Keys and electronic | Piano | LOW | 88 KEYS | Wave |  |
| Keys and electronic | Organ | LV2 | CATHEDRAL | Guard | Guards the whole side, not just the Organ. |
| Keys and electronic | Organ | LV3 | PULL ALL STOPS | 3 pushes |  |
| Keys and electronic | Organ | LOW | TOCCATA | Drop |  |
| Keys and electronic | Accordion | LV2 | POLKA | 3 pushes |  |
| Keys and electronic | Accordion | LV3 | SQUEEZEBOX | Guard |  |
| Keys and electronic | Accordion | LOW | FULL BELLOWS | Every enemy |  |
| Keys and electronic | Synth | LV2 | LFO | 2 pushes |  |
| Keys and electronic | Synth | LV3 | SAWTOOTH | Big fan |  |
| Keys and electronic | Synth | LOW | WHITE NOISE | Wave |  |
| Keys and electronic | Turntables | LV2 | SCRATCH | 2 pushes |  |
| Keys and electronic | Turntables | LV3 | REWIND | Trick | Puts its side back where it stood before the other side’s last turn; a fighter that dove in that turn climbs back on. |
| Keys and electronic | Turntables | LOW | BASS DROP | Drop |  |
