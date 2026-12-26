# Voice Engine 2: how a note can be played

For Aedan's composition system. A Voice Engine 2 instrument is asked for a note with a **`Play`**
(`bf-sound/src/voice/engine2/play.rs`): the pitch and length, plus everything a player does with one note. A part asks
with `MusicCtx::note_played(voice, &play, cap)`. Under Classic, or for a voice that is not on Voice Engine 2 yet, the
same call plays the voice's ordinary note and leaves the rest of the `Play` aside, so asking never breaks anything.

Every instrument can play every one of its techniques (Aedan, 2026-11-26): what is one note's business is asked for in
its `Play`; what is notes in a row (trills, runs, repeated notes, glissandos, clusters, a pedal changed between
chords) is the composition system's, made of single notes. An instrument takes what it can do and ignores the rest: a
piano has no vibrato, an organ no accent by touch. Since stage 1b the piano is the struck-string engine (Aedan's pick
P16) and the organ the pipe engine (O8); since stage 2 the acoustic guitar, electric guitar, bass guitar, ukulele and
harp are the plucked-string engine (A6, E2, B3, U6, H3); since stage 3 the violin, viola, cello, contrabass and
octobass are the bowed-string engine (Vn3, Va3, Vc1, Cb1, Oc2); since stage 4 the soprano, alto, tenor and bari
saxophones, the clarinet, bass clarinet and contrabass clarinet, the oboe, the bassoon and contrabassoon, the bagpipes
and the accordion are the reed engine (Ss2, As2, Ts2, Bs2, Cl1, Bc1, Cc1, Ob1, Bn1, Cf2, Bp1, Ac1). The winds (reeds,
brass and flutes) share one set of ways to play (below, "The winds' ways"); each wind family's table comes with its
engine. Since stage 6a the marimba is the struck-body engine (Ma1; Mc since stage 6e), and since 2026-12-22 the
glockenspiel (Gk1) and the vibraphone (Vb1); the bars and drums share the strikers' ways (below). The snare drum, the
bass drum, the DRUMS kit and the timpani keep the sound they have today
(Aedan, 2026-12-01), and since stage 6d play every technique on it (below, "Today's drums").

The engines work one note at a time at any sample rate, so the same notes could later be played by a plugin.

## The fields

| Field | In plain words | Piano | Organ |
|---|---|---|---|
| `midi` | Which note (60 is middle C; a fraction is between two keys). | yes | yes (under G2 on the pedal board) |
| `dur` | How long the key is held, in seconds. The note rings on after it as the instrument does. | yes: the dampers land when the key comes up (the top keys from F6 have none, as on a real piano) | yes: the pipes stop quickly |
| `vel` | How hard, 0 to 1. | strength: the hammer's speed, harder is louder and brighter | how loud only (a pipe sounds the same however the key goes down) |
| `accent` | An accent on top of `vel`, 0 to 1. | a harder strike (up to 0.12 more strength) | the pipes speak quicker, with more of their start's chiff |
| `slur_from` | Join this note to the one before without a new start. | no (a piano always strikes) | no |
| `bend` | Slide the pitch: a bend, a fall, a doit. | no | no |
| `scoop` | Start the note off its pitch and slide onto it. | no | no |
| `swell` | A change over the note's start, from one value to another (0 to 1). | no | the crescendo: the stops come in, in the order a builder adds them, from the softest towards the full set |
| `vibrato` | A wobble, so many cents, so many times a second. | no | the tremulant: the wind shakes the level and a hair of the pitch (0.25 dB and 0.4 cents for every cent asked) |
| `pedals` | The piano's three pedals (below). | yes | no |
| `mute` | `Open`, `Muted`, `Choked`, `Clipped`. | `Muted`: damped by hand on the strings (short, dull); `Choked`, `Clipped`: the dampers land twice as hard | `Choked`, `Clipped`: the quickest stop |
| `together` | How many notes start at once, this one included. | no | a chord of 3 or more sags a hair in pitch, as the wind does under a big chord |
| `technique` | `Normal`, `Harmonic(n)`, `Plucked`. | `Harmonic(n)`: the string touched at 1/n as it is struck (2 sounds an octave up); `Plucked`: the string pulled by a finger inside the piano | no |
| `stops` | The organ's registration (below). | no | yes; none asked is the grand chorus Aedan picked |
| `register` | An accordion's register: which banks of reeds sound. | no | no |
| `expression` | A volume pedal over the note, 0 shut to 1 open, with no new start. | no | the swell box: shut is 24 dB quieter and much darker |
| `position` | Where a plucked string is plucked, as a part of the string from the bridge (0.5 the middle); on a struck bar or head, where it is struck, 0 the centre to 1 the edge. | no | no |
| `string` | Which string a fretted note is played on, from 0 (a guitar's low E, a ukulele's high G). | no | no |
| `mallet` | What a bar, a drum or a cymbal is struck with (yarn, rubber, plastic, brass, felt, a beater, a stick, a brush, the hand); none is the player's usual. | no | no |

The plucked strings take `midi`, `dur`, `vel`, `accent`, `slur_from`, `bend`, `vibrato`, `mute`, `technique`,
`position` and `string` (below); the rest they leave aside. The bowed strings take those and `swell`, `expression`
and `tie` (below), `position` there being where the bow sits and `string` counted from the lowest string. The reeds
take `midi`, `dur`, `vel`, `accent`, `slur_from`, `tie`, `bend`, `scoop`, `swell`, `vibrato`, `mute` (the tongue
stops), `technique` and, on the accordion, `register` (below).

`Play::plain(midi, dur, vel)` is a note with none of the extras: open, on its own, no pedal, the organ's own stops.

## The piano's techniques

| Technique | Ask for it with | What it does |
|---|---|---|
| Strength | `vel` | a slow hammer is soft and round; a fast one squeezes the felt and is louder and brighter |
| Accent | `accent` | a harder strike on top of the strength |
| Staccato, legato | `dur` | the dampers land when the key comes up, over about 20 ms |
| Sustain pedal | `pedals.sustain = 1.0` | the dampers stay off: the note rings on and the strings around it ring along softly |
| Half pedal | `pedals.sustain` between 0 and 0.9 | the dampers only touch the strings: the note dies between damped and held |
| Pedal up at a moment | `pedals.lift = Some(s)` | the sustain and middle pedals come up `s` seconds into the note, and the dampers land then |
| Soft pedal (una corda) | `pedals.soft = true` | one string fewer struck, with softer felt: quieter and darker |
| Middle pedal (sostenuto) | `pedals.sostenuto = true` | this note's dampers stay up, the other strings stay quiet (no ring-along) |
| Damped by hand | `mute = Muted` | a hand on the strings: a short, dull note |
| Choked | `mute = Choked` or `Clipped` | the dampers land twice as hard |
| Harmonic | `technique = Harmonic(n)` | the string touched at 1/n of its length: only every n-th overtone rings on (2 an octave up, 3 an octave and a fifth) |
| Plucked inside | `technique = Plucked` | the string pulled aside and let go: no hammer's knock, a softer, rounder start |

Trills, runs, repeated notes, glissandos and clusters are the composition system's, as single notes (a key's repeats
already take turns among three slightly different strikes).

## The organ's techniques

| Technique | Ask for it with | What it does |
|---|---|---|
| Registration | `stops` | which stops sound; `Stops::of(manual, pedal)` names them, and there are ready sets (below) |
| Couplers | `stops.sub`, `stops.octave` | every manual note also an octave under, or over |
| Crescendo | `swell` | the stops come in over the note's start, in a builder's order |
| Swell box | `expression` | a volume pedal: quieter and darker shut |
| Tremulant | `vibrato` | the wind shakes |
| Accent | `accent` | the pipes speak quicker and with more chiff |
| Short stop | `mute = Clipped` | as short as the pipes go |
| Big chord | `together` | the wind sags a hair |

