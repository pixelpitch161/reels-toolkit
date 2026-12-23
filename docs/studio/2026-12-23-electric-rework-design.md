# The Electric Guitar, reworked: THE ONE WHO NEVER LOOKS BACK

Form 2 of `ELECTRIC`, Boxing only. One of the ten reworks of the second batch (Aedan,
2026-12-23 18:18Z). No pick rounds: five designers of its own (a guitarist, a brawler, a
showrunner, a pixel artist, a bandleader), three rounds, ten kits, one vote. The whole
brainstorm, with mock pictures and two ear sketches, lies in
`/mnt/project-files/ballfight-studio/electric-rework/brainstorm/`.

**What a viewer says:** "It sticks a lightning bolt on you, turns its back, and never looks
at the explosion."

It is the fighter it always was: lightning, a fuzz pedal, tapping, a smashed guitar. The same
four names, grown up. Nobody speaks and nothing is written. One law runs through all of it:
**if it looks, it goes wrong.**

## What it looks like

- Sunglasses (49 x 18 px) over its health ring. The guitar's own neck and headstock (83 px)
  stick up out of the ball and lean back over its shoulder. One guitar, not two: the body stays
  in the glass, upright and in line with the neck, the model's own neck is left out.
- Six strings, true fret spacing, six pegs on the left from the front and on the right from
  behind. The head has the model's own cut-off tip.
- **It is not plugged in.** A coiled cable with a bare plug drags behind the ball. It always
  lies on the side the Electric came from, so one still frame says "it is walking away".
- Lightning is a **folded plank**: flat faces, a neon strip on the lit ones and a dark strip on
  the others, ink all round. No glow. It breaks into planks when it is done.
- Green belongs to it. The one warm thing is the spark on the fuse.

| | |
|---|---|
| pale / neon / dark / ink | (246,255,222) / (100,255,120) / (24,176,96) / (14,16,34) |
| spark | white / (255,232,96) / ink |

## 1. WAIT FOR IT (standard)

It catches a bolt with its headstock, sticks it on the enemy like a fuse, turns its back and
strolls away, one slow step a beat. The fuse burns down one fold a beat, a black crack comes
down from the sky to meet it, the enemy's glass goes black from below until it is the cartoon
bomb. On the 1 the thunder comes. It does not look.

Beats: thunder `T` always on the first beat of a bar, the plant on `T - W`, the catch one beat
before that. `W` = 4 (bolts 1 and 2), 2 (from bolt 3), 1 (once its own level is 3). After every
second thunder at `W` 1 that hit, **the long one**: `W` 4 again, a thick fuse, the widest blast.

| | W 4 | W 2 | W 1 | long |
|---|---|---|---|---|
| plant / thunder (points of 100, before `TUNE`) | 1.0 / 4.5 | 1.0 / 4.0 | 1.0 / 3.6 | 1.0 / 6.5 |
| blast, centre to centre | 1.7 | 2.1 | 2.5 | 2.6 |

- The black cracks on the floor are the blast: whoever stands on them gets it, the Electric too.
- Too far for the neck: it tosses the bolt over its shoulder without looking. The bolt comes
  down upright on a marked spot on the same beat. Missed: it stands in the floor and burns there.
- **The dud.** The third bolt (else the fourth), later one in eight. The fuse is out, nothing
  happens, everything stops. It looks round, goes back, and the thunder comes exactly one bar
  late in both their faces. Soot with two clean patches where the glasses were.
- A strong hit from close by while it holds the bolt: the bolt jumps into the hitter.
- In a corner the post takes it (a lightning rod): more damage, no flight.
- **The last fuse:** the small hits never kill. When the enemy has less left than a long thunder
  takes, the next bolt is the long one.

## 2. DISTORTION (level 2), 9 beats

A stomp box falls over the enemy (CLANK, on the 1), the Electric hops on and treads the switch
(CLICK). A round wave goes in and a square one comes out: the box goes up and the enemy is a
**cube**. Nobody moves for a whole beat. It tries to roll and tips over. The Electric leans on
it, looking the other way, and tips it edge by edge into the ropes, where it pops round again.
The cube's own notes are fuzzed as long as it is square.
Box caught nobody: the Electric looks under it, the box drops on it, and for four beats it is a
cube in sunglasses.

## 3. TAPPING (level 3), 11 beats

Two bolts, and it stands on them: legs. Two-handed tapping with two feet. Steps on
2, 3, 4, 5, 6, 6.5, each foot one note, then a foot either side of the enemy (7, 7.5), a silent
beat, and it **sits down**. It stays seated for a beat. One time in eight it looks down at its
feet and they cross.

## 4. GUITAR SMASH (below 250 HP, once), 20 beats

| beat | |
|---|---|
| 0 | The greatest flash goes into the plug. Every lamp out. It turns its back as always |
| 1 to 4 | Four chugs, four slow steps, the guitar 60, 100, 150, 210 px. Everybody counts |
| 5 | Nothing |
| 6 | It takes the glasses off, turns round and looks at us with two pale eyes |
| 8 | SMASH. The ring breaks in two from post to post |
| 9, 10 | Silence. The enemy hangs over the gap and does not fall. It looks down. It drops |
| 12 to 14.5 | The six strings, thinnest to thickest, one bolt each, pull the halves together |
| 15 | A beat of nothing |
| 16 | **CLAP**, the thunder it owed. The enemy between the halves |
| 17 | Out like wet soap; the lamps come back post by post; glasses on; it turns its back |

The ring opens in the picture only: everything drawn is shifted along the way toward us
(-42 px / +26 px) by its side of the line from post to post, so the fight itself does not know.
The seam stays; a fuse that goes off on it takes a quarter more.

## Rulings on what the designers disagreed about

- Waits 4, 2, 1 (it halves; a wait of 3 leaves idle beats; no 0, without a fuse there is no picture).
- DISTORTION 9 beats and GUITAR SMASH 20, so that the last edge and the clap fall on a 1.
- The bright stroke fills the crack **from the enemy up to the sky** (as real lightning does).
- The crowd stamps the chugs the guitar leaves out. A dud: one lonely kick drum.
- No distances written anywhere, no feeling for the glasses with a stick (the cable finds them).
- A loss: the glasses fly up and land on the winner.

## Code

`bf-sim/src/brain/electric.rs` and `brain/electric/` (rules), `bf-content/src/fighters/electric/`
(`form2/` picture, `sound/` sound), the times all three share in
`bf-core/src/thunder.rs`, events `el_*`. Form 1 is untouched.
