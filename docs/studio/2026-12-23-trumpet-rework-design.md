# The Trumpet, reworked: THE ROYAL TREATMENT (Dec 23, 2026)

One of the second ten Boxing reworks Aedan asked for on 2026-12-23 ("Do the same process that was used for the recent
batch of reworks"): no pick rounds, a brainstorm with subagents, built until it is ready to merge, merged only on his
okay. Boxing only. Form 1 (the valve combo) stays as it is for every old fight.

## Where the idea comes from

Five designers wrote kits without seeing each other's; all five came to royalty by themselves (the trumpet is the
instrument that announces kings), and in the second round all five voted for the same one:

> **A herald honours its enemy, and every honour flattens it.** The enemy keeps every honour it gets: the grander it
> looks, the nearer it is to the K.O.

Left out: a tiny king who lives on the ring (28 pixels between two fighters' effects), a palace guard whose face never
moves (no ball has a face), a drawbridge (grand, but not an honour).

What it keeps from the starter Trumpet: the yellow, and the three valves that punch ta, ta, TAAA.

Rules it lives by: nobody speaks (Aedan, 2026-12-23), no written words, no whole-screen flashes, every note a trumpet
can play, everything works in every arena.

## The herald

- A yellow ball. A white ostrich feather with a crimson clasp, which swings against its movement and sweeps the floor
  when it bows. A long straight herald's trumpet with a white and crimson banner, held in a white glove.
- Its three valves are gold rods that end in white-gloved fists with crimson cuffs; the third is the big one. They
  punch, they pull carpets, they lift swords. A punch stops on the enemy's glass and springs back.
- The habit: **it bows before it has looked whether it hit.**
- The carpet is always a heavy ROLL: crimson, gold edges, white spiral ends. Never waving cloth (the Baritone Horn's).

## RED CARPET (its standard attack, six beats)

| beat | what happens |
|---|---|
| 0 | THUMP. A rolled-up carpet drops in front of it. It bows; a red tongue on the floor points where the roll will go. |
| 1 | One glove kicks it off. |
| 2 | The roll hits (it steers a little on the way) and unrolls under the enemy, whose feet stick in it. |
| 3, 3.5 | The herald has walked up on its carpet: ta, ta. |
| 4 | TAAA: the big glove. The enemy flies down the hall into the ropes. |
| 5 | It bows. |

What else can happen, by where the enemy is and never by the clock alone:

- **Rug pull.** The enemy stands on an old carpet when a phrase begins: the gloves take its end (0), YANK (1), it rides
  into ta (2), ta (2.5), TAAA (3).
- **Ta ta TAAA.** The enemy is too close for a carpet: gloves only (1, 1.5, 2).
- **Rolled up.** The TAAA would only press it into the ropes: the carpet rolls up with it inside, is beaten like a
  dusty rug (4, 4.5) and kicked open (5).
- **Fermata.** The enemy is out of reach at the TAAA: the big glove stays up, the herald tiptoes after it, and the note
  comes up to two beats late. At most twice a fight.
- **Hand towel.** Once a fight the roll is far too small. It looks at it, and kicks it anyway; it is five metres long.
- **Missed.** The ropes throw the roll back under the herald, which runs on it for a beat like a log-roller and bows as
  if that had been the plan. The roll can still hit on its way back.

The honours, on the enemy for the rest of the fight: a crimson plume after the first TAAA, a medal after each of the
next ones, then the specials' helmet, sash and crown. They are heavy: each makes it 4% slower.

## KNIGHTY KNIGHT (level 2, eight beats)

A tasselled cushion slides under the enemy, which sinks in (it is slow, and still fights). A sword far too long. *Ting*,
the left side. *Ting*, the right side. Then the sword goes up for the third, and it is too heavy: the herald reels after
the enemy underneath it, the shadow of the blade swinging over the floor. A beat of nothing. BONK, with the flat of the
blade. The enemy is a pancake; what pops up again wears a knight's helmet. The second time there is one polite ting more
before the BONK.

## GUARD OF HONOR (level 3, ten beats)

The herald takes its place at the far corner and kicks a carpet down the whole length of the ring; the roll bowls the
enemy to the near end. Six guards in bearskin hats stamp in, three on either side, and raise their trumpets to an arch.
A beat of silence. Then the herald pulls the carpet in with the enemy on it: the first pair bats it on, the second pair
bats it on, the third pair stands to attention and lets it by. At the top waits the big glove. TAAA: back down the
avenue, into the ropes. All six hats jump. The last guard strikes a beat late, at nothing.

## IF THE CROWN FITS (low, once, fourteen beats)

A carpet as wide as the ring comes over the ropes, with the herald running on top of it, and the enemy runs in front of
it until there is no more ring. Crushed, flung back to the middle. The whole floor is red now, and stays red to the end
(so from here on every carpet is already lying: rug pulls only). A shadow with points looks for the enemy and stops.
CLANG: a crown four times too big. Its great moment: light, confetti, one long chord. It does not fit. Giant white
gloves come down from above and hammer it smaller: mi, re, a rest, DO. It fits. The enemy wears it to the end.

If the enemy gets out from under the crown, the crown rolls after it on its edge like a cogwheel.

## The ends, and the VS card

- **It wins**: the loser flies and lands, and a carpet unrolls over it: a bump under the carpet, with stars round it. The
  herald blows its fanfare beside it and bows. A tiny bald king in a purple robe toddles along the carpet, takes back his
  crown (or brings his own) and puts it on; it swallows him. A crown on two little feet walks off the edge of the ring,
  falls, sits there for a moment, and walks round the ring instead. The carpet was never for you.
- **It loses**: its last carpet rolls to the winner's feet. Its trumpet, left lying there, cracks two notes, mi, re ...
  and the winner's own instrument plays the last one while two gloves put the crown on the winner. It fits. (A winner
  that makes a picture of the loser's end itself only gets the crown.)
- **VS card**: crowns on its panel, the feather on the ball, and its carpet rolls over the dividing line and bumps into
  the enemy's side.

## The tune

One tune for the whole fight, a bite at a time: the prelude of Charpentier's *Te Deum* (1690s, public domain), the one
fanfare everybody knows. It moves on only when a TAAA lands. Its last three notes, mi, re, DO, are kept for the crown.
Written from memory, checked against nothing.

## How it is built

- Engine: `bf-sim/src/brain/trumpet.rs`, `trumpet/knight.rs`, `trumpet/guard.rs`, `trumpet/crown.rs`; events `tp_`,
  `tpa_`, `tpb_`, `tpc_`.
- Picture and sound: `bf-content/src/fighters/trumpet/herald*`, `herald_sound*`, times of the ends in `when.rs`.
- Targets, measured over every opponent before anything was drawn: the roll and the TAAA each land in 7 of 10 phrases;
  bars in which nothing happens under 35%; the enemy without control of itself under 30% of the fight.
- Balance as built: `TUNE` 2.0, `FRAIL` 1.35 (the numbers are in HANDOFF.md).
