# The Alto Clarinet, the 56th fighter: MUSICAL CHAIRS

Asked for by Aedan on 2026-12-22 (one thread per new fighter; the brainstorm is the thread's own, with subagents; build
everything up to the merge, merge only on his okay). Four designers brought 79 themes and 12 worked-out kits and voted
4 to 0 for this one; a critic and an engineer then took it apart. This is what is being built.

## The idea

A player's place in a band is a "chair", the best one is "first chair", and wind bands of the 1940s really debated taking
the alto clarinet's chair away. So it brought its own. It hits you with it, sits you down in it, and the seat throws you
out. Through the fight it climbs from LAST CHAIR to FIRST CHAIR. And ALTO is what a stop sign says in Mexico: when the
red ALTO! octagon slaps down, the music stops.

- Colour: **bottle green** (8, 76, 56), dark (2, 34, 26). Its things: bottle-green club leather (38, 128, 92), chrome
  tubes in hard bands, brass studs and tags, black rubber feet, a 2 px ink outline. Stop red (214, 36, 44) only for
  ALTO!.
- The seats are low-poly meshes drawn by the fighter's own small renderer in the game's camera, so they swing, tumble,
  fold and open for real, at any size, in front of and behind the balls.

## The moves (beats; ring units: ropes at 3, a ball's radius 0.6)

**TAKE A SEAT** (standard, a bar of four beats, two hits)

| Beat | |
|---|---|
| 0 | the seat comes out of the ball and is drawn back; it steers in |
| 1 | WHACK: the flat of the seat, swung when near, thrown when far; the enemy flies off |
| 2 | the seat is under the enemy, wherever it is: it plops into it |
| 3 | the seat's own way of throwing it out: the second hit |

Every WHACK that lands gets it a better seat (a brass tag names it): LAST CHAIR, a steel **folding chair** (folds up on the
enemy, SNAP, and spits it out); 4TH CHAIR, an **office chair** (rolls off with it, stops dead at the rope, the enemy does
not); 3RD CHAIR, a **recliner** (lies back, then the footrest fires it off in a high arc); 2ND CHAIR, a **sofa** (swallows
it, a lump runs along under the cushions, the armrest spits it out with coins and a TV remote). Then sofas, with a recliner
or an office chair in between. A dent the shape of a ball stays in the seat that hit.

**MUSICAL CHAIRS** (level 2, 9 beats): the ring's floor becomes a school gym's boards with a taped circle, two chairs back to
back in the middle. Both run round them, faster and faster, still fighting; one chair folds up and goes. ALTO! The music
really stops for half a beat. Whoever is nearer the last chair gets it: the enemy dives for it and the clarinet whips it
away (it hangs over a dotted outline, WHUMP), or the clarinet sits down first and boots it. Then CLANG, with that same
chair.

**CHAIR REACTION** (level 3, 8 beats): nine folded chairs clack up in one open row round the ring, each bigger than the
last. The clarinet sits down on the smallest. It tips. They topple round the ring like dominoes, faster and faster, a note
each up the scale, and swat whoever is by the ropes; the last, bigger than two balls, turns to the enemy, teeters, and
falls on it.

**FIRST CHAIR** (low, 12 beats): a folding chair as big as the ring drops in leg by leg with the enemy in its seat. SNAP,
it folds up on it, and with the SNAP: ALTO! Silence. The little clarinet sits down on top and plays five warm notes, all
alone, the only time you ever hear it by itself, while the enemy kicks dents into the steel under it. Then it springs
open, BOIOING, the band is back, and the enemy hits the glass of your phone, slides down it and drops.

Never two of its specials at a time; one that is due waits. Everything that holds the enemy checks every step that nothing
else drives it, and lets go at once if so.

## Character

- VS card: a row of band chairs, one gap; it unfolds its own. **NOBODY SAVED IT A SEAT.**
- It only wants to sit down: whenever it does, something takes the seat away, until FIRST CHAIR.
- Victory: it sits, and finishes the lonely phrase. **SEAT TAKEN.** The beaten enemy's chair folds up under it.

## Sound

Own voice in the reed engine (Acl1): between the clarinet and the bass clarinet, darker and breathier than the first, quicker
than the second. The second hits land on the chord's 1, 3, 5, 7 and 8 as the seats grow, so the climb is a tune. MUSICAL
CHAIRS runs round to *Pop Goes the Weasel* in the fight's own scale. CHAIR REACTION is a run up to the leading note, which
the crash resolves. FIRST CHAIR's solo stops on the leading note; at its victory it plays the missing last note.
Foley stays out of 150 to 1500 Hz, which is the clarinet's.

## For Boxing only

Nothing for Bar Fight or Stage Dive (Aedan, 2026-12-22): it joins other modes when he asks.
