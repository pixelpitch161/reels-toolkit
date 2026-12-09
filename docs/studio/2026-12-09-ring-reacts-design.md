# Momentum bar, the ring reacts, final stretch lift (design, 2026-12-09)

Aedan's picks from the growth idea page (https://claude.ai/artifact/KysMXVwb2jucPQeup834TD, round 2): **F13 momentum
bar, F25 the ring reacts, F30 final stretch lift.** Why: more of the fight's swings readable with the sound off, and a
finish that feels like it builds.

## What gets built

All three are picture-only (the fight, its seed search and its sound are untouched) and ride the bold hit effects:
they draw when the fight has the bold effects and `picture.hit_fx` is not false, which is every fight the app makes.
No new fight-file key and no new switch. New code in `bf-picture/src/bold/arena_fx.rs`.

**F13 momentum bar.** A thin tug-of-war bar (3 px plus outline) just above the HUD, across the full width of the two
HP bars: the left part in the left fighter's colour, the right part in the right fighter's, a white marker where they
meet. The marker leans toward whoever has more HP: lean = tanh(HP gap / 6 engine HP), so a 60-HP gap of 1000 shown
leans it about three quarters and a couple of hits already move it (Aedan's change of 2026-12-09: the first build leaned
on damage dealt in the last 3.5 s, which did not read to viewers; the HP lean shows lead changes and comebacks).
Smoothed over 0.3 s so it slides instead of jumping. In the middle when HP is level. Shown from FIGHT! to the K.O.
The leader's side brightens a little once the lean is strong.

**F25 the ring reacts.** Shocks are the heavy hits (6+ HP, the same ones that jolt the camera) and the rework's rope
slams.
- Corner posts shake: a quick decaying wobble of about 1 to 2 px, strongest on the post nearest the shock.
- LED boards dent: the boards nearest the shock buckle (go dark with a bent top edge in the hitter's colour) and the
  buckle runs outward along the boards for about 0.3 s, then they flicker back.
- The front row ducks: people in the first two rows drop and stop cheering while a ball is close to the ropes on their
  side.

**F30 final stretch lift.** For the last 2 bars before the K.O. (the same window in which the music already brings
every layer in, "final exchange"):
- The whole crowd jumps on every beat, arms go up, more phones come out.
- The LED chase runs at double speed and the boards glow brighter on the beat.
- Music: unchanged. The arrangement already steps up in exactly this window (all layers in for the final exchange),
  so the picture now matches what the music does.

## My calls
- Gated on the bold hit effects instead of a new key: they are the same family of reactive extras.
- "Huge hits" = heavy hits (6+ HP, about one a fight) plus rope slams, so the ring reacts a few times a fight and
  never on every tap.
- No white flashes, no level changes, no higher notes.
- Classic fights and every older reference picture stay byte-exact.

## Approaches considered
- Momentum from HP lead instead of recent damage: first rejected, then chosen by Aedan after the first build (see F13); the HP bars already show the lead; momentum shows who is
  on a run.
- A music change for F30 (extra percussion or a crowd stomp): left out, the final exchange already adds every layer
  and A4 (crowd stomp-clap) was not picked.
