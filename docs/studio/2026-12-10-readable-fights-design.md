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
"WW1 WH3 WH4 WC3 WC4", plus a size slider (below).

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

Added by Aedan, 2026-12-10 00:30Z: "I also want to try smaller damage numbers. Add a slider to change the size of
the damage numbers and hit count".

- **Number size slider.** Settings gets a row "Damage numbers" with a slider from 50% to 150% in steps of 5%, a
  value field, and 100% (today's sizes) as the default. It sizes every hit number block: the damage digits, the
  `N HITS` line, `ROPE SLAM`, `CRIT!` and `NX USUAL`. Like "Rematch intro", it is written into each fight when its
  video starts (`picture.number_size`, absent = 100%, so old files keep their look), and the preview follows it.
  WH3's spacing uses the scaled sizes.

Not picked: WW2 floor disc, WW3 name plates, WW4 vivid colours, WH1 number plates, WH2 streaks, WH6 glow, WC1
calmer arena, WC2 back-row camera flashes, WX1 and WX2 removals.

## My calls (please check)

- **WH4 keeps the big ones.** A CRIT! and the K.O. number keep their full time even when a newer number starts on
  that fighter; only plain numbers and combos give way. Otherwise a tap right after a crit would wipe it.
- **WC4 is per fighter.** The try-out put every over-ring effect behind both balls, which also pushed a fighter's
  own shield behind itself. The build only puts the other fighter's effects behind.
- **The slider moves in whole-pixel steps.** The numbers are pixel text (each font pixel is a whole 3 x 3 block in
  the video), so a size is rounded to whole font pixels and never goes below the smallest text the game has. At 50%
  a tap is the smallest size and solid and heavy numbers share the next one; at 150% every size is about half as
  big again. Neighbouring slider steps can look the same.
- **The K.O. number keeps its size**, so the finish still slams in big; the slider sizes everything else.
- **Where it applies.** Bold fights with the hit effects on, i.e. every fight made in the app. Old episode files
  keep their look, as every bold change has.

## How it is built

- `bf-picture/src/bold/hits.rs`: WW1 in the HP ring, WH3 in number placement, WH4 in the numbers' fade.
- `bf-picture/src/ring/frame.rs`: WC4 round each look's `over_ring` call (keep the other ball's pixels before
  it, lay them back after).
- `bf-content/src/fighters/tuba/form2_ink.rs`: WC3.
- Slider: `bf-core` fight file key `picture.number_size`; `bf-picture` hits.rs scales each line's font size by it;
  `bf-app` Settings row (`screens/settings.rs`, stored in `store/settings.rs`), written into the fight with the
  other settings when a video starts, and the preview redrawn when it changes.
- Tests: number placement keeps two fighters' numbers apart when the balls touch; an older run fades when a newer
  number starts and a crit does not; the ring's lost part is never darker than the fighter's colour times 0.42.
  Checks: `cargo test -p bf-picture bold::hits`, `no_std_maths`, fmt and clippy, and a still of Tuba v French Horn
  and Flute v Euphonium next to the page's clips.
- Merge into the build branch, not installed until Aedan asks.

## Built (2026-12-10)

Built as designed, with one call made while checking stills: once the K.O. number is up, the other numbers give way to it the same way as WH4 (0.1 s), because a number of the other fighter's could sit against the K.O. block and read as one line. The Settings value is kept as a whole percent (50 to 150, steps of 5) in settings.toml as `number_size`; the fight file gets it as `picture.number_size` when a video starts (only fights made in the app; 100% writes nothing).

## Corrected (2026-12-16, code review)

WH3 was worked out afresh for every frame, so a number changed sides whenever the two balls passed each other, and it
jumped up or down when a banner or another number came into its way. Over 990 pairings 36 in 100 numbers jumped at
least once between two frames, some of them back and forth. Now:

- A number keeps the side it came up on (away from the hitter at its first hit) while it shows. Only when its box has
  stood over the hitter's ball for 0.1 s, and the other side is free of it, does it go over to the other side.
- Whenever a number has to move by more than the balls do, it glides there over 0.2 s.
- A number goes above the ones in its way, as before. Where there is no room for that at some moment while it shows
  (a ball near the top edge, a banner), it goes below them from the start. It used to be pushed back on top of them:
  over the same 990 pairings 393 pairs of numbers, mostly CRIT!s, covered each other for 0.4 s or longer. Now 28 do.
- A number that gives way (WH4) holds no place any more: the newer one comes up at its own place at once and no longer
  above the old one, from where it dropped down 0.1 s later.
- The K.O. number keeps clear of the word "K.O." at the top of the picture and stands under it. In 199 of the 990
  fights, those that end near the top corner, it covered the word. The other numbers, and a DODGE or BLOCK from right
  before the K.O., give way to it on the real clock: the fight's clock stands still during the K.O. freeze, so they
  used to stay up with it.

The place of a number is still a function of the time alone, so the preview and the render show the same.
