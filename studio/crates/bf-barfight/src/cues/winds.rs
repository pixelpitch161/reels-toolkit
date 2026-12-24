//! When the thing of each of the 200 attacks leaves and on which beats its wind-up strikes: the table behind
//! [`super::leaves`] and [`super::gestures`], fighter by fighter in the kits' order. The beats are those the shows
//! strike on, so that what is seen and what is heard are one beat; an attack whose show gives its thing no time of its
//! own leaves by its path. A show that also strikes in the last eighth does so in silence: the breath is nobody's.

use super::{A1, A1N, A2, A2N, A3, A3N, A4, A4N, Row, Wind};

/// The table: a row a fighter.
#[rustfmt::skip]
pub(super) const WINDS: [Row; 50] = [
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
            // WA-WA
            Wind::from(&[A1N, A2, A3, A3N], A4N),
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
            // VALKYRIE RIDE
            Wind::from(&[A1, A2, A3], A4),
            // SHIELD CHARGE
            Wind::from(&[A1, A2, A3, A4], A4),
            // SPLITTING THE ANVIL
            Wind::from(&[A2, A3], A4N),
        ],
    },
    Row {
        fighter: "MELLOPHONE",
        winds: [
            // Slapback
            Wind::from(&[A1N], A2N),
            // HORNS UP
            Wind::from(&[A2, A2N, A3], A4),
            // PRESS BOX
            Wind::from(&[A1N, A2, A2N, A3, A3N], A4N),
            // STADIUM ECHO
            Wind::from(&[A1, A2, A3N], A4N),
        ],
    },
    Row {
        fighter: "HORN",
        winds: [
            // Flamethrower
            Wind::from(&[A2, A3], A4),
            // STOPPED HORN
            Wind::from(&[A1, A2, A3, A4], A4),
            // HORN RIP
            Wind::from(&[A2, A4], A4N),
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
            // POWER SLIDE
            Wind::from(&[A1N, A2], A3),
            // PEDAL TONE
            Wind::from(&[A1N, A2N, A4], A4N),
        ],
    },
    Row {
        fighter: "TUBA",
        winds: [
            // The bell
            Wind::from(&[A2N, A3, A4], A4),
            // OOMPAH
            Wind::from(&[A1, A2], A4),
            // BRASS WALL
            Wind::from(&[A1, A2, A3, A4], A4),
            // SUBSONIC
            Wind::from(&[A1, A2, A3], A4N),
        ],
    },
    Row {
        fighter: "EUPHONIUM",
        winds: [
            // Bell mortar
            Wind::from(&[A2, A3], A3),
            // MARCHING ORDERS
            Wind::from(&[A1, A2, A3], A3),
            // IDENTITY CRISIS
            Wind::by_path(&[A1, A2]),
            // NOT A TUBA
            Wind::from(&[A2, A3, A3N], A4),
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
            // PICCOLO
            Wind::from(&[A1, A2N], A3),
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
            // Endpin anchor
            Wind::from(&[A1, A2], A4),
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
            // ENDLESS NOTE
            Wind::from(&[A1, A3N], A4N),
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
            // STILL WATER
            Wind::from(&[A1N, A3], A2),
            // NEITHER ENGLISH NOR A HORN
            Wind::from(&[A2, A3], A4N),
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
            // Hornet swarm
            Wind::from(&[A1, A1N, A2, A2N], A4),
            // KICK THE HIVE
            Wind::from(&[A1, A2], A2N),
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
            // SATELLITE
            Wind::from(&[A2, A3, A4], A4),
            // LAST DANCE
            Wind::by_path(&[A1, A2, A3]),
        ],
    },
    Row {
        fighter: "TENOR SAX",
        winds: [
            // Finders keepers
            Wind::from(&[A1, A3, A4], A2),
            // MY KIDS!
            Wind::from(&[A1, A1N, A2, A4], A4N),
            // DO NOT FEED
            Wind::from(&[A1, A3, A3N, A4], A2),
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
            // SKANK
            Wind::from(&[A1N], A4N),
            // CABLE SNAP
            Wind::from(&[A2, A3, A4], A4N),
        ],
    },
    Row {
        fighter: "BASS SAX",
        winds: [
            // Pad bumpers
            Wind::from(&[A1], A3),
            // FLIPPERS
            Wind::by_path(&[A2, A2N]),
            // MULTIBALL
            Wind::from(&[A1, A3], A3),
            // TILT
            Wind::from(&[A1, A2, A2N], A3),
        ],
    },
    Row {
        fighter: "SOPRILLO SAX",
        winds: [
            // Run rings (live wire)
            Wind::from(&[A1], A3),
            // YOUR OWN SIZE
            Wind::from(&[A1, A2], A3),
            // SMALL WORLD
            Wind::from(&[A1N, A2, A2N], A3),
            // 33 CENTIMETRES
            Wind::from(&[A1, A1N, A2N, A3], A4N),
        ],
    },
    Row {
        fighter: "SUB-CONTRABASS SAX",
        winds: [
            // 26 Hertz (lacquer)
            Wind::from(&[A1, A3, A4], A2),
            // 13 METRES
            Wind::from(&[A1, A1N, A2], A4N),
            // WORLD RECORD
            Wind::from(&[A1, A1N, A2, A2N, A3, A3N], A4),
            // 164 YEARS
            Wind::from(&[A1, A3, A3N, A4], A2),
        ],
    },
    Row {
        fighter: "VIOLIN",
        winds: [
            // Bow blade
            Wind::from(&[A1N], A4),
            // PIZZICATO
            Wind::from(&[A1N, A2N, A3], A4),
            // TREMOLO
            Wind::from(&[A1, A3], A4),
            // SCREECH
            Wind::from(&[A1N, A2N], A3N),
        ],
    },
    Row {
        fighter: "VIOLA",
        winds: [
            // Counting rests
            Wind::from(&[A2, A3], A3N),
            // DOUBLE STOP
            Wind::from(&[A1N, A2N], A3),
            // MELODY AT LAST
            Wind::from(&[A1], A2),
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
            // TAKE A BOW
            Wind::from(&[A1, A2, A3], A4N),
            // LAST TRY, HONEST
            Wind::from(&[A1N, A2, A2N], A3),
        ],
    },
    Row {
        fighter: "CONTRABASS",
        winds: [
            // Walking bass
            Wind::by_path(&[A1]),
            // SLAP BASS
            Wind::from(&[A1N], A4),
            // DOUBLE TIME
            Wind::by_path(&[A1, A2, A2N]),
            // THE ELEPHANT
            Wind::by_path(&[A1, A2, A3]),
        ],
    },
    Row {
        fighter: "OCTOBASS",
        winds: [
            // Lever punch
            Wind::from(&[A2N, A3, A3N, A4], A4N),
            // FOOT PEDAL
            Wind::from(&[A2, A3], A3N),
            // SEVEN LEVERS
            Wind::from(&[A1N, A2, A2N, A3], A4),
            // BELOW HEARING
            Wind::from(&[A2, A3N, A4], A4N),
        ],
    },
    Row {
        fighter: "HARP",
        winds: [
            // Glissando
            Wind::from(&[A1, A2], A4),
            // HARP SEAL
            Wind::by_path(&[A1]),
            // SEALED
            Wind::by_path(&[A1]),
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
            // HANG TEN
            Wind::from(&[A1, A2], A3),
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
            // Pick toss
            Wind::from(&[A1N, A2], A3N),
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
            // Paradiddle
            Wind::from(&[A1, A2, A3], A3N),
            // FLAM
            Wind::from(&[A1, A2, A3], A3N),
            // RIMSHOT
            Wind::from(&[A1, A3], A2),
            // BUZZ ROLL
            Wind::from(&[A1], A4),
        ],
    },
    Row {
        fighter: "BASS DRUM",
        winds: [
            // Steamroller
            Wind::from(&[A1, A2, A3], A3N),
            // HEARTBEAT
            Wind::from(&[A1, A2, A3, A4], A2),
            // DRUM ROLL
            Wind::from(&[A1, A2, A3, A4], A4),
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
            // Mallet run
            Wind::from(&[A1, A2, A3], A3N),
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
            // Piano roll
            Wind::from(&[A1], A2),
            // SUSTAIN
            Wind::from(&[A1, A2N], A4),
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
            // CATHEDRAL
            Wind::from(&[A1, A2, A3], A3N),
            // PULL ALL STOPS
            Wind::from(&[A1, A2, A3, A4], A4),
            // TOCCATA
            Wind::from(&[A1, A1N, A2, A2N, A3, A3N], A4N),
        ],
    },
    Row {
        fighter: "ACCORDION",
        winds: [
            // Bellows bite
            Wind::from(&[A1, A2], A2N),
            // POLKA
            Wind::from(&[A1, A2, A3], A4),
            // SQUEEZEBOX
            Wind::from(&[A1, A2, A3, A4], A3),
            // FULL BELLOWS
            Wind::from(&[A1, A2], A3),
        ],
    },
    Row {
        fighter: "SYNTH",
        winds: [
            // Drag and drop
            Wind::from(&[A1, A2, A2N], A3),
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
            // The ring is the record
            Wind::from(&[A1, A2, A3, A4], A4),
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
            // Karaoke line
            Wind::from(&[A1, A1N, A2, A3, A4], A4),
            // DOO-WOP
            Wind::from(&[A1, A2, A3, A4], A2),
            // WORD STEPS
            Wind::from(&[A1, A2N, A3, A3N, A4], A2),
            // MIC DROP
            Wind::from(&[A1], A4N),
        ],
    },
];
