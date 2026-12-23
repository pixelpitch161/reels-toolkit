# CONTRABASSOON, second form: THE PLUMBER

2026-12-23. One of ten Boxing reworks Aedan asked for on 2026-12-23 ("do the same process that was used for the recent
batch of 10 new fighters"): no pick rounds, the thread's own brainstorm, built all the way up to the merge, merged only
on Aedan's okay. Form 1 (U-BEND and its three abilities) stays exactly as it was; this is form 2.

## The idea

Five and a half metres of tube, silver bends and a water key: it is plumbing. So it is a plumber, and the worst one in
the world. **Every job it does makes it worse.** It brings a pipe wrench as big as itself, treats the enemy as a screw,
is very proud of it, and then it blows up. Every job leaves a leak in the ring, and the leaks are its band.

**It never says a word** (Aedan, Dec 23, after the first version: "I don't want the fighters to 'speak' during their
attacks or moves"). The first version wrote FIXED., OTHER WAY and QUACK under the balls, TOLD YOU on the sign and words
on its bill; now it is all told by what it does.

- *A visible tool.* A steel pipe wrench, 80 pixels long, whose jaw really slides open to the enemy's width before it
  bites. It touches the enemy in all four moves.
- *A running joke.* A glint, *ting*, as on anything that is as good as new, and the plumber swells with pride: right
  *before* the bang. In defeat, when it is gone, all the leaks stop by themselves, its wrench gleams, and it is true for
  the first time.
- *A yellow rubber duck*, 22 pixels, in every move, wherever the water is, never hurt, never in a hurry.
- *A chain with a sign, DO NOT PULL*, hangs into the video from the first second. The low move pulls it.
- *Four ways out*: the standard attack throws you UP, level 2 ROUND, level 3 ACROSS, the low move DOWN.

## The tune

*The Blue Danube* (Johann Strauss II, 1866, public domain), because it is a question and an answer. The plumber plays the
five notes (root, root, third, fifth, fifth), its leaks answer *plip plip, plop plop*. A phrase is eight beats:

| Beat | The job | The sound |
|---|---|---|
| 0 | the jaws rattle open, it steps in | root |
| 1 | CLANK, shut on the enemy | root |
| 2 | CREAK, a turn | third |
| 3 | CREAK, a turn; the glint | fifth, *ting* |
| 4 | POP | fifth, the column |
| 5, 5½ | the first and third leak | *plip plip* |
| 7, 7½ | the second and fourth leak | *plop plop* |

A leak's jet fires **only on its own drip**, so the tune starts full of holes and is whole at four leaks. The fifth leak
is one drip too many, on a wrong note.

## LEFTY LOOSEY (the standard attack)

The wrench goes round the enemy as it would round a nut: the enemy stays where it is, turns and comes up on a steel
thread, and the plumber walks the handle round. Which job it does comes from a deck, not from a dice: the first is
straight, so that one knows how it should go, and the rest are shuffled by the fight's seed.

| Job | What happens |
|---|---|
| STRAIGHT | as above |
| LATE | beat 4: nothing. It shrugs and leaves. Beat 6: the stub turns its head and shoots the enemy in the back |
| OTHER WAY | the enemy goes *down* into the floor. The plumber starts. Out again, and POP, twice as high. Once a fight |
| TAP SHUT | POP; then it shuts the tap: the water is gone, the enemy is not. It hangs, then falls |
| WRONG HOLE | the glint here, POP there: under the plumber |
| PLUG IT | with leaks about: it putts the enemy into a leak like a cork. Every jet dies. Silence. The glint. The floor swells, POP, and harder for each leak |
| FLOOR JOB | when the enemy cannot be held (it flies, walks, is gone): the floor is unscrewed under where it is heading |
| RIDE | the jaws miss: they bite the floor, and it sits on its own jet |

A thrown enemy skips over the leaks like a stone on a pond, three at the most (the BANG's flies clean across the ring). In between, the handle jabs whoever comes
too close, and the jaws yank whoever hides in a corner. One hard hit makes the jaws let go.

## FISHBOWL (level 2, in place of WATER KEY)

All sixty fighters are glass balls. The silver crook bends over the enemy like a tap and its ball fills up in three
taps, each *ting* lower than the last (true of a glass), and a goldfish plops in (*The Trout*, Schubert, 1817). It is
slower, it slops, and all it plays goes under water, while the plumber strolls round it. Then a CLONK of the wrench, and
the water leaves by one side and drives it round the ring.

## THERE'S YOUR PROBLEM (level 3, in place of HOT PIPES)

A folded pipe, the instrument's own shape, lies across the ring. The wrench knocks the enemy into its mouth: a bulge
going round the silver bends, with its health number on it. It sticks. The pipe behind it swells and turns red. The
plumber looks into the bell. *Plop*: the duck. Nothing. It turns its back, proud. BANG.

## ROYAL FLUSH (once, under a quarter of its health, in place of FIVE AND A HALF METRES)

The chain. The first pull does nothing. CLACK, and the sign turns over: on its back is a duck. The ring is a toilet: seat, cistern, roll. The enemy circles three laps to
the waltz, in three at last. GLUG. Only the duck is left, turning. The plumber leans over the hole, a shadow grows, it
steps aside, and the enemy falls in from the top of the video. The leaks have run into the bowl, and each has made it
worse.

## The end

*It wins:* it sits down on a toilet and writes the bill, all in pictures: a drop and 5 (as many as there are), a
green tick and 0, a coin and 1000. The cistern gleams, it pulls the chain and flushes itself. The duck looks out of the seat, the plumber falls back in from the
top of the video, *quack*. *It loses:* it bursts into pipes, the wrench falls, and then every leak in the ring stops by
itself, one after the other. The wrench gleams.

## The picture

Water is never a stain: every water shape is opaque, with ink, body and foam. Steel, oxblood, white and yellow tell the
jokes; the water only delivers the blow. Dark things have a light edge (near-black arena floors). No words but
the chain's sign. Not vulgar, and nothing of anybody's famous plumber.

## Ground rules it keeps

Its three specials go one at a time. Something else that holds or moves the enemy is never fought over: a special waits,
and the standard attack has the FLOOR JOB. A special that is due never holds up a job, and one that an enemy keeps from
its first beat (the Cello has it by the neck on every bar) starts on the third. No enemy is out of its own control for more than about a third of a fight.
Every number is multiplied by `TUNE`, every hit on it by `FRAIL`. It works in every arena.

## Code

`bf-sim/src/brain/cfagott.rs` and `cfagott/` (jobs, leaks, bowl, bend, flush); events `cf_*`, `cfa_*`, `cfb_*`, `cfc_*`.
Picture `bf-content/src/fighters/contrabassoon/form2/`; sound `sound/form2.rs` and `sound/plumbing.rs`. `latest_form("CONTRABASSOON")` is 2.
