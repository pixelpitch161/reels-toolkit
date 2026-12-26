# Violin rework: design

The fifth fighter of the fighter-by-fighter rework, after the Tuba, the Euphonium, the Flute and the French Horn,
done the Horn's way (Aedan, 2026-12-09 15:37Z: "Yes it should"): first the standard attack alone, with its way of
moving built in and its effects finished, then the specials built on it. He asked that it stay in the game's style
("doesn't stray too far from the style"), so every move is made only from the violin itself: bow, strings, rosin,
plucked and bowed notes, and sound as a visible wave. He picked the attack on the round 1 page (16:29Z: "BA1") and
the specials on the round 2 page (19:47Z: "BP1 BT1 BS1"). Every pick was built as a working try-out in the real
engine and watched as real fight clips with sound, so this design is short: it says which try-outs become the real
Violin and what changes on the way.

## What the Violin becomes

- **Standard attack: the ring is the violin (BA1).** The ring's ropes are its strings. It bows a stretch of the
  rope for a beat and a quarter; the bowed rope shivers on all three heights and bites anyone leaning on it for 14.
  At the end of the stroke the note peels off the rope as a wave that crosses the whole ring, 70 and a throw into
  the opposite rope for 30 more. The wave covers only the stretch that was bowed, and its lane shows on the floor
  while the stroke is drawn.
- **How it moves (part of BA1).** It lives on the ropes. Between strokes it sprints round the edge to the side
  opposite the enemy, so the wave always crosses toward them, then plants its bow and draws.
- **PIZZICATO: the slingshot (BP1).** It turns its back, runs into the rope behind it, and the rope catches it and
  fires it at the enemy at 12 units a second. A hit rams for 80 and throws the enemy into the ropes (30 more if
  they hit one). The run-up is a beat of warning, and the line is set the moment the rope lets go.
- **TREMOLO: tremolo storm (BT1).** For three seconds it saws a short stretch of rope sixteen times a beat; every
  stroke peels off a narrow ripple (1.5 units wide), about 24 in all, 8 each with a light push. It slides along the
  rope to keep level with the enemy, so the stream follows them.
- **SCREECH: all four strings (BS1).** The low-health move. It runs to the nearest corner and rides one whole lap of
  the ring on the bow in three beats, each rope a string (G, D, A, E), leaving each rope ringing and lit. When the
  lap closes, all four ropes sound at once: four walls of sound close on the middle, 50 each, pushing the enemy
  inward, and where they meet they clash for 60 more. A corner is the only escape from the clash.

The looks and the sound are the ones in the clips: the bow dragging on the rope, the violet lens of the bowed
stretch, rosin smoke and the wave as a curved wall of light with two echoes; the rope drawn tight and ringing out
after the slingshot, the comet ribbon, the V of sound and the hit flash; the blur of the tremolo on all three
ropes and the train of ripples; the glowing lap, the closing square of light and the pillar and sparks of the
clash. Every move plays its own notes as in the clips: bowed notes with a fifth, the slingshot's creak, twang
and fifth, a real tremolo, the four open strings in turn and then together.

## How it is built

- The reworked Violin is **form 2**. Fights made before keep their own rules and replay exactly as they did. New
  fights in the app get form 2 once this merges.
- The picked try-outs move out of the workbench into the Violin's own brain, look and sound files: BA1 from
  `brain/violin.rs` and `fighters/violin/lab.rs`, the three specials from `brain/violin2.rs` and `lab2.rs`, the
  sounds from `sound.rs` (the `lab` arms). The wave styles the picks use (normal, tremolo, closing) come along;
  the crushing style (BS3) does not. The ring's two rope opt-ins (`rope_events` for the sideways twang and
  `rope_press`) stay, `rope_press` only if a kept move uses it. The try-out switches (the `lab` codes), the ideas
  that were not picked and today's spinning bow are removed for form 2. The clip tool, the stage directions and
  the shared effects kit stay.
- **Names.** PIZZICATO, TREMOLO and SCREECH keep their names. The three descriptions in the app are rewritten to
  say what the moves now do.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) rewrite the Violin from
scratch against the design, (3) leave it behind the `lab` rule. Chosen: 1, as for the four fighters before. It is
the code Aedan watched, so the merged Violin looks and plays like the clips; 2 risks drifting from what was picked,
and 3 leaves a test switch in real fights.

## Re-balance (ground rule GH5)

Today's Violin wins 14 of 60 even fights against the six test rivals. BA1 alone won 33, and the picked set together
(BA1 with BP1, BT1 and BS1) wins 45 of 60: Trumpet, Piccolo and Clarinet 10 of 10, Bass Drum 9, Harp 6, French
Horn 0, average fight 43 s. After the build its damage numbers are tuned until it wins between 35% and 65% of its
fights against the whole roster (`ballfight pairs --only VIOLIN`), the rule the earlier builds followed. Two things
stay in view. BA1's waves land 85% of the time, which the round 1 page said the build would lower, so a little of
the balance comes from the wave lane rather than damage alone. And SCREECH fired in about one fight in four in this
measurement; it will show more once the damage comes down, and the build reports how often.

## Checks

- An old Violin fight replays to the same result as before.
- Form 2 tests: a stroke lasts a beat and a quarter, bites the rope 14 and its wave does 70 plus a throw, only in
  the bowed lane; the slingshot runs into the rope behind, flies at 12 and rams for 80 at most once; the tremolo
  lasts three seconds and its ripples do 8 each; SCREECH only comes at low health, laps all four ropes, its walls
  do 50 and the clash 60 only near the middle.
- `ballfight specials --only VIOLIN` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No other fighter changes. The Violin's colour design V30 is already in the app and is not touched here.

## My calls (say so if any is wrong)

- The numbers are the ones in the clips you watched; only damage and the wave's hit rate move in the re-balance.
- The tremolo's ripples come only from the Violin's side of the ring, so the counter (outrun it along the rope, or
  get behind it) stays as on the page.
- The build runs in its own thread, as the earlier ones did, so the next fighter can start at once.