The stops: manual Praestant 16', Bourdon 16', Principal 8', Gedackt 8', Salicional 8', Voix celeste 8', Octave 4',
Rohrflute 4', Quint 2 2/3', Superoctave 2', Mixture IV, Cymbal III, Trumpet 8', Oboe 8'; pedal Subbass 16',
Octavebass 8', Choralbass 4', Posaune 16'. Ready sets: `soft` (a stopped flute), `flutes`, `strings` (the celeste
beating gently), `principal`, `chorus` (8' to the mixture), `grand` (the chorus with the 16' stops, O8 as picked),
`full` (with the cymbal and the reeds), `trumpet` (a trumpet solo over a flute), `oboe`.

## The plucked strings' techniques

ACOUSTIC, ELECTRIC, BASS GUITAR, UKULELE and HARP. A plain note is the instrument's own way: the electric and the bass
with a pick, the rest with the fingers.

| Technique | Ask for it with | What it does |
|---|---|---|
| Strength | `vel` | louder, and a touch brighter (the string leaves a harder pluck sooner) |
| Accent | `accent` | a harder pluck on top of the strength |
| Let ring, staccato | `dur` | the fretting finger lifts (or the hand damps) when the note is let go; a harp's strings ring on unless damped |
| Fingers, pick, nails, thumb | `technique = Fingers`, `Picked`, `Nails`, `Thumb` | the flesh is round, a pick sharp and bright with a click, nails crisp, the thumb deep and soft |
| Pluck point | `position` | near the bridge (0.05) thin and bright (sul ponticello, a harp's pres de la table); over the neck (0.4) round (sul tasto) |
| Which string | `string` | the same note higher up a lower string: rounder |
| Slap, pop | `technique = Slap`, `Pop` | the bass's thumb struck over the last frets, the finger snapping a string on the frets: a bright knock, a crack |
| Tapping | `technique = Tapped` | a fingertip hammered onto the fret, no pluck: softer, rounder |
| Hammer-on, pull-off | `technique = Hammer` with `slur_from` | no new pluck: the pitch changes at once, the string still ringing |
| Slide | `slur_from` | no new pluck: the string slides from that pitch to this one over 60 ms |
| Bend, scoop, fall | `bend` | the pitch pushed up (or down) by so many cents, starting at a moment, over a time; a bend let down is the bent pitch as both the note and `slur_from`, with a bend down from it |
| Vibrato | `vibrato` | the fretting finger rocks the pitch, growing in over a quarter second |
| Harmonic | `technique = Harmonic(n)` | the string touched at 1/n: only every n-th overtone rings (2 an octave up) |
| Pinch harmonic | `technique = PinchHarmonic` | the pick and the thumb's edge together: a high overtone squeals out (with the electric's amp) |
| Palm mute, etouffe | `mute = Muted` | the side of the hand on the strings by the bridge: short and dull (the chug); a harp's string damped by the palm |
| Dead note, chunk | `mute = Choked` | the string muted by the fretting hand: a short, pitchless thud |
| As short as it goes | `mute = Clipped` | let go at once |

