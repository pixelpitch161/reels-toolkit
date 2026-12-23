# ACOUSTIC, second form: WHERE'S MY PICK? (design)

2026-12-23. Boxing only. The Acoustic Guitar keeps its name, colour (tan 214,160,100), model, voice and place in the roster; its
second form replaces the attacks, the way it fights and every picture and sound of them. A fight whose `forms` gives it form 1, and
every fight without `rework`, keep the six-string rake.

**One sentence a viewer says:** "He's smashing every guitar he owns over your head to find his pick, and it's ON HIS HEAD."

Aedan asked for no pick rounds: five designers (a guitarist, a fight designer, a comedy writer, a pixel artist, a bandleader) wrote 15
kits, criticised each other's and voted; a judge who had written nothing scored them. All six voted for this man. A third round went
over the winner. Their papers: `/mnt/project-files/ballfight-studio/acoustic-rework/brainstorm/`.

**Nobody speaks.** Aedan, Dec 23, after the first version: "I don't want the fighters to "speak" during their attacks or moves." The first
version had speech bubbles (NOPE., ONE MORE., OH., the enemy's unfinished IT'S ON YOUR-). They are gone; this paper describes what took
their place: looking about, shaking a head, pointing, and a gleam on the pick. What is still written is no speech: price tags, the tuner's
SHARP, FLAT and OK, sound words, the LOST posters.

## Approaches weighed

1. **WHERE'S MY PICK?** (chosen). One want, one running joke, and the enemy is what he breaks the guitars on. Trade-off: many props.
2. **The campfire guy** (plays at you until you flee: marshmallows, a singalong). Warm, but nothing in it hits, and the crowd of
   "that guy at the party" jokes is told already.
3. **The luthier** (he builds a guitar out of you: glue, clamps, a saw). Handsome, slow, and near the Contrabassoon's plumber.
4. **The slide / cowboy / fingerstyle percussionist** kits: each one good move and no reason for the other three.

