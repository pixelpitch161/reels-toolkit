# Flute rework: design

The third fighter of the fighter-by-fighter rework, after the Tuba and the Euphonium. Aedan picked the attacks
on the mechanics page (2026-12-09 03:34Z: "FA1 FB1 FB3 FT1 FD1 FP2. For the visuals, really focus on improving
the look and movement of the snakes"), then the looks on the visuals page (04:33Z: "WS1 WA1 WB1 WG3 WT1 WD3
WK1. The bodyguard should be colored like the other snakes") and the style (04:34Z: "Also, use FS3 for the
fighting style"). Every pick was built as a working try-out in the real engine and watched as real fight clips,
so this design is short: it says which try-outs become the real Flute and what changes on the way.

## What the Flute becomes

- **Style: the trapper (FS3).** It circles the enemy at a distance. In the beat and a half before each new
  basket it runs to cut the enemy off, so the basket goes down in the enemy's path, and then it slips away
  again.
- **The cobras: the strike done right (FA1).** Three baskets at most. On the beat, every cobra with the enemy
  within its reach rears for a whole beat, locks its lane a third of a beat before it goes, and bites for 70 of
  1000 in place of today's 11. A strike can be dodged, and a cobra rests before it rears again.
- **Thrown baskets (FB1).** Every four beats the Flute throws a new basket to where the enemy is heading, in
  place of setting it down at its own feet. The throw takes one beat. When a fourth lands, the oldest goes.
- **The bodyguard (FB3).** A small cobra rides on the Flute and bites whoever touches it for 50, at most once
  every three beats.
- **FLUTTER TONGUE: the blowpipe (FT1).** It breathes in for half a beat and blows sixteen darts in four beats,
  one on every sixteenth, each with its own note, 15 damage each.
- **SNAKE DANCE: the dance done right (FD1).** The cobras leave their baskets, ring the enemy for three beats,
  then all strike inward at once for 50 each and go home.
- **PICCOLO: the king cobra (FP2).** Its low-HP move. One basket bursts and a crowned king cobra more than
  twice the size stands for eight beats. It rears every two beats, reaches much further and bites for 160.

## The snakes (Aedan's steer)

The Charmed cobra (WS1) replaces today's cobra everywhere: a slim hooded snake in the Flute's steel blue with
dark bands and mint eyes. It is coiled round the mouth of its basket, sways in a slow S over two beats, flares
its hood and leans back before a strike, shoots out long and thin to the place it bites, then whips back,
wobbles and hangs its head. Its head throws a shadow on the floor. Off its basket it lies along the floor
behind its head. Baskets and snakes are 40% bigger than today.

Looks for the attacks:

- **The strike: its shadow goes first (WA1).** A dark shadow with a hooded head and two red eyes creeps from the
  basket to the enemy for the whole beat of the rear, lies straight down the lane with red edges at the lock,
  and the body shoots along it. A hit leaves two red fang marks on the enemy for half a second.
- **Thrown baskets: tumbling lob (WB1).** A wicker basket tumbles on a high arc with after-images, a turning
  ring tightens on the landing place, and a ring of dust spreads where it lands.
- **The bodyguard: turban (WG3).** Three coils on top of the Flute with its head standing up out of the middle
  and swaying. A red ring tightens on its head the instant before it bites.
- **The blowpipe: snake darts (WT1).** Every dart is a small pale banded snake that flies head first with its
  mouth open and wriggles.
- **The dance: ribbons (WD3).** A gold band goes round the enemy and a gold ribbon runs from it to every snake.
  The ribbons hang slack and wave, then turn red and pull tight for the strike. Today's thin mint lines from
  the Flute to each cobra are gone.
- **The king: the emperor (WK1).** Darker steel with broad gold bands, gold eyes and a crown. It comes up in a
  burst of gold rays, and the floor stays split in dark cracks round it for as long as it stands.

Every special move plays its own notes and noises, as in the clips: the hiss that swells before a strike, a
note for every dart, the charmer's tune in the dance, the low note that rises with the king.

## The bodyguard's colour (Aedan, 04:33Z)

"The bodyguard should be colored like the other snakes." On the page it was emerald, because the plain silver
one could not be seen against the silver Flute. In the build it is the same steel blue with dark bands and mint
eyes as the cobras. To keep it readable it keeps its dark outline, its bands are the cobras' dark ones, and the
turban sits on top of the ball, where most of it shows against the floor and not against the Flute.

## How it is built

- The reworked Flute is **form 2**. Fights made before keep their own rules and replay exactly as they did. New
  fights in the app get form 2 once this merges.
- The picked try-outs move out of the workbench into the Flute's own brain, look and sound files. The try-out
  switches (the `lab` codes), the ideas that were not picked and the looks that were not picked are removed for
  the Flute. The clip tool and the stage directions stay for the next fighters' pages.
- Ability names stay (FLUTTER TONGUE, SNAKE DANCE, PICCOLO). Their descriptions in the app are rewritten to say
  what they now do.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) rewrite the Flute from
scratch against the design, (3) leave it behind the `lab` rule. Chosen: 1, as for the Tuba and the Euphonium.
It is the code Aedan watched, so the merged Flute looks and plays like the clips; 2 risks drifting from what
was picked, and 3 leaves a test switch in real fights.

## Re-balance (ground rule GH5)

Today's Flute wins 2 of 60 even fights against the six test rivals. The whole picked set together, with the
trapper style, wins 53 of 60 (Trumpet, Violin, Piccolo, Bass Drum and Harp 10 of 10 each, Clarinet 3 of 10).
That is too strong. After the build its damage numbers are tuned down until it wins between 35% and 65% of its
fights against the whole roster (`ballfight pairs --only FLUTE`), the rule the Tuba's and the Euphonium's
builds followed. Two things stay in view. The Clarinet outreaches a cobra and beats most versions, so that
pairing is looked at by itself. And a Flute that is winning seldom drops under 250 HP, so the king cobra showed
in fewer than one fight in ten in this measurement; it will show more once the damage comes down, and the
build reports how often.

## Checks

- An old Flute fight replays to the same result as before.
- Form 2 tests: a cobra only rears with the enemy in reach, locks a third of a beat before it strikes and does
  70; a basket is thrown every four beats and there are never more than three; the bodyguard bites on touch
  and not again for three beats; the blowpipe fires sixteen darts in four beats; the dance gathers for three
  beats and then every cobra strikes; the king only comes under 250 HP, stands eight beats and does 160.
- `ballfight specials --only FLUTE` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No other fighter changes. The next fighter's pages go on in parallel.

## My calls (say so if any is wrong)

- The numbers are the ones in the clips you watched; only damage moves in the re-balance.
- You picked the trapper after the pages were made, so no clip shows it together with thrown baskets. The two
  fit: the trapper runs ahead of the enemy just before each throw, so the basket has a short way to go. The
  measurement above is with both on.
- The king is the Charmed cobra made big, in the emperor's colours.
- The build runs in its own thread, as the Tuba's and the Euphonium's did, so the next fighter's first page can
  start at once.
