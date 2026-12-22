# BASS TROMBONE: the Stone Guest (design)

Asked for by the owner on 2026-12-22, as one of ten new fighters: "These are not brainstorms with me, so do not wait
for me - go all the way up until merging (don't merge until I give the okay). Instead, have each thread do it's own
brainstorming session with subagents discussing, suggesting improvements, and refining ideas with each other. Each
fighter's mechanics and visuals should be up-to par (preferably better, to take advantage of Opus 5.6 capabilities) with
recent new fighters and reworks."

So there was no pick round. Five designers (an artist, a fight designer, a historian, a player from the band room, a
video director) each brought ideas, then all five read each other's, voted and improved the winner. All five put the
same idea first. What is written here is that idea with their corrections; the calls marked *(call)* are the builder's.

## Who it is

**THE STONE GUEST: the politest fighter in the ring, arranging your funeral while you are still fighting.**

In Mozart's Don Giovanni the trombones play only when the statue of the dead Commendatore speaks. The statue nods, comes
to supper and takes its host down with it. Trombones were the instruments of tombs and the underworld from Monteverdi's
Orfeo on; Beethoven's were played at his own funeral. The bass trombone is the one at the bottom of that chord.

- **One material: moonlit marble.** Lit top (232,255,246), middle (140,184,182), dark side (62,88,102), ink edge
  (18,22,36). Rounded blank gravestones. No crosses, dates, angels or skulls.
- **One accent: the enemy's own colour, and it always means "this is yours"**: the outline of the grave, the portrait
  carved on the slab, the light in the statue's eyes.
- **Ball colour moonstone (216,252,240), dark (72,104,98)**, free in the colour list.
- It says little, politely, with a full stop. The only shout of the whole fight is its last move.

### Not wanted

Religious signs, gore, real cemeteries; a second colour of its own; a whole-picture flash or strobe; a move whose joke is
used up the first time; anything that hides who hits whom; the ring so full of stone that you cannot see the fight.

## The fight

Times are beats (0.42 s at the usual tempo). Damage is as shown on the screen out of 1000, before balancing. "Ring units"
are those of the engine (the ring is 6 x 6, a ball 1.2 wide, the shared speed about 2.6 a second).

### Standard: TOMBSTONES (weapon kind `tombstone`), a bar, hit on beat 4

| Beat | What happens |
|---|---|
| 1 | A grave outline in the enemy's colour slides over the floor after the enemy at 4 units a second, from where the last one lay. The ball glides to a spot 2.2 to 3.3 from the enemy, beside it or further up the screen, never nearer the camera (a standing slab would hide the enemy). |
| 2.5 | **CLACK.** The plot locks and sinks a little. Stones shoot up from the ball to it, small to big. The ball stops dead and turns to marble. |
| 3 | The ball **taps** the smallest stone, the smallest tap that will do it. Each falls on the next, a bigger one each time. |
| 4 | **TOCK.** The big slab comes down on the plot, its top edge swatting the enemy out ahead of it. Face up on the fallen slab: the enemy's own instrument, carved, a bold silhouette in its colour. |

- **1.5 beats from lock to hit is the number that matters.** The designer's simulation: 87 % of slabs land on moving
  dummies; locked 2 beats before it is about 60 %; 1 beat before, nobody ever gets away. The enemy's brain reads the
  danger at the tap (a published tell, so it is never a lie), and steps out if it can.
- **A row that has been tapped cannot be stopped.** Throw the fighter across the ring and the stone still falls on you.
  Before the tap a hard hit (staggered, held or grabbed) cancels it and the stones sink.
- **It grows with the hits it lands:** 0 to 3 hits, slab 1.6 wide and 1.6 tall, 3 stones, 28; 4 to 8, 1.8 x 1.9, 4
  stones, 36; 9 and more, 2.1 x 2.3, 4 thicker stones, 46. After two misses in a row the next plot is half a unit
  wider: FAMILY PLOT.
- **Marble:** from the lock to the hit it takes a third of any knock and cannot step out of anything.
- **Up close** (enemy within 1.7 while the plot is still loose): one slab shoots up between them (8); a beat later the
  ball shoulders it over (20).
- **At the ropes** the slab throws the enemy into them (a rope slam when one is due). A hopping enemy is swatted out of
  the air; one that is diving, in pieces or out of the world is missed.
- **A miss** drops flush into the plot, blank side up, and the floor closes over it.
- **The skyline:** every hit that lands raises a gravestone outside the two far ropes, from the LEFT and RIGHT corners
  up toward the TOP one, up to 7 a side. Behind the TOP corner stands an **empty plinth** from the first second.

### Level 2: CONDOLENCES. (kind `wreath`), 6 beats, about 90

A ring-shaped shadow follows the enemy. A stone funeral wreath (chunky leaves, a ribbon) sails in flat like a quoit,
shadow locked at 2.5, **CLONK** round the enemy at 3 (15), and wobbles like a coin on a table, faster and faster and
lower and lower (six bumps of 5), stops dead, silence, **CLAP** (45). The enemy drags it for a bar at 60 % of its speed,
then it bursts. Within 1.9 of a corner post it lands round the POST and hangs there: a miss that leaves a trophy.
Its word is on the banner, not on the stone (too small to read there); from the third time on there are two wreaths.

### Level 3: MIND THE STEP. (kind `monument`), 8 beats, about 125

An eight-sided plot chases and locks at 1.5; stone drums (5, later 6) shoot up under the enemy and carry it up, 2 units at most:
a monument, with the enemy as the statue on top. Then the ball shoots through the bottom drum across the screen, back
and forth, once a beat on 3, 4, 5 and 6, and each time the tower drops a floor (8 each). On 7 it leans back into the
ropes; on 8 it goes through everything that is left and the enemy (75). The drums are real bodies: they slide, come
back off the ropes, bump both fighters (10 a touch to the enemy, at most twice), then crumble. When one comes back at the fighter itself: PARDON.

### Low health: LAST LAUGH! (kind `last_laugh`), 8 beats and the next downbeat, about 165

Once a fight, under 250.

| Beat | What happens |
|---|---|
| 1-2 | The music stops. Footsteps: TA. TA. TA. TA. The headstones still missing shoot up. A hooded giant of marble, from the waist up (hood like a trombone's bell, two round valves for eyes), grinds up behind the TOP corner, its head clear of the counter and the banners. |
| 3-4 | First trigger: a click, a tap. Seven stones fall up the left side, each lighting as it sounds: F E E♭ D D♭ C, and **the seventh stays dark and silent.** (With one trigger a bass trombone has no low B.) |
| 5 | The row hits the giant. It rocks forward (the ring shudders, a small hit), it rocks back. It holds. Silence. The enemy laughs: HA HA. |
| 5.5-6.5 | The ball glides across to the other side on one long glissando. |
| 7-8 | Second trigger. The right-hand row, twice as fast, and this time the B sounds. |
| 8.5 | The giant looks at the enemy, its eyes light in the enemy's colour, and it **nods**. That fixes the spot. It leans over the ropes and **its arm runs out like a trombone's slide**, section out of section. |
| 9 | **SLAM**, toward us, the open palm over the enemy, the ball between its fingers. A pedal B♭. LAST LAUGH! |

165 under the hand, 90 for the edge. The slide-arm *(call)* is what makes it reach every corner of the ring: a giant
that simply fell over would end at the ring's middle, or be too tall for the picture. The hand's shadow follows the enemy
until the nod. While it runs the fighter is marble: a quarter of any damage, and it cannot be moved. The low B is never
heard before the second row. The banner LAST LAUGH! waits for the slam. After it the giant bows and sinks; the skyline
stays down.

### Character

- Title card: a gravestone rises behind the ball; its VS panel is a moonlit row of stones.
- Idle: it straightens a stone. K.O.: it turns to marble and tips over like its own gravestones.
- Every win: a stone rises where the loser broke, HERE LIES, its name under it. If the last move never came, the giant
  still rises behind the TOP corner and nods. All stone is gone before the balls glide home (the video loops).
- Against TROMBONE the first plot is a FAMILY PLOT.

## Sound

Its own preset `Bn1` in the brass engine: the biggest bore and bell of the trombone family, a slower and darker attack
than TROMBONE's, brighter and rougher when it is pushed. Every technique of the horn through Play: tongued, legato
(slide), glissando, falls, growl and flutter, pedal notes, mutes, and the two valves. Every stone has a note: the row is
a line of hard-tongued low notes, each a semitone below the last and longer, the tap is *pp*, the slab is the loud one.
A phone plays nothing under about 60 Hz, so the weight sits in the overtones; the last note is pedal B♭ (B♭1, 58 Hz).

## Constraints

- A rework fighter from its first day: engine brain `bf_sim::brain::btrombone`, picture in
  `bf-content/src/fighters/bass_trombone/`, no classic form. The bold look, side banners and hit marks of the others.
- Works in every arena now and later: stones stand on any floor, outside the ropes they stand on the arena's own ground
  or, where there is none, on the ring's edge *(call: on a strip of the apron's height, so it needs no ground at all)*.
- The original arena's frames without this fighter do not change by a byte.
- Model from real web photos, made on the owner's PC; no copy of the project there.
- Balance: 55 to 70 % of its fights at `--dmg 0.45`, few without a K.O.
- Clutter: at most 4 standing stones, 2 slabs, 3 loose drums, 2 wreaths.
- Specials start on a bar line, one at a time, after a tapped row has fallen (as the Voice's do), and guard against
  every state another fighter can put a ball in (held, grabbed, pinned, in the air, diving, in pieces, rewinding, tiny,
  huge, shielded) and against a ring that changes size.
- A K.O. in the middle of a move: the engine stops there, so the picture finishes the fall, then sinks the stones.

## Approaches considered

1. **Stones as painted sprites.** Quick, but a falling stone turns in space, and a turned sprite looks like paper.
2. **Real solids in the picture (chosen).** A small stone kit: convex blocks with bevels, turned in space, lit by the
   ring's spotlight, with veins, an ink edge and a real shadow, sorted between the balls and ropes like every body. The
   engine keeps only what matters to the fight: where the plot is, when it locks and falls, who it hits. All five moves'
   objects (slab, wreath, drums, giant, headstones) come from the same kit, so they are one material.
3. **Real rigid-body physics in the engine for everything.** The row must land on the beat, so its fall is scripted to
   the beat with a falling body's speed-up; only the drums, which are free, are simulated as bodies.

## What is left to the builder

Exact sizes and speeds after looking at real frames; how the stones light; the words' places; the composer's sheet; the
fighter's guard; and cutting the second wreath first if the ring gets full.

## The builder check (2026-12-22)

A fresh reviewer read this against the code. Its findings are in the text above; the biggest: a giant that topples
cannot reach (now a slide-arm), the tower ran out of drums (now four single shots), the skyline must be painted under the
far ropes, a tell may only be published once it is true, the engine has no knock resistance (scaled in
`pacing::on_knock`), and nothing but the picture can finish a move after a K.O. Calls made for the owner, easy to change
later: HERE LIES with the loser's name stays (it is a joke about a ball), the last move never misses completely, and the
model is the usual modern bass trombone (two independent valves, open wrap, 9.5 inch bell).

## What the critics changed after it was built (2026-12-22)

Three critics (an artist, a fight designer, a director) watched the built fighter twice and argued it out between them. Where
this differs from the text above, this is how it is.

- **The row is three beats, not four**, so the fight has more of it: lock 1.125, tap 1.5, the big stone on 3. A row has 5, 6 or 7
  stones, falls visibly one by one (62 % of the way from tap to hit is the walk, the rest the big stone's own fall), stands in a
  curve instead of a line, never twice running with the same bend, and waits until FIGHT! has left the ring.
- **CONDOLENCES.** gets quicker the second time (four bumps, the clap a beat earlier), and from the third a second wreath drops
  on top of the first. SO SORRY., STILL SORRY., SO, SO SORRY.
- **MIND THE STEP.** has three single shots (2, 3, 4) and a held breath before the last on 6; the enemy hangs over nothing until 7.
  The drums are wider than a ball.
- **LAST LAUGH!** lasts two bars and a half. The enemy looks up at the hand and slows, freezes at the nod on 7.25, and the hand lands on the bar line
  at 8 and lies on it for a beat and a quarter: the enemy is flat under it. The hand itself was made again, bigger, with a real palm. It
  never misses altogether unless something else carries the enemy off.
- **Words are cut into marble plaques**, and the carvings on the stones are dark grooves of the enemy's own model with a
  fighter's-choice view, because light lines on light stone could not be read.
- **The VS card** got the hooded guest in its corner; it opens its eyes once a round.
- Left alone on purpose: the giant's head and slit eyes, the quiet before they open, the statue's hang, MINE., the small stones
  that knock an enemy along.