For the build: a brain of its own behind `acoustic::on` (as the Alto Sax's second form) with the Vibraphone's way of carrying a ball
(`carried`, put in its place after every step), its own painter in `fighters/acoustic/pick/`, its own sheet of sprites. The other two
ways fell: bending the rake's state machine (nothing of it is left), and a new roster entry (it is the same fighter).

## The man

The tan ball with the guitar in it; on top a flat RED PICK (the only red thing he owns), a hand's breadth off the middle and crooked, so
that he is a man with something on his head and not a ring with a ruby. White socks in leather sandals. During the count-in he strums
once, the pick flies up, turns over twice, and sticks on his own head. FIGHT! He looks left, he
looks right, left again, and the pick gleams above him.

Reminders of the joke, one per third of the fight and no more: once around bar 7 the pick is knocked off and lands on his head again
(the same arc); with the third guitar he sees himself in the gold, straightens the pick like a hat, and the enemy, who has watched him,
points at it: a broken string of the guitar it wears gets up, bends over and pokes three times, and he slings it away just then. Then nothing
until he finds it.

## 1. SMASH HIT, the standard attack: a loop of 8 beats

| beat | |
|---|---|
| 0 | The next guitar comes out from behind his back, its price tag swinging. |
| 1 to 2.75 | Up over his head; a guitar-shaped shadow with a light rim on the floor follows the enemy, on a leash of 0.65 units once it is announced, and locks a quarter beat before the hit. |
| 3 | **SMASH**: the enemy's ball goes through the lower bout and WEARS the guitar. Further than 2.9 units: a LOB, end over end. |
| 3.5 | One small thing falls out. Not the pick: he shakes his head, and the pick up there gleams. (The fourth time the enemy shakes its own.) |
| 4 to 6 | Worn: the enemy runs and fights on, a little slower, the neck trailing behind it. Two strums on the guitar it wears (at 5 and 5.5). |
| 6 | He takes it by the neck. |
| 6.5 to 7.25 | He swings it round and lets go. |
| 8 | Into the ropes, always on a beat: slam, and the guitar bursts there. |

Miss: BOING, the guitar stays whole and quivers; he looks it over for scratches; the next swing three beats later. After two misses
running he aims better.

The guitars, each a dearer one: `$20` (scuffed tan: a dust bunny falls out), `$99` (black: keys), `$9,000` (gold: the mirror; nothing at all
falls out), `NOT MINE` (the enemy's own dark colour: a sock), `MUSEUM` (old and dark, a brass plate; he hesitates once), `$5` (a plastic toy: TINK, it sits on
the enemy like a hat); then round again from `$99` with other things inside.

After the low special he has his pick and does not search any more: no tags, nothing falls out, four real strums instead of two.

## 2. JUST TUNING (level 2; form 1's CAPO)

A chrome tuning peg goes into the enemy's side like a wind-up key. Crank: `SHARP`, a needle. Crank back: `FLAT`, a pancake. Always in this
order: sharp, then flat, then up to pitch is how a string is tuned. A hair up: `OK`. He nods and walks away; the enemy tiptoes off behind
his back. He stops dead, looks over his shoulder, the peg gleams, the enemy starts. He comes back, cranks, and it snaps: PLING, off into the ropes.

## 3. PRESS F (level 3; form 1's FINGERPICK)

The canvas turns into the neck of a guitar: rosewood, frets, six strings, the nut. A giant left hand comes in over the ropes and takes the
true F grip: middle, ring and little finger down one by one, walls to the enemy; then the index finger falls flat across all six strings with
the enemy under it. He strums: BZZT, everybody's first F. It trembles, a drop of sweat; it rolls and presses harder; he strums again, the F is clean, and the
enemy shoots out like wet soap. No ropes: it stops short of them. Two places for the hand (over the right or the left back ropes), a quarter
turn apart, never mirrored.

## 4. LOST PICK (below 250 HP, once; form 1's BIG STRUM)

His biggest guitar slides in under the enemy, hole up; it falls in, PLOP. He picks the guitar up by the neck and shakes it like a salt cellar: a coin; the
other sock; one BLUE pick: he shakes his head. Neck down, up again, a slap, and everything comes out: hundreds of picks and the enemy in the middle. All
colours but red. He sags, and the red one slides off his head and stands in the heap. Nothing moves, no sound. He sees it. One real strum: the picks rise and
hang still in two rings, all points at the enemy; they go in, low string to high.

From the PLOP to the last wave he takes a tenth of every hit, and only the picks may finish the fight.

## The VS card

His panel is the wooden one he always had, with posters all over it: `LOST`, a picture of the pick, `REWARD: ONE SOCK`, slips to tear off.

## The end

He wins with the pick found: one perfect chord, a bow, and the pick slips, the same arc as at the start, into his own guitar. PLINK. He
looks at us. He turns the guitar upside down. He wins without having found it: he looks left, right, bends down to the floor, and it slides off his head before his eyes. He loses: the pick flies up, the same arc, and sticks on the
WINNER's head, which celebrates without noticing; the broken neck of his guitar gets up out of the wreck,
points at it three times, twice, once, and drops.

## Rules that must hold

- The enemy is really held under 30% of a fight; a counter lets repeats of the specials wait above 24% and leaves the sling out above 27%.
- Every spot, strength and throw has dice (`f.rng`), or Auto-balance cannot even out a pair.
- Nothing hits without a landed hit: a shield, a shadow, a flight turns the smash into a BOING.
- Works on hoppers, walkers, rollers, huge and tiny enemies, in all 17 arenas, on dark and on pale floors.
- Red is the pick's alone. Never on screen: KABONG (a cartoon's), a big FAIL, SALE, a guitar broken on the floor.
- True to the instrument: strings end at a bridge, four wound and two plain, three pegs a side, never mirrored, the F grip as in the books.
