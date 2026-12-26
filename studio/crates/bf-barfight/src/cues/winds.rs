//! When the thing of each of the 240 attacks leaves and on which beats its wind-up strikes: the table behind
//! [`super::leaves`] and [`super::gestures`], fighter by fighter in the kits' order. The beats are those the shows
//! strike on, so that what is seen and what is heard are one beat; an attack whose show gives its thing no time of its
//! own leaves by its path. A show that also strikes in the last eighth does so in silence: the breath is nobody's.

use super::{A1, A1N, A2, A2N, A3, A3N, A4, A4N, Row, Wind};

/// The ordinary attacks whose second or third ending (1 or 2, [`crate::Match::nth`] by threes) winds up another way than
/// the first: whose, which, and how.
#[rustfmt::skip]
pub(super) const AGAIN: [(&str, usize, Wind); 33] = [
    // the bottle: a glove shakes it on each, and off flies the cork
    ("TRUMPET", 1, Wind::from(&[A1, A1N, A2, A2N], A3)),
    // the plunger, handle first: it nudges you
    ("CORNET", 2, Wind::from(&[A1N, A2N, A4], A3)),
    // the giant baby: four stomps, and it leaps
    ("ENGLISH HORN", 1, Wind::from(&[A2N, A3, A3N, A4], A4N)),
    // the rake: two dashes on tiptoe, and down with it
    ("BASSOON", 2, Wind::from(&[A1N, A2N, A3N, A4], A4N)),
    // tomatoes: there it is, and there it flies
    ("ALTO SAX", 1, Wind::from(&[A1, A1N, A2N, A3N], A3)),
    // the burning glass: it comes, and its dot gets smaller and hotter
    ("ALTO SAX", 2, Wind::from(&[A1, A1N, A3, A4], A4N)),
    // the huge ball falls; it is pulled back, and further
    ("BASS SAX", 2, Wind::from(&[A1, A1N, A2], A2N)),
    // curling: a ring of the rink freezes on each, and the seal lets itself go
    ("HARP", 1, Wind::from(&[A1N, A2, A2N, A3], A2)),
    // salmon: its ball goes up, comes down on its own head, and out it pops
    ("HARP", 2, Wind::from(&[A1, A2, A3, A4], A4)),
    // the jump leads: snap, snap, the red one, the black one, and it bites
    ("ELECTRIC", 1, Wind::from(&[A2, A2N, A3, A3N, A4], A4N)),
    // the dark glasses: a bolt sticks to its headstock, and lies down in folds
    ("ELECTRIC", 2, Wind::from(&[A2, A2N, A3, A3N, A4], A4N)),
    // the giant football: the boot pumps it up on its own drum
    ("BASS DRUM", 1, Wind::from(&[A1N, A2, A2N], A3)),
    // tin cans: two, two more, and the last one
    ("MARIMBA", 1, Wind::from(&[A1N, A2], A2N)),
    // the marble run: the bars roll out over the page
    ("MARIMBA", 2, Wind::from(&[A1], A2N)),
    // headphones: it nods to its own bass
    ("TURNTABLES", 1, Wind::from(&[A1N, A2, A2N], A3)),
    // the roller skate: the foot steps on it
    ("CONTRABASS", 2, Wind::by_path(&[A1N])),
    // six red cups, each on the last
    ("BASS GUITAR", 1, Wind::from(&[A1N, A2], A2N)),
    // the machine hangs: click, bigger, click, bigger
    ("SYNTH", 1, Wind::from(&[A2, A2N], A3)),
    // the yo-yo: down and up, once right round, and off
    ("TURNTABLES", 2, Wind::from(&[A1, A2], A3)),
    // the double pushes in; the cone falls on it; one careful step aside
    ("BASS RECORDER", 1, Wind::from(&[A2N, A3N, A4], A2)),
    // played too fast: a small double, and its quick little steps
    ("BASS RECORDER", 2, Wind::from(&[A3, A3N, A4], A2N)),
    // the clip bends, and bends, and pegs you to the line
    ("CONTRA-ALTO CLARINET", 2, Wind::from(&[A1, A1N, A4], A2)),
    // it rolls past, and you hop after it
    ("CIMBASSO", 1, Wind::from(&[A1, A1N, A2N, A3, A3N], A2)),
    // it rains; and it opens over you
    ("BASS FLUTE", 1, Wind::from(&[A1, A2, A4], A2)),
    // the cloth is spread; the handle hooks its edge
    ("BASS FLUTE", 2, Wind::from(&[A2, A4], A2)),
    // eye to eye: your eyes get bigger, and bigger
    ("BASS TROMBONE", 1, Wind::from(&[A1, A2, A3, A4], A2)),
    // you turn round; a pigeon lands on him; creak
    ("BASS TROMBONE", 2, Wind::from(&[A2, A3, A4], A2)),
    // it stamps up, and it sneezes
    ("SARRUSOPHONE", 1, Wind::from(&[A1, A2, A4], A2)),
    // a roar; a small dog trots in; off with the bone
    ("SARRUSOPHONE", 2, Wind::from(&[A2, A3, A4], A2)),
    // the knee: one tap, and nothing
    ("GLOCKENSPIEL", 1, Wind::from(&[A3, A4], A2N)),
    // the doll: ting, and ting
    ("GLOCKENSPIEL", 2, Wind::from(&[A2, A4], A2N)),
    // the blanket is laid over you
    ("VIBRAPHONE", 1, Wind::from(&[A1, A3], A2)),
    // the blanket is pulled up to your nose
    ("VIBRAPHONE", 2, Wind::from(&[A1, A3], A2)),
];

