# BASS TRUMPET model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, or the original where it is smaller; the PNG ones
saved as JPEG to keep the repo small; fetched on the owner's PC on 2026-12-13). Each file page names its author and
licence. The fighter is a four-valve rotary bass trumpet (its voice and card say so), so the German-style Thein horns
are the references; the Bach piston horn and the three-trumpet line-up are for comparison only.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Thein_bass_trumpet_in_C_with_4_rotary_valves.jpg` | https://commons.wikimedia.org/wiki/File:Thein_bass_trumpet_in_C_with_4_rotary_valves.png (original 4640 x 2720) | Jonathan Harker, CC0 | A Thein bass trumpet in C with four rotary valves, lacquered rose brass with nickel-silver valve work, lying flat, whole, from the side the lead pipe and the rotor caps face: mouthpiece left, bell right. The main reference: the model was traced from it at 1200 px wide. |
| `photos/WANZ_Instrument_2024-09_IMG_7737_Thein_bass_trumpet_crop.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7737_Thein_bass_trumpet_(crop).jpg | Jonathanischoice, CC BY 4.0 | Another Thein bass trumpet lying flat, whole, from the other side: the four rotors' linkage side, the levers and the slide loops' depth. |
| `photos/WANZ_Instrument_2024-09_IMG_7730_Thein_bass_trumpet.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7730_Thein_bass_trumpet.png | Jonathanischoice, CC BY 4.0 | Close-up of the same horn's valve block: four nickel-silver rotor caps in a row, each with a domed boss in its middle, the brass knuckles between them, the thumb hook's cork and the water key's ring. |
| `photos/WANZ_Instrument_2024-09_IMG_7722_Bach_bass_trumpet.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7722_Bach_bass_trumpet.png | Jonathanischoice, CC BY 4.0 | A Bach three-piston bass trumpet standing bell down: the American piston form of the same instrument, a long trumpet with a narrow wrap. For comparison only. |
| `photos/Basstrompete-Piccolo-und-B-Trompete-DrTrumpet.jpg` | https://commons.wikimedia.org/wiki/File:Basstrompete-Piccolo-und-B-Trompete-DrTrumpet.JPG | DrTrumpet, CC0 | A piccolo trumpet, a B flat trumpet and a bass trumpet side by side: the bass trumpet as a trumpet stretched long and deep, its bell bigger and its loops nested several deep. The reference for its size against TRUMPET. |

## What the photos show

L is the length from the mouthpiece's rim to the bell's rim (about 80 cm on the Thein, 1030 px in the main photo).

- **Layout.** A trumpet's layout, longer and deeper: the mouthpiece and the lead pipe run straight back along the
  middle; the bell pipe runs along the top from the bell to a long bow at the mouthpiece end, which swings down into
  the bottom tube; the bottom tube runs to a bow at the bell end and comes back up into the valve block. The wrap is
  about 0.22 L deep (top of the bell pipe to the bottom tube) and 0.69 L long (the long bow at 0.10 L to the bell-end
  bow at 0.79 L).
- **Mouthpiece.** Silver, about 0.07 L long, its rim about 0.04 L across; a silver receiver behind it.
- **Lead pipe.** Straight, at 0.06 L below the bell's axis, from the receiver at 0.11 L to about 0.68 L, then down into
  the slides at the bell end. Thin (about 0.015 L across).
- **Valves.** Four rotary valves in a row in the middle of the wrap, from 0.37 to 0.54 L, their round caps (about 0.045
  L across) facing the camera, nickel-silver with a domed boss. Silver cranks run down from them to a silver axle along
  the bottom of the valve block, and a spoon-shaped finger paddle hangs from each.
- **Slides.** Loops nested inside the wrap: the main tuning slide's long oval (0.25 to 0.65 L) behind the valves, a
  short loop at the mouthpiece end, two more loops at the bell end inside the bell-end bow; silver slide sleeves on the
  top leg and the bottom tube near the mouthpiece end.
- **Silver work.** A long thumb rod across the middle of the wrap, an upright brace at the mouthpiece end, a thumb hook
  rising over the bell pipe with a cork tip, a water key along the bottom at the bell end.
- **Bell.** About 0.26 L across at the rim (about 21 cm). The bell pipe is a near cylinder to about 0.55 L; the flare
  doubles its width by 0.79 L, is about half the rim's width at 0.88 L and opens fast over the last tenth to a rolled
  rim.
- **Colours.** Lacquered rose brass (the Thein's is redder than a yellow-brass trumpet), nickel-silver caps, levers,
  paddles, sleeves and rods, a silver mouthpiece, a cork on the thumb hook.

## Model and previews

`studio/scripts/models/bass_trumpet_model.py` writes `studio/crates/bf-content/data/models/BASS TRUMPET.json` (1055
faces). It is BARITONE HORN's script's method and file format (round tubes swept along traced paths, a bell of
revolution with a lighter inside, a rolled rim and a dark unshaded throat). It builds the horn in the main photo's
pixels, traced from it, and lays it flat as TRUMPET's model lies in its ball (TRUMPET.json: mouthpiece at -x, bell at
+x, valve tops up, the lead pipe towards the camera), for the same roster view (yaw 0, the camera 16 degrees above).

Changed on purpose, so it reads at ball size and as this fighter:

- **Fatness.** The tubing is drawn 1.7 times thicker than life (`FAT`), the lead pipe and the slide loops with it, so
  the nested loops read as tubes and not as lines.
- **Valve work.** The rotor caps and their casings are drawn about 1.25 times bigger and the paddles about 1.5 times, and the
  thin rods (thumb rod, brace, hook, cranks) several times thicker than life, so the silver valve block
  reads as four discs over a row of paddles.
- **Loops.** The nesting is simplified: the bell section, the main tuning slide's oval, one short loop at the
  mouthpiece end and one loop at the bell end, with the lead pipe's own bow (the photo has one more loop at the bell
  end). The water key is left off: at ball size it was a stray grey line under the horn.
- **Colour.** Rose-gold lacquer (230, 166, 78), a little warmer than TRUMPET's yellow brass (228, 178, 72), so the
  two read apart; TRUMPET's silver (212, 214, 224) for the valve work.

`render_vs_card_x2.png` is the model as the game shows it, in its ball on the VS card (`ballfight frame
studio/fights/dev/bold_bass_trumpet_low.toml --frame 20`, the ball cropped and doubled); the two-line name covers
the top of the ball and the bell there, as it does for every two-line name. `render_fight_x3.png` is the ball in a fight
(`bass_trumpet_vs_target_dummy.toml`, frame 150, `--up`, so x3), where the bell shows.

Compared with the photos on 2026-12-13:

1. The first pass (tubing 1.4 times life, caps 24 px, a water key) matched the main photo's layout in a plain preview,
   but in the game's ball the thin tubes were mostly dark outline and the water key a stray line. The tubing was
   made 1.7 times life, the caps, casings and paddles bigger, the water key dropped and the lacquer a little lighter.
2. Now the layout matches the Thein: the silver mouthpiece and the straight lead pipe on the left, the long oval wrap
   with nested loops, four silver rotor caps in a row over a row of silver paddles, the thumb hook's cork over the
   bell pipe and the big flared bell on the right, about a quarter of the length across. Against TRUMPET in its ball
   it is longer in the wrap, deeper, with a bigger bell and round caps instead of three upright pistons, so the two
   read apart. It lies at TRUMPET's angle and facing (mouthpiece left, bell right, lead pipe and caps to the camera).
