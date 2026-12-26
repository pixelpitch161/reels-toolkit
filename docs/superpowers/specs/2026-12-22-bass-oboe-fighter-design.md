# BASS OBOE: Saturn, the Bringer of Old Age

Design of the Bass Oboe, a new Boxing fighter (2026-12-22). Settled by four designers and a critic in three rounds, as
Aedan asked for this batch: no approval stops, built up to the merge, merged only on Aedan's word. Boxing mode only.

## Intent

The bass oboe is an oboe twice as long, an octave down, with one famous moment: the solo in Holst's *Saturn, the
Bringer of Old Age*. So the fighter ages its enemy. **The enemy's age is the health it has lost, a year for every
hundredth; it dies at a hundred.** Everything the fighter uses is a part of a clock or of a birthday, and the bass oboe
itself is the tool in every move: two clock hands, a ratchet lever, a blowpipe, an axe.

Goals: every move reads in one second at 360 px; it is funny (the beard, the candles, the 0) and frightening (it never
hurries); nothing looks like another fighter's move; it works in every arena; its music is made of the same clock.
Not goals: faces, hats or spectacles on the enemy; a quotation from Holst; the other game modes.

## Approaches weighed

- **Twelve separate concepts** (swan song, double reed blades, a barrel organ...): each strong alone, no story together.
- **Old age as a status effect** beside an ordinary weapon: cheap, but the age would be a number and nobody would care.
- **Chosen: one world, age as the running layer** that every move adds to and uses. The beard is the hook: it grows all
  fight, and each move does something to it.

## Units and code

Ring 6 x 6 units, ball radius 0.6, beat about 0.42 s, `q` a quarter beat. X is right on the screen, Z down the screen,
y up. Rules: `bf-sim/src/brain/boboe.rs` and `boboe/{closing,works,returns,grain}.rs`. Picture:
`bf-content/src/fighters/bass_oboe/` (`look.rs` hands every hook to the parts `age`, `closing`, `works`, `returns`,
`grain`). Events: `bo_*`, `bow_*`, `bor_*`, `bog_*`.

## Age (all fight)

- A beard from the lower rim, simulated as five strands and drawn as one outlined shape that splits into locks: stubble
  at 8, 0.35 units at 14, 0.75 at 36, 1.15 at 60, 1.6 at 85. It lags, drags, slaps, and is caught, wound in, burnt and
  sanded by the moves.
- The glass yellows, the rim greys, a net of fine cracks from 55. Never over the number.
- 20, 40, 60 and 80 each ring one bell, print AGE nn and shoot the beard out; inside a special it waits for the end.
- Every hit leaves a small heap of dust, the enemy's years. The low special picks them all up.
- The K.O. is not a burst: the last hit is year 100, and the enemy falls to ash from the top down, the beard laid on the
  heap (opt-in hook `Look::takes_ko`).

## Standard: CLOSING TIME (`closing_time`)

A clock face on the canvas round the fighter. The instrument comes apart: the long body with its bulb bell is the minute
hand, the silver question-mark crook the hour hand. On the beat they jump open round the enemy (ten past ten), to forty
degrees (TICK), stay where the enemy's own bouncing has ratcheted them (TOCK), and shut (DONG): the enemy is squeezed out
sideways like a pip into the ropes. The hands are solid; every touch is aimed to land on the grid. The rest between loops
shrinks as the enemy ages. A hard hit on the fighter knocks the clock back (KCOT). From age 60 every second clap catches
the beard: out, taut, BOINK, back for a second hit exactly a beat later. The fighter stands still and takes one quick
step on the beat, like a second hand. Damage before `TUNE`: touch 0.5, clap 3.4, BOINK 1.8.

## Level 2: THE WORKS (`the_works`, 24 q)

The canvas opens on the clock's movement: two brass gears with real depth under them. The DONG throws the enemy into the
cradle between them; the beard goes in first, a tooth at a time (4, 4, 4), CRUNCH (26), jammed, and one last heave of the
instrument used as a ratchet lever pops the enemy out below (38). A hard knock on the fighter before the first crunch
frees it, less half its beard.

## Level 3: HAPPY RETURNS (`happy_returns`, 28 q)

A dark two-tier cake heaves up under the enemy, a candle for every ten years and its age in wax numerals. The fighter
breathes in through the bell and blows them out. Dark, silent; the smoke plaits into one rope, a spark runs back along
it, every wick relights at once and one fire from the cake carries the enemy into the ropes (8, 50). Cream stays.

## Low, below 250 HP: THE LAST GRAIN (`last_grain`, 36 q)

The ticking stops. Old Saturn's two hands bring an hourglass and close it round the enemy; the dust of the whole fight
rises, turns to gold and pours on its head (5 x 4); the hands turn it over, over the ropes; the enemy corks the neck (20).
The fighter swings the whole instrument at it: TINK, **0**. The only silence. One finger taps the lid, one grain falls,
and everything comes down (130).

## Looks

Midnight blue `(20, 20, 128)`, pale gold and moon silver as its light. Midnight blue reads as black on a dark floor, so
the body is lit steel blue with a one-pixel pale edge and an ink line outside it, and the HUD colour is lighter. VS panel:
rows of small clocks whose hands close from ten past ten to twelve.

## Voice and music

The reed engine's own preset `HB1`: a cone twice an oboe's length, formants an octave lower, the closed bulb bell, a slow
late vibrato, every technique a double reed has. Long, stepwise, sighing melodies in B2 to F5. In the attack the two
hands are two notes: a fifth apart at ten past ten, a third, a semitone, one note as they shut. The clock's tick runs all
fight and stops for the low special.

## Balance and edge cases

Frail (1.75) with `TUNE` 0.45 to start; the win table decides (aim 55 to 65 %). Every hold ends if anything else takes
the enemy, a stage direction can start any special at any time, the fighter may be on either side, and no move carries a
ball outside the ropes.