/// The table: a row a fighter.
#[rustfmt::skip]
pub(super) const WINDS: [Row; 60] = [
    Row {
        fighter: "TRUMPET",
        winds: [
            // Red carpet: the roll drops, the bow, the kick
            Wind::from(&[A1, A2], A3),
            // KNIGHTY KNIGHT: the cushion, one shoulder, the other; and over it goes
            Wind::from(&[A1, A2, A3], A4N),
            // GUARD OF HONOR: three pairs stamp in, the trumpets go up; the tug at the carpet
            Wind::from(&[A1N, A2, A2N, A3], A4N),
            // IF THE CROWN FITS: the fanfare, and the shadow stops
            Wind::from(&[A1, A1N, A2, A4], A4N),
        ],
    },
    Row {
        fighter: "CORNET",
        winds: [
            // Plunger mute
            Wind::from(&[A1N, A2N], A4),
            // WA-WA: open, shut, open; you take hold of it
            Wind::from(&[A1, A1N, A2, A4], A3),
            // DERBY HAT
            Wind::from(&[A1N, A2N], A3N),
            // STOP-TIME
            Wind::from(&[A1N, A2, A2N, A3, A3N], A4N),
        ],
    },
    Row {
        fighter: "FLUGELHORN",
        winds: [
            // Lamp: the click, and three wiggles
            Wind::from(&[A1N, A2, A2N, A3], A3),
            // LOOSE THREAD: three jumpers, the thread found, and pulled
            Wind::from(&[A1, A1N, A2, A3N, A4], A2N),
            // GLOW UP: its silk comes out, over it goes, and round and round
            Wind::from(&[A1N, A2N, A3, A3N, A4], A2N),
            // BIG LAMP: it sees it, it goes, it is there
            Wind::from(&[A1, A2, A4], A4N),
        ],
    },
    Row {
        fighter: "BASS TRUMPET",
        winds: [
            // Hammer throw
            Wind::from(&[A1, A2, A3], A4),
            // VALKYRIE RIDE: a rider rears up on each
            Wind::from(&[A1N, A2, A2N], A4),
            // SHIELD CHARGE: three shields; they lock
            Wind::from(&[A1, A1N, A2, A3N], A4),
            // SPLITTING THE ANVIL
            Wind::from(&[A2, A3], A4N),
        ],
    },
    Row {
        fighter: "MELLOPHONE",
        winds: [
            // Stadium snacks: the snack hops on its tray, twice
            Wind::from(&[A1N, A2], A2N),
            // HORNS UP
            Wind::from(&[A2, A2N, A3], A4),
            // KISS CAM: the screen comes down; lips in it, nearer
            Wind::from(&[A1, A3, A3N], A4),
            // STADIUM ECHO: four banks of lights; they paw the ground
            Wind::from(&[A1, A1N, A2, A2N, A3, A3N], A4),
        ],
    },
    Row {
        fighter: "HORN",
        winds: [
            // Flamethrower
            Wind::from(&[A2, A3], A4),
            // STOPPED HORN
            Wind::from(&[A1, A2, A3, A4], A4),
            // HORN RIP: the bottle is put down, the fuse is lit, it fizzes, the bottle leans
            Wind::from(&[A1N, A2, A2N, A3N], A4),
            // FLASHOVER
            Wind::from(&[A1, A3], A4N),
        ],
    },
    Row {
        fighter: "TROMBONE",
        winds: [
            // Slide lance
            Wind::from(&[A1N, A2], A3),
            // SAD TROMBONE
            Wind::from(&[A2, A3, A3N, A4], A4N),
            // POWER SLIDE: it digs, and digs
            Wind::from(&[A3, A4], A3),
            // PEDAL TONE
            Wind::from(&[A1N, A2N, A4], A4N),
        ],
    },
    Row {
        fighter: "TUBA",
        winds: [
            // The bell: three gulps of air, and it is blown out
            Wind::from(&[A1, A1N, A2], A2N),
            // OOMPAH
            Wind::from(&[A1, A2], A4),
            // BRASS WALL: the four sides of the castle strike home
            Wind::from(&[A1N, A2, A2N, A3], A3N),
            // SUBSONIC: three bounces on the board
            Wind::from(&[A2, A3, A4], A4),
        ],
    },
    Row {
        fighter: "EUPHONIUM",
        winds: [
            // Human cannonball
            Wind::from(&[A2, A3], A3),
            // MARCHING ORDERS
            Wind::from(&[A1, A2, A3], A3),
            // IDENTITY CRISIS
            Wind::by_path(&[A1, A2]),
            // NOT A TUBA: one blown up, a horn, its head shakes, a poodle
            Wind::from(&[A1, A1N, A2, A2N], A3),
        ],
    },
    Row {
        fighter: "BARITONE HORN",
        winds: [
            // Ole!
            Wind::from(&[A2N, A3, A3N], A4),
            // POINT TAKEN
            Wind::from(&[A1N, A2, A2N], A3),
            // LOVE AT FIRST SIGHT
            Wind::from(&[A2, A2N, A3, A3N], A4N),
            // THE ROSE
            Wind::from(&[A1, A1N, A2], A2N),
        ],
    },
    Row {
        fighter: "SOUSAPHONE",
        winds: [
            // Drill set
            Wind::from(&[A1N, A2], A2N),
            // HORN FLASH
            Wind::from(&[A1N, A2, A2N], A3N),
            // DOUBLE TIME
            Wind::from(&[A1N, A2, A2N], A3),
            // COMPANY FRONT
            Wind::from(&[A1, A1N, A2N], A3),
        ],
    },
    Row {
        fighter: "OPHICLEIDE",
        winds: [
            // Whiplash
            Wind::from(&[A1, A2, A3], A4N),
            // FORBIDDEN FRUIT
            Wind::from(&[A1N, A2N, A4], A4N),
            // SNAKE
            Wind::from(&[A1, A2, A3, A3N, A4], A4N),
            // BAD HAIR DAY
            Wind::from(&[A1, A2N, A3N], A4N),
        ],
    },
    Row {
        fighter: "FLUTE",
        winds: [
            // Crystal cobra
            Wind::from(&[A1N, A4], A2),
            // FLUTTER TONGUE
            Wind::from(&[A1N, A3], A4),
            // SNAKE DANCE
            Wind::from(&[A2, A2N, A3], A3N),
            // PICCOLO: the basket, the small one hisses, the king's hood, his crown
            Wind::from(&[A1, A2, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "PICCOLO",
        winds: [
            // Here comes the plane
            Wind::from(&[A1, A1N, A2], A2N),
            // SHAPE NOTES
            Wind::from(&[A1, A2, A2N, A4], A4N),
            // QUICK CHANGE
            Wind::from(&[A1, A2, A2N, A3, A3N, A4], A4N),
            // GLASS SHATTER
            Wind::from(&[A1N, A2, A2N, A3], A4N),
        ],
    },
    Row {
        fighter: "CLARINET",
        winds: [
            // Twelfth jump
            Wind::from(&[A2, A3, A4], A2),
            // SQUEAK
            Wind::from(&[A1, A1N, A2], A2),
            // CLARION
            Wind::from(&[A2, A3, A4], A4),
            // RHAPSODY
            Wind::from(&[A1], A2),
        ],
    },
    Row {
        fighter: "BASS CLARINET",
        winds: [
            // Moving in: the hermit crab plops up, its cork pings off, and it runs
            Wind::from(&[A1, A2], A3),
            // SLAP TONGUE
            Wind::from(&[A1, A2, A3], A4),
            // MULTIPHONICS
            Wind::from(&[A1, A2, A3, A4], A3),
            // LIGHTS OUT
            Wind::from(&[A1, A2, A3, A4], A2),
        ],
    },
    Row {
        fighter: "CONTRABASS CLARINET",
        winds: [
            // Tug life
            Wind::from(&[A1, A2], A3),
            // OH BUOY
            Wind::from(&[A1, A1N, A2, A2N, A3N], A4N),
            // SHIP AHOY
            Wind::from(&[A1, A2, A3, A4], A4N),
            // BIGGER BOAT
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "OBOE",
        winds: [
            // Tuning A
            Wind::from(&[A1N], A3N),
            // DOUBLE REED
            Wind::from(&[A1, A2, A2N, A3N, A4], A3N),
            // ENDLESS NOTE: three gulps of air, and the belt runs
            Wind::from(&[A1, A1N, A2, A2N], A3),
            // ILL WIND
            Wind::from(&[A2N, A3N], A4N),
        ],
    },
    Row {
        fighter: "ENGLISH HORN",
        winds: [
            // The swan
            Wind::from(&[A4], A2),
            // RIVER OF TUONELA
            Wind::from(&[A1, A4], A4),
            // STILL WATER: the drop touches the page three times, a bigger one each time
            Wind::from(&[A2, A3, A4], A1N),
            // SWAN SONG: she staggers, staggers, and stretches up trembling
            Wind::from(&[A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "BASSOON",
        winds: [
            // Tiptoe
            Wind::from(&[A1N, A2N, A3N], A4N),
            // STACCATO
            Wind::from(&[A1, A2, A3, A4], A4N),
            // BOCAL HOOK
            Wind::from(&[A2, A3, A4], A4N),
            // MOUNTAIN KING
            Wind::from(&[A1, A2, A2N, A3, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "CONTRABASSOON",
        winds: [
            // Lefty loosey
            Wind::from(&[A1N, A3, A3N, A4], A2),
            // FISHBOWL
            Wind::from(&[A1, A1N, A3, A3N, A4], A2),
            // THERE’S YOUR PROBLEM
            Wind::from(&[A1N, A2, A2N, A4], A3),
            // ROYAL FLUSH
            Wind::from(&[A1N, A2, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "BAGPIPES",
        winds: [
            // Bag inflate
            Wind::from(&[A1, A1N, A2], A2N),
            // WAR CRY
            Wind::from(&[A1, A1N, A2], A2N),
            // HIGHLAND FLING
            Wind::from(&[A1, A1N], A2N),
            // BAG BURST
            Wind::by_path(&[A1, A2, A3, A4]),
        ],
    },
    Row {
        fighter: "SOPRANO SAX",
        winds: [
            // Hornet swarm: the stone, the sharpener or the ink; it is ground, and ground, and ground
            Wind::from(&[A2, A2N, A3], A4),
            // KICK THE HIVE: the nest thumps down, the boot, it breaks over them
            Wind::from(&[A1, A2, A4], A4N),
            // BUZZ OFF
            Wind::from(&[A2, A3], A3),
            // QUEEN
            Wind::from(&[A1, A1N, A3N], A4N),
        ],
    },
    Row {
        fighter: "ALTO SAX",
        winds: [
            // Spotlight solo
            Wind::from(&[A1, A1N, A3N], A4N),
            // CONSTELLATION
            Wind::from(&[A2, A3], A4),
            // SATELLITE: a wing unfolds, the other; the four corners stand ready
            Wind::from(&[A2, A2N, A4], A4N),
            // LAST DANCE
            Wind::by_path(&[A1, A2, A3]),
        ],
    },
    Row {
        fighter: "TENOR SAX",
        winds: [
            // Finders keepers: out of its ball, something in its beak, and over it waddles
            Wind::from(&[A1, A1N, A3], A2),
            // MY KIDS!
            Wind::from(&[A1, A1N, A2, A4], A4N),
            // DO NOT FEED: the crumb falls, and lies there; one looks up, and all of them
            Wind::from(&[A2, A3, A3N, A4], A2),
            // MINE NOW
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "BARI SAX",
        winds: [
            // Wrecking ball
            Wind::from(&[A1N, A3, A4], A2N),
            // GROWL
            Wind::from(&[A1N, A2N, A3, A4], A4N),
            // SKANK: the frame comes down; the ram goes up a notch, a notch, a notch
            Wind::from(&[A1N, A2, A3, A4], A4N),
            // CABLE SNAP: over you, something breaks out there, the house claps down flat; ping
            Wind::from(&[A1N, A2, A3N], A4N),
        ],
    },
    Row {
        fighter: "BASS SAX",
        winds: [
            // Pad bumpers
            Wind::from(&[A1], A3),
            // FLIPPERS: the two small ones clack, the giant ones rise
            Wind::from(&[A2, A2N, A3, A3N], A2N),
            // MULTIBALL: the triangle claps down; tok, tok, tok; the cue
            Wind::from(&[A1N, A2, A2N, A3, A3N], A4N),
            // TILT: two shoves at the table, and it tips
            Wind::from(&[A1, A2, A3], A3),
        ],
    },
    Row {
        fighter: "SOPRILLO SAX",
        winds: [
            // Live wire
            Wind::from(&[A1], A3),
            // YOUR OWN SIZE: the machine thumps down, the sock, the door
            Wind::from(&[A1N, A2, A3], A4),
            // SMALL WORLD
            Wind::from(&[A1N, A2, A2N], A3),
            // 33 CENTIMETRES
            Wind::from(&[A1, A1N, A2N, A3], A4N),
        ],
    },
    Row {
        fighter: "SUB-CONTRABASS SAX",
        winds: [
            // 26 Hertz: its head pops out and looks round; then one long breath
            Wind::from(&[A1N, A2], A2),
            // 13 METRES
            Wind::from(&[A1, A1N, A2], A4N),
            // WORLD RECORD
            Wind::from(&[A1, A1N, A2, A2N, A3, A3N], A4),
            // 164 YEARS: the plan falls open, four parts clonk into place
            Wind::from(&[A1N, A2, A3, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "VIOLIN",
        winds: [
            // Bow blade
            Wind::from(&[A1N], A4),
            // PIZZICATO: four cuts; the slices are flicked up
            Wind::from(&[A1N, A2, A2N, A3, A3N], A4),
            // TREMOLO
            Wind::from(&[A1, A3], A4),
            // SCREECH: the ear defenders, the bow, it stands up with a thump
            Wind::from(&[A1, A2, A3], A3N),
        ],
    },
    Row {
        fighter: "VIOLA",
        winds: [
            // Counting rests
            Wind::from(&[A2, A3], A3N),
            // DOUBLE STOP
            Wind::from(&[A1N, A2N], A3),
            // MELODY AT LAST: the key, the key, the lid; you hop, and are on the pin
            Wind::from(&[A1N, A2, A2N, A3N, A4], A3),
            // VIOLA JOKE
            Wind::from(&[A2, A2N], A4),
        ],
    },
    Row {
        fighter: "CELLO",
        winds: [
            // Hold still
            Wind::from(&[A1N, A2, A2N], A4),
            // LOVE AT FIRST SHOT
            Wind::from(&[A1N, A2, A2N], A3),
            // TAKE A BOW: a polite bow, another; the great swing
            Wind::from(&[A1, A2, A3], A4),
            // LAST TRY, HONEST
            Wind::from(&[A1N, A2, A2N], A3),
        ],
    },
    Row {
        fighter: "CONTRABASS",
        winds: [
            // Walking bass: the first step
            Wind::by_path(&[A2]),
            // SLAP BASS: the trunk pops out, and measures its blow twice
            Wind::from(&[A1, A3, A3N], A4),
            // BIG TOP: the elephant trots in, one foot on the ball, both
            Wind::from(&[A1, A1N, A2, A2N, A3, A4], A4N),
            // THE ELEPHANT
            Wind::by_path(&[A1, A2, A3]),
        ],
    },
    Row {
        fighter: "OCTOBASS",
        winds: [
            // Lever punch
            Wind::from(&[A2N, A3, A3N, A4], A4N),
            // FOOT PEDAL: the bin is shoved under you; the pedal, the pedal
            Wind::from(&[A1N, A2, A3], A4),
            // JACKPOT: the machine, its lever; a reel stops, another
            Wind::from(&[A1N, A2, A3, A3N], A4N),
            // BELOW HEARING
            Wind::from(&[A2, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "HARP",
        winds: [
            // Glissando
            Wind::from(&[A1, A2], A4),
            // HARP SEAL: the slide, the strings snap tight, and a lullaby
            Wind::from(&[A1, A2, A2N, A3, A3N, A4], A4N),
            // SEALED: the envelopes, the scoop, the lick, the flap, the drop of wax
            Wind::from(&[A1, A2N, A3, A3N, A4], A4N),
            // ORCA-STRA
            Wind::by_path(&[A1]),
        ],
    },
    Row {
        fighter: "UKULELE",
        winds: [
            // Surf’s up
            Wind::by_path(&[A1, A1N]),
            // FACEPALM
            Wind::from(&[A1, A2, A3, A4], A4N),
            // FLOOR IS LAVA
            Wind::from(&[A1, A1N], A2),
            // HANG TEN: the last small wave, the sea goes out, the shell, the ripple
            Wind::from(&[A1, A1N, A3, A3N], A4N),
        ],
    },
    Row {
        fighter: "ACOUSTIC",
        winds: [
            // Smash hit
            Wind::from(&[A1N, A2, A2N], A3),
            // JUST TUNING
            Wind::from(&[A1N, A2, A2N], A3),
            // WRONG PICK
            Wind::from(&[A1N, A2, A2N], A3),
            // LOST PICK
            Wind::from(&[A2, A2N, A3, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "ELECTRIC",
        winds: [
            // Wait for it
            Wind::from(&[A1N, A2N, A3, A3N, A4], A4N),
            // DISTORTION
            Wind::from(&[A2, A3, A4], A4N),
            // TAPPING
            Wind::from(&[A1N, A2, A3, A4], A4N),
            // GLASSES OFF
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "BASS GUITAR",
        winds: [
            // Pick toss: it swings back three times, a little further each time
            Wind::from(&[A1, A1N, A2], A2N),
            // FRET SLIDE
            Wind::from(&[A1N, A2, A2N, A3], A3N),
            // HEADSTOCK SWING
            Wind::from(&[A1, A2, A3], A4N),
            // SLINGSHOT
            Wind::from(&[A1N, A2, A2N, A3, A3N], A4N),
        ],
    },
    Row {
        fighter: "DRUMS",
        winds: [
            // Clap trap: tink; hop, hop, hop, hop; krr-r-rk; and shut
            Wind::from(&[A1N, A2, A2N, A3, A3N, A4], A4N),
            // HEAD EMPTY: the hat goes up; tink, tink; and the tiny one jumps
            Wind::from(&[A1N, A2, A2N], A3),
            // HAT TRICK: tok, tok on the hat, and the leap
            Wind::from(&[A1N, A2, A2N], A3N),
            // ROUND OF APPLAUSE: tink, tink, ... and it stands still; and then the big one's cymbals
            Wind::from(&[A1N, A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "SNARE DRUM",
        winds: [
            // Paradiddle: it looks out of its ball, and clicks its heels
            Wind::from(&[A2, A3], A3N),
            // FLAM: the trap slides in; three hops nearer to the cheese
            Wind::from(&[A1N, A2, A3, A4], A4N),
            // RIMSHOT
            Wind::from(&[A1, A3], A2),
            // BUZZ ROLL
            Wind::from(&[A1], A4),
        ],
    },
    Row {
        fighter: "BASS DRUM",
        winds: [
            // Kick drum: the football drops on its spot, the boot goes back
            Wind::from(&[A1N, A2], A3),
            // FOUL PLAY: it runs on the spot, and slides
            Wind::from(&[A1N, A2, A2N], A3),
            // FOOSBALL: the two rods come in; tick, tack; the men lean back
            Wind::from(&[A1, A1N, A2, A3, A4], A4N),
            // 1812 OVERTURE
            Wind::from(&[A1], A4),
        ],
    },
    Row {
        fighter: "TIMPANI",
        winds: [
            // Abduction
            Wind::from(&[A1N, A2, A3], A2N),
            // HOLY COW
            Wind::from(&[A1N, A2, A3N, A4], A2N),
            // CROP CIRCLE
            Wind::from(&[A1N, A2, A3, A4], A2N),
            // MOTHERSHIP
            Wind::from(&[A1N, A2, A3, A3N], A2),
        ],
    },
    Row {
        fighter: "MARIMBA",
        winds: [
            // Marble run, the high striker: the mallet tries it, tries it, and strikes
            Wind::from(&[A2, A3], A4),
            // TREMOLO
            Wind::from(&[A1, A2, A3], A4),
            // DEAD STROKE
            Wind::from(&[A1, A2], A2),
            // FIVE OCTAVES
            Wind::from(&[A1, A2, A3], A3),
        ],
    },
    Row {
        fighter: "PIANO",
        winds: [
            // The ivories
            Wind::from(&[A1], A2),
            // SUSTAIN: it is hauled in; the stool on its lid slips, and again
            Wind::from(&[A1, A3, A3N], A4N),
            // GLISSANDO
            Wind::from(&[A1N, A2N], A4N),
            // 88 KEYS
            Wind::from(&[A1, A2, A3], A3N),
        ],
    },
    Row {
        fighter: "ORGAN",
        winds: [
            // The pipes
            Wind::from(&[A1, A2, A3], A3N),
            // CATHEDRAL: two strokes of the bell; the neck jerks out; its cheeks fill
            Wind::from(&[A1N, A2, A2N, A3, A3N, A4], A4N),
            // PULL ALL STOPS
            Wind::from(&[A1, A2, A3, A4], A4),
            // TOCCATA: a small bat for every note; they are one; the cape opens
            Wind::from(&[A1, A1N, A2, A2N, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "ACCORDION",
        winds: [
            // Bellows bite
            Wind::from(&[A1, A2], A2N),
            // POLKA: the coil stands up; it comes down, FLOP, three times
            Wind::from(&[A1, A2, A3, A4], A4N),
            // SQUEEZEBOX: the ruffs pop open, the shut one clacks down at your feet, it is open
            Wind::from(&[A1, A1N, A2, A3], A4N),
            // FULL BELLOWS: three strokes of a pump
            Wind::from(&[A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "SYNTH",
        winds: [
            // Drag and drop: the pointer pops out, and clicks
            Wind::from(&[A1, A2N], A3),
            // RESIZE
            Wind::from(&[A1, A2N, A3N, A4], A4N),
            // SCREENSAVER
            Wind::from(&[A1, A2, A3, A4], A4N),
            // LOST CURSOR
            Wind::from(&[A1, A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "TURNTABLES",
        winds: [
            // The ring is the record: two sleeves thrown out of the crate, the green one found
            Wind::from(&[A1, A1N, A2], A3),
            // SCRATCH
            Wind::from(&[A1, A2, A3], A2),
            // REWIND
            Wind::from(&[A1, A2], A4),
            // BASS DROP
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "VOICE",
        winds: [
            // Frog in the throat: two dry coughs, and it pops out
            Wind::from(&[A1, A1N, A2], A4N),
            // DOO-WOP: they slide in, sway, sway, and throw their quiffs back
            Wind::from(&[A1, A2, A3, A4], A4),
            // YODEL: small, big, small, big, small, big
            Wind::from(&[A1, A1N, A2, A2N, A3, A3N], A4),
            // MIC DROP
            Wind::from(&[A1], A4N),
        ],
    },
    Row {
        fighter: "BASS RECORDER",
        winds: [
            // Playback: you lean left, it does; you lean right, it does: half a beat late
            Wind::from(&[A1, A2N, A3, A3N, A4], A2),
            // PAUSE: hop, hop, and the highest
            Wind::from(&[A2, A3, A4], A4N),
            // STUCK ON REPEAT: the water balloon wobbles up
            Wind::from(&[A2, A3, A4], A3),
            // HOT CROSS BUNS: the tray, the dough, the glow, and you swell
            Wind::from(&[A1, A2, A3, A4], A2),
        ],
    },
    Row {
        fighter: "CONTRA-ALTO CLARINET",
        winds: [
            // See attached: the clip bends, and bends
            Wind::from(&[A1, A1N], A2),
            // IN A MEETING: the table, the tie, the red line climbs
            Wind::from(&[A1, A2, A2N, A3, A3N, A4], A4N),
            // PINK SLIP: left, right, left, right, like a feather
            Wind::from(&[A1, A2, A3, A4], A2),
            // DESK TOY: the frame, the strings, the first ball drawn back
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "CIMBASSO",
        winds: [
            // Face in the hole: the wheels squeak; the prop is kicked in
            Wind::from(&[A1, A1N, A4], A2N),
            // MIND THE GLASS: on tiptoe, four steps, and the cap is lifted
            Wind::from(&[A2, A2N, A3, A3N, A4], A3),
            // WRONG DOOR: the door, and you take a run
            Wind::from(&[A1, A2, A4], A2),
            // FULL HOUSE: the arch, the stage, the lamp, the bow
            Wind::from(&[A1, A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "BASS FLUTE",
        winds: [
            // Allow me: a tap with the tip, and open
            Wind::from(&[A1, A2], A2N),
            // AFTER YOU: left, right, left
            Wind::from(&[A2, A3, A4], A2),
            // RUSH HOUR: rain, and the first steps
            Wind::from(&[A1, A2, A3], A3),
            // ONE DROP: a drop, another, and the print runs
            Wind::from(&[A1, A2, A3], A2),
        ],
    },
    Row {
        fighter: "BASS TROMBONE",
        winds: [
            // Don’t look now.: the plinth is set down; you look away
            Wind::from(&[A1, A2], A2),
            // CONDOLENCES.: three strokes of the bell
            Wind::from(&[A2, A3, A4], A4N),
            // PIGEONS.: they look down, and take off
            Wind::from(&[A2, A2N, A3], A3),
            // SO SORRY.: he rises, and rises, sees you, and bows
            Wind::from(&[A1, A2, A3, A4], A4),
        ],
    },
    Row {
        fighter: "ALTO CLARINET",
        winds: [
            // Take a seat: it paws the ground, and gallops up
            Wind::from(&[A1, A1N, A4], A2N),
            // FLAT PACK: taped up, once, twice, three times
            Wind::from(&[A1, A2, A3], A4N),
            // MUSICAL CHAIRS: round, and round, and round
            Wind::from(&[A1, A2, A3, A3N], A4N),
            // WRONG ROW: they lean back; excuse me
            Wind::from(&[A1, A3, A3N, A4], A3),
        ],
    },
    Row {
        fighter: "SARRUSOPHONE",
        winds: [
            // Chomp: its jaw claps, and its feet stamp
            Wind::from(&[A1, A2, A3, A4], A2),
            // TINY ARMS: its steps shake the page
            Wind::from(&[A1, A2, A3], A3),
            // DINO NUGGET: the cutter comes round
            Wind::from(&[A2, A3, A4], A3),
            // NOT THIS TIME: the rock, its knees, its turn, and its tail
            Wind::from(&[A1, A2, A3, A4], A4),
        ],
    },
    Row {
        fighter: "GLOCKENSPIEL",
        winds: [
            // Just a tap: ting, and ting
            Wind::from(&[A2, A3], A2N),
            // ONE MORE TAP: tap, tap, tap, tap
            Wind::from(&[A1, A2, A2N, A3], A2),
            // TOWN HALL: the doors, and out they turn
            Wind::from(&[A2, A3, A4], A3),
            // HAIRLINE: ting; it grows; it runs
            Wind::from(&[A1, A2, A3], A2),
        ],
    },
    Row {
        fighter: "BASS OBOE",
        winds: [
            // Time flies: tick, tock, tick, tock
            Wind::from(&[A1, A2, A3, A4], A2),
            // PARKING: its indicator, on every beat
            Wind::from(&[A1, A2, A3, A4], A2),
            // SATURN RETURNS: the night opens, the ring settles, and it hums
            Wind::from(&[A1, A2, A3, A4], A3),
            // THE LAST GRAIN: you slide, and slide, one grain falls
            Wind::from(&[A1, A2, A3, A4], A2),
        ],
    },
    Row {
        fighter: "VIBRAPHONE",
        winds: [
            // Bedtime: the mallet creeps up, and is raised
            Wind::from(&[A3, A4], A2),
            // COUNTING SHEEP: three hops up to the fence
            Wind::from(&[A2, A3, A4], A2N),
            // CONTAGIOUS: one note yawns, wider in three steps
            Wind::from(&[A1, A2, A2N, A3, A3N], A2N),
            // SWEET DREAMS: over, and over, and over, tireder each time
            Wind::from(&[A2, A3, A4], A2),
        ],
    },
];
