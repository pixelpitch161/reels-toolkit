# Bar Fight: the whole design

Dec 17, 2026 · @Aedan

Exported from the Claude Doc [Bar Fight: the whole design](https://claude.ai/artifact/VdCRTUgiNyKHWEC766k1py), which stays the source of truth; its Attacks and Specials tabs are Appendices A and B here.

Bar Fight is a turn-based second game for BALLFIGHT Studio: two teams of one instrument trade shots on a sheet of music, one turn every two bars, and the last ball to pop loses between 0:49 and 0:53 of a 61-second video. It was designed as Shots (PW1) from Aedan’s picks on nine phase pages. Aedan approved this design on Dec 17, 2026 (“Approve and build in this thread”); the build plan is `docs/studio/2026-12-17-bar-fight-plan.md`.

Codes in brackets are the picks each rule comes from. “Claude’s call” marks what Claude decided where the picks left a gap; section 10 lists them all.

## 1. What it is, and why

Bar Fight is a second game in BALLFIGHT Studio, next to boxing: two teams of floating balls trade shots across a sheet of music, one turn every two bars.

- **Teams:** each side is 1 to 4 balls of one instrument (three Trumpets against three Tubas), floating on a page two phone screens wide.
- **Turns:** a turn is exactly two bars. The shooter aims through the first bar, and its shot lands on the one of the second.
- **Shots:** every fighter shoots its own attack and fires its own specials from today’s fights. Notes on the page are cover that shots bite away.
- **The video:** the camera follows every shot. The music is written turn by turn: the shooter plays its tune while the band keeps the groove, and the score follows the match.
- **The end:** the last ball to pop loses. The search times that K.O. to land between 0:49 and 0:53 of a 61-second video, as in boxing.

**Why.** Aedan asked for battle styles beyond boxing, then for modes built on each fighter’s own powers (round 3: PW1 and PW4 picked), then for turn-based ones (round 4). For the base PW1 he picked the follow cam look, “a turn is two bars” and “the score follows the match” (PL4, PM2, PM4). Bar Fight gives the channel a second kind of video that reads as a game, keeps every hit in time with the music, and ends in results people argue about: close finishes and stomps both (his phase 9 note: stomps “create viewer arguments and rematch demands”).

**What success looks like**

- From the desk, a request becomes a checked 61 s Bar Fight video as easily as a boxing one, and autopilot can make Bar Fight videos for the rows switched to it.
- Any of the 60 fighters it has moves for can play, with its own attack and its own three specials, in teams of 1 to 4. (A new fighter goes to Boxing first; it gets its moves here when Aedan asks for them.)
- Every hit lands on the beat grid; the K.O. lands between 0:49 and 0:53; the video loops cleanly.
- Fight cards range from photo finishes to stomps, and the tags make either easy to find.
- Boxing is untouched.

This is the base game. Bar Fight’s own arenas and its variations (PW1a, PW1b) come later, made for this mode.

## 2. Goals, non-goals, anti-goals

This build is the whole base game for every fighter, team size and theme; arenas, mixed teams and moving balls wait for later.

**Goals**

- The match rules of sections 5.1 to 5.6, for the 60 fighters it has moves for, teams of 1 to 4, at all 62 themes.
- The video of section 6: the follow cam and everything on screen, on the paper and ink page.
- The music of section 7, written by the app’s own composer and voices.
- The desk, search, fight cards, timeline, autopilot plan and Episodes of section 8.

**Non-goals (not in this build)**

- Bar Fight arenas and variations (later, made for this mode: CL1 and Aedan’s note).
- Teams that mix instruments (one instrument a side: SF1).
- Balls that move, fall or get knocked back (SM1: nobody moves).
- Autopilot choosing the game by itself (WS1: Aedan chooses each video’s game).
- Posting anywhere (the app never posts, as today).

**Anti-goals (a failure even if it works)**

- The camera bouncing in and out to the beat (Aedan’s phase 6 note).
- Higher notes for intensity (his standing music rule).
- Whole-screen flashes.
- Forcing boxing’s arenas onto the page (his phase 2 note).
- Only close finishes (his phase 9 note: stomps are wanted too).
- A ball shown on the line-up card that never gets a turn (FT3).
- Any change to boxing fights, videos or the desk while Mode is Boxing.

## 3. Constraints

Bar Fight lives in the same app and keeps every rule a boxing video keeps today.

- The same Windows app, crates, desk, queue, To post, Episodes, autopilot and release path as today.
- Deterministic: a fight plays the same from its seed in the search, the preview and the render. The brains, the cover, where the balls float, who opens and the camera all come from the seed.
- The same video: 61 s, 1080 by 1920, 30 or 60 fps, loop-clean, the safe zone. Every render check passes or is fixed by the render’s own fixes; no check stops a render (the standing rule).
- The music system’s rules: Composer 2 writes the fighters’ parts from their idiom sheets and the theme family’s style guide; each fighter stands `polish::OVER_BAND` (3 dB) over the band; videos at -14 LUFS; never higher notes for intensity.
- The every-arena rule (studio/CLAUDE.md) binds boxing. Bar Fight has one look (paper and ink, CL1) and is outside it; when Bar Fight arenas come, they get a rule of their own.

## 4. Approaches

Bar Fight is built as its own game inside the Studio, reusing everything around the fight; this is Claude’s call, since Aedan left the how to Claude.

How the design was settled: a base page with four looks and four music ideas (picked PL4 follow cam, PM2 a turn is two bars, PM4 the score follows the match), then nine phase pages with one animated sketch per idea, each phase built on the picks before it. Aedan picked on every page; his notes are quoted where they matter.

- **A. Its own game inside the Studio (chosen).** A new turn-based match engine next to the boxing engine, and its own scene in the renderer (the page, cover, shots, camera and on-screen parts). The shared parts learn the second game: the desk, balance, the search and story, the composer and mix, the render job and its checks, the queue, autopilot, To post and Episodes. Boxing stays as it is.
- **B. Bar Fight on top of the boxing engine (rejected).** The boxing engine is a continuous ball fight in a square ring at 120 steps a second. Bar Fight’s balls never move, take turns, form teams, sit on a page two screens wide and hide behind cover, so almost nothing of the ring’s rules would be used, and every change would risk boxing.
- **C. A separate tool (rejected).** It would lose the desk, requests, autopilot, the render queue and posting.

## 5. The match

Two equal teams of one instrument float on a page of music and take two-bar turns until one side’s last ball pops.

### 5.1 Teams and hit points (SF1, NM3, HB1)

- One instrument a side, several balls of it. Both sides have the same number of balls: 1 to 4, set on the desk, 3 by default. One a side is a duel.
- Each side has 1000 HP, split evenly over its balls: 1 ball 1000, 2 balls 500 each, 3 balls 333, 333 and 334, 4 balls 250 each. A ball pops at 0 and is out of the match.
- When a side’s last ball pops, that side loses. That pop is the K.O.

### 5.2 The page (SZ2, FL1, SM1, CV1, CV2, SC2, CL1)

- One sheet of music, two phone screens wide and one tall (720 by 640 in the sketches’ units, where the phone frame is 360 by 640). The follow cam pans across it and a mini-map shows all of it (section 6).
- The sides float left and right: side A in the left half, side B in the right. Where each ball floats comes from the seed.
- No gravity and nothing to stand on: balls float where the match puts them and never move. No knock-back, no dodging, no falls.
- Cover is big notes and note heads printed on the page. The seed places it; the desk sets how much cover there is and the mix of the two kinds (section 8.2).
- Shots bite cover. Holes stay to the end of the match; nothing falls.
- One look: paper and ink (staves, notes, ink lines), drawn at Boxing’s visual quality: a lit page, raised glossy ink, scorched bites, Boxing’s glass balls, shots in light; each fighter’s own colour on its balls and shots.

### 5.3 Turns and time (ST2, OR1, TM1)

- A turn is exactly two bars at the video’s tempo. Bar 1 is the aim, and the shot’s first hit lands on the one of bar 2. Later hits of the same shot (a burst, a chain’s jumps, a split’s pieces, a second shot) land on later eighth notes of bar 2, and the rest of bar 2 plays out what the shot did.
- The tempo is the desk’s (theme and tempo, as for boxing). Every theme plays at its own tempo, 96 to 172 bpm (TM1), so a turn lasts 480 / bpm seconds: 5.0 s at 96 bpm, 4.0 s at 120, 3.4 s at 140, 3.0 s at 160, 2.8 s at 172.
- Bar 1 of the video is the line-up card (section 6.2). Turn 1 starts at bar 2, so the first hit is on the one of bar 3. Turns go on until the K.O., which the search keeps between 0:49 and 0:53: about 10 turns at 96 bpm, 13 at 120, 15 at 140, 17 at 160 and 18 at 172 (section 9).
- **Who opens: a coin toss (Aedan’s pick).** The seed picks which side shoots first. Then the turns go side to side, and each side goes through its balls in order: with A opening, A1, B1, A2, B2, A3, B3, then A1 again; with B opening, B1, A1, B2, A2 and on. A popped ball is skipped, and the next shooter is marked under its ball.
- **Why a coin toss.** The video’s tempo is snapped to a whole number of bars in 61 s (24 to 44 bars, as for boxing), so the tempo sets which turn’s hit lands between 0:49 and 0:53, and the sides alternate. At most tempos only one turn’s hit falls in that window, so with a fixed opener the tempo alone would decide which side can land the K.O. With the coin toss either side can win at every tempo, and Balance’s test matches are fair to both.
- **25 bars.** At 25 bars (about 98 bpm) no turn’s first hit falls in the window: the hits fall at 0:48.8 and 0:53.7. Claude’s call: for Bar Fight the desk moves such a theme to the nearest bar count that has one (24 or 26 bars, about 4 bpm away).
- **After the K.O.:** the winner close-up and two bars of victory, then the music runs back into the opening groove and the picture back to the line-up card, so the 61 s video loops.

Drawing (in the doc): one 61-second video at 30 bars (118 bpm). Bar 1 is the line-up card (VS); turns 1 to 13 follow, two bars each, side A on the odd turns. LV2 unlocks at 0:12 and LV3 at 0:24. Turn 12's hit at 0:48.8 falls just before the K.O. window (0:49 to 0:53), so turn 13's hit at 0:52.9 is the K.O.; then two bars of victory, the opening groove, and the loop back to VS.

Turn 12’s hit falls at 0:48.8, just before the window, so turn 13 lands the K.O.; at other tempos it is another turn (section 9), and the coin toss decides which side that turn belongs to.

### 5.4 Shots (FS2, LD1 to LD8, FP1 to FP7, RG1, OS2, SL2, SD2)

- Every fighter shoots its own attack from today’s fights. Appendix A lists all 60: what each attack is, how it flies and what it does when it lands. Aedan kept the table as drawn.
- What a shot does when it lands, eight ways: **plain hit**; **area blast** (everything inside the ring is hit); **pierce** (through a ball and on, hitting what is behind); **chain** (jumps from ball to ball); **split** (breaks into three pieces); **sticky** (stays on the ball and goes off at the start of the next turn); **makes cover** (writes new cover in front of the ball it hit); **dig** (bites deep into cover).
- How a shot flies with no gravity, seven ways: **straight**, **curve**, **wave**, **homing**, **boomerang** (hits going and coming back), **bank** (off the page edge), **steps**. Flight time varies (a straight shot about 2 beats, a homing one about 3.5), but the first contact is always exactly on the one.
- No range limit (RG1).
- **Friendly fire (OS2):** a friend in the way takes the hit. This counts for everything a shot does: the line, a blast, a chain’s jump, a split’s piece, a boomerang coming back. Friendly fire numbers are red (CO2).
- Each shot has its fighter’s own look from today’s attack (SL2), drawn to fly across the page.
- Damage depends on the attack (SD2). Hits are scaled to the tempo and the team size so the K.O. lands in the window at any tempo, and each fighter is tuned in test matches (section 5.5).

### 5.5 Aiming, the team brain and balance (AM1, AB3, Aedan’s brain note, FR2, BL2)

- **Sure shot (AM1).** A shot hits what it aims at. It misses only when every enemy ball is hidden behind cover, and then it opens a way instead (bites the cover in front of one).
- **Target ring (AB3).** While a fighter aims, a ring closes in on its target, as big as the shot’s reach: a blast’s ring is the blast’s size, a special’s ring the special’s size.
- **One smart brain for the whole team.** Aedan, verbatim: “it should be an intelligent combo. Whatever will do the most overall damage, finishing off a low opponent, or opening a gap for it’s teammate (or itself if its alone) to set up for a potentially better attack the next turn. Same concept for if every fighter thinks the same. They should work together for the best strategy.” Each turn the side weighs every shot its shooter can take, normal or special, and takes the one worth most: the most damage in all, a K.O. on a low ball, or a hole in the cover that gives a teammate (or itself, when alone) a better shot next turn. Teammates plan together: a hole opened this turn is used by the side’s next shooter.
- **Through a friend only when it pays (FR2).** The brain takes a shot that also hits a friend only when the enemy loses more than the friend.
- **Brains play from the seed.** The same seed always makes the same choices.
- **Balance (BL2).** Every fighter is tuned in Bar Fight test matches to win about half its fights, as boxing’s fighters were. The desk’s damage handicap still evens out a pair (section 8.3).

### 5.6 Specials (SP1, SX2, SU4, LO1, SH3, SV2)

- Every fighter keeps its three specials from today (LV2, LV3 and the low special), each in its own shape. Appendix B lists all 150 and what each of the 17 shapes does: two shots, three shots, many shots, big ring, beam, wave, every ball, crash, giant, fan, swarm, chain, trap, freeze, shield, cover and trick.
- **Unlocks on the clock:** LV2 at 0:12 and LV3 at 0:24, for both sides. Boxing unlocks them by damage dealt; Bar Fight uses the clock so the music can plan for them (Claude’s call, shown on the phase 1 and 5 pages and kept). A side gets its low special when its total falls under 250 (LO1).
- **Recharge like today (SU4):** after a side fires its LV2 or LV3, that special is back two of the side’s own turns later. The low special still fires only once (Claude’s reading).
- The ball whose turn it is fires the special, when the team brain judges this the best moment for it.
- A special takes the same two bars and lands on the one; a special with several hits lands them on the beats of bar 2.
- Specials don’t move balls. Where today’s special pushes, pulls or carries a ball, in Bar Fight it does damage, makes a ball skip its next turn (freeze) or writes new cover instead (Appendix B already reads this way).
- **Freeze:** a frozen ball is skipped once, like a popped ball, and its side’s next ball shoots instead. When it is its side’s last ball, the side loses that turn (Claude’s call).
- **Tricks** (copy, undo, slip through) are not chosen while they have nothing to work on, such as no enemy special to copy yet (Claude’s call).
- **Shields (SH3):** a shield special puts a dome over each ball of the side, and the fighter still fires its normal shot. Each dome stops the next shot that reaches it, then breaks.
- **Marks that stay (SV2):** every special leaves its mark on the page (a burn, a crack, a ring of ink) until the end.
- The side banner names each special as it fires, as in today’s fights.
- Everything in 5.5 applies to specials too: sure shot, the ring at the special’s size, the brain picks the moment, friendly fire.

## 6. The video

A follow cam glides with every shot and never bounces to the beat, and the screen carries only the line-up, a bar per ball, the beat dots and the numbers.

### 6.1 The camera (phase 6: CT3, CI1, CI2, CR1, CS4, CK3, CM1, CV3 with Aedan’s note, CB1)

- **Aim (CT3):** while a fighter aims, the camera pulls back to show the shooter and its target ring together, then pushes in along the shot’s path as it flies.
- **On the one (CI1, CI2):** the camera punches in on the hit, and the first hit of each turn freezes the picture for a sixteenth note. The music never stops for it.
- **After the hit (CR1):** the camera stays on the hit until the next fighter aims.
- **Specials (CS4):** filmed to fit their shape. The camera hops along for two or three shots, chains and swarms, and pulls back for beams, waves, big rings, fans and specials that hit every ball.
- **The K.O. (CK3):** the camera pushes in close on the winner, about 1.8 times. That close-up is the one time the camera goes past 1.4 times. No slow motion and no K.O. replay.
- **Mini-map (CM1):** a small map of the whole page sits in the bottom left corner while the camera is zoomed in. Built so (rulings R48 and R53): it fades out as the view comes to show the whole page or nearly all of it, which needs no map (gone at a zoom of 0.6 and below, whole from 0.65, eased with the camera’s glides), and it gives way while a ball the camera frames, or the foot of a damage number jumping off one, is under it, so a shooter never aims from under the map.
- **How it moves (CV3, Aedan’s note, CB1):** smooth glides. Aedan, verbatim: “The camera should not bounce in and out to the beat like in the examples”. Nothing zooms in and out with the beat; the beat shows in the music and the beat dots, never in the camera.
- Camera rules: every move starts on the beat grid; the zoom stays between the whole page and about 1.4 times (the K.O. close-up aside); the camera plays from the seed.

### 6.2 On screen (phase 7: VS2, TB2, TU1, CO2, PO1, PO2, KO1, WN2)

- **The line-up card (VS2):** the video opens on both teams with the turn order drawn 1, 2, 3 and on between them (the side the coin toss picked first), then VS; the balls fly from the card to their places on the page. BAR FIGHT is stamped on the card (MN3). This card, with both teams and VS, is the video’s cover frame.
- **The top bar (TB2):** a bar for every ball, each side’s total beside its bars, the shooter’s bar edged red, and each side’s LV2, LV3 and LOW pills.
- **Beat dots (TU1):** eight dots count the two bars of a turn; the fifth, the one, is red.
- **Numbers:** damage numbers as today (the hit impact look and the Damage numbers slider); friendly fire numbers in red (CO2). No landing words, turn totals or big-moment words.
- **A pop (PO1, PO2):** the popped ball’s ring shatters, and a rest (the music symbol) stays where it floated. Built so (the look plan, `docs/studio/2026-12-18-bar-fight-look-plan.md`): the whole glass ball breaks with its ring, and its glass lies on the page until the line-up card comes back.
- **The K.O. (KO1):** a big gold K.O. number, and the bars break.
- **The winner card (WN2):** a team photo: every ball of the winning side, each one’s damage, a star on the top scorer.
- On-screen rules: no whole-screen flashes; words are outlined as Boxing’s on Boxing-style ink panels; everything stays inside the phone’s safe area; the request hooks carry over (the pinned comment on the card, CALLED IT / NOT TODAY, the end ask; there is no crowd, so no sign).

## 7. The music (phase 8, with PM2 and PM4)

The music comes first: every turn is two bars, only the shooter plays its tune, and the score follows the match from the opening bar to the tape stop.

- **Music first.** A turn is exactly two bars, and the search keeps fights that fit the music: every hit is on the beat grid, the first on the one of bar 2, later hits of the same shot on eighth notes.
- **Who plays (PT1):** only the shooter plays its tune on its turn. Its teammates and the other side are quiet; the band keeps the groove. Turns alternate sides, so the tunes trade like call and answer (PM2).
- **The aim bar (AR1, AR2 on specials):** the band plays on through a normal aim bar. A special’s aim bar is stop time instead: hi-hat only, and the band crashes back in on the one (Aedan: “AR2 on Specials”).
- **Hits (HO3, HO4; not HO1, HO2):** each hit is one plain kick and snare, whatever its damage; friendly fire sounds like any hit. A pop takes a one-beat rest in the band and rings like glass.
- **Specials (MT2):** a special gets a fanfare that the whole side plays together (the one time teammates are heard), with the band on each hit. A low sting marks the moment a side unlocks its low special.
- **The last turns (MT4 with Aedan’s note):** in the last three turns before the K.O. window the music does not get busier; the shooter plays its coolest riffs and special techniques (the top of its technique ramp). Aedan, verbatim: “MT4 but not necessarily busier, just cooler riffs or special techniques”. The drums stay as they are (Claude’s reading).
- **The K.O. (KT1):** a tape stop in the music only; the picture keeps its speed for the winner close-up.
- **After the K.O. (VT2):** two bars of victory, played by the whole winning side together (Claude’s call), then straight back into the opening groove so the video loops.
- **The opening bar (OP1):** under the line-up card the music plays the turn order, one note per ball in turn order (the opening side first), then VS.
- **Sound effects (FX1):** music only. No paper or ink sounds.
- **Music rules:** the tempo comes from the desk and the number of turns follows from it; never higher notes for more intensity (each fighter stays in the middle of its own range); levels as today (each fighter 3 dB over the band, the video at -14 LUFS, nothing jumping out over the music around it); the desk’s theme picks the band’s style, as today.
- Not picked, so not built: a key change for a new leader (MT1), half time for a side under 250 (MT3), the shooter’s team in harmony or the other side backing (PT2, PT3).

## 8. The desk and the video (phase 9)

Bar Fight is chosen on a Mode row at the top of the desk, and from there balance, search, fight cards, autopilot and Episodes work as they do for boxing.

### 8.1 Where you choose Bar Fight (MD1)

- A new first row in the recipe: **Mode**, Boxing or Bar Fight. Everything under it follows the switch: Fighters gains Balls a side, Show becomes Page, and Balance and Find fights run again for the game chosen.
- Flipping back to Boxing finds the boxing fights again. Flipping starts Balance and Find fights over (as on the phase 9 page: about a minute each).

### 8.2 Teams and cover (TP1)

- Under Fighters: **Balls a side**, 1 2 3 4, 3 by default.
- A **Page** row in place of Show, with two sliders: **Cover**, from a few notes to lots, and **Mix**, from all big notes to all note heads. The page preview beside them changes as you drag. Balance and Find fights run again when you let go of a slider.

### 8.3 Balance, search and what every fight must have (FT1, FT3, FT5, SE1; FT2 and FT4 not picked)

- **Balance works as today**, run at the team size and cover chosen: test matches between the pair; the damage handicap is the only thing it changes; Fair means each side wins 40 to 60% of them.
- **Find fights works as today:** it searches seeds and keeps the fights that fit Bar Fight’s beat sheet. The seed sets everything else, the coin toss included.
- **Bar Fight’s beat sheet.** A fight is kept only when:
  - the K.O. lands between 0:49 and 0:53 (SE1);
  - the lead (on the two sides’ totals) changes hands at least twice (FT1); today’s “Also accept 1 lead change” fallback works for Bar Fight too;
  - every ball shoots at least once before it pops (FT3);
  - each side fires its LV2 and its LV3 at least once (FT5).
- **No close-finish rule.** The winners may end with any HP (FT2 not picked). Aedan, verbatim: “The best stories for a fight have close finishes, but I don’t want to be limited to just choosing close finishes. Stomps where one fighter or team wins by a large margin also create viewer arguments and rematch demands, which helps engagement”. So the search’s ranking must not push stomps down: today’s story score adds points for a close finish (`bf-story` `score()`: `(max_winner_hp - winner_hp) / 3`), and Bar Fight’s score leaves that term out.
- Two lead changes stay a must for stomps too: a stomp can trade the lead early and then run away (Claude’s call).
- Turns that only bite cover may come one after another (FT4 not picked).

### 8.4 Fight cards, tags and the timeline (SR1 to SR4, LN2)

- Fight cards stay as today: three frames (the middle, the last lead change, the K.O.), the words, the tags, and the tag chips that filter them.
- **Story tags.** Today’s four stay: Comeback, Photo finish, Back and forth, Last-second swing. Bar Fight adds:
  - **Through the hole (SR1):** a ball shoots through a hole its own side opened on purpose in an earlier turn.
  - **Two in one (SR2):** one shot pops two balls.
  - **Friendly fire (SR3):** a side pops one of its own balls.
  - **Last ball standing (SR4):** the winners are down to their last ball when they win (teams of 2 or more).
  - **Stomp (Claude’s call, from Aedan’s note):** the winners end with 275 of their 1000 HP or more, so stomps are as easy to find as photo finishes. The design said half their HP (500); it was calibrated to 275 in the build (ruling R49), because 500 marked 0.2% of test fits and 275 marks 9.8%, as Photo finish marks 9.9%.
- **The fight in one line (LN2):** the line on each fight card and the timeline’s Story lane show a turn strip: one block per turn in the shooter’s colour, as tall as the damage it did, a white ring for each pop, a star for a special, gold for the K.O. turn and an outline for a turn that only hit cover.
- **Highlights (H)** jump to every pop, every special and the K.O. turn (in place of boxing’s lead changes).

### 8.5 Which videos are Bar Fight (WS1)

- Every video is Boxing until Aedan says otherwise: the Mode row on the desk, and a Boxing / Bar Fight switch on each row of an autopilot plan. Autopilot finds, picks and renders the rows switched to Bar Fight as Bar Fight.
- Autopilot rows switched to Bar Fight play 3 balls a side with the default cover (Claude’s call).
- Autopilot does not move a pair to Bar Fight by itself, even when boxing can’t make it (the cost Aedan accepted with WS1).

### 8.6 The name (MN3)

- The game is called **BAR FIGHT**: every turn is two bars of music. It is stamped on the line-up card.
- Captions: the title reads “Trumpet vs Tuba BAR FIGHT”, the description and captions ask “comment the next bar fight”, and the tags add #barfight.
- Claude’s call: the app shows “Bar Fight” everywhere (the Mode row, Episodes, the autopilot plan); “Shots” was only the working name.

### 8.7 The rest stays as today

- **The video:** 61 seconds, 1080 by 1920, 30 or 60 fps, the loop and the safe zone, the same captions apart from the name, To post and the one Uploaded tick. The cover frame is the line-up card with both teams and VS.
- **Episodes** gets a Mode column and a filter. A rematch is the same pair in the same game. A request counts as done once its pair is made in either game.

## 9. Numbers

A match lasts 10 to 19 turns, set by the video’s bar count; the K.O. comes on the first turn whose hit falls at 0:49 or later.

| Video bars in 61 s | Tempo (bpm) | A turn (2 bars) | Turn that lands the K.O. | Whose turn that is |
| --- | --- | --- | --- | --- |
| 24 | 94 | 5.1 s | 10 | the side that did not open |
| 25 | 98 | 4.9 s | none: moved to 24 or 26 bars |  |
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

Worked out with the line-up card on bar 1, turn 1 starting on bar 2, and turn n’s first hit falling 2n bars in. The video’s tempo is the theme’s tempo snapped to a whole number of bars in 61 s, as for boxing.

| Balls a side | HP per ball |
| --- | --- |
| 1 | 1000 |
| 2 | 500 each |
| 3 | 333, 333, 334 |
| 4 | 250 each |

- Clock: LV2 unlocks at 0:12, LV3 at 0:24 (both sides); the low special under 250 total; the K.O. between 0:49 and 0:53; the video is 61 s.
- Camera: zoom between the whole page and about 1.4 times; the K.O. close-up about 1.8 times; the hit stop is a sixteenth note.
- Balance: Fair is 40 to 60% wins in test matches. Stomp: winners end with 275 HP or more (500 in the design, calibrated to 275 in the build, ruling R49).

## 10. Calls Claude made (please check these)

Twelve rules were Claude’s calls where the picks left a gap; each is also marked where it sits above.

1. The app calls the game Bar Fight everywhere (the Mode row, Episodes, the autopilot plan, captions with #barfight); “Shots” was the working name.
2. A **Stomp** tag (winners end with 275 of 1000 HP or more; the design’s 500 was calibrated to 275 in the build, ruling R49, so the tag marks about as many fights as Photo finish), and no close-finish points in Bar Fight’s ranking, so stomps are kept, ranked fairly and easy to find (from Aedan’s phase 9 note).
3. Two lead changes (FT1) are still a must for stomps: a stomp can trade the lead early and then run away, and today’s “Also accept 1 lead change” fallback loosens it where needed.
4. At 25 bars (about 98 bpm) no turn lands in the K.O. window, so the desk moves Bar Fight to the nearest bar count that has one (24 or 26 bars, about 4 bpm away).
5. The victory two bars are played by the whole winning side together.
6. In the last three turns the drums stay as they are; only the shooter’s riffs get cooler.
7. The low special fires once a match, as today; LV2 and LV3 recharge.
8. Specials unlock on the clock (0:12, 0:24), not by damage as in boxing: shown on the phase 1 and 5 pages and kept.
9. A frozen ball is skipped once, like a popped ball: its side’s next ball shoots instead. When it is its side’s last ball, the side loses that turn.
10. A trick special (copy, undo, slip through) is not chosen while it has nothing to work on, such as no enemy special to copy yet.
11. Autopilot rows switched to Bar Fight play 3 balls a side with the default cover.
12. Bar Fight is built as its own game inside the Studio, sharing the desk, music, search, render and posting with boxing (section 4).

## 11. Left to the builder

How the code is laid out, how things are drawn and the tuning numbers are the builder’s to settle within the rules above.

- How the engine is laid out (a new module or crate beside `bf-sim`), what a Bar Fight recording holds, and how the story, search, composer, picture and export read it.
- How the page, cover, balls and each attack’s look are drawn on paper; the camera’s easing; the line-up card’s timing within its bar.
- The damage tables, tuned in Bar Fight test matches to about half wins per fighter (BL2), and the scaling of hits with tempo and team size.
- The exact thresholds of the tags, so each marks about as many fights in Bar Fight as it does in boxing. Today’s Photo finish (10 HP or less) may be too tight for teams; Stomp’s 500 is the starting point. Settled in the build (ruling R49): in Bar Fight, Photo finish is 12 shown HP or less (9.9% of test fits, as boxing’s 10 HP marks 9.0%) and Stomp is 275 shown HP or more (9.8%).
- How the composer writes a turn (the shooter’s two bars, the fanfares, the stop time, the rests) inside Composer 2’s sheets and guides.
- New render checks Bar Fight needs (every hit on the beat grid, the K.O. in the window), next to the shared ones.
- The desk’s layout details, within the Ball Studio look; the plan’s stages and tests.

## The pages this design comes from

All 60 attacks are in Appendix A and all 180 specials in Appendix B; both tables are also CSV files beside the sketches (below).

- [Base page: looks PL1 to PL4, music PM1 to PM4](https://claude.ai/artifact/XssgEmjiGKfQbhmKuNJCEJ)
- [Phase 1, the game](https://claude.ai/artifact/YKvX8gmqtLBye1XhijjDx9)
- [Phase 2, the page and the teams](https://claude.ai/artifact/DCGkmi1EVCKHvrb2XX5rvS)
- [Phase 3, the shots](https://claude.ai/artifact/Wuh2SWHxd6CwL3uYkwAMY4)
- [Phase 4, aiming, brains and balance](https://claude.ai/artifact/QpmtjzGtKWWstkWxkMH54M)
- [Phase 5, special shots](https://claude.ai/artifact/GJUgCCNFbwW9eb83B11c9d)
- [Phase 6, the follow cam](https://claude.ai/artifact/JAfzuKRLGiYkcAVQrSp3zq)
- [Phase 7, on screen](https://claude.ai/artifact/2DEj9RKA1ZrVPk1p7ntkMp)
- [Phase 8, sound and music](https://claude.ai/artifact/W1UG4HNBwe7BwiTzcmAnej)
- [Phase 9, the desk and the video](https://claude.ai/artifact/NdFsG85LDn2x39kmsVqGon)

The sketches behind each page are in the project files under `ballfight-studio/battle-styles/shots-design/`, folders `phase1` to `phase9`, each with a README. They show every rule above in motion and are a reference, not code to port. The design folder there holds `bar-fight-attacks.csv` and `bar-fight-specials.csv`.

## Appendix A: the 60 attacks

Every fighter shoots its own attack from today’s fights (FS2); Aedan kept this table as drawn on the phase 3 page; the Voice, the 50th fighter, joined after it (Dec 18), and its row is Claude’s call, from its boxing moves. The last ten rows, the ten fighters of Dec 22, joined on Dec 25 when Aedan asked for them; their attacks are Claude’s too, and new ones made for this page rather than their boxing moves. How a shot flies and what it does when it lands are described in section 5.4.

| Family | Fighter | Attack | Flies | Lands | Note |
| --- | --- | --- | --- | --- | --- |
| Brass | Trumpet | Valve combo | Straight | Plain hit | three quick blasts |
| Brass | Cornet | Plunger mute | Straight | Sticky | pops at the start of the next turn |
| Brass | Flugelhorn | Wingbeat | Wave | Area (small) | a gust |
| Brass | Bass Trumpet | Hammer throw | Boomerang | Plain hit | hits going and coming back |
| Brass | Mellophone | Slapback | Bank | Plain hit | the echo off the page edge |
| Brass | French Horn | Flamethrower | Straight | Area | bursts into flame |
| Low brass | Trombone | Slide lance | Straight | Pierce |  |
| Low brass | Tuba | The bell | Curve | Area | a big sound blast |
| Low brass | Euphonium | Bell mortar | Curve | Area | the comic cannonball |
| Low brass | Baritone Horn | Triad | Straight | Split | a chord of three |
| Low brass | Sousaphone | Drill set | Straight | Dig |  |
| Low brass | Ophicleide | Keyed serpent | Wave | Plain hit | a snake |
| Woodwinds | Flute | Crystal cobra | Homing | Plain hit |  |
| Woodwinds | Piccolo | Piercing note | Bank | Pierce | its form 2 bank shot |
| Woodwinds | Clarinet | Twelfth jump | Steps | Plain hit | one big step up |
| Woodwinds | Bass Clarinet | Endpin anchor | Straight | Sticky | the anchor holds, then pulls |
| Woodwinds | Contrabass Clarinet | Foghorn | Straight | Pierce | a wide beam |
| Woodwinds | Oboe | Tuning A | Homing | Plain hit | tunes in on its target |
| Woodwinds | English Horn | The swan | Homing | Plain hit | slow and gliding |
| Woodwinds | Bassoon | Tiptoe | Steps | Plain hit | small steps |
| Woodwinds | Contrabassoon | U-bend | Steps | Plain hit | pipes with bends |
| Woodwinds | Bagpipes | Bag inflate | Curve | Area | the bag bursts |
| Saxes | Soprano Sax | Hornet swarm | Homing | Split | the hornets home in |
| Saxes | Alto Sax | Spotlight solo | Straight | Pierce | a spotlight beam |
| Saxes | Tenor Sax | Crowd pleaser | Straight | Split | a volley |
| Saxes | Bari Sax | Wrecking ball | Curve | Area | a swing |
| Saxes | Bass Sax | Pad bumpers | Bank | Plain hit | bumpers |
| Saxes | Soprillo Sax | Run rings (live wire) | Straight | Chain |  |
| Saxes | Sub-contrabass Sax | 26 Hertz (lacquer) | Wave | Sticky | liquid lacquer sets |
| Strings | Violin | Bow blade | Curve | Plain hit | the bow arc |
| Strings | Viola | Counting rests | Straight | Sticky | goes off after a rest |
| Strings | Cello | The embrace | Curve | Sticky | holds on, then squeezes |
| Strings | Contrabass | Walking bass | Steps | Plain hit | a walking line |
| Strings | Octobass | Lever punch | Straight | Plain hit | slow and heavy |
| Strings | Harp | The strings | Curve | Makes cover | strings in front of the ball it hit |
| Plucked | Ukulele | Surf’s up | Wave | Area (small) | a splash |
| Plucked | Acoustic | Six-string rake | Straight | Split | six lines |
| Plucked | Electric | Lightning riff | Straight | Chain |  |
| Plucked | Bass Guitar | Pick toss | Bank | Plain hit | the pick ricochets |
| Percussion | Drums | Drumhead rings | Straight | Area | rings out |
| Percussion | Snare Drum | Paradiddle | Straight | Plain hit | four quick sticks |
| Percussion | Bass Drum | Steamroller | Straight | Dig | rolls through |
| Percussion | Timpani | Two kettles | Curve | Area | two at once |
| Percussion | Marimba | Mallet run | Bank | Plain hit | mallets bounce |
| Keys and electronic | Piano | Piano roll | Steps | Plain hit |  |
| Keys and electronic | Organ | The pipes | Straight | Pierce | a beam from the pipes |
| Keys and electronic | Accordion | Bellows bite | Wave | Dig | bites through cover |
| Keys and electronic | Synth | Patch cables | Straight | Chain | cables patch ball to ball |
| Keys and electronic | Turntables | The ring is the record | Boomerang | Plain hit | a scratch, back and forth |
| Voice | Voice | Karaoke line | Steps | Area (small) | hops word by word; the big word slams |
| Woodwinds | Bass Recorder | Playback | Boomerang | Plain hit | your double, wound of tape: it copies you too late, or shows you what comes, or is a melted copy |
| Woodwinds | Contra-alto Clarinet | See attached | Bank | Plain hit | a paperclip clips on: a tie the shredder wants, a target for pencils, or your own mat, which swats you |
| Low brass | Cimbasso | Face in the hole | Homing | Makes cover | a painted seaside board falls on you, your face in its hole: a diva, a peacock, a horse’s wrong end |
| Woodwinds | Bass Flute | Allow me | Wave | Area | you run round on an umbrella; or it shelters you and tips out on you; or it does the tablecloth trick |
| Low brass | Bass Trombone | Don’t look now. | Steps | Plain hit | a statue moves while you look away, and bows into you; or as you blink; or is caught, and falls on you |
| Woodwinds | Alto Clarinet | Take a seat | Homing | Plain hit | a chair steps back, then sits on you; or an office chair winds you up too high; or a sofa swallows you |
| Woodwinds | Sarrusophone | Chomp | Straight | Dig | a T. rex skeleton eats you, and you fall out below; or you become its head; or a dog steals its shin |
| Percussion | Glockenspiel | Just a tap | Curve | Area (small) | one tiny tap, then far too much: all the ketchup; or you buzz like a phone; or you open like a locket |
| Woodwinds | Bass Oboe | Time flies | Curve | Plain hit | it makes you old: your back goes over a peanut; or you are a daisy, plucked; or a week-old balloon |
| Percussion | Vibraphone | Bedtime | Curve | Plain hit | asleep, you walk into its mallet; or are tucked in too tight; or something lives under your bed |

## Appendix B: the 180 specials

Every fighter keeps its three specials from today (SX2): LV2, LV3 and the low special, each in one of 17 shapes. Aedan kept this table as drawn on the phase 5 page, and the Voice’s row and the last ten, as in Appendix A, are Claude’s call; the rules for specials are in section 5.6.

| Shape | What it does |
| --- | --- |
| 2 shots | two of its shots in one turn |
| 3 shots | three, one a beat |
| many shots | a run of small shots through the bar |
| big ring | lands and rings out wide, like an area blast but much bigger |
| beam | straight across the whole page, through balls and cover |
| wave | sweeps across the enemy side; cover in the way softens it |
| every ball | hits every enemy ball where it floats; cover does not help |
| crash | a marked spot through the aim bar, then a heavy hit there on the one |
| giant | one huge shot that bites a big hole |
| fan | a spread of small notes over an area |
| swarm | several small pieces that home in on different balls |
| chain | jumps from ball to ball |
| trap | lands now and goes off at the start of the enemy’s next turn |
| freeze | the ball it hits skips its next turn |
| shield | a dome over each ball of the side |
| cover | writes new cover onto the page |
| trick | bends a rule: copies, undoes, slips through |

| Fighter | LV2 | LV3 | LOW |
| --- | --- | --- | --- |
| Trumpet | FANFARE (big ring): a ring of gold banners bursts where it lands | DOUBLE TONGUE (2 shots): ta-ka: two blasts, on the one and on two | HIGH C (beam): charges through the aim bar, then a gold beam across the page |
| Cornet | WA-WA (shield): the plunger cups the bell | DERBY HAT (trap): a derby hat drops over a ball and slams shut next turn | STOP-TIME (freeze): four stabs; a ball it hits skips its next turn |
| Flugelhorn | FLANKING CALL (2 shots): two gusts curve in from above and below | FEATHER SHOWER (fan): nine feathers drift over an area | TAKE WING (giant): soars over all cover and dives on one ball |
| Bass Trumpet | VALKYRIE RIDE (swarm): ember riders charge, one at each enemy ball | SHIELD CHARGE (giant): a shield wall rams through cover into one ball | SPLITTING THE ANVIL (every ball): the anvil lands; three cracks race out to three balls |
| Mellophone | HORNS UP (3 shots): three fast blasts with the bells up | PRESS BOX (fan): plays to the stands: a wide spread of echoes | STADIUM ECHO (wave): the echo rolls back off the far edge across the enemy side |
| French Horn | STOPPED HORN (shield): a copper hand plugs the bell | HORN RIP (2 shots): two flame bursts, on the one and on two | FLASHOVER (wave): the flame rolls across the whole enemy side |
| Trombone | SAD TROMBONE (big ring): a wah-wah ring; balls it hits shoot weaker next turn | POWER SLIDE (2 shots): two lances, on the one and on two | PEDAL TONE (crash): a marked spot, then the lowest note crashes down on it |
| Tuba | OOMPAH (2 shots): oom on the one, pah on three | BRASS WALL (shield): a brass dome over the side | SUBSONIC (every ball): the page ripples like water under every enemy ball |
| Euphonium | MARCHING ORDERS (3 shots): three shells, one a beat | IDENTITY CRISIS (trick): copies the enemy’s last special and fires it back | NOT A TUBA (fan): a barrage of fourteen small shells over the enemy side |
| Baritone Horn | INVERSION (3 shots): the triad flips: three notes cross through one ball | SUSPENSION (trap): a held chord hangs over a ball and resolves onto it next turn | NOT A EUPHONIUM (giant): taps and taps, then one huge blow |
| Sousaphone | HORN FLASH (fan): the bell spins and flashes a wide arc | DOUBLE TIME (2 shots): two drills, on the one and on two | COMPANY FRONT (wave): the band marches across the enemy side in one line |
| Ophicleide | SHED SKIN (shield): its old skin is left as a decoy that takes the next hit | CONSTRICT (trap): coils round a ball and squeezes now and again next turn | THE SERPENT (swarm): a great serpent winds over the page and bites up to three balls |
| Flute | FLUTTER TONGUE (2 shots): two cobras strike, on the one and on two | SNAKE DANCE (swarm): the cobras leave the basket and chase two balls | PICCOLO (wave): a piercing note cracks across the enemy side |
| Piccolo | TRILL (3 shots): three needles in a quick trill | OVER THE BAND (beam): one high note over everything, through all cover | GLASS SHATTER (fan): glass shards burst over the enemy side |
| Clarinet | SQUEAK (freeze): a shrill squeak; the ball it hits skips its next turn | CLARION (2 shots): two big steps up, on the one and on two | RHAPSODY (chain): the famous run zig-zags from ball to ball |
| Bass Clarinet | SLAP TONGUE (giant): one heavy slap that tears a hole in cover | MULTIPHONICS (2 shots): two notes at once: the shot and a ghost twin | LIGHTS OUT (trick): the page goes dark and a homing blow lands |
| Contrabass Clarinet | FOG BANK (cover): a fog bank rolls in front of its side and blocks shots | MOTORBOAT (3 shots): three foghorn blasts in a row | SHIP’S HORN (beam): a wide beam across the page |
| Oboe | DOUBLE REED (2 shots): two blades scissor in from both sides | ENDLESS NOTE (beam): the A held a whole bar: a thin beam that follows its ball | ILL WIND (wave): an out-of-tune wave; balls it hits shoot weaker next turn |
| English Horn | RIVER OF TUONELA (wave): a dark river flows across the enemy side | STILL WATER (trap): a still pool forms under a ball and bursts next turn | NEITHER ENGLISH NOR A HORN (crash): stamps, then a drop from above on one ball |
| Bassoon | STACCATO (3 shots): three short steps, one a beat | BOCAL HOOK (freeze): the hook catches a ball: it skips its next turn | MOUNTAIN KING (many shots): a run of notes that speeds up to the end of the bar |
| Contrabassoon | WATER KEY (fan): a spray of water over an area | HOT PIPES (2 shots): two shots, the second twice as hard | FIVE AND A HALF METRES (beam): the pipe unfolds across the page, through everything |
| Bagpipes | WAR CRY (big ring): a tartan ring bursts where it lands | HIGHLAND FLING (2 shots): two bags fly, on the one and on two | BAG BURST (wave): the bag pops: a tartan wave across the enemy side |
| Soprano Sax | KICK THE HIVE (swarm): the hive bursts: hornets chase every enemy ball | BUZZ OFF (trap): a buzzing cloud sits on a ball and stings it again next turn | QUEEN (giant): the queen: one big homing sting |
| Alto Sax | CONSTELLATION (chain): stars light over the enemy balls, then link up and strike | SATELLITE (trap): a satellite circles a ball and fires down next turn | LAST DANCE (every ball): a column of light drops on every enemy ball |
| Tenor Sax | WALK THE BAR (3 shots): three honks walking along a line of balls | SUBTONE (2 shots): a hush, then two shots twice as hard | STAGE DIVE (crash): leaps over all cover and crashes down with a ring |
| Bari Sax | GROWL (big ring): a growl ring where it lands | SKANK (2 shots): off the beat: hits on the ands | CABLE SNAP (crash): the cable snaps and the wrecking ball drops on one ball |
| Bass Sax | FLIPPERS (shield): pinball flippers bat the next shot back at its shooter | MULTIBALL (swarm): five pinballs bank off the edges at several balls | TILT (every ball): the page shakes like a tilted table: every enemy ball is hit |
| Soprillo Sax | YOUR OWN SIZE (trick): shrinks the ball it hits: its next shot is weaker | SMALL WORLD (big ring): a ring that catches the whole enemy side | 33 CENTIMETRES (trick): a tiny shot that slips through any cover |
| Sub-contrabass Sax | 13 METRES (beam): thirteen metres of tube: edge to edge | WORLD RECORD (giant): the lowest note there is: one giant blast | 164 YEARS (trap): it waited 164 years: lands now, goes off big next turn |
| Violin | PIZZICATO (fan): five plucked notes in a fan | TREMOLO (3 shots): three quick bow strokes | SCREECH (wave): a screech across the enemy side |
| Viola | DOUBLE STOP (2 shots): two strings at once: two bows side by side | MELODY AT LAST (many shots): at last the tune: four notes, one a beat | VIOLA JOKE (crash): the punchline: a giant viola drops on one ball |
| Cello | VIBRATO (trap): a shivering note sits on a ball until its next turn | PRELUDE (many shots): the prelude: eight notes in its rhythm | SWAN SONG (crash): the swan rises, glides and dives on one ball |
| Contrabass | SLAP BASS (big ring): a slap that rings out where it lands | DOUBLE TIME (2 shots): the walking line doubles: two steps on one and two | THE ELEPHANT (wave): an elephant stampedes across the enemy side |
| Octobass | FOOT PEDAL (freeze): a lever stamp: the ball it hits skips its next turn | SEVEN LEVERS (fan): seven punches in a fan | BELOW HEARING (giant): a note too low to hear: one huge slow shot |
| Harp | PLUCK (fan): seven strings plucked in a fan | ANGEL WINGS (shield): wings fold over the side | 47 STRINGS (wave): all 47 strings sweep across the enemy side |
| Ukulele | CHUNK (big ring): a splash ring where it lands | SPEED STRUM (2 shots): two waves, on the one and on two | UKE-NADO (wave): a waterspout winds across the enemy side |
| Acoustic | CAPO (2 shots): the capo clamps on: two rakes | FINGERPICK (fan): six single strings flick out like whips | BIG STRUM (wave): all six strings sweep the enemy side |
| Electric | DISTORTION (chain): the bolt forks and jumps to two balls at once | TAPPING (many shots): four quick bolts, one a beat | GUITAR SMASH (big ring): smashes the guitar: a big ring and flying splinters |
| Bass Guitar | FRET SLIDE (beam): slides along a fret line, cutting through cover | HEADSTOCK SWING (fan): a wide headstock swing over an area | SLINGSHOT (giant): pulls back two beats, then one huge pick |
| Drums | DRUM ROLL (3 shots): a roll: three rings, one a beat | CRASH CYMBAL (shield): a cymbal held up as a shield | DOUBLE KICK (crash): a marked spot, then two kicks crash down |
| Snare Drum | FLAM (2 shots): two sticks a hair apart | RIMSHOT (freeze): a big crack: the ball skips its next turn | BUZZ ROLL (big ring): a buzzing ring that ticks four times |
| Bass Drum | HEARTBEAT (2 shots): lub-dub: two thumps | DRUM ROLL (wave): rolls across the enemy side in a zig-zag | 1812 OVERTURE (crash): five cannon shots at marked spots, one a beat |
| Timpani | PEDAL SLIDE (big ring): the pitch slides up and the ring grows as it goes | CROSS-STICKING (2 shots): crossed sticks: two kettles at once | FULL SET (every ball): every kettle: a boom on every enemy ball |
| Marimba | TREMOLO (3 shots): a rolled note: three mallets | DEAD STROKE (freeze): pins the ball: it skips its next turn | FIVE OCTAVES (fan): 61 mallets spray over the enemy side |
| Piano | SUSTAIN (trap): the pedal holds: notes hang over a ball and fall next turn | GLISSANDO (fan): fifteen notes sweep in an arc | 88 KEYS (wave): all 88 keys fly across the enemy side |
| Organ | CATHEDRAL (shield): stone arches over the side | PULL ALL STOPS (3 shots): every pipe: three beams, one a beat | TOCCATA (crash): a marked spot, then a crash of chords |
| Accordion | POLKA (3 shots): bites on every beat | SQUEEZEBOX (shield): folds shut, buttons glowing | FULL BELLOWS (every ball): the bellows stretch across the page and clamp every enemy ball |
| Synth | LFO (2 shots): the cables pulse twice as fast: two jolts | SAWTOOTH (fan): saw-wave cables whip across an area | WHITE NOISE (wave): a wave of static with glitch blocks |
| Turntables | SCRATCH (2 shots): the record scratches out and back: two passes | REWIND (trick): undoes the damage its side took last turn | BASS DROP (crash): a giant record crashes down on a marked spot |
| Voice | DOO-WOP (3 shots): doo, wop, sh-boom: one a beat | WORD STEPS (trap): sings a ball up a stair of words; next turn it falls | MIC DROP (crash): the mic drops head first on a marked spot |
| Bass Recorder | PAUSE (freeze): you are paused in mid-hop, at your silliest, and a loose end of tape strolls up and tips you askew | STUCK ON REPEAT (3 shots): a water balloon, and again; you give up and lean in; it stops a finger before you, and you poke it | HOT CROSS BUNS (every ball): you are all buns on a baking tray and get a cross of icing each; then a bite is out of the fattest |
| Contra-alto Clarinet | IN A MEETING (freeze): a table, a tie on you, and the chart’s red line falls out of it and hits you; and you have to stay | PINK SLIP (giant): a pink sheet floats down on you and weighs a ton; a box for your things; and your successor sits there | DESK TOY (chain): you all hang in the clicking desk toy: the knock runs from ball to ball, and the last one flies out |
| Cimbasso | MIND THE GLASS (giant): two notes carry a pane past you, a peanut just misses it, they sigh with relief: that breaks it | WRONG DOOR (2 shots): behind the green door is a brick wall; behind the red one a bear in a shower cap, who whacks you | FULL HOUSE (wave): the page is a pop-up theatre, you all take a bow on its stage, and then the page is turned |
| Bass Flute | AFTER YOU (freeze): you both step left, both step right, bump; then each waves the other past, all through your lost turn | RUSH HOUR (swarm): rain in the city: umbrellas hurry over the page and bounce you from one to the next; you have none | ONE DROP (wave): rain makes the print run: the notes you shelter under melt and pour down on you, row by row |
| Bass Trombone | CONDOLENCES. (trap): the funeral comes a little early: a stone wreath, flowers, bows; you protest; then the slab falls | PIGEONS. (fan): five fat pigeons take you all for statues and sit down on your heads; you do not dare to move; an egg | SO SORRY. (wave): a marble giant bows, his forehead lands on all of you; he is appalled, and apologises: with a bow |
| Alto Clarinet | FLAT PACK (trap): you build a chair from the parcel and sit down, proud; one screw is left over; it all falls apart | MUSICAL CHAIRS (big ring): you sit down first, in triumph; but the music plays on; then it stops, and they all sit down on you | WRONG ROW (every ball): it squeezes past all of you along the cinema row, finds no seat, and comes all the way back |
| Sarrusophone | TINY ARMS (many shots): the huge skeleton pats you with arms as long as spoons; it swings so hard that one comes off | DINO NUGGET (2 shots): you are cut out as a dinosaur nugget and dipped; it opens its mouth, sees the shape, and cannot do it | NOT THIS TIME (crash): the meteor comes for the T. rex again; this time its tail bats it on to you, and you are the fossil |
| Glockenspiel | ONE MORE TAP (giant): it taps you into a splendid glass giraffe, steps back, admires you, and gives you one more tap | TOWN HALL (3 shots): you are the bell between two wooden clock men; one hits the other by mistake; then you get both | HAIRLINE (every ball): one tap on the page: a tiny crack; it runs after you all, one by one, and the page’s corner falls off |
| Bass Oboe | PARKING (many shots): an old ball on a mobility scooter crawls up and parks on you; not straight; back, forward, back | SATURN RETURNS (big ring): you are Saturn; your ring flies off, mows the others down, comes home too wide and slides off you | THE LAST GRAIN (every ball): you all plop through the neck of an hourglass, dig yourselves out, and then it is turned over |
| Vibraphone | COUNTING SHEEP (3 shots): you are the fence: a sheep brushes you, a fat one bumps you, and the third one is not a sheep | CONTAGIOUS (chain): it yawns, the notes yawn, you hold it in and yawn worse: it sucks in the next one, and he yawns too | SWEET DREAMS (every ball): a sheep that cannot sleep counts you over its fence; you trip; it nods off and rolls over on you |
