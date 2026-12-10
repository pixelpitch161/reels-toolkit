# Easier-to-follow fights: design (2026-12-10)

Status: waiting for Aedan's approval. Picture only: nothing here changes a fight, its damage, timing or sound.

## Why

Aedan, 2026-12-09 23:43Z: a recent comment said "cant even tell what's going on but thats okay", and there are
moments where it is hard to tell who is hitting whom. He asked for less clutter and clearer fights without making
them less exciting, improving before removing.

Four fights made the way the app makes a new fight now (rework brains, 1000 HP, the round 3 hit effects, colour
designs, Main Event), watched frame by frame:

- A fighter's colour mostly lives on its HP ring, and the lost part of the ring is near-black. In the final
  stretch both balls are pale bodies in black rings.
- Up close, both fighters' damage numbers sit 22 px beside the ball that was hit and are then pushed upward to
  clear each other, so they pile into one column over the pair (4 or 5 blocks). A finished combo stays almost a
  second next to the new number on the same fighter.
- The Tuba's form 2 charge whites out the whole screen each time it lands (12 times in Tuba v French Horn seed 2).
- Flames, walls and summons are drawn over the balls and hide them.

## What Aedan picked

From the page https://claude.ai/artifact/FPJgjfr58etnAtFkcUhmka (15 ideas, each a real clip next to today;
source in the project files under `ballfight-studio/readable-fights/`). His words, 2026-12-10 00:27Z:
"WW1 WH3 WH4 WC3 WC4".

- **WW1, the ring keeps its colour.** The lost part of the HP ring is a dim shade of the fighter's colour (42% of
  it) instead of near-black, with a thin pale line round the outside. It still drains, tears and flashes as today
  (HR1's white-then-red chunk is drawn over it). At the K.O. the loser's ring bursts and the winner's turns gold, as
  today.
- **WH3, each fighter's numbers on its own side.** A number stands fully out on the side of the hit ball away from
  the hitter (18 px plus half the number's width from the ball's centre, instead of 22 px). When it would overlap a
  number of the other fighter's, it moves sideways, outward, instead of up. Numbers on the same fighter still stack
  as today. The K.O. number stays centred over the loser.
- **WH4, newest number wins.** When a new number starts on a fighter, older numbers on that fighter fade out over
  0.1 s instead of finishing their time.
- **WC3, flashes light the ring, not the screen.** The Tuba's charge flash becomes a hot burst round the spot it
  lands on (a hot disc growing from 60 to 100 px and a white core, over 0.12 s) instead of a wash over the whole
  picture. It is the only whole-picture white flash in the roster today; the guide
  (`docs/studio/bold-effects.md`) gets the rule so later fighters follow it. The Cornet's and Octobass's
  colour drains (time stop, lights out) are not flashes and stay.
- **WC4, fighters on top of the effects.** The other fighter's over-ring effects (flames, walls, beams, summons)
  pass behind a ball: its own pixels are laid back over them at 82%, feathered over the last 2.5 px of its edge.
  A fighter's own effects on itself (shields, auras) stay on top of it. Hit sparks and particles still fly over
  both. Off from the K.O. on.

Not picked: WW2 floor disc, WW3 name plates, WW4 vivid colours, WH1 number plates, WH2 streaks, WH6 glow, WC1
calmer arena, WC2 back-row camera flashes, WX1 and WX2 removals.

## My calls (please check)

- **WH4 keeps the big ones.** A CRIT! and the K.O. number keep their full time even when a newer number starts on
  that fighter; only plain numbers and combos give way. Otherwise a tap right after a crit would wipe it.
- **WC4 is per fighter.** The try-out put every over-ring effect behind both balls, which also pushed a fighter's
  own shield behind itself. The build only puts the other fighter's effects behind.
- **Where it applies.** Bold fights with the hit effects on, i.e. every fight made in the app. Old episode files
  keep their look, as every bold change has.

## How it is built

- `bf-picture/src/bold/hits.rs`: WW1 in the HP ring, WH3 in number placement, WH4 in the numbers' fade.
- `bf-picture/src/ring/frame.rs`: WC4 round each look's `over_ring` call (keep the other ball's pixels before
  it, lay them back after).
- `bf-content/src/fighters/tuba/form2_ink.rs`: WC3.
- Tests: number placement keeps two fighters' numbers apart when the balls touch; an older run fades when a newer
  number starts and a crit does not; the ring's lost part is never darker than the fighter's colour times 0.42.
  Checks: `cargo test -p bf-picture bold::hits`, `no_std_maths`, fmt and clippy, and a still of Tuba v French Horn
  and Flute v Euphonium next to the page's clips.
- Merge into the build branch, not installed until Aedan asks.
