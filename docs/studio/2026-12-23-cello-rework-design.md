# The Cello reworked: WILLIAM TELL (form 2), 2026-12-23

One of the ten Boxing reworks Aedan asked for on 2026-12-23 ("Do the same process that was used for the recent batch of
10 new fighters", no pick rounds, merge only on Aedan's okay). Five designers worked in three rounds, fifteen kits, one
vote: all five chose this one, three had come to it on their own. A fresh critic then took it apart.

**The idea.** A cello has a bow, so it is an archer, and Rossini's William Tell overture opens with five solo cellos. An
apple sits on the enemy's head. The Cello aims at the apple. It hits the enemy. Every time. Nobody ever says whether it is
a bad shot or a liar.

## What holds for the whole fight

1. Nothing touches the fruit before the low special, not even on a miss.
2. It owns ONE arrow. After every shot it has to go and pull it out again.
3. The "feather" in its green hat is a red and cream fletching: the second arrow, in plain sight from the first picture.
   Nobody mentions it.
4. The crosshair shakes on the FRUIT, all fight long. Only once it does not.
5. It never says a word (the owner's rule of Dec 23: fighters do not speak in their attacks). What it thinks of a shot, its
   hat shows: it hides under it, looks the other way and whistles, or lifts it to the enemy; on a miss the hat jumps and
   turns right round. Only blows make letters (SMACK!, WHACK!), and the scoreboard (BULLSEYE!).
6. The bow is a cello bow (black frog with a pearl eye at one end, pointed tip at the other, flat cream hair) bent like an
   archer's. Drawing it is one long low note, and the note is cut dead before the shot.
7. The galop is not heard before the low special.
8. Nothing falls into two halves before the low special.

## The moves

- **HOLD STILL** (standard). Beat 0 the spike goes into the floor and the bow opens; the enemy is slowed; beat 1½ the note
  stops, the line locks, nothing moves; beat 2 THUNK, the arrow is in the enemy and takes it along. A rope within its
  flight: it hangs there, nailed, until the Cello comes and pulls the arrow out (beat 4). No rope: it runs about with the
  arrow in it and the Cello hanging on the other end (beat 5 or 6). Pulling it out throws the two apart, which makes room
  for the next shot. The fruit grows with every second arrow (apple, pineapple, watermelon) so the shot gets easier and
  easier. By themselves: NAILED, RUNAWAY, IT WENT UP (a solid hit while it draws; the arrow comes down again, one time in
  four on its own hat), WITH THE WOOD (too close: two knocks with the stick), the miss (the fruit hangs in the air, looks
  down, drops, hops back on), the sixth arrow blindfolded.
- **LOVE AT FIRST SHOT** (level 2, 8 beats). A heart on the point of the arrow, from the hip. The enemy falls in love with a
  corner post. It is slapped off (SMACK), bounces off (BONK), and the third time the post leans out of the way and it flies
  over the corner. It climbs back in; its heart cracks and drops on its head. Miss: the post is the one in love, and kisses
  whoever is nearer.
- **TAKE A BOW** (level 3, 8 to 12 beats). It throws its bow up out of the picture and tips over, a bow. The crowd bows, and
  stays down. The enemy does not. The bow comes back wider than the ring and rolls it into the corners, down-bow, up-bow,
  until it has learned: it bows, the bow passes over its head, silence, it stands up, proud. Nobody else does. WHACK. Miss:
  the Cello stands up to see why.
- **LAST TRY, HONEST** (once below 250 HP, 19 beats). The smallest apple of the fight, plip. It swells, three thumps, until
  nobody could miss it and the enemy lies flat under it. The Cello leans out over the ropes behind the biggest bow it has;
  five cellos on one note; nothing. The scoreboard says BULLSEYE! The galop at last, the crowd is up, the enemy hops about
  unhurt, the board turns to 1. The music stops, one step before its tune climbs, for a whole bar. The crosshair slides off the apple, down, on
  to the enemy, and stands dead still. The feather comes out of the hat: it is an arrow, held up for all to see. Then the
  three notes the tune still owes: DUM, the arrow. DUM, the far corner. DUM, the two halves clap
  shut on it. The Cello lifts its hat. From then on the fruit is a cherry.
- **Win:** it bites into the apple, the worm too, the galop's last three notes, the tally stays (0/8; 1/8 if
  the low special hit). **Loss:** the string
  snaps, the bow goes straight (a cello bow again), the hat falls, the fruit rolls over and plops on its own head.

## Facts

The overture was first heard in Paris in 1829 and begins with five solo cellos. The hat on a pole and the hidden second
arrow are the legend. Tell shot a crossbow: no text may say he used a bow.

## The numbers and the events

The engine is `bf_sim::brain::cello` (`cello.rs`, `cello/{love,bow,last}.rs`); every event and its fields stand at the top of
those four files. The roster keeps the names of form 1 (VIBRATO, PRELUDE, SWAN SONG); `bf_core::roster::shown_move` shows the
new ones.
