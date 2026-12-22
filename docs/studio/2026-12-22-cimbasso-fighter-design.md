# CIMBASSO: the fighter whose set falls down

Design, 2026-12-22. Aedan asked for ten new fighters, each invented by its own team of subagents without pick rounds, built up to
the merge and then held for his OK. Five designers pitched fifteen sets of moves; two critics (a phone viewer with Aedan's
picks in hand, an engineer who read the camera) judged them; all seven voted for this one. Sketches with the ring camera's real numbers:
[falling front](cimbasso/falling-front.png), [full house](cimbasso/full-house.png), [glass and doors](cimbasso/glass-and-doors.png).

## The idea
Old stage and film-set scenery: painted house fronts that fall flat. **The house falls on you, unless you stand where the open window
lands.** Everybody knows the joke, nobody needs a word of it, and every bar has a near miss in it.

Why the cimbasso: it spent its first century in the pit at La Scala in front of painted houses, and the last forty years in
Hollywood's studios, as the low blast of every trailer. The two things it has always played in front of are sets. It is the loudest low
horn there is, its bell points straight ahead, and its note blows the house down.

Colour: **limelight** (176, 240, 128), dark (72, 108, 44); limelight lit opera stages. The houses wear poster colours with ink outlines.

What the roster does not have yet: nothing topples, no danger has a safe hole in it, nobody goes through a door or a window.

## What the camera asks for (measured, 58 degrees down)
- A front that falls up the screen (or to the upper left or right) keeps its painted face to us and lands right way up. One that falls down the
  screen is a line at 32 degrees and lands showing its back, so its back is the room inside (wallpaper, a picture, a lamp).
- Fronts fall in six directions, never straight left or right, where they are only a line.
- What stands leans back until it falls: it then shows four fifths of its height instead of half.
- A window that spares a ball is at least 1.75 x 2 ring units; a front at least 3.3 wide.
- Ragged hole = hit. Clean square hole = safe.

## The moves

### Standard: HOUSE DOWN (4 beats, all fight)
- **0:** CLACK. A front flips up out of the floor between it and the enemy. On the floor where it will land lies its shadow, with the
  window's lit square in it.
- **0 to 2:** the cimbasso drives the front ahead of it, at the enemy.
- **2:** it plants itself and blows. Shutters and tiles fly off, the front creaks and goes. From here nothing steers it.
- **3:** SLAM. Under the wood: the big hit, thrown on past the roof, and the ball bursts through on that frame, leaving a ragged hole. In
  the window: not a scratch; half a beat later the shutters clap on it, a nip.
- The front lies there until the next one comes up, then drops through the floor plank by plank.

Grows: every hit that lands makes the next house taller: cottage, town house, saloon, tenement, castle, palace (2.9 to 5 long); then the three
tallest in turn. The window moves every bar (left, right, high, low). Every fourth front hangs half way for a beat first. Below half its HP it is
night: the windows are lit. Knocked hard before it blows, the front falls the wrong way, over the cimbasso itself, which stands
in the window: no hit, a turn lost.

**Pulled over (added in the build).** An enemy that slips in on the cimbasso's own side of the front was safe there, and the fast ones lived
there. Now the cimbasso breathes in and pulls the house down over both of them: it stands in the window, the enemy is under the wood.

### Level 2: MIND THE GLASS (9 beats)
Two workmen in white carry a big pane of glass into the ring, exactly where they should not: behind the enemy. They stop. They look at
the cimbasso. It charges, and the enemy goes through the glass (CRASH, big hard triangles; the men still hold their hands up). Two more come with a bigger
pane; back through that one. Then one man with a tiny pane. He trips. *Tink.* They run.

### Level 3: WRONG DOOR (9 beats)
Five coloured doors clack up along the two far ropes: five valves, five doors. The enemy is knocked through one; it slams; light falls out of another,
which flies open and shoots the enemy out to the middle, where the cimbasso bats it into the next. Three times, faster and faster on the beat.
The last time it is dropped in front of a door, unhurt, and the door falls on it. Then the rest fall, clack, clack, clack, clack.

### Low: FULL HOUSE (12 beats, once, below 250 HP)
A whole theatre goes up behind the far ropes, storey by storey, as wide as the ring. Its shadow covers the ring, all but one lit square, and the
cimbasso plants itself in it. The music holds its breath over one creak; both shove for the square. It blows. The theatre comes down over the whole
ring, rope to rope: we see the house from the inside, red velvet and gold boxes, and one ball standing in one window. A lump runs about
under the velvet, and bursts out into the ropes. The boards drop away. One late flower pot: *tink.*

If the enemy holds the window when it lands, it is spared.

## Sound
The note is the blow: a pedal BRAAAM with a wooden slam on it. Clack (up), creak (a half-valve smear), slam, glass, valve click, door, *tink*. The voice
(Voice Engine 2 brass, preset `Ci1`) is a valved contrabass trombone: cylindrical bore, a cool fast air stream, dark and cutting, with every
technique in Play: tongued, legato leaps, sforzando, double tongue, flutter, half-valve smear, growl, mutes, pedal, BRAAAM.

## Balance and arenas
Numbers are the brain's constants; aim 55 to 65 % against the roster. Built: 60 % (`ballfight pairs --only CIMBASSO --dmg 0.45 --seeds 12`). Fronts bring their own light and ink outline, so they read on every floor; the
landing shadow is floor paint through the venue hooks. The shadow has a thin lit edge, so it reads on the dark floors too (Neon Grid). `ballfight arenas --roster --only CIMBASSO` and `every_arena` before the merge.

## Considered and dropped
The evil eye (best single picture; no near miss, no visible push), the wooden storm (a marble run and a ship; a dash with a ladder under it), a horned bomb (too near
the Euphonium), a folding city (high risk of looking janky), trains (the Bass Trombone's), trapdoors (a vanished ball looks like a bug).
