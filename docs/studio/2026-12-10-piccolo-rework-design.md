# Piccolo rework: design

The sixth fighter of the fighter-by-fighter rework, after the Tuba, the Euphonium, the Flute, the French Horn and
the Violin, done the Horn's way: first the standard attack alone, then the specials. Aedan picked the attack on
the round 1 page (2026-12-09 23:39Z: "PA2"). He turned down the first specials page because the moves were too
close to the standard attack (2026-12-10 00:13Z). He said specials only need to share the instrument's theme, and
asked for more glass ideas. From the second page he picked two (00:39Z: "PT4 PO5") and gave his own idea for the
third: "the entire floor turns to glass and cracks. Over the course of a beat, the cracks light up from one corner
to another and damage above them. Then, all the shard of glass of the floor break and pop up, stunning the enemy".
That idea was built as the try-out PG6. After the first clip he asked for the floor to "crack like real glass",
with the light inside the cracks rather than across the whole floor (00:52Z), and it was rebuilt that way. Then he
asked for it to be "much more dramatic", with cracks in the open spots too (01:12Z). Every pick is a working try-out in the real engine that has been watched as
a real fight clip with sound, so this design is short. It says which try-outs become the real Piccolo and what
changes on the way.

## What the Piccolo becomes

- **Standard attack: the bank shot (PA2).** The Piccolo is the smallest and highest voice, so it never fires
  straight at the enemy. It reads a rope and banks its note off it. While it aims for a beat, the line of the
  shot is drawn on the floor, and the line locks at 0.6 of the beat. Then a needle of sound leaves at 18 units a
  second, passes through the enemy for 65, throws them into the rope for 25 more, and can bounce up to three
  times. Between shots it keeps its distance and finds an angle.
- **TRILL: birdsong (PT4).** The piccolo is the band's bird. It lets go six small birds of light that circle the
  enemy for six beats. Every half beat one bird dives at where the enemy is heading, for 10 and a small shove.
  The Piccolo keeps banking shots while the birds work. A sharp change of direction makes a dive miss.
- **OVER THE BAND: echo canon (PO5).** It stands and plays four notes, one a beat. Each note is a ring of sound
  across the ring, and every rope sends each note back as a ring of its own, so the ring fills with crossing
  rings. Each ring that passes the enemy hits once for 3.5. It is light, but up to twenty rings can land.