Strums, rolled chords, tremolo picking, trills, glissandos and a harp's bisbigliando are the composition system's,
made of single notes (a strum is the chord's notes a few milliseconds apart, low to high going down). The electric's
and the bass's amps play on the fighter's whole part, so a chord's notes distort together, as on a real amp.

## The bowed strings' techniques

VIOLIN, VIOLA, CELLO, CONTRABASS and OCTOBASS. A plain note is bowed (détaché); on the contrabass and the octobass a
plain note under half a second is plucked, as an orchestra's bass plays a walking line, and `Arco` bows it whatever its
length.

| Technique | Ask for it with | What it does |
|---|---|---|
| Strength | `vel` | the bow's speed and weight together: louder, with the same overtone balance (no darker) |
| Accent | `accent` | a bitten start: more speed and weight at once, settling on the note within about 30 ms; a strong accent starts quicker |
| Détaché, legato | `dur` | the bow lifts after the note and the string rings on freely until the finger lifts (an open string until it dies away) |
| Slur | `slur_from` | the bow keeps moving: no new start, the finger moving to the new note in a few milliseconds |
| Tie, slur on | `tie` | this note hands over to the next instead of stopping (the next comes with `slur_from` set to this pitch) |
| Portamento | `slur_from` with a `bend` of 0 cents | the finger slides from the note before over the bend's `over` seconds |
| Bend, scoop, fall | `bend` | the finger slides the pitch so many cents, from a moment, over a time |
| Martelé | `technique = Martele` | a hammered stroke: a strong accent, and the bow stopped on the string at the note's end (its weight let off with its speed) |
| Spiccato | `technique = Spiccato` | the bow dropped onto the string and bouncing off: a short, light note that rings on free |
| Tremolo | `technique = Tremolo` | the bow back and forth 14 times a second all through the note |
| Col legno battuto | `technique = ColLegno` | the string struck with the bow's wood: a dry tick with a ghost of the note |
| Col legno tratto | `technique = ColLegnoTratto` | drawn with the wood: a thin, airy, whistling bowed note |
| Sul ponticello, sul tasto | `position` | where the bow sits, as a part of the string from the bridge (0.02 to 0.3): by the bridge glassy and thin (a lighter, slower bow, as a player does there), over the fingerboard soft and sweet; none is the instrument's own spot |
| Harmonic | `technique = Harmonic(n)` | the string touched lightly at 1/n: the n-th overtone sounds, the fundamental gone (2 an octave up, 3 an octave and a fifth) |
| Con sordino | `mute = Muted` | a mute on the bridge: darker and veiled, a little quieter |
| Pizzicato | `technique = Pizzicato` | plucked by the finger, dying away |
| Snap pizzicato | `technique = SnapPizz` | pulled up and let slap back onto the fingerboard: louder, with a crack |
| Left-hand pizzicato | `technique = LeftHandPizz` | plucked by the stopping hand: softer and thinner |
| Slap | `technique = Slap` | the basses' slap: the string pulled and let hit the fingerboard, a clack with the note |
| Vibrato | `vibrato` | the finger rocks the pitch, so many cents, so many times a second, coming in after `wait`; `None` is the player's own (the violin 24 cents at 5 Hz, the octobass 12 at 4.6), a vibrato of 0 cents none at all |
| Swell, expression | `swell`, `expression` | the bow's speed and weight change over the note: a crescendo, a diminuendo |
| Choked | `mute = Choked` | the hand damps the string as the bow leaves |
| As short as it goes | `mute = Clipped` | a stroke of 60 ms at the most, the bow stopped on the string |
| Which string | `string` | counted from the lowest (0 is the violin's G, the cello's C); the same note higher up a lower string is a heavier string, stopped: fuller and more covered; none, or a string tuned over the note, the highest string that has it |

Double stops and chords are several notes at once (one `Play` each). Trills, runs, glissandos of notes, sautillé and
ricochet runs are the composition system's, made of single notes; a note's repeats already take turns among three
slightly different bows.

## The reeds' techniques

SOPRANO SAX, ALTO SAX, TENOR SAX, BARI SAX, CLARINET, BASS CLARINET, CONTRABASS CLARINET, OBOE, BASSOON,
CONTRABASSOON, BAGPIPES and ACCORDION, asked with the winds' ways (below). A plain note is tongued; on the BAGPIPES a
plain note has the piper's high-G grace in front of it (high A before a high G), as the bag never stops the air and the
tongue never touches the reed.

| Technique | Ask for it with | What it does |
|---|---|---|
| Strength | `vel` | the breath: louder and brighter (more of the reed's beating) |
| Accent | `accent` | more breath at the start and more loudness at the bell, settling in about 70 ms |
| Tongued start | `technique = Normal` | the tongue leaves the reed: the breath held behind it pushes in and the reed swings a little wider for a few cycles |
| "k" tongue (double, triple tonguing) | `technique = BackTongue` | a softer, slower release than the "t" (its notes in a row are the composition system's) |
| Soft "d" tongue | `technique = SoftTongue` | a gentle release and a gentle stop, for a tongued legato |
| Breath start | `technique = Breath` | no tongue: the breath builds the note, with more air heard at first |
| Key click | `technique = KeyClick` | the keys slapped shut with no breath: a small pitched pop of the tube, no tone |
| Slur | `slur_from` (and `tie` on the note before) | one breath: the fingers move, no new start; across registers each resonance hands on its swing |
| Smear, glide | `slur_from` with a `bend` of 0 cents | the pitch glides from the note before over the bend's `over` seconds |
| Bend | `bend` | the lip slides the pitch so many cents, from `at`, over `over` (the ear lets go meanwhile) |
| Fall, doit | `bend` from the note's end (`at` = `dur`) | the pitch drops (or rises) as the breath goes, over `over` |
| Scoop | `scoop` | starts so many cents off (under it when negative), stays `at`, reaches the note over `over` |
| Swell, sforzando | `swell` | the breath changes over the note (a sforzando: an accent with a swell from 1 down) |
| Vibrato | `vibrato` | the jaw rocks the pitch, so many cents, so many times a second, coming in after `wait` and growing over 0.3 s (held to 400 cents and 20 Hz); `None` is the player's own (the saxophones 15 to 18 cents at 4.8 to 5.8 Hz, the oboe 16 at 5.4, the bass oboe 17 at 4.7, the bassoons 15 and 12; the clarinets, the bagpipe and the accordion none), 0 cents none at all |
| Tongue stop, staccato | `mute = Choked` or `Clipped` | the tongue lands back on the reed at the note's end |
| Growl | `technique = Growl` | the throat growls into the tone: a rough buzz (97 Hz) through the breath |
| Hummed note | `technique = Sung(n)` | the voice hums n semitones from the note into the instrument, beating against it |
| Flutter tongue | `technique = Flutter` | the tongue rolls an "r" against the reed, 26 times a second |
| Subtone | `technique = Subtone` | the lip damps the reed: soft, breathy and dark, started by the breath |
| Slap tongue | `technique = Slap` | the tongue pulls the reed off and lets it snap back: a pop, then the note |
| Air tone | `technique = AirTone` | breath through the instrument, the reed hardly sounding (on the accordion the air button: the bellows with no reed) |
| Register, harmonic | `technique = Harmonic(n)` | the note on the tube's n-th resonance (a clarinet's 1, 3, 5; a saxophone's 1, 2, 3) |
| Shake | `technique = Shake` | a wide, quick lip shake (70 cents at 7 Hz) |
| Grace notes, drones (BAGPIPES) | a plain note; `slur_from` for none; `register = Bass` for the drones | the high-G grace before a plain note, none on a slurred one; the drones (two tenors on A3, a bass on A2, struck in one after the other) as one note held as long as asked |
| Registers (ACCORDION) | `register` | `One` one reed, `Two` two (one 9 cents sharp), `Musette` three (14 cents either way), `Low` an octave down, `Octave` the bandoneon's two octaves, `Master` all five; the bass side's `Bass` button (the note and two octaves over) and `Chord` button; none asked is the musette |
| Bellows shake (ACCORDION) | `technique = Tremolo` | the bellows shaken 7 times a second |
| Bend, wobble (ACCORDION) | `bend`, `vibrato` | the bellows pushed for a bend; a vibrato is the bellows' wobble of the level (its cents over 100 the share of the level that swings, at most 0.6) |

ALTO CLARINET (Acl1) plays every clarinet technique above, with a light vibrato of its own (7 cents at 4.8 Hz), its
growl on the root and its slaps under its fighter's WHACKs.

CONTRA-ALTO CLARINET (Ca1) plays every clarinet technique above: no vibrato unless asked for, its harmonics the odd ones
(`Harmonic(3)`, `Harmonic(5)`), its slap the short notes once a fight has warmed up.

BASS OBOE (Hb1) plays every double reed's technique above (no subtone or slap: it has no single reed to damp or slap):
its own vibrato is slow (4.7 Hz) and waits 0.34 s, so its sheet asks for no other; its long tune notes start with the
soft tongue. Its top F is slow to speak when very soft (0.4 s at a strength of 0.05, 0.1 s from 0.25).

BASS SAX (Bx1) plays every saxophone technique above: its vibrato 14 cents at 4.3 Hz, its growl's buzz at 82 Hz, its
harmonics (`Harmonic(2)`, `Harmonic(3)`) the altissimo.

SARRUSOPHONE (Sr1) plays every row above but the bagpipe's and the accordion's own. It is a double reed, but it is
also played with a single-reed mouthpiece, and Sidney Bechet slapped, smeared and growled on it in 1924, so it has the
saxophones' slap tongue, smear and subtone too. What is its own:

| Technique | Ask for it with | On the SARRUSOPHONE |
|---|---|---|
| Strength | `vel` | a round, dark tone when soft, a brassy roar when hard: the lip opens and the wave leans over in the metal cone (its 2 to 5 kHz rise by about 12 dB from the softest to the loudest) |
| Tongued start | `technique = Normal` | speaks at once even at the bottom, and opens over the first quarter of a second as a half-holed bassoon note does, hollow first |
| Growl | `technique = Growl` | the throat at 74 Hz |
| Honk | `technique = Growl` with `accent` 1, `vel` 1 and a `scoop` from 100 to 200 cents under over 0.07 s | one bark; a `bend` of -600 cents near its end makes it drop |
| Roar | `technique = Growl` with a `swell` from 0.25 to 1.15 | the growl opening up, held on a low note |
| Vibrato | `vibrato` | none asked: the jaw's, 15 cents at 5 Hz; the lip's is narrower and slower (12 cents at 4 Hz) |
| Register, harmonic | `technique = Harmonic(n)` | its own fingering is the 1st resonance up to MIDI 40, the 2nd up to 52, the 3rd above |
| Two notes at once (a multiphonic) | `technique = Sung(n)` | the voice hums n semitones from the note; a whole chord is several notes at once, the composition system's |
| Mutes | `mute` | none taken (as on a saxophone most of the sound leaves by the open holes, so a mute in the bell would do little): any mute but the tongue's own stops, `Choked` and `Clipped`, plays the open horn |

Trills, runs, repeated tonguing, a rip and multiphonics in a row are the composition system's, made of single notes;
a note's repeats already take turns among three slightly different takes (the breath and the player's wander).

## The brass and flutes' techniques

The brass engine (TRUMPET, CORNET, FLUGELHORN, HORN, MELLOPHONE, TROMBONE, BASS TROMBONE, EUPHONIUM, TUBA, SOUSAPHONE,
CIMBASSO) and the flute engine (FLUTE, PICCOLO, BASS RECORDER, BASS FLUTE) take the winds' fields below; this is how
each sounds on them.

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain note | `Play::plain` | a tongued start ("t"): the tongue lets go, the breath rises with a little overshoot, the lips lock on their natural note (on the flutes the breath first, the tone growing out of it as the jet locks onto its resonance) |
| Strength | `vel` | the breath: louder is brighter, the blare (the wave steepening down the bore) growing on the loudest notes |
| Accent | `accent` | a quicker start, a bigger overshoot, a harder tongue |
| Sforzando | `swell` from over 1 (`from`: how far over, `to`: where it falls back, `over`: how quickly) | the breath thrown in hard and dropped back (brass 1.5 to 0.45 in 0.12 s as the round played it, flutes 1.6 to 0.55) |
| Crescendo, diminuendo | `swell` from 1 or under | the breath over the note; `expression` a second swell on top |
| Double, triple tonguing | `technique = BackTongue` on the "k" notes | brass: a softer, slower back-of-the-tongue start played after its tongued note (the horn still ringing); flutes: as tongued, as the round's flute tongued them |
| Soft tongue, breath start | `technique = SoftTongue`, `Breath` | a "d": slower, no overshoot; no tongue: the breath swells in (the flutes' breathy "hoo") |
| Slur, lip slur | `slur_from`, `tie` on the note before | the note it slurs from plays for 0.2 s first, the lips carried across (re-set where they would land between natural notes); 12 ms join |
| Smear, glide, trombone slide | `slur_from` with a `bend` of 0 cents | the pitch glides over the bend's `over` |
| Scoop, fall, doit, bend | `scoop`, `bend` | the lips (and half-pressed valves past what the lips can pull) carry the pitch; a fall of over 150 cents dies away |
| Vibrato | `vibrato` | none asked: the player's own on notes of half a second or more (Tp1 5 cents, Tb1 4.8, Fl1 6 at 5.2 Hz, Pc1 5 at 5.8 Hz, Su1 none); 0 cents none |
| Tongue stop, shortest note | `mute = Choked`, `Clipped` | the breath cut in 5 ms; a note of 60 ms at most |
| Lip shake | `technique = Shake` | the lips flick to the next natural note up and back, 6.5 times a second, after 0.15 s |
| Flutter tongue | `technique = Flutter` | the tongue rolls an R: the air cut and let go about 24 times a second (the bass flute's wide jet 22, nearly shut each time) |
| Growl | `technique = Growl` | the player hums into the horn: a rough 92 Hz buzz in the breath under the note |
| Half valve | `technique = HalfValve` | the valves half down: a choked, nasal note a little flat (Fh1 0.55, the rest 0.6) |
| Natural note | `technique = Harmonic(n)` | brass: the n-th natural note, its fingering found to suit; flutes: the note fingered as the n-th harmonic of a lower one |
| Fingering | `string` | semitones the valves or slide lower the horn (0 open, the trombone's first position), 100 and over the double horn's other side |
| Mutes | `mute = Muted`/`Straight`, `Cup`, `Harmon`, `HarmonStem`, `Practice`, `StopMute` | each a filter with the round's level against the open horn (3 to 15 dB quieter on the trumpet) |
| Plunger | `mute = Plunger`, its opening `expression` (from, to, over) | closed with none; with one, opening from `from` to `to` over `over` and back (a wah every 2 x `over`) while the note holds |
| Stopped horn | `mute = Stopped` | the hand closing the bell: brassy and buzzing |
| Whistle tone, jet whistle | `technique = WhistleTone`, `JetWhistle` | flutes: a faint pure whistle on a high harmonic; a rush of air through the tube |
| Key clicks, air | `technique = KeyClick`, `AirTone` | flutes: the pads alone, pitched by the tube; the breath through the flute with no note |
| Tongue ram | `technique = Slap` | flutes: the tongue shut into the mouth hole: a dark thump of the stopped tube at the note asked for (fingered a seventh higher), odd harmonics only |
| Singing while playing | `technique = Sung(n)` | flutes: a hummed note n semitones from the played one, beating against it |

BASS RECORDER (Rc1, the flute engine as a duct flute, since the Bass Recorder's build of 2026-12-22) takes the flutes'
rows above, with these:

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain note | `Play::plain` | a "tu": a spit of air through the windway (the chiff, the tube's upper notes for 16 ms) and a push of held breath, then the round low tone; F3 speaks in 40 to 60 ms |
| Strength | `vel` | its edge is where the maker put it and no lip can turn on it, so more breath is hardly louder, a little sharper at the start and airier |
| Double tonguing | `technique = BackTongue` | a "k": half the chiff of the "t", so t-k-t-k is heard as a pair |
| Finger vibrato (flattement) | `technique = Flattement` | a finger shading the edge of a hole: 45 cents down and back 5 times a second, never over the note |
| Spat "t" (sputato) | `technique = Sputato` | almost only the consonant: a hard chiff and 28 ms of note |
| Squeak | `technique = Harmonic(5)`, a `scoop` up into it | the low note overblown to a high one of the tube's |
| Shading off | `bend` of 0 cents with `slur_from`; `bend` | the fingers slid off the holes one by one, not in steps |

A lip shake and a growl need lips or a reed: on a recorder they are the plain note (its player sings into it instead,
`Sung(n)`).

A brass note over the player's reliable top (MELLOPHONE 81, EUPHONIUM 72, SOUSAPHONE 56, OPHICLEIDE and BARITONE HORN
72, BASS TROMBONE 70, CIMBASSO 67), or one no lip tension sounds cleanly, is played an octave down, as a player out of reach would.

OPHICLEIDE (Op1), BARITONE HORN (Bh1) and CIMBASSO (Ci1) take the brass rows above, with these:

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Key click (OPHICLEIDE) | `technique = KeyClick` | the pads slapped shut with no breath: the tube rings at the note fingered (on the valve brass KeyClick is a plain note) |
| Half-opened key (OPHICLEIDE) | `technique = HalfValve` | the key half open: the muffled, unsteady note of the valves' half valve |
| Fingering (OPHICLEIDE) | `string` | semitones under the shortest tube (all keys open): 11 the whole tube (C2's harmonics), 12 the bell key shut, under 11 a key opened |
| Mutes | `mute` | OPHICLEIDE: none taken, any mute plays the open horn; BARITONE HORN and CIMBASSO: straight, cup, harmon (stem in and out), plunger and practice; `Stopped` and `StopMute` play the open horn |
| Vibrato | `vibrato` | none asked: OPHICLEIDE 8 cents at 5 Hz, BARITONE HORN 7 at 5.2 Hz, CIMBASSO 3.5 at 5 Hz |
| Pedal note (CIMBASSO) | `technique = Harmonic(1)` | the open horn's own fundamental, F1 (and with the valves the notes under it): about 6 dB louder than the plain F1, which takes all five valves |

BASS TROMBONE (Bn1) takes every brass row above: the slide's glides, scoops, falls and doits, flutter, growl, shake and
natural notes, and the straight, cup, harmon (stem in and out), plunger and practice mutes (`Stopped` and `StopMute`
play the open horn). Its half valve is one of its two valves half turned. Its own vibrato is narrow, 5 cents at 5 Hz.
Its pedals (B flat 1 and under) are played as any other note, down to E 1 or so.

## The marimba's techniques

The struck-body engine (MARIMBA Mc) takes the strikers' fields below; this is how each sounds on it. Every stroke is
its own (its spot, strength and hand a little different each time, on the same bar), so no two repeats are copies.

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain stroke | `Play::plain` | the yarn mallet strikes the bar a little off its middle and leaves, the tube blooms, the bar rings its own time (4.4 s at C4, a low bar longest); a low bar knocks as it is struck (the wood), a high one sounds almost no overtone |
| Strength, accent | `vel`, `accent` | the mallet's speed (a full accent 40% faster): louder is brighter |
| Where it is struck | `position` 0 to 1 | the bar's middle (its second way left out) to its end (thin and bright); none: the player's usual spot |
| Mallet, hand | `mallet` | any of the strikers' mallets (none: the marimba's graduated medium yarns); `Hand` a very soft heavy mallet, no knock |
| Roll | `technique = Roll` held for `dur`, `swell` | two mallets alternating, a hair uneven (7 strokes a second on the low bars to 12 on the high), the bar ringing on under them |
| Dead stroke | `technique = DeadStroke` | the mallet pressed into the bar (a 70 ms ring) |
| Muffled, damped after the stroke | `mute = Muted`, `Choked` | the hand stops the bar at the end of `dur` |
| Shortest | `mute = Clipped` | stopped 20 ms after the stroke |
| Shaft click | `technique = Shaft` | the mallet's rattan shaft on the bar's edge at its first way's node: a dry click with the bar's higher ways in it |
| Bowed bar | `technique = Bowed` held for `dur` (`vel` the bow's speed) | a bass bow drawn across the bar's end: the fundamental alone, held (it speaks in about 0.2 to 0.4 s, pressed at least as hard as a bar ringing 1 s needs) |

A four-mallet chord is notes at once with `together`.

## The glockenspiel's techniques

The struck-body engine with steel bars (GLOCKENSPIEL Gk1, since the Glockenspiel's build of 2026-12-22) takes the
strikers' fields below, and two more that only steel has a use for (`pedals.lift`, `vibrato`). Every stroke is its own,
as the marimba's.

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain stroke | `Play::plain` | a hard plastic ball: a ting, then a pure tone that rings for seconds whatever `dur` says (6.5 s on F5, 1.8 s on C8) |
| Strength, accent | `vel`, `accent` | the ball's speed: louder is brighter |
| Ball | `mallet = Rubber`, `Plastic`, `Brass` | soft and round, hardly any ting; the plain one; a spark on top. The other mallets work too (yarn a dull bell, a stick, the hand) |
| Where it is struck | `position` 0 to 1 | the bar's middle (purest) to its end (more ting) |
| Damped by the hand | `mute = Choked` | stopped at the end of `dur` (0.12 s to -60 dB) |
| Shortest | `mute = Clipped` | stopped 20 ms after the stroke |
| A cloth on the bars | `mute = Muted` | a music box: the note dies at once (0.3 s to -60 dB) |
| The damper pedal | `pedals.lift` | the bar rings until the pedal comes up at that time, then its felt stops it (0.25 s) |
| Dead stroke | `technique = DeadStroke` | the ball left lying on the bar: a clack with the note in it |
| Roll | `technique = Roll` held for `dur`, `swell` | 9 to 13 strokes a second, the bar ringing on under them |
| Vibrato | `vibrato` | a hand waved over the bar: the loudness wavers, not the pitch (40 cents asked is the deepest) |
| Shaft click | `technique = Shaft` | the stick's shaft on the bar's edge: a tick |
| Bowed bar | `technique = Bowed` held for `dur` | the note alone, held; it speaks in about 0.4 s |

Trills, double stops, four-ball chords, grace notes, clusters and glissandos are notes in a row or at once.

## The vibraphone's techniques

The struck-body engine again (VIBRAPHONE Vb1), with a motor and a pedal. No two repeats are copies.

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain stroke | `Play::plain` | a medium cord mallet strikes the bar a little off its middle; the bar rings under its turning motor until the note ends, then the pedal's felt stops it (0.1 to 0.2 s) |
| Strength, accent | `vel`, `accent` | the mallet's speed (a full accent 40% faster): louder is brighter |
| Mallets | `mallet` | `SoftYarn` round and dark, `MediumYarn` (none asked), `HardYarn` bright; any other striker's works too |
| Where it is struck | `position` 0 to 1 | the bar's middle (its overtone left out) to its end (thin); none: the player's usual spot |
| Motor | `vibrato` | the discs turn `hz` times a second and shut the tubes the more the more `cents` (25: all the way, about 8 dB); it waves the loudness and the colour, not the pitch. None asked: its own, slow and gentle (4.6 a second, about 4 dB). `cents` or `hz` 0: the motor stands still. `wait`: it is switched on that late and spins up. The fastest is 12 |
| Pedal down | `pedals.sustain = 1.0` (0.9 and up) | the felt stays off: the bar rings its own time (12 s at F3, 6 at C5, 3 at F6) |
| Pedal up at a moment | `pedals.lift = Some(s)` | the felt lands `s` seconds into the note, but not before `dur` |
| Half pedal | `pedals.sustain` between 0 and 0.9 | the felt brushes the bar from the note's end on: it dies between stopped and ringing |
| Stopped by a mallet | `mute = Choked` | the other mallet laid on the bar at the end of `dur` |
| Shortest | `mute = Clipped` | stopped 20 ms after the stroke |
| A hand on the bar | `mute = Muted` (or any other mute) | the bar struck under the hand: a short, dull note |
| Dead stroke | `technique = DeadStroke` | the mallet pressed into the bar: a note of about a tenth of a second |
| Bend | `bend` down (`cents` to -100) | a hard mallet dragged along the ringing bar: the pitch sinks as asked, a half step at most, and the note darkens and fades a little |
| Bend up, scoop | `bend` up (to 100), `scoop` | the bar is struck with the mallet already on it, bent down, and let back up: `bend` starts on `midi` and ends over it, `scoop` ends on `midi` |
| Roll | `technique = Roll` held for `dur`, `swell` | two mallets alternating, 8 to 11 strokes a second, the bar ringing on under them |
| Flam, drag | `technique = Flam`, `Drag` | one or two soft strokes on the note's start, the main one 28 or 62 ms after it (as on the drums) |
| Bowed bar | `technique = Bowed` held for `dur` (`vel` the bow's speed, `swell`) | nearly the note alone, out of nothing: it speaks in 0.2 to 0.4 s, swells, and rings on under the pedal when the bow leaves |
| Harmonic | `technique = Harmonic(4)` (any number) | a finger on the bar's middle, struck at its end: a glassy note two octaves up |
| Shaft click | `technique = Shaft` | the mallet's shaft on the bar's edge: a dry click |

A chord is notes at once with `together`; ask for the same `vibrato` on each and they wave as one, as one motor turns
under every bar. A move that strikes one bar many times, or needs a motor that speeds up, uses `struck::note_with`
(`More`: a `Motor` of its own and a list of strokes on the one ringing bar).

## The voice's techniques

The sung engine (VOICE Vo1, since the Voice's build of 2026-12-18) is a singer built from how a voice works: the
folds' buzz built from its overtones (each weighed by how the folds close and by the throat and mouth's five
formants at its frequency), the breath through the folds, the pitch wandering a few cents. It takes the winds'
fields below and `position` for the vowel; this is how each sounds on it. Each repeat breathes its own way (its
vibrato, its wander and its vowel's tint a little different).

| Technique | Ask for it with | What the engine does |
|---|---|---|
| Plain note | `Play::plain` | "ah", a balanced start (the breath and the folds together over 30 ms), the singer's vibrato (30 cents at 5.6 Hz) blooming after 0.28 s on notes of half a second or more, a 0.1 s release |
| Strength | `vel` | louder is brighter: the folds close harder, the overtones roll off later; up the voice a little louder, and over B flat 4 (the head voice) a little lighter and airier |
| Accent | `accent` | a glottal attack: a 6 ms start with a click of breath, an overshoot, brighter for its first 60 ms |
| Sforzando, crescendo, diminuendo | `swell` (from over 1: a sforzando), `expression` | the breath over the note |
| Breath start | `technique = Breath` | an "h": 60 ms of breath through the vowel, then a breathy voice |
| "La", "ga" | `technique = SoftTongue`, `BackTongue` | the tongue's tip at the ridge gliding open into the vowel; the back of the tongue shut, a burst, then the voice from its pinched shape (scat's fast notes) |
| Slur, glide | `slur_from` (a `bend` of 0 cents for the glide's length), `tie` on the note before | the voice carried from the note before, no new start: 70 ms, or the glide asked |
| Scoop, fall, doit, bend | `scoop`, `bend` | the pitch slides; a fall or a doit of more than 150 cents runs out of breath as it goes |
| Vibrato | `vibrato` | as asked; 0 cents none |
| Glottal stop, shortest note | `mute = Choked`, `Clipped` | the voice cut in 5 ms; a note of 60 ms at most |
| Vowel | `position` 0 to 1 | along the chart's edge: "oo" (0), "oh", "ah" (0.5, the plain note's), "eh", "ee" (1); the mouth opens over a high note so the first formant stays over the pitch |
| Sung wah | `mute = Plunger`, its opening `expression` | the mouth from "oo" to "ah" and back as the opening asks ("oo" with none) |
| Falsetto | `technique = Falsetto` | only the folds' thin edges: light, pure, airy, a quicker, lighter vibrato |
| Belt | `technique = Belt` | the chest voice carried high: pressed folds, the ring at full strength, the first formant tuned to the second overtone, bright and loud |
| Hum | `technique = Hum` | the lips shut, the sound through the nose ("mm") |
| Vocal fry | `technique = Fry` | the slack folds creak for 0.16 s, then the voice comes up from a semitone under the note |
| Whisper | `technique = AirTone` | the breath alone through the vowel, no buzz |
| Rasp | `technique = Growl` | the false folds join in at half the pitch, rough and uneven |
| Rolled R | `technique = Flutter` | the tongue's tip taps the ridge 26 times a second |
| Gospel shake | `technique = Shake` | up to a whole tone over the note and back, 6.5 times a second, after 0.15 s |
| Overtone singing | `technique = Harmonic(n)` (2 to 16) | the tongue pinches the second and third formants into one narrow peak on the n-th overtone: it whistles over the note's drone |

## The winds' ways

The reeds (saxophones, clarinets, oboe, bassoon, contrabassoon, bagpipe, accordion), the brass (trumpet, cornet,
flugelhorn, horn, mellophone, trombone, euphonium, tuba, sousaphone) and the flutes (flute, piccolo) are asked with the
same fields. A wind takes the ones its players have and leaves the rest (a flute has no mute, a trumpet no subtone).

| Technique | Ask for it with |
|---|---|
| Tongued start ("t"), the plain note | `technique = Normal` |
| Double and triple tonguing | the "k" notes `technique = BackTongue` ("tu-ku", "tu-tu-ku" are notes in a row) |
| Soft legato tongue ("d") | `technique = SoftTongue` |
| Breath start, no tongue | `technique = Breath` |
| Slur, lip slur | `slur_from`, with `tie` on the note before |
| Smear, glissando, a trombone's slide | `slur_from` with a `bend` of 0 cents: the glide over the bend's `over` |
| Accent, sforzando | `accent`; a sforzando is an accent with a `swell` from 1 down, or a `swell` from over 1 (the breath thrown in past the note's strength, as the brass and flutes' round played it; the reeds take a swell up to 1.2): either way works on every wind |
| Crescendo, diminuendo | `swell` |
| Vibrato | `vibrato`; none is the player's own, 0 cents none at all |
| Scoop | `scoop`: starts so many cents off, stays `at`, reaches the note over `over` |
| Fall, doit, bend | `bend` (down a fall, up a doit) |
| Tongue stop | `mute = Choked` |
| Flutter tongue, growl | `technique = Flutter`, `Growl` |
| Slap tongue (reeds), tongue ram (flutes) | `technique = Slap` |
| Subtone (saxophones) | `technique = Subtone` |
| Air tone | `technique = AirTone` |
| Key clicks | `technique = KeyClick` |
| Register, harmonic, natural note | `technique = Harmonic(n)`: the n-th resonance of the tube (a clarinet's 1, 3, 5; a flute's harmonic; a brass natural note) |
| Lip shake (brass) | `technique = Shake` |
| Half valve (brass) | `technique = HalfValve` |
| Fingering (brass) | `string`: how many semitones the valves or the slide lower the horn (0 open, the trombone's first position), plus 100 for a double horn's other side |
| Mutes (brass) | `mute = Muted` (the straight mute), `Straight`, `Cup`, `Harmon` (stem out), `HarmonStem` (stem in), `Plunger` (its opening over the note is `expression`, none closed), `Practice` |
| Stopped horn | `mute = Stopped` (the hand), `StopMute` (the brass stopping mute) |
| Whistle tone, jet whistle (flutes) | `technique = WhistleTone`, `JetWhistle` |
| Singing while playing (flutes) | `technique = Sung(n)`: a hummed note n semitones from the played one |
| Accordion register | `register`: `One`, `Two`, `Musette`, `Low`, `Octave` (bandoneon), `Master`, `Bass`, `Chord` |
| Bellows shake (accordion) | `technique = Tremolo` |

Trills, runs, repeated tonguing, a rip up the natural notes and multiphonics in a row are the composition system's,
made of single notes.

## The strikers' ways

The bars and drums (MARIMBA, GLOCKENSPIEL, VIBRAPHONE, TIMPANI, SNARE DRUM, BASS DRUM and the DRUMS kit) are asked with
the same fields. A striker takes the ones its players have and leaves the rest (a marimba has no rimshot, a bass drum no
snares); each fighter's own table follows (the three bar instruments' above, the four drums' below).

| Technique | Ask for it with |
|---|---|
| A stroke, its strength, an accent | `vel`, `accent`; a ghost note is a very soft `vel` |
| Mallet, stick, beater, brush, hand | `mallet`: `SoftYarn`, `MediumYarn`, `HardYarn`, `Rubber`, `Plastic`, `Brass` (bars); `TimpaniSoft`, `TimpaniGeneral`, `TimpaniHard`, `TimpaniWood`; `Stick`, `Brush`; `KickFelt`, `KickPlastic`, `KickWood`; `ConcertBass` (lambswool), `MarchingBass` (hard felt); `Hand` |
| Where it is struck | `position`: 0 the centre (a bar's middle, a head's centre) to 1 the edge (a bar's end, near a head's rim) |
| Roll (single strokes), a rolled chord | `technique = Roll` held for `dur`, `swell` for a crescendo or fade, `together` for the chord's notes |
| Dead stroke, buried kick | `technique = DeadStroke`: the mallet, stick or beater left on the bar or head |
| Muffled, étouffé, coperti | `mute = Muted`: a hand, knee or cloth on the head (or a cloth on a glockenspiel's bars) as it is struck |
| A pedal's felt (glockenspiel) | `pedals.lift`: when it comes up |
| A hand waved over the bar (glockenspiel) | `vibrato` |
| Damped after the stroke, a cymbal grabbed | `mute = Choked`: stopped at the end of `dur` |
| As short as it goes | `mute = Clipped` |
| Pedal glissando (timpani), a roll with a glide | `bend` (with `technique = Roll` for a glissando roll) |
| Timpani harmonic | `technique = Harmonic(2)`: a finger at the centre as it is struck |
| Rimshot, rim click | `technique = Rimshot`; with `position` 1, the rim alone |
| Cross-stick (side stick) | `technique = CrossStick` |
| Press (buzz) roll, buzz stroke | `technique = PressRoll` held for `dur` (a short note: one buzz stroke), `swell` |
| Open (double-stroke) roll | `technique = OpenRoll` held for `dur` |
| Flam, drag (ruff) | `technique = Flam`, `Drag`: the grace strokes on the note's start, the main stroke after them (below) |
| Snares off | `technique = SnaresOff` |
| Brush tap, brush sweep | `technique = BrushTap`, `BrushSweep` (held for `dur`) |
| Hi-hat closed, half open, open | `technique = HatClosed`, `HatHalf`, `HatOpen` |
| Foot chick, foot splash | `technique = FootChick`, `FootSplash` |
| Bark (hi-hat opened and closed) | `technique = HatOpen` with `mute = Choked` and a short `dur` |
| Ride bell | `technique = Bell` |
| Crash choked | `mute = Choked` |
| Shaft click (the bars) | `technique = Shaft` |
| Bowed bar (the bars) | `technique = Bowed` held for `dur` |
| Motor (vibraphone) | `vibrato`: the discs in its tubes, so many waves a second, the deeper the more cents |
| Pedal (vibraphone) | `pedals.sustain`, `pedals.lift`: the felt off the bars |
| A mallet dragged on the bar (vibraphone) | `bend`, `scoop`: a half step at most |

Rudiments (paradiddles, ratamacues), fills, four-mallet patterns, heel-toe and double-pedal kicks, cross-sticking
between drums and a glissando across the bars are the composition system's, made of single notes.

### Today's drums

The SNARE DRUM, the BASS DRUM, the DRUMS kit and the TIMPANI sound as they do in the app today (Aedan, 2026-12-01);
stage 6d builds every technique on that sound (`bf-sound/src/voice/engine2/synth_drums.rs`): today's strokes, made
at any sample rate, with their head tones, noises and envelopes changed the way a player changes them, and today's
strokes put together for flams, drags and rolls.

- **The route.** Each of the four voices names its techniques through `Voice::techniques` (its `TECHNIQUES`
  instrument), never `Voice::engine2`, so its fights, its polish and every plain note keep today's path: the fights
  are byte for byte today's. `MusicCtx::note_played`, under the Composed arrangement only, sends a note that is not
  `Play::plain` to the techniques, at the voice's own gain; its repeats take turns among today's three takes (a few
  cents and a little level). A plain note sent there anyway is today's note exactly (checked sample for sample). The
  Classic arrangement never reaches them.
- **Flams and drags.** The grace stroke sounds on the note's start and the main stroke `FLAM_LEAD` (28 ms) after it; a
  drag's two grace strokes on the start and 31 ms later, its main stroke `DRAG_LEAD` (62 ms) after the start. To put
  the main stroke on the beat, start the note that much early (both constants are public in `synth_drums.rs`).
- **Rolls.** A single-stroke roll (`Roll`) alternates the hands, a little uneven (the second hand 3 ms late and 8%
  softer, every stroke 2 ms either way); an open roll (`OpenRoll`) plays each hand twice, the second a bounce; a
  `swell` shapes either over the note (from its `from` to its `to` over `over` s).
- **Stopping.** `Choked` stops the drum at the end of `dur` (a cymbal grabbed); `Clipped` as short as the drum goes.

#### SNARE DRUM

| Technique | Ask for it with | What it does |
|---|---|---|
| Plain tap | `Play::plain` | today's tap; a note held over 0.3 s is today's press roll |
| Strength, ghost notes | `vel` (a ghost note about 0.1 to 0.2) | louder is brighter, the snares rattling longer |
| Accent | `accent` | a harder stick: more click and crack, a longer rattle, up to a third louder |
| Centre, usual spot, edge | `position` 0 to 1 (none: the usual spot, 0.35) | the centre fuller and shorter; the edge thinner, with a ring |
| Flam, drag | `technique = Flam`, `Drag` | grace strokes from the other hand before the main stroke |
| Rimshot | `technique = Rimshot` | today's rim shot: the stick on the head and the hoop at once |
| The rim alone | `technique = Rimshot`, `position` 1 | the stick on the hoop: a click and the hoop's crack |
| Cross-stick | `technique = CrossStick` | the stick laid across the head, its butt on the hoop: a woody tock |
| Press roll, buzz stroke | `technique = PressRoll` held for `dur`, `swell` | today's buzz roll (28 bounces a second) at any length |
| Open roll | `technique = OpenRoll` held for `dur`, `swell` | double strokes, 18 a second |
| Single-stroke roll | `technique = Roll` held for `dur`, `swell` | today's tap, 15 a second from alternating hands |
| Dead stroke | `technique = DeadStroke` | the stick pressed into the head: short and choked |
| Snares off | `technique = SnaresOff` | the head alone: it rings like a high tom |
| Brush tap, brush sweep | `technique = BrushTap` (or `mallet = Brush`), `BrushSweep` held for `dur`, `swell` | the brush's wires over the snares; the sweep circling the head |
| Muffled | `mute = Muted` | a hand on the head: shorter and darker |
| Choked, clipped | `mute = Choked` (at the end of `dur`), `Clipped` (50 ms) | |
| Stick, felt mallet, hand | `mallet`: `Stick` (the usual); a soft one (`TimpaniGeneral`, `TimpaniSoft`, `SoftYarn`, `MediumYarn`, `KickFelt`, `ConcertBass`): round, no click; a hard one (`TimpaniHard`, `Rubber`, `HardYarn`, `KickPlastic`, `MarchingBass`); `Hand` | |

#### BASS DRUM

| Technique | Ask for it with | What it does |
|---|---|---|
| Plain stroke | `Play::plain` | today's felt mallet stroke, the BOOM from `vel` 0.9; under MIDI 24, today's roll (on the note two octaves up) swelling into a BOOM |
| Strength, accent | `vel`, `accent` | louder and brighter, the hard ones dropping in pitch at the start; an accent more of the mallet's thump |
| Centre, usual spot, edge | `position` 0 to 1 (none: the usual spot, 0.3) | the centre dull and short; near the rim more of the high tones, less of the fundamental |
| Roll | `technique = Roll` held for `dur` | today's roll (two mallets, 32nd notes at 126 BPM, growing into a BOOM); with a `swell` the strokes follow it (a BOOM at the end if it reaches 0.9) |
| Press roll | `technique = PressRoll` held for `dur`, `swell` | the mallets pressed into the head, 24 short damped strokes a second |
| Open roll, flam, drag | `technique = OpenRoll`, `Flam`, `Drag` | today's strokes put together (an open roll's about 17 a second) |
| Dead stroke | `technique = DeadStroke` | the mallet left on the head: a short, dead thump |
| Muffled | `mute = Muted` | a hand on the head |
| Choked, clipped | `mute = Choked` (at the end of `dur`), `Clipped` (60 ms) | |
| Beaters and mallets | `mallet`: none, `ConcertBass`, `TimpaniGeneral`, `MediumYarn` (today's felt); `MarchingBass` (hard felt); `KickFelt`, `KickPlastic`, `KickWood`; `TimpaniSoft`, `SoftYarn`; `TimpaniHard`, `HardYarn`, `Rubber`; `TimpaniWood`; `Stick`; `Hand`; `Brush` | each its own touch: how long it stays on the head, its click, how much of the ring |
| Rimshot, the hoop alone | `technique = Rimshot`; with `position` 1 the hoop alone | a stick on the hoop and the head at once; the hoop's click alone |
| Cross-stick | `technique = CrossStick` | the stick laid on the head, its butt on the hoop |
| Brush tap, brush sweep | `technique = BrushTap`, `BrushSweep` held for `dur` | |

#### DRUMS (the kit)

A plain note is today's: it snaps to the nearest of today's drums (36 the kick, 38 the snare, 41, 45 and 48 the toms,
49 the crash), whatever its number. A note asked any other way (a technique, a mute, a mallet, a spot, an accent, a
swell; `mallet = Stick` is the usual stick and changes nothing else) names its piece by its General MIDI number: 35
and 36 the kick; 38 and 39 the snare, 37 a cross-stick on it and 40 a rimshot (when no other technique is asked); 41
and 43 the floor tom, 45 and 47 the low tom, 48 and 50 the high tom; 42 the hi-hat closed, 44 its foot, 46 open; 51
and 59 the ride, 53 its bell; 49, 52, 55 and 57 the crash; any other number snaps as a plain note does. A hi-hat
technique always strikes the hi-hat and `Bell` the ride's bell, whatever the number.

| Piece | Techniques | What they do |
|---|---|---|
| Snare | everything the SNARE DRUM table has but its long plain note's roll (its strokes and rolls are the kit snare's own; a press roll is today's buzz on the kit snare's rattle) | as there |
| Toms | strength, accent, spot, flam, drag, rimshot, the rim alone, cross-stick, the rolls (a press roll short damped strokes, 24 a second), dead stroke, brush tap and sweep, muffled, choked, clipped, felt mallets, the hand | today's tom changed as the snare is |
| Kick | `mallet` (none or `Stick`: today's beater; soft ones rounder; `KickPlastic`, `Rubber`, `HardYarn` more click; `KickWood`, `TimpaniWood` a woody knock; `Hand`; `Brush`), `technique = DeadStroke` (the beater buried in the head), `Flam` and `Drag` (a double pedal), `Roll` (10 strokes a second), `position`, `mute = Muted`, `accent` | today's kick changed as a drummer changes it |
| Hi-hat | `technique = HatClosed`, `HatHalf` (the two cymbals sizzling), `HatOpen` (rings about a second and a half), `FootChick`, `FootSplash` | made in today's kit's own style: noise filtered high, no detuning, no oscillators near each other |
| Closing an open hat | the open hat asked with `mute = Choked` and `dur` up to the next hi-hat note | the foot shuts it at the end of `dur`, a soft chick as it closes; a short `dur` is the bark |
| Ride | 51 or 59 (the bow), 53 or `technique = Bell` (the bell); a `position` under 0.3 moves from the bow towards the bell; `technique = Roll` (soft mallets) | three partials far apart and a short, high wash; the bell's three lower partials |
| Crash | today's crash; `mute = Choked` grabbed at the end of `dur`; `technique = Roll` soft mallets swelling (from 0.15 to full over the roll, or as `swell` asks), then ringing away; a soft mallet or the hand darker, a brush lighter | |

The cymbals sit under the drums as Aedan set them (each hit's loudness over 400 ms against the hard snare): the
closed hat about 15 dB under, the ride's bow 13, half open 12, open 9, the bell 10, the foot's chick 21 and its splash
14. Today's crash is today's (about 4 dB over the hard snare).

#### TIMPANI

| Technique | Ask for it with | What it does |
|---|---|---|
| Plain stroke | `Play::plain` | today's stroke (general felt), ringing `dur` and a little after |
| Strength, accent | `vel`, `accent` | louder, brighter, ringing longer; an accent more of the felt's thump and the upper tones |
| Centre, normal spot, edge | `position` 0 to 1 (none: the normal spot, 0.75) | the centre a dull, short thud with little pitch; near the rim thinner, more of the upper tones |
| Mallets | `mallet`: `TimpaniSoft` (also `SoftYarn`, `ConcertBass`), `TimpaniGeneral` (the usual), `TimpaniHard` (also `HardYarn`, `Rubber`, `KickPlastic`), `TimpaniWood` (also `Stick`, `KickWood`), `Hand`, `Brush` | very round to the sharpest knock |
| Roll | `technique = Roll` (or `PressRoll`, `OpenRoll`) held for `dur`, `swell` | single strokes, 10 a second, each ringing on to the roll's end |
| Two drums at once | the two notes with `together` 2 | struck together; rolled, one hand on each (5 strokes a second each) |
| Pedal glide | `bend` (cents, when, over how long); with `technique = Roll` a glissando roll | the pitch slides as it rings |
| Dead stroke | `technique = DeadStroke` | the mallet left on the head: a short, dead tock |
| Muffled | `mute = Muted` | a cloth on the head (étouffé, coperti): short and dark |
| Stopped by the hand | `mute = Choked` | stopped at the end of `dur` |
| As short as it goes | `mute = Clipped` | stopped 0.1 s in |
| Harmonic | `technique = Harmonic(2)` | a finger at the centre as it is struck: the octave rings |
| Flam, drag | `technique = Flam`, `Drag` | |

## What today's parts pass by themselves

- Every fighter note that goes through `MusicCtx::note` (the attacks' riffs, the music's lines) is played as
  `Play::plain` with its pitch, length and strength, and its repeats take turns among three slightly different takes,
  as a real player never plays a note twice the same (a struck bar's repeats are each their own, since stage 6e).
- The organ fighter's chords pass `together` (the chord's size) and, for CATHEDRAL, PULL ALL STOPS and the title blast,
  a `swell` from halfway (or 0.6) through the stops to the full set.
- The marimba fighter's TREMOLO passes `technique = Roll` on its line's note and its fifth, DEAD STROKE's pin
  `technique = DeadStroke`, a long solo note a `Roll` after its first stroke.
- The vibraphone fighter's written part passes its motor on every note (`vibrato` of 10 cents, 3.6 to 6 waves a second
  as the fight heats up), the pedal under its chords and long notes, soft and hard mallets, `Choked` and `DeadStroke`
  for its short notes and a `bend` of a half step.
- The snare drum, the bass drum, the kit and the timpani pass only plain notes: their fights play their voices as
  today, byte for byte.
- Every note's loudness at its `vel` is the old voice's at that velocity (matched once per voice from 0.1 to 1, in
  the middle of its register), so the balance today's parts were written for stands; only the tone changes with
  `vel`. A real piano's soft notes are much quieter than that: the composition system can be given that range when
  it is built.

## How the composition system would ask for a phrase

A sketch, not code that exists yet:

```text
piano, bars 1-2, pedal down for the bar:
  C4 0.5 s  vel 0.55  sustain 1.0  lift 2.0
  E4 0.5 s  vel 0.50  sustain 1.0  lift 1.5
  G4 1.0 s  vel 0.65  sustain 1.0  lift 1.0  accent 0.5      (the top of the phrase leans in)
  C6 1.0 s  vel 0.6   technique Harmonic(2)                    (a bell-like harmonic over it)
organ, under it:
  chord C3 E3 G3  2.0 s  vel 0.8  together 3  stops flutes  swell 0.0 -> 1.0 over 1.5 s   (stops coming in)
  chord F3 A3 C4  1.0 s  vel 0.8  together 3  stops chorus  mute Clipped                  (a short, dry stab)
  chord G2 D3 B3  2.0 s  vel 0.8  together 3  stops strings  expression 0.3 -> 1.0 over 2 s  vibrato 6 cents
```

Each line is one `Play`; a chord is several `Play`s that share `together`. The composition system decides the
musical choices (where the pedal goes down, which note leans in, which stops); the instrument decides how that sounds.
