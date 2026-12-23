# UKULELE, form 2: THE JUMPING FLEA

Aedan, Dec 23, 2026: "Choose a batch of 10 fighters (boxing) that have not been reworked to rework. Do the same process that was used for the
recent batch of 10 new fighters." So there were no pick rounds: five designers (showrunner, brawler, pixel, ukist, animator) brought ten kits, voted
twice and refined the winner; this page is what they and the builder settled. Boxing only. Nothing merges before Aedan's okay.

## Why this one

Today's Ukulele surfs on small waves: the generic beach idea, and one of the weakest looks of the sixty. The new one is the word itself: ukulele means
"jumping flea", and everybody who ever learned it tuned it to "My dog has fleas" (G C E A). So the Ukulele IS the flea, and whoever it fights turns
into the DOG: ears, a tail, and a hind leg that scratches, and misses.

### Approaches weighed

1. **The jumping flea and the dog** (picked, five votes of five, twice): one joke that every viewer knows without sound, told in four different pictures.
2. **The relentlessly happy TV advert** (whistling, claps, price tags): needs reading, and is about sound. Freed.
3. **A flea circus only**: a string of circus props without an enemy who acts. Its cannon and strongman became the level 3 special.

## Three rules

1. **The fourth note is the hit.** G, C, E promise it, A delivers it. The standard attack teaches it; the specials play with it.
2. **Everything that hurts is signed in Ukulele pink** (255, 138, 178): the lump, the paw's pads, the impact star, the paw mark on the glass.
3. **The flea is on or beside the thing that hurts until a moment before it does.** The enemy never hurts the flea with a dog part.

## The body

The pink ball is the flea's body. Two hind legs, knees above the ball, are ukulele necks: dark thighs with cream frets, a tuning peg for a knee, koa
shins, cream shoes; a headstock looks out at the top. It never glides: it folds for a beat, leaps in an arc, lands with a squash and dust.

## MY DOG HAS FLEAS (standard; a bar a kick)

| beat | note | |
|---|---|---|
| 4 of the bar before | chunk | it folds |
| 1 | G | it leaps, its shadow follows the enemy and locks 0.2 s before it lands |
| 2 | C | it lands ON the enemy (within 0.9 units) and bites; a pink lump; the first time, floppy ears pop out of the enemy |
| 3 | E | the enemy's own hairy hind leg comes up and stands cocked beside its ball, trembling |
| 4 | A | the flea is off a moment before; its pink outline stays; the paw goes through it into the enemy's own ball, and the enemy flies into the ropes |

- **Three bodies, counted by the lumps:** ONE LEG; TWO LEGS (a short kick inward, half a beat later the big one out); ON ITS BACK (it likes the belly rub, then pedals itself across the ring in five
  strokes and into the ropes). Then the lumps pop, and it starts again.
- **The strum bar** after the first kick and after every third: the flea sits at the ropes and strums, and every down stroke thumps the enemy's hind leg on the floor, wherever it is. The ukulele plays the
  enemy. When it stops its hand in the air, the leg stops in the air.
- **Dog parts stay:** ears from the first kick, a wagging tail from the second, a pink paw mark on the glass for every kick. Breeds by family: hound (brass), spaniel (woodwind), pointed ears
  (strings), bulldog (the rest). From the fifth kick the enemy tries not to scratch: the leg comes out, goes back in, trembles, gives in.
- **Way out:** move out of the shadow (a miss: it lands beside, one free hop, then a kick at half force, or it shrugs and tunes a peg); one hit of 60 or more while it rides throws it off and pops a lump. While it
  rides, hits on it count half. The enemy keeps its feet and its weapon until the paw lands.
- **The kick** goes along the normal of a rope at least a unit away: always across the picture, so the leg is seen from the side.
- **Words** MY, DOG, HAS, FLEAS over the first kick only.

## FETCH! (level 2)

A birch stick with a leaf, held behind its back where WE can see it. Fake one, a huge wind-up: nothing flies, the enemy sprints away with its nose into the ropes. The stick rises, the enemy's ears shoot up
again: it has learned nothing. Fake two, a twitch: it runs into a corner post, DONG, and the post stays crooked. Then it refuses, turns its back, proud. The stick flies end over end: BONK. No A before that: the
downbeats of the fakes are silent. Second visit: it refuses at once, and is hit at once. Third: paws on its head, nothing, one ear peeks, BONK. Its weapon goes on all the time; only its feet are ours.

## FLEA CIRCUS (level 3)

A red and gold cannon a third of the ring wide rolls in and follows the enemy. BOOM: one speck. It lands: "-1", in the biggest number there is. Nothing. The enemy rises off its own shadow, and nobody knows why,
until a magnifying glass slides in under it: a flea strongman with a moustache. One arm. Over the shoulder INTO the cannon, which bulges; two ears stick out. BOOM, for real, right across the ring. Second visit: the
enemy sees the cannon, panics and hides: in the cannon. The flea looks in, looks at us, and lights the fuse. Third: the strongman does it on one finger, reading the paper.

## BLESS YOU (low, once)

A giant dog in a vet's cone has been asleep behind the top corner since second one; an ear twitches at every kick, an eye opens when the stick goes up. The flea leaps out of the ring into the dark. *Tick.* The
head comes over the ropes, chin on the canvas. G: the flea lands on its nose, the eyes go cross. C: AH, the enemy slides towards the nose. E: AAH. Then the A is missing: the dog has forgotten. The enemy cannot stand it
and plays the note itself, one tiny toot. The eyes snap to it: CHOO, the length of the ring into the bottom ropes. The dog looks left, right, at us: who was that? The crowd: BLESS YOU. It sleeps on with its chin
on the ring. Out of the wedge (the side corners) it is less than half.

## Ends, card

- It wins: G, C, E, and waits; the sleeping dog's leg thumps the A. It loses: a tiny flea climbs out, leaps, and lands on the winner: two floppy ears pop out of it.
- VS panel: BEWARE OF THE DOG, DOG crossed out, FLEA painted over it.

## Build

- Engine: `bf_sim::brain::ukulele` (form 2, `on` = rework + form 2), one file a move; events `uk_`, `ukf_`, `ukc_`, `ukb_`. It takes the place of the `surf` weapon and the three roster specials; form 1 stays as it is. All
  numbers are constants there, `TUNE` scales every damage, `FRAIL` every hit on it. Dice (`f.rng`) in its spots and its hits' strength, so Auto-balance can even any pair.
- Picture: `bf-content/src/fighters/ukulele/flea/`, drawn only from those events. Ears, legs and tail are drawn from the enemy's own colour, so every opponent becomes its own dog.
- Sound: open strings G4 C4 E4 A4 every round, the bass and the strum bar go through C, Am, F, G7. Never higher notes for more.
- Every arena, every opponent; the enemy is held under a third of the fight.