- **GLASS SHATTER: the shattered floor (PG6, Aedan's idea).** This is the low-health move. Three blows strike the
  floor, which is now a pane of glass. The first lands under the enemy, the next across from it, and the last off
  to one side. The floor cracks the way real glass does, over a beat and a half:
  - From each blow, nearly straight spokes run out. They kink and fork now and then.
  - Short straight cracks join the spokes into rings, close together near the blow and sparse further out.
  - A crack stops where it meets one already there. This is why the later blows' cracks end on the first blow's.
  - Where the floor is still whole, more cracks run in from the nearest crack and on through the open glass. This
    goes on until no spot, corners included, is more than half a unit from a crack.

  Then, over one beat, light runs **through the cracks alone**, from the corner nearest the Piccolo to the far
  corner. The floor itself does not light up. Where the light has just passed, a crack burns anyone on it for 8.
  It burns for a third of a beat, at most once every 0.12 s. The cracks keep glowing gold and pulse for half a
  beat more. Then every shard of the floor breaks and pops up into the air: 50 damage and a stun of a beat and a
  quarter. The enemy is always on the floor, so only a held enemy escapes the break. The Piccolo stands and plays
  through the whole move.

The looks and sound are the ones in the clips:
- **Bank shot:** the aim line on the floor, then the needle and its trail, rope hits and lamps.
- **Birdsong:** wings beating in warm and ice light, white streaks for the dives, sparks on each peck. Bird calls
  played on the piccolo.
- **Echo canon:** a warm ring for each note and ice rings coming back off the ropes, the ropes twanging and the
  floor lit under each ring. A real canon: each echo is played quieter, exactly when its ring arrives.
- **Shattered floor:**
  - Picture, the blows: each blow is a flash and two shock rings, with glass spat up out of it. The ring shakes
    and all four ropes jump, and a white crush is left in the glass.
  - Picture, the cracks: they race out as white-hot streaks that spit sparks, and leave white hairlines with a
    faint ice edge, the glass bending the light.
  - Picture, the light: it is gold and runs inside the cracks only, with a white-hot, sparking head racing along
    each crack. It lights the fighters gold as it passes them, and anyone a crack burns gets a zap.
  - Picture, before the break: the cracks pulse brighter and brighter, light spits up out of them, and the ring
    shudders harder each eighth of a beat.
  - Picture, the break: a white blink, the cracks flaring, and a shock ring tearing across the floor. The ring
    shakes hard and the ropes jump. 240 spinning shards, taken from along the cracks, pop up high and glint as
    they turn. The floor shows torn away beneath them, and shards circle over the stunned enemy.
  - Sound: a deep boom, a crash and a high note for each blow. Glass crackles as it breaks, and eight notes climb
    as the light runs. Then the top note and the one under it are trilled, louder and louder, with a low shudder
    under it, until the floor gives way with a long crash, a sub-thump and the top note in two octaves.

## How it is built

- The reworked Piccolo is **form 2**. Fights made before it keep their own rules and replay exactly as they did.
  New fights in the app get form 2 once this merges.
- The picked try-outs move from the workbench into the Piccolo's own brain, look and sound files:
  - PA2 comes from `brain/piccolo.rs` and `fighters/piccolo/lab.rs`.
  - PT4, PO5 and PG6 come from `brain/piccolo2b.rs` and `lab2b.rs`.
  - The sounds come from `sound_lab.rs` and `sound_lab2.rs`.
  - The projectile kinds the picks use stay. Kinds 3 to 8 from the first specials page do not.
- These are removed for form 2:
  - the try-out switches (the `lab` codes)
  - the other five attacks of round 1
  - every special that was not picked (PT1-3, PT5-6, PO1-4, PO6, PG1-5)
  - today's Piccolo attack
- The clip tool, the stage directions and the shared effects kit stay.
- **Names.** TRILL, OVER THE BAND and GLASS SHATTER keep their names. The three descriptions in the app are
  rewritten to say what the moves now do.

Approaches considered:
1. Promote the try-out code as it is and strip the switches.
2. Rewrite the Piccolo from scratch against this design.
3. Leave it behind the `lab` rule.

Chosen: 1, as for the five fighters before. It is the code Aedan watched, so the merged Piccolo looks and plays
like the clips. Option 2 risks drifting from what was picked, and option 3 leaves a test switch in real fights.

## Re-balance (ground rule GH5)

Today's Piccolo wins 0 of 60 even fights against the six test rivals (Trumpet, French Horn, Violin, Bass Drum,
Clarinet and Harp). The bank shot alone wins 40. The picked set together (PA2 with PT4, PO5 and PG6) also wins 40
of 60:
- Trumpet, Violin, Bass Drum and Harp: 10 of 10 each
- French Horn and Clarinet: 0 each
- Average fight: 32 s

In the set's fights, birdsong comes 3.7 times a fight and the canon 2.3. The shattered floor fired in about one
fight in four. When it was set to fire, it came 1.35 times a fight, burned about twice each go, and its break
caught the enemy 93% of the time.

After the build, the damage numbers are tuned until it wins between 35% and 65% of its fights against the whole
roster (`ballfight pairs --only PICCOLO`). This is the rule the earlier builds followed. The French Horn and the
Clarinet beating it every time is the thing to look at first: the build reports why, and what the tuning changes
there.

## Checks

- An old Piccolo fight replays to the same result as before.
- Form 2 tests:
  - The bank shot aims for a beat, locks at 0.6, flies at 18, passes through for 65 and adds 25 for the rope.
  - Birdsong lasts six beats with one dive every half beat, and each peck does 10.
  - The canon plays four notes, and each ring and echo hits at most once for 3.5.
  - The shattered floor comes only at low health. Cracks burn only after the light has run through them and only
    for a third of a beat. A crack stops where it meets another. The break comes three beats after the call, does 50 and stuns a beat and a quarter.
- `ballfight specials --only PICCOLO` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests run before the merge.

## Not in this build

No install. No other fighter changes.
