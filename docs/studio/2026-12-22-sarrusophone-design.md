# SARRUSOPHONE, the 57th fighter: design (2026-12-22)

Aedan asked for ten new fighters at once, each designed by its own thread's team of designers instead of with him:
"these are not brainstorms with me, so do not wait for me ... have each thread do its own brainstorming session with
subagents discussing, suggesting improvements, and refining ideas with each other". Five designers worked three rounds
on this one (first ideas apart, then a critique of each other's, then details); this is what they settled on. For
Boxing only (Aedan, Dec 22): nothing for the other modes until he asks.

## What it is

A metal double-reed horn, patented in Paris in 1856 to play outdoors where bassoons could not be heard. Hardly anyone
has built one since about 1930. So it is **EXTINCT**: a **T. rex skeleton with the glass ball in its ribs**, from the
first frame. Everybody knows how that story goes: dinosaur, rock, bones. Its fight runs it **backwards**: bones, rock,
dinosaur. It eats the meteor, and comes back to life.

Colour: fern green (92, 134, 0), dark (36, 60, 4), the widest gap left in the readable greens (CIEDE2000 15.5 from the
nearest taken colour). Its bones are cream, the neutral third tone; amber and ember orange are its accents.

## Approaches considered

1. **The Sorcerer's Apprentice** (Dukas wrote its one famous solo): brooms, buckets, a flood. Known, but the enemy
   fights the brooms, not the fighter, and nothing in it is the instrument's own story.
2. **A walking machine of folded tube**: reads as plumbing, which the Contrabassoon already is.
3. **EXTINCT** (chosen; four of the five designers came to it on their own). One concrete thing everyone knows, a body
   nobody else in the roster has, humour in the action (tiny arms), and an ending with a payoff.

How it is drawn: not a sprite sheet but a jointed skeleton. Every bone is a tapered rod between two joints in space,
turned with the body and drawn far to near in three flat tones with a one-pixel outline, so it can face, lunge, bite,
swing its tail and run in every direction. The living T. rex is the same joints with skin.

## The moves

**STOMP STOMP CHOMP** (standard, four beats, the stadium clap). Left foot, right foot, each a stride that lands on its
beat with a three-toed print (steps never hurt: damaging footsteps belong to other fighters); on the second the neck
folds back and the jaw opens; on three it lunges and bites, a frozen moment, tooth marks, and the head throws the enemy
to one side while the body spins the other way, so that the tail meets them on four and bats them into the ropes.

- The **tail is the score**: three bones at the start, two to eight. A bite that lands adds one; a solid hit taken
  knocks one off (it lies on the floor and is picked up by walking over it). Longer tail: longer reach, harder swat.
- A bite that misses near a rope bites the **rope**, stretches it, and is fired back tail first.
- A solid hit during the wind-up knocks the **skull off**: it snaps at whoever comes near while the body gropes for it.

**BABY TEETH** (level 2). It lays an egg; a small skeleton hatches with the shell for a hat, sprints, trips over its own
head, and hangs on the enemy's rim by its teeth like a flag. Then the parent bites the other side: a tug of war, left,
right, POP. A bigger baby each time.

**STUCK IN AMBER** (level 3). It drools a drop of amber and slings it; it sets hard round the enemy. The arms are too
short to push the block. So it turns round and whacks it with its tail: the block slides to the ropes like a curling
stone, cracks, and comes straight back. Four tail bones or more: a second whack bursts it. Fewer: the block scoops it
up and it rides along to the far rope.

**METEOR SNACK** (low). A whistle, a strip of shadow. It does not run: it plants its feet and catches the rock in its
jaws, is shoved back, and sweeps the enemy into the ropes; the dust clears on a T. rex with a burning meteor in its
teeth. CRUNCH, GULP: the glow slides down its neck into the ribs and beats there like a heart, and with every beat
green skin runs further over the bones. The eye opens. ROAR: SARRUSOSAURUS. It stays alive to the end, biting twice as
often, taking harder hits, still with tiny arms.

## Numbers

Every number is a constant in the brain file (`bf_sim::brain::sarrus` and its specials' files); the roster holds only
names. Balance aims for the roster's middle (55 to 65% wins over the other fighters).

## What the build changed

- An enemy that slips behind it gets the **tail** straight away, without waiting for the bite: circling fighters could
  stand at its back all fight.
- After one bar broken by a hit it **digs in**: the next solid hits hardly move it until it has bitten. Quick fighters
  kept it from ever biting.
- The strides steer after the enemy, and the tail goes after an enemy it would not reach.
- Hits on it count 1.4 times (a skeleton is brittle).
- No two fights walk alike: its strides swerve and shorten and its throws spread a little with the fight's own dice.
- **STUCK IN AMBER** takes hold of hoppers and walkers too, and goes before the second egg, so that every long fight
  shows all three.
- It comes alive **once** a fight; a second METEOR SNACK never comes.
- The **winner's scene**: it lays one more egg, and what hatches from that one is a living, green baby with the shell for
  a hat. It roars along. The loser's skeleton falls apart, bone by bone.
- The footprints have a lit lip and the meteor's lane glowing edges, so that both show on a black floor.
