//! The abilities' roster settings: [`AbilityCfg`] and its kinds. The five kinds FLUTE and TROMBONE fight with and
//! `shield` are typed here; each further kind of the kit has its own module (`roster::abilities::<kind>`), owned by
//! its fighter's port, and loads as [`AbilityKind::Unsupported`] until that module's `PORTED` is true.

use std::collections::BTreeMap;

use serde_json::Value as Json;

use crate::roster::{Entry, RosterError, join};

pub mod altissimo;
pub mod amber;
pub mod arc;
pub mod bad_edit;
pub mod barrage;
pub mod beam;
pub mod below_hearing;
pub mod buzz;
pub mod buzz_roll;
pub mod cannons;
pub mod chair_reaction;
pub mod clamp;
pub mod company_front;
pub mod constrict;
pub mod copy;
pub mod counting_sheep;
pub mod dead_stroke;
pub mod derby;
pub mod detune;
pub mod doo_wop;
pub mod double_stop;
pub mod drum_roll;
pub mod earthquake;
pub mod encore;
pub mod endless;
pub mod far;
pub mod first_chair;
pub mod five_octaves;
pub mod flam;
pub mod flank;
pub mod flash_spin;
pub mod flick;
pub mod flippers;
pub mod foot_pedal;
pub mod fork;
pub mod fret_slide;
pub mod full_house;
pub mod full_set;
pub mod great_serpent;
pub mod greatest_hits;
pub mod happy_returns;
pub mod hatchling;
pub mod headstock;
pub mod heartbeat;
pub mod hive;
pub mod hook;
pub mod horns_up;
pub mod hot_pipes;
pub mod inversion;
pub mod joke;
pub mod joust;
pub mod lash;
pub mod last_grain;
pub mod last_laugh;
pub mod lights_out;
pub mod magic_bells;
pub mod magnet;
pub mod melody;
pub mod meteor;
pub mod mind_glass;
pub mod monument;
pub mod mountain;
pub mod multiball;
pub mod musical_chairs;
pub mod neither;
pub mod not_a_euphonium;
pub mod octave;
pub mod offbeat;
pub mod one_drop;
pub mod over_band;
pub mod pedal_slide;
pub mod pipe_box;
pub mod prelude;
pub mod press_box;
pub mod private_cloud;
pub mod queen;
pub mod record;
pub mod rewind;
pub mod rhapsody;
pub mod rimshot;
pub mod ring_the_bell;
pub mod river;
pub mod runoff;
pub mod runway;
pub mod seven_levers;
pub mod shatter;
pub mod shed_skin;
pub mod shield_charge;
pub mod shredder;
pub mod shrink;
pub mod slap;
pub mod slingshot;
pub mod smash;
pub mod snap;
pub mod snip;
pub mod split_anvil;
pub mod spout;
pub mod stadium_echo;
pub mod stagedive;
pub mod stampede;
pub mod still_water;
pub mod stoptime;
pub mod stuck_loop;
pub mod stun;
pub mod subtone;
pub mod suspension;
pub mod sustain;
pub mod swan;
pub mod sweep;
pub mod sweet_dreams;
pub mod take_a_number;
pub mod take_wing;
pub mod tapping;
pub mod the_works;
pub mod tilt;
pub mod tiny;
pub mod tremolo;
pub mod twin;
pub mod up_and_away;
pub mod valkyrie_ride;
pub mod vibe_check;
pub mod vibrato;
pub mod water_key;
pub mod whip;
pub mod word_steps;
pub mod world;
pub mod wreath;
pub mod wrong_door;
pub mod years;

/// An ability.
#[derive(Clone, Debug, PartialEq)]
pub struct AbilityCfg {
    /// Its name, such as `FLUTTER TONGUE`.
    pub name: String,
    /// Its kind.
    pub kind: AbilityKind,
    /// Every number in the entry (ints as `f64`; all of the roster's are exact), by name: `every_bars`,
    /// `dur_beats`, `mult`, `speed`, `radius`, `dmg`, `knock`, `tele`, ...
    pub params: BTreeMap<String, f64>,
    /// A shockwave's or wave's `slow` (`ab.get('slow')`: the enemy it hits moves at `mult` x speed for `dur` s).
    /// `None` when the entry has none or one Python counts as false (an empty table).
    pub slow: Option<SlowCfg>,
    /// A wave's `detune` (OBOE's ILL WIND, `fight.py` 2845 to 2846, 3069 to 3071): `None` unless the option is ported
    /// ([`detune::PORTED`]) and the entry has one Python counts as true.
    pub detune: Option<detune::DetuneCfg>,
    /// What an ability of a kit kind holds besides its numbers ([`AbilitySettings::Plain`] for the kinds that hold
    /// only numbers, and for every kind not ported).
    pub settings: AbilitySettings,
}

impl AbilityCfg {
    /// `params[name]`, when the entry has it.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.params.get(name).copied()
    }
}

/// An ability's `slow` option.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlowCfg {
    /// The speed multiplier while slowed.
    pub mult: f64,
    /// Seconds it lasts.
    pub dur: f64,
}

/// An ability kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbilityKind {
    /// `haste`: the fighter's grid runs `mult` x faster for `dur` s or `dur_beats` beats.
    Haste,
    /// `dance`: the cobras chase the enemy (SNAKE DANCE).
    Dance,
    /// `wave`: a ring that spreads from the fighter.
    Wave,
    /// `shockwave`: a ring that spreads from the fighter (it may slow).
    Shockwave,
    /// `slam`: a telegraphed strike where the enemy is heading.
    Slam,
    /// `shield`: hits on the fighter are blocked for `dur` s or `dur_beats` beats (TUBA, HORN, ORGAN; `fight.py` 2847
    /// to 2848).
    Shield,
    /// `sustain`: PIANO's SUSTAIN (`fight.py` `trigger` 2941 to 2943).
    Sustain,
    /// `arc`: PIANO's 88 KEYS ARC (`fight.py` `trigger` 2852 to 2858).
    Arc,
    /// `runoff`: PIANO's 88 KEYS (`fight.py` `trigger` 2944 to 2945).
    Runoff,
    /// `beam`: TRUMPET's HIGH C (`fight.py` `trigger` 2870 to 2871).
    Beam,
    /// `stun`: CLARINET's SQUEAK (`fight.py` `trigger` 2889 to 2892).
    Stun,
    /// `rhapsody`: CLARINET's RHAPSODY (`fight.py` `trigger` 2930 to 2932 (the chain runs in `jump_tick`)).
    Rhapsody,
    /// `snip`: OBOE's DOUBLE REED (`fight.py` `trigger` 2882 to 2883).
    Snip,
    /// `endless`: OBOE's ENDLESS NOTE (`fight.py` `trigger` 2884 to 2888).
    Endless,
    /// `flash_spin`: SOUSAPHONE's HORN FLASH (`fight.py` `trigger` 2977 to 2979).
    FlashSpin,
    /// `company_front`: SOUSAPHONE's COMPANY FRONT (`fight.py` `trigger` 2980 to 2982).
    CompanyFront,
    /// `runway`: TENOR SAX's WALK THE BAR (`fight.py` `trigger` 2966 to 2968).
    Runway,
    /// `subtone`: TENOR SAX's SUBTONE (`fight.py` `trigger` 2969 to 2972).
    Subtone,
    /// `stagedive`: TENOR SAX's STAGE DIVE (`fight.py` `trigger` 2973 to 2976).
    Stagedive,
    /// `octave`: ALTO SAX's OCTAVE KEY (`fight.py` `trigger` 2958 to 2960).
    Octave,
    /// `altissimo`: ALTO SAX's ALTISSIMO (`fight.py` `trigger` 2961 to 2963).
    Altissimo,
    /// `encore`: ALTO SAX's ENCORE (`fight.py` `trigger` 2964 to 2965).
    Encore,
    /// `twin`: BASS CLARINET's MULTIPHONICS (`fight.py` `trigger` 2897 to 2899).
    Twin,
    /// `lights_out`: BASS CLARINET's LIGHTS OUT (`fight.py` `trigger` 2895 to 2896).
    LightsOut,
    /// `slap`: CONTRABASS's SLAP BASS (`fight.py` `trigger` 2946 to 2947).
    Slap,
    /// `stampede`: CONTRABASS's THE ELEPHANT (`fight.py` `trigger` 2953 to 2954).
    Stampede,
    /// `hook`: BASSOON's BOCAL HOOK (`fight.py` `trigger` 2915 to 2916).
    Hook,
    /// `mountain`: BASSOON's MOUNTAIN KING (`fight.py` `trigger` 2917 to 2918).
    Mountain,
    /// `flick`: HORN's FINAL FLICK (`fight.py` `trigger` 2880 to 2881).
    Flick,
    /// `whip`: ACOUSTIC's FINGERPICK (`fight.py` `trigger` 2872 to 2873).
    Whip,
    /// `sweep`: ACOUSTIC's BIG STRUM (`fight.py` `trigger` 2872 to 2873).
    Sweep,
    /// `fork`: ELECTRIC's DISTORTION (`fight.py` `trigger` 2933 to 2935).
    Fork,
    /// `tapping`: ELECTRIC's TAPPING (`fight.py` `trigger` 2936 to 2938).
    Tapping,
    /// `smash`: ELECTRIC's the smash (`fight.py` `trigger` 2939 to 2940).
    Smash,
    /// `vibrato`: CELLO's VIBRATO (`fight.py` `trigger` 2955 to 2957).
    Vibrato,
    /// `prelude`: CELLO's PRELUDE (`fight.py` `trigger` 2948 to 2950).
    Prelude,
    /// `swan`: CELLO's SWAN SONG (`fight.py` `trigger` 2951 to 2952).
    Swan,
    /// `heartbeat`: BASS DRUM's HEARTBEAT (`fight.py` `trigger` 2983 to 2984).
    Heartbeat,
    /// `drum_roll`: BASS DRUM's DRUM ROLL (`fight.py` `trigger` 2985 to 2986).
    DrumRoll,
    /// `cannons`: BASS DRUM's 1812 OVERTURE (`fight.py` `trigger` 2987 to 2988).
    Cannons,
    /// `copy`: EUPHONIUM's IDENTITY CRISIS (`fight.py` `trigger` 2893 to 2894).
    Copy,
    /// `barrage`: EUPHONIUM's NOT A TUBA (`fight.py` `trigger` 2900 to 2901).
    Barrage,
    /// `clamp`: ACCORDION's FULL BELLOWS (`fight.py` `trigger` 2876 to 2877; milestone 4).
    Clamp,
    /// `rewind`: TURNTABLES's REWIND (`fight.py` `trigger` 2866 to 2867; milestone 4).
    Rewind,
    /// `lash`: SYNTH's SAWTOOTH (`fight.py` `trigger` 2868 to 2869; milestone 4).
    Lash,
    /// `spout`: UKULELE's UKE-NADO (`fight.py` `trigger` 2872 to 2873; milestone 4).
    Spout,
    /// `offbeat`: BARI SAX's SKANK (`fight.py` `trigger` 2911 to 2914; milestone 4).
    Offbeat,
    /// `derby`: CORNET's DERBY HAT (a from-scratch fighter).
    Derby,
    /// `stoptime`: CORNET's STOP-TIME (a from-scratch fighter).
    Stoptime,
    /// `snap`: BARI SAX's CABLE SNAP (`fight.py` `trigger` 2919 to 2920; milestone 4).
    Snap,
    /// `double_stop`: VIOLA's DOUBLE STOP (`fight.py` `trigger` 2928 to 2929; milestone 4).
    DoubleStop,
    /// `melody`: VIOLA's MELODY AT LAST (`fight.py` `trigger` 2923 to 2927; milestone 4).
    Melody,
    /// `joke`: VIOLA's VIOLA JOKE (`fight.py` `trigger` 2921 to 2922; milestone 4).
    Joke,
    /// `water_key`: CONTRABASSOON's WATER KEY (made in the Studio).
    WaterKey,
    /// `hot_pipes`: CONTRABASSOON's HOT PIPES (made in the Studio).
    HotPipes,
    /// `pipe_box`: CONTRABASSOON's FIVE AND A HALF METRES (made in the Studio).
    PipeBox,
    /// `tremolo`: MARIMBA's TREMOLO (a Studio kind).
    Tremolo,
    /// `dead_stroke`: MARIMBA's DEAD STROKE (a Studio kind).
    DeadStroke,
    /// `five_octaves`: MARIMBA's FIVE OCTAVES (a Studio kind).
    FiveOctaves,
    /// `over_band`: PICCOLO's OVER THE BAND (a Studio kind).
    OverBand,
    /// `shatter`: PICCOLO's GLASS SHATTER (a Studio kind).
    Shatter,
    /// `hive`: SOPRANO SAX's KICK THE HIVE (a Studio kind).
    Hive,
    /// `buzz`: SOPRANO SAX's BUZZ OFF (a Studio kind).
    Buzz,
    /// `queen`: SOPRANO SAX's QUEEN (a Studio kind).
    Queen,
    /// `horns_up`: MELLOPHONE's HORNS UP (a Studio kind).
    HornsUp,
    /// `press_box`: MELLOPHONE's PRESS BOX (a Studio kind).
    PressBox,
    /// `stadium_echo`: MELLOPHONE's STADIUM ECHO (a Studio kind).
    StadiumEcho,
    /// `pedal_slide`: TIMPANI's PEDAL SLIDE (a Studio kind).
    PedalSlide,
    /// `full_set`: TIMPANI's FULL SET (a Studio kind).
    FullSet,
    /// `flank`: FLUGELHORN's FLANKING CALL (a Studio kind).
    Flank,
    /// `take_wing`: FLUGELHORN's TAKE WING (a Studio kind).
    TakeWing,
    /// `flam`: SNARE DRUM's FLAM (a Studio kind).
    Flam,
    /// `rimshot`: SNARE DRUM's RIMSHOT (a Studio kind).
    Rimshot,
    /// `buzz_roll`: SNARE DRUM's BUZZ ROLL (a Studio kind).
    BuzzRoll,
    /// `foot_pedal`: OCTOBASS's FOOT PEDAL (a Studio kind).
    FootPedal,
    /// `seven_levers`: OCTOBASS's SEVEN LEVERS (a Studio kind).
    SevenLevers,
    /// `below_hearing`: OCTOBASS's BELOW HEARING (a Studio kind).
    BelowHearing,
    /// `shed_skin`: OPHICLEIDE's SHED SKIN (a Studio kind).
    ShedSkin,
    /// `constrict`: OPHICLEIDE's CONSTRICT (a Studio kind).
    Constrict,
    /// `great_serpent`: OPHICLEIDE's THE SERPENT (a Studio kind).
    GreatSerpent,
    /// `flippers`: BASS SAX's FLIPPERS (a Studio kind).
    Flippers,
    /// `multiball`: BASS SAX's MULTIBALL (a Studio kind).
    Multiball,
    /// `tilt`: BASS SAX's TILT (a Studio kind).
    Tilt,
    /// `river`: ENGLISH HORN's RIVER OF TUONELA (a Studio kind).
    River,
    /// `still_water`: ENGLISH HORN's STILL WATER (a Studio kind).
    StillWater,
    /// `neither`: ENGLISH HORN's NEITHER ENGLISH NOR A HORN (a Studio kind).
    Neither,
    /// `far`: SUB-CONTRABASS SAX's 13 METRES (a Studio kind).
    Far,
    /// `record`: SUB-CONTRABASS SAX's WORLD RECORD (a Studio kind).
    Record,
    /// `years`: SUB-CONTRABASS SAX's 164 YEARS (a Studio kind).
    Years,
    /// `shrink`: SOPRILLO SAX's YOUR OWN SIZE (a Studio kind).
    Shrink,
    /// `world`: SOPRILLO SAX's SMALL WORLD (a Studio kind).
    World,
    /// `tiny`: SOPRILLO SAX's 33 CENTIMETRES (a Studio kind).
    Tiny,
    /// `valkyrie_ride`: BASS TRUMPET's VALKYRIE RIDE (a Studio kind).
    ValkyrieRide,
    /// `shield_charge`: BASS TRUMPET's SHIELD CHARGE (a Studio kind).
    ShieldCharge,
    /// `split_anvil`: BASS TRUMPET's SPLITTING THE ANVIL (a Studio kind).
    SplitAnvil,
    /// `fret_slide`: BASS GUITAR's FRET SLIDE (a Studio kind).
    FretSlide,
    /// `headstock`: BASS GUITAR's HEADSTOCK SWING (a Studio kind).
    Headstock,
    /// `slingshot`: BASS GUITAR's SLINGSHOT (a Studio kind).
    Slingshot,
    /// `inversion`: BARITONE HORN's INVERSION (a Studio kind).
    Inversion,
    /// `suspension`: BARITONE HORN's SUSPENSION (a Studio kind).
    Suspension,
    /// `not_a_euphonium`: BARITONE HORN's NOT A EUPHONIUM (a Studio kind).
    NotAEuphonium,
    /// `doo_wop`: VOICE's DOO-WOP (a Studio kind).
    DooWop,
    /// `word_steps`: VOICE's WORD STEPS (a Studio kind).
    WordSteps,
    /// `wreath`: BASS TROMBONE's CONDOLENCES. (a Studio kind).
    Wreath,
    /// `monument`: BASS TROMBONE's MIND THE STEP. (a Studio kind).
    Monument,
    /// `last_laugh`: BASS TROMBONE's LAST LAUGH! (a Studio kind).
    LastLaugh,
    /// `earthquake`: VOICE's MIC DROP (a Studio kind).
    Earthquake,
    /// `stuck_loop`: BASS RECORDER's STUCK ON REPEAT (a Studio kind).
    StuckLoop,
    /// `bad_edit`: BASS RECORDER's BAD EDIT (a Studio kind).
    BadEdit,
    /// `greatest_hits`: BASS RECORDER's GREATEST HITS (a Studio kind).
    GreatestHits,
    /// `take_a_number`: CONTRA-ALTO CLARINET's TAKE A NUMBER (a Studio kind).
    TakeANumber,
    /// `magnet`: CONTRA-ALTO CLARINET's PULLED INTO A MEETING (a Studio kind).
    Magnet,
    /// `shredder`: CONTRA-ALTO CLARINET's NO PAPERCLIPS (a Studio kind).
    Shredder,
    /// `mind_glass`: CIMBASSO's MIND THE GLASS (a Studio kind).
    MindGlass,
    /// `wrong_door`: CIMBASSO's WRONG DOOR (a Studio kind).
    WrongDoor,
    /// `full_house`: CIMBASSO's FULL HOUSE (a Studio kind).
    FullHouse,
    /// `private_cloud`: BASS FLUTE's JUST YOU (a Studio kind).
    PrivateCloud,
    /// `up_and_away`: BASS FLUTE's UP AND AWAY (a Studio kind).
    UpAndAway,
    /// `one_drop`: BASS FLUTE's ONE DROP (a Studio kind).
    OneDrop,
    /// `musical_chairs`: ALTO CLARINET's MUSICAL CHAIRS (a Studio kind).
    MusicalChairs,
    /// `chair_reaction`: ALTO CLARINET's CHAIR REACTION (a Studio kind).
    ChairReaction,
    /// `first_chair`: ALTO CLARINET's FIRST CHAIR (a Studio kind).
    FirstChair,
    /// `hatchling`: SARRUSOPHONE's BABY TEETH (a Studio kind).
    Hatchling,
    /// `amber`: SARRUSOPHONE's STUCK IN AMBER (a Studio kind).
    Amber,
    /// `meteor`: SARRUSOPHONE's METEOR SNACK (a Studio kind).
    Meteor,
    /// `magic_bells`: GLOCKENSPIEL's MAGIC BELLS (a Studio kind).
    MagicBells,
    /// `joust`: GLOCKENSPIEL's JOUST (a Studio kind).
    Joust,
    /// `ring_the_bell`: GLOCKENSPIEL's RING THE BELL (a Studio kind).
    RingTheBell,
    /// `the_works`: BASS OBOE's THE WORKS (a Studio kind).
    TheWorks,
    /// `happy_returns`: BASS OBOE's HAPPY RETURNS (a Studio kind).
    HappyReturns,
    /// `last_grain`: BASS OBOE's THE LAST GRAIN (a Studio kind).
    LastGrain,
    /// `counting_sheep`: VIBRAPHONE's COUNTING SHEEP (a Studio kind).
    CountingSheep,
    /// `vibe_check`: VIBRAPHONE's VIBE CHECK (a Studio kind).
    VibeCheck,
    /// `sweet_dreams`: VIBRAPHONE's SWEET DREAMS (a Studio kind).
    SweetDreams,
    /// A kind the engine has not ported yet, or a ported kind with an option it has not ported, written
    /// `kind+option` (OBOE's `"wave+detune"`).
    Unsupported(String),
}

/// What an ability holds besides its numbers, by kind: each kit kind's own settings (`roster::abilities::<kind>`).
#[derive(Clone, Debug, PartialEq)]
pub enum AbilitySettings {
    /// Nothing besides the numbers: the kinds FLUTE and TROMBONE use, `shield`, and every kind not ported.
    Plain,
    /// Kind `sustain`.
    Sustain(sustain::SustainCfg),
    /// Kind `arc`.
    Arc(arc::ArcCfg),
    /// Kind `runoff`.
    Runoff(runoff::RunoffCfg),
    /// Kind `beam`.
    Beam(beam::BeamCfg),
    /// Kind `stun`.
    Stun(stun::StunCfg),
    /// Kind `rhapsody`.
    Rhapsody(rhapsody::RhapsodyCfg),
    /// Kind `snip`.
    Snip(snip::SnipCfg),
    /// Kind `endless`.
    Endless(endless::EndlessCfg),
    /// Kind `flash_spin`.
    FlashSpin(flash_spin::FlashSpinCfg),
    /// Kind `company_front`.
    CompanyFront(company_front::CompanyFrontCfg),
    /// Kind `runway`.
    Runway(runway::RunwayCfg),
    /// Kind `subtone`.
    Subtone(subtone::SubtoneCfg),
    /// Kind `stagedive`.
    Stagedive(stagedive::StagediveCfg),
    /// Kind `octave`.
    Octave(octave::OctaveCfg),
    /// Kind `altissimo`.
    Altissimo(altissimo::AltissimoCfg),
    /// Kind `encore`.
    Encore(encore::EncoreCfg),
    /// Kind `twin`.
    Twin(twin::TwinCfg),
    /// Kind `lights_out`.
    LightsOut(lights_out::LightsOutCfg),
    /// Kind `slap`.
    Slap(slap::SlapCfg),
    /// Kind `stampede`.
    Stampede(stampede::StampedeCfg),
    /// Kind `hook`.
    Hook(hook::HookCfg),
    /// Kind `mountain`.
    Mountain(mountain::MountainCfg),
    /// Kind `flick`.
    Flick(flick::FlickCfg),
    /// Kind `whip`.
    Whip(whip::WhipCfg),
    /// Kind `sweep`.
    Sweep(sweep::SweepCfg),
    /// Kind `fork`.
    Fork(fork::ForkCfg),
    /// Kind `tapping`.
    Tapping(tapping::TappingCfg),
    /// Kind `smash`.
    Smash(smash::SmashCfg),
    /// Kind `vibrato`.
    Vibrato(vibrato::VibratoCfg),
    /// Kind `prelude`.
    Prelude(prelude::PreludeCfg),
    /// Kind `swan`.
    Swan(swan::SwanCfg),
    /// Kind `heartbeat`.
    Heartbeat(heartbeat::HeartbeatCfg),
    /// Kind `drum_roll`.
    DrumRoll(drum_roll::DrumRollCfg),
    /// Kind `cannons`.
    Cannons(cannons::CannonsCfg),
    /// Kind `copy`.
    Copy(copy::CopyCfg),
    /// Kind `barrage`.
    Barrage(barrage::BarrageCfg),
    /// Kind `clamp`.
    Clamp(clamp::ClampCfg),
    /// Kind `rewind`.
    Rewind(rewind::RewindCfg),
    /// Kind `lash`.
    Lash(lash::LashCfg),
    /// Kind `spout`.
    Spout(spout::SpoutCfg),
    /// Kind `offbeat`.
    Offbeat(offbeat::OffbeatCfg),
    /// Kind `derby`.
    Derby(derby::DerbyCfg),
    /// Kind `stoptime`.
    Stoptime(stoptime::StoptimeCfg),
    /// Kind `snap`.
    Snap(snap::SnapCfg),
    /// Kind `double_stop`.
    DoubleStop(double_stop::DoubleStopCfg),
    /// Kind `melody`.
    Melody(melody::MelodyCfg),
    /// Kind `joke`.
    Joke(joke::JokeCfg),
    /// Kind `water_key`.
    WaterKey(water_key::WaterKeyCfg),
    /// Kind `hot_pipes`.
    HotPipes(hot_pipes::HotPipesCfg),
    /// Kind `pipe_box`.
    PipeBox(pipe_box::PipeBoxCfg),
    /// Kind `tremolo`.
    Tremolo(tremolo::TremoloCfg),
    /// Kind `dead_stroke`.
    DeadStroke(dead_stroke::DeadStrokeCfg),
    /// Kind `five_octaves`.
    FiveOctaves(five_octaves::FiveOctavesCfg),
    /// Kind `over_band`.
    OverBand(over_band::OverBandCfg),
    /// Kind `shatter`.
    Shatter(shatter::ShatterCfg),
    /// Kind `hive`.
    Hive(hive::HiveCfg),
    /// Kind `buzz`.
    Buzz(buzz::BuzzCfg),
    /// Kind `queen`.
    Queen(queen::QueenCfg),
    /// Kind `horns_up`.
    HornsUp(horns_up::HornsUpCfg),
    /// Kind `press_box`.
    PressBox(press_box::PressBoxCfg),
    /// Kind `stadium_echo`.
    StadiumEcho(stadium_echo::StadiumEchoCfg),
    /// Kind `pedal_slide`.
    PedalSlide(pedal_slide::PedalSlideCfg),
    /// Kind `full_set`.
    FullSet(full_set::FullSetCfg),
    /// Kind `flank`.
    Flank(flank::FlankCfg),
    /// Kind `take_wing`.
    TakeWing(take_wing::TakeWingCfg),
    /// Kind `flam`.
    Flam(flam::FlamCfg),
    /// Kind `rimshot`.
    Rimshot(rimshot::RimshotCfg),
    /// Kind `buzz_roll`.
    BuzzRoll(buzz_roll::BuzzRollCfg),
    /// Kind `foot_pedal`.
    FootPedal(foot_pedal::FootPedalCfg),
    /// Kind `seven_levers`.
    SevenLevers(seven_levers::SevenLeversCfg),
    /// Kind `below_hearing`.
    BelowHearing(below_hearing::BelowHearingCfg),
    /// Kind `shed_skin`.
    ShedSkin(shed_skin::ShedSkinCfg),
    /// Kind `constrict`.
    Constrict(constrict::ConstrictCfg),
    /// Kind `great_serpent`.
    GreatSerpent(great_serpent::GreatSerpentCfg),
    /// Kind `flippers`.
    Flippers(flippers::FlippersCfg),
    /// Kind `multiball`.
    Multiball(multiball::MultiballCfg),
    /// Kind `tilt`.
    Tilt(tilt::TiltCfg),
    /// Kind `river`.
    River(river::RiverCfg),
    /// Kind `still_water`.
    StillWater(still_water::StillWaterCfg),
    /// Kind `neither`.
    Neither(neither::NeitherCfg),
    /// Kind `far`.
    Far(far::FarCfg),
    /// Kind `record`.
    Record(record::RecordCfg),
    /// Kind `years`.
    Years(years::YearsCfg),
    /// Kind `shrink`.
    Shrink(shrink::ShrinkCfg),
    /// Kind `world`.
    World(world::WorldCfg),
    /// Kind `tiny`.
    Tiny(tiny::TinyCfg),
    /// Kind `valkyrie_ride`.
    ValkyrieRide(valkyrie_ride::ValkyrieRideCfg),
    /// Kind `shield_charge`.
    ShieldCharge(shield_charge::ShieldChargeCfg),
    /// Kind `split_anvil`.
    SplitAnvil(split_anvil::SplitAnvilCfg),
    /// Kind `fret_slide`.
    FretSlide(fret_slide::FretSlideCfg),
    /// Kind `headstock`.
    Headstock(headstock::HeadstockCfg),
    /// Kind `slingshot`.
    Slingshot(slingshot::SlingshotCfg),
    /// Kind `inversion`.
    Inversion(inversion::InversionCfg),
    /// Kind `suspension`.
    Suspension(suspension::SuspensionCfg),
    /// Kind `not_a_euphonium`.
    NotAEuphonium(not_a_euphonium::NotAEuphoniumCfg),
    /// Kind `doo_wop`.
    DooWop(doo_wop::DooWopCfg),
    /// Kind `word_steps`.
    WordSteps(word_steps::WordStepsCfg),
    /// Kind `wreath`.
    Wreath(wreath::WreathCfg),
    /// Kind `monument`.
    Monument(monument::MonumentCfg),
    /// Kind `last_laugh`.
    LastLaugh(last_laugh::LastLaughCfg),
    /// Kind `earthquake`.
    Earthquake(earthquake::EarthquakeCfg),
    /// Kind `stuck_loop`.
    StuckLoop(stuck_loop::StuckLoopCfg),
    /// Kind `bad_edit`.
    BadEdit(bad_edit::BadEditCfg),
    /// Kind `greatest_hits`.
    GreatestHits(greatest_hits::GreatestHitsCfg),
    /// Kind `take_a_number`.
    TakeANumber(take_a_number::TakeANumberCfg),
    /// Kind `magnet`.
    Magnet(magnet::MagnetCfg),
    /// Kind `shredder`.
    Shredder(shredder::ShredderCfg),
    /// Kind `mind_glass`.
    MindGlass(mind_glass::MindGlassCfg),
    /// Kind `wrong_door`.
    WrongDoor(wrong_door::WrongDoorCfg),
    /// Kind `full_house`.
    FullHouse(full_house::FullHouseCfg),
    /// Kind `private_cloud`.
    PrivateCloud(private_cloud::PrivateCloudCfg),
    /// Kind `up_and_away`.
    UpAndAway(up_and_away::UpAndAwayCfg),
    /// Kind `one_drop`.
    OneDrop(one_drop::OneDropCfg),
    /// Kind `musical_chairs`.
    MusicalChairs(musical_chairs::MusicalChairsCfg),
    /// Kind `chair_reaction`.
    ChairReaction(chair_reaction::ChairReactionCfg),
    /// Kind `first_chair`.
    FirstChair(first_chair::FirstChairCfg),
    /// Kind `hatchling`.
    Hatchling(hatchling::HatchlingCfg),
    /// Kind `amber`.
    Amber(amber::AmberCfg),
    /// Kind `meteor`.
    Meteor(meteor::MeteorCfg),
    /// Kind `magic_bells`.
    MagicBells(magic_bells::MagicBellsCfg),
    /// Kind `joust`.
    Joust(joust::JoustCfg),
    /// Kind `ring_the_bell`.
    RingTheBell(ring_the_bell::RingTheBellCfg),
    /// Kind `the_works`.
    TheWorks(the_works::TheWorksCfg),
    /// Kind `happy_returns`.
    HappyReturns(happy_returns::HappyReturnsCfg),
    /// Kind `last_grain`.
    LastGrain(last_grain::LastGrainCfg),
    /// Kind `counting_sheep`.
    CountingSheep(counting_sheep::CountingSheepCfg),
    /// Kind `vibe_check`.
    VibeCheck(vibe_check::VibeCheckCfg),
    /// Kind `sweet_dreams`.
    SweetDreams(sweet_dreams::SweetDreamsCfg),
}

impl AbilityKind {
    /// The kind's name in `fighters.py` (`ab['kind']`), as an `ability` event carries it. For a kind the engine has
    /// not ported it is the kind alone, without the `+option` an unported option adds.
    pub fn name(&self) -> &str {
        match self {
            AbilityKind::Haste => "haste",
            AbilityKind::Dance => "dance",
            AbilityKind::Wave => "wave",
            AbilityKind::Shockwave => "shockwave",
            AbilityKind::Slam => "slam",
            AbilityKind::Shield => "shield",
            AbilityKind::Sustain => "sustain",
            AbilityKind::Arc => "arc",
            AbilityKind::Runoff => "runoff",
            AbilityKind::Beam => "beam",
            AbilityKind::Stun => "stun",
            AbilityKind::Rhapsody => "rhapsody",
            AbilityKind::Snip => "snip",
            AbilityKind::Endless => "endless",
            AbilityKind::FlashSpin => "flash_spin",
            AbilityKind::CompanyFront => "company_front",
            AbilityKind::Runway => "runway",
            AbilityKind::Subtone => "subtone",
            AbilityKind::Stagedive => "stagedive",
            AbilityKind::Octave => "octave",
            AbilityKind::Altissimo => "altissimo",
            AbilityKind::Encore => "encore",
            AbilityKind::Twin => "twin",
            AbilityKind::LightsOut => "lights_out",
            AbilityKind::Slap => "slap",
            AbilityKind::Stampede => "stampede",
            AbilityKind::Hook => "hook",
            AbilityKind::Mountain => "mountain",
            AbilityKind::Flick => "flick",
            AbilityKind::Whip => "whip",
            AbilityKind::Sweep => "sweep",
            AbilityKind::Fork => "fork",
            AbilityKind::Tapping => "tapping",
            AbilityKind::Smash => "smash",
            AbilityKind::Vibrato => "vibrato",
            AbilityKind::Prelude => "prelude",
            AbilityKind::Swan => "swan",
            AbilityKind::Heartbeat => "heartbeat",
            AbilityKind::DrumRoll => "drum_roll",
            AbilityKind::Cannons => "cannons",
            AbilityKind::Copy => "copy",
            AbilityKind::Barrage => "barrage",
            AbilityKind::Clamp => "clamp",
            AbilityKind::Rewind => "rewind",
            AbilityKind::Lash => "lash",
            AbilityKind::Spout => "spout",
            AbilityKind::Offbeat => "offbeat",
            AbilityKind::Derby => "derby",
            AbilityKind::Stoptime => "stoptime",
            AbilityKind::Snap => "snap",
            AbilityKind::DoubleStop => "double_stop",
            AbilityKind::Melody => "melody",
            AbilityKind::Joke => "joke",
            AbilityKind::WaterKey => "water_key",
            AbilityKind::HotPipes => "hot_pipes",
            AbilityKind::PipeBox => "pipe_box",
            AbilityKind::Tremolo => "tremolo",
            AbilityKind::DeadStroke => "dead_stroke",
            AbilityKind::FiveOctaves => "five_octaves",
            AbilityKind::OverBand => "over_band",
            AbilityKind::Shatter => "shatter",
            AbilityKind::Hive => "hive",
            AbilityKind::Buzz => "buzz",
            AbilityKind::Queen => "queen",
            AbilityKind::HornsUp => "horns_up",
            AbilityKind::PressBox => "press_box",
            AbilityKind::StadiumEcho => "stadium_echo",
            AbilityKind::PedalSlide => "pedal_slide",
            AbilityKind::FullSet => "full_set",
            AbilityKind::Flank => "flank",
            AbilityKind::TakeWing => "take_wing",
            AbilityKind::Flam => "flam",
            AbilityKind::Rimshot => "rimshot",
            AbilityKind::BuzzRoll => "buzz_roll",
            AbilityKind::FootPedal => "foot_pedal",
            AbilityKind::SevenLevers => "seven_levers",
            AbilityKind::BelowHearing => "below_hearing",
            AbilityKind::ShedSkin => "shed_skin",
            AbilityKind::Constrict => "constrict",
            AbilityKind::GreatSerpent => "great_serpent",
            AbilityKind::Flippers => "flippers",
            AbilityKind::Multiball => "multiball",
            AbilityKind::Tilt => "tilt",
            AbilityKind::River => "river",
            AbilityKind::StillWater => "still_water",
            AbilityKind::Neither => "neither",
            AbilityKind::Far => "far",
            AbilityKind::Record => "record",
            AbilityKind::Years => "years",
            AbilityKind::Shrink => "shrink",
            AbilityKind::World => "world",
            AbilityKind::Tiny => "tiny",
            AbilityKind::ValkyrieRide => "valkyrie_ride",
            AbilityKind::ShieldCharge => "shield_charge",
            AbilityKind::SplitAnvil => "split_anvil",
            AbilityKind::FretSlide => "fret_slide",
            AbilityKind::Headstock => "headstock",
            AbilityKind::Slingshot => "slingshot",
            AbilityKind::Inversion => "inversion",
            AbilityKind::Suspension => "suspension",
            AbilityKind::NotAEuphonium => "not_a_euphonium",
            AbilityKind::DooWop => "doo_wop",
            AbilityKind::WordSteps => "word_steps",
            AbilityKind::Wreath => "wreath",
            AbilityKind::Monument => "monument",
            AbilityKind::LastLaugh => "last_laugh",
            AbilityKind::Earthquake => "earthquake",
            AbilityKind::StuckLoop => "stuck_loop",
            AbilityKind::BadEdit => "bad_edit",
            AbilityKind::GreatestHits => "greatest_hits",
            AbilityKind::TakeANumber => "take_a_number",
            AbilityKind::Magnet => "magnet",
            AbilityKind::Shredder => "shredder",
            AbilityKind::MindGlass => "mind_glass",
            AbilityKind::WrongDoor => "wrong_door",
            AbilityKind::FullHouse => "full_house",
            AbilityKind::PrivateCloud => "private_cloud",
            AbilityKind::UpAndAway => "up_and_away",
            AbilityKind::OneDrop => "one_drop",
            AbilityKind::MusicalChairs => "musical_chairs",
            AbilityKind::ChairReaction => "chair_reaction",
            AbilityKind::FirstChair => "first_chair",
            AbilityKind::Hatchling => "hatchling",
            AbilityKind::Amber => "amber",
            AbilityKind::Meteor => "meteor",
            AbilityKind::MagicBells => "magic_bells",
            AbilityKind::Joust => "joust",
            AbilityKind::RingTheBell => "ring_the_bell",
            AbilityKind::TheWorks => "the_works",
            AbilityKind::HappyReturns => "happy_returns",
            AbilityKind::LastGrain => "last_grain",
            AbilityKind::CountingSheep => "counting_sheep",
            AbilityKind::VibeCheck => "vibe_check",
            AbilityKind::SweetDreams => "sweet_dreams",
            AbilityKind::Unsupported(kind) => kind.split('+').next().unwrap_or(kind),
        }
    }

    /// The kind of this name; a kit kind whose module is not ported yet is [`AbilityKind::Unsupported`].
    pub(crate) fn from_name(kind: &str) -> AbilityKind {
        match kind {
            "haste" => AbilityKind::Haste,
            "dance" => AbilityKind::Dance,
            "wave" => AbilityKind::Wave,
            "shockwave" => AbilityKind::Shockwave,
            "slam" => AbilityKind::Slam,
            "shield" => AbilityKind::Shield,
            "sustain" if sustain::PORTED => AbilityKind::Sustain,
            "arc" if arc::PORTED => AbilityKind::Arc,
            "runoff" if runoff::PORTED => AbilityKind::Runoff,
            "beam" if beam::PORTED => AbilityKind::Beam,
            "stun" if stun::PORTED => AbilityKind::Stun,
            "rhapsody" if rhapsody::PORTED => AbilityKind::Rhapsody,
            "snip" if snip::PORTED => AbilityKind::Snip,
            "endless" if endless::PORTED => AbilityKind::Endless,
            "flash_spin" if flash_spin::PORTED => AbilityKind::FlashSpin,
            "company_front" if company_front::PORTED => AbilityKind::CompanyFront,
            "runway" if runway::PORTED => AbilityKind::Runway,
            "subtone" if subtone::PORTED => AbilityKind::Subtone,
            "stagedive" if stagedive::PORTED => AbilityKind::Stagedive,
            "octave" if octave::PORTED => AbilityKind::Octave,
            "altissimo" if altissimo::PORTED => AbilityKind::Altissimo,
            "encore" if encore::PORTED => AbilityKind::Encore,
            "twin" if twin::PORTED => AbilityKind::Twin,
            "lights_out" if lights_out::PORTED => AbilityKind::LightsOut,
            "slap" if slap::PORTED => AbilityKind::Slap,
            "stampede" if stampede::PORTED => AbilityKind::Stampede,
            "hook" if hook::PORTED => AbilityKind::Hook,
            "mountain" if mountain::PORTED => AbilityKind::Mountain,
            "flick" if flick::PORTED => AbilityKind::Flick,
            "whip" if whip::PORTED => AbilityKind::Whip,
            "sweep" if sweep::PORTED => AbilityKind::Sweep,
            "fork" if fork::PORTED => AbilityKind::Fork,
            "tapping" if tapping::PORTED => AbilityKind::Tapping,
            "smash" if smash::PORTED => AbilityKind::Smash,
            "vibrato" if vibrato::PORTED => AbilityKind::Vibrato,
            "prelude" if prelude::PORTED => AbilityKind::Prelude,
            "swan" if swan::PORTED => AbilityKind::Swan,
            "heartbeat" if heartbeat::PORTED => AbilityKind::Heartbeat,
            "drum_roll" if drum_roll::PORTED => AbilityKind::DrumRoll,
            "cannons" if cannons::PORTED => AbilityKind::Cannons,
            "copy" if copy::PORTED => AbilityKind::Copy,
            "barrage" if barrage::PORTED => AbilityKind::Barrage,
            "clamp" if clamp::PORTED => AbilityKind::Clamp,
            "rewind" if rewind::PORTED => AbilityKind::Rewind,
            "lash" if lash::PORTED => AbilityKind::Lash,
            "spout" if spout::PORTED => AbilityKind::Spout,
            "offbeat" if offbeat::PORTED => AbilityKind::Offbeat,
            "derby" if derby::PORTED => AbilityKind::Derby,
            "stoptime" if stoptime::PORTED => AbilityKind::Stoptime,
            "snap" if snap::PORTED => AbilityKind::Snap,
            "double_stop" if double_stop::PORTED => AbilityKind::DoubleStop,
            "melody" if melody::PORTED => AbilityKind::Melody,
            "joke" if joke::PORTED => AbilityKind::Joke,
            "water_key" if water_key::PORTED => AbilityKind::WaterKey,
            "hot_pipes" if hot_pipes::PORTED => AbilityKind::HotPipes,
            "pipe_box" if pipe_box::PORTED => AbilityKind::PipeBox,
            "tremolo" if tremolo::PORTED => AbilityKind::Tremolo,
            "dead_stroke" if dead_stroke::PORTED => AbilityKind::DeadStroke,
            "five_octaves" if five_octaves::PORTED => AbilityKind::FiveOctaves,
            "over_band" if over_band::PORTED => AbilityKind::OverBand,
            "shatter" if shatter::PORTED => AbilityKind::Shatter,
            "hive" if hive::PORTED => AbilityKind::Hive,
            "buzz" if buzz::PORTED => AbilityKind::Buzz,
            "queen" if queen::PORTED => AbilityKind::Queen,
            "horns_up" if horns_up::PORTED => AbilityKind::HornsUp,
            "press_box" if press_box::PORTED => AbilityKind::PressBox,
            "stadium_echo" if stadium_echo::PORTED => AbilityKind::StadiumEcho,
            "pedal_slide" if pedal_slide::PORTED => AbilityKind::PedalSlide,
            "full_set" if full_set::PORTED => AbilityKind::FullSet,
            "flank" if flank::PORTED => AbilityKind::Flank,
            "take_wing" if take_wing::PORTED => AbilityKind::TakeWing,
            "flam" if flam::PORTED => AbilityKind::Flam,
            "rimshot" if rimshot::PORTED => AbilityKind::Rimshot,
            "buzz_roll" if buzz_roll::PORTED => AbilityKind::BuzzRoll,
            "foot_pedal" if foot_pedal::PORTED => AbilityKind::FootPedal,
            "seven_levers" if seven_levers::PORTED => AbilityKind::SevenLevers,
            "below_hearing" if below_hearing::PORTED => AbilityKind::BelowHearing,
            "shed_skin" if shed_skin::PORTED => AbilityKind::ShedSkin,
            "constrict" if constrict::PORTED => AbilityKind::Constrict,
            "great_serpent" if great_serpent::PORTED => AbilityKind::GreatSerpent,
            "flippers" if flippers::PORTED => AbilityKind::Flippers,
            "multiball" if multiball::PORTED => AbilityKind::Multiball,
            "tilt" if tilt::PORTED => AbilityKind::Tilt,
            "river" if river::PORTED => AbilityKind::River,
            "still_water" if still_water::PORTED => AbilityKind::StillWater,
            "neither" if neither::PORTED => AbilityKind::Neither,
            "far" if far::PORTED => AbilityKind::Far,
            "record" if record::PORTED => AbilityKind::Record,
            "years" if years::PORTED => AbilityKind::Years,
            "shrink" if shrink::PORTED => AbilityKind::Shrink,
            "world" if world::PORTED => AbilityKind::World,
            "tiny" if tiny::PORTED => AbilityKind::Tiny,
            "valkyrie_ride" if valkyrie_ride::PORTED => AbilityKind::ValkyrieRide,
            "shield_charge" if shield_charge::PORTED => AbilityKind::ShieldCharge,
            "split_anvil" if split_anvil::PORTED => AbilityKind::SplitAnvil,
            "fret_slide" if fret_slide::PORTED => AbilityKind::FretSlide,
            "headstock" if headstock::PORTED => AbilityKind::Headstock,
            "slingshot" if slingshot::PORTED => AbilityKind::Slingshot,
            "inversion" if inversion::PORTED => AbilityKind::Inversion,
            "suspension" if suspension::PORTED => AbilityKind::Suspension,
            "not_a_euphonium" if not_a_euphonium::PORTED => AbilityKind::NotAEuphonium,
            "doo_wop" if doo_wop::PORTED => AbilityKind::DooWop,
            "word_steps" if word_steps::PORTED => AbilityKind::WordSteps,
            "wreath" if wreath::PORTED => AbilityKind::Wreath,
            "monument" if monument::PORTED => AbilityKind::Monument,
            "last_laugh" if last_laugh::PORTED => AbilityKind::LastLaugh,
            "earthquake" if earthquake::PORTED => AbilityKind::Earthquake,
            "stuck_loop" if stuck_loop::PORTED => AbilityKind::StuckLoop,
            "bad_edit" if bad_edit::PORTED => AbilityKind::BadEdit,
            "greatest_hits" if greatest_hits::PORTED => AbilityKind::GreatestHits,
            "take_a_number" if take_a_number::PORTED => AbilityKind::TakeANumber,
            "magnet" if magnet::PORTED => AbilityKind::Magnet,
            "shredder" if shredder::PORTED => AbilityKind::Shredder,
            "mind_glass" if mind_glass::PORTED => AbilityKind::MindGlass,
            "wrong_door" if wrong_door::PORTED => AbilityKind::WrongDoor,
            "full_house" if full_house::PORTED => AbilityKind::FullHouse,
            "private_cloud" if private_cloud::PORTED => AbilityKind::PrivateCloud,
            "up_and_away" if up_and_away::PORTED => AbilityKind::UpAndAway,
            "one_drop" if one_drop::PORTED => AbilityKind::OneDrop,
            "musical_chairs" if musical_chairs::PORTED => AbilityKind::MusicalChairs,
            "chair_reaction" if chair_reaction::PORTED => AbilityKind::ChairReaction,
            "first_chair" if first_chair::PORTED => AbilityKind::FirstChair,
            "hatchling" if hatchling::PORTED => AbilityKind::Hatchling,
            "amber" if amber::PORTED => AbilityKind::Amber,
            "meteor" if meteor::PORTED => AbilityKind::Meteor,
            "magic_bells" if magic_bells::PORTED => AbilityKind::MagicBells,
            "joust" if joust::PORTED => AbilityKind::Joust,
            "ring_the_bell" if ring_the_bell::PORTED => AbilityKind::RingTheBell,
            "the_works" if the_works::PORTED => AbilityKind::TheWorks,
            "happy_returns" if happy_returns::PORTED => AbilityKind::HappyReturns,
            "last_grain" if last_grain::PORTED => AbilityKind::LastGrain,
            "counting_sheep" if counting_sheep::PORTED => AbilityKind::CountingSheep,
            "vibe_check" if vibe_check::PORTED => AbilityKind::VibeCheck,
            "sweet_dreams" if sweet_dreams::PORTED => AbilityKind::SweetDreams,
            other => AbilityKind::Unsupported(other.to_string()),
        }
    }

    /// The numbers `fight.py` reads as `ab[name]` for this kind (`every_bars` for an unlock is checked separately);
    /// a group of names means one of them (`dur` or `dur_beats`).
    pub(crate) fn required(&self) -> &'static [&'static [&'static str]] {
        match self {
            AbilityKind::Haste => &[&["mult"], &["dur", "dur_beats"]],
            AbilityKind::Dance | AbilityKind::Shield => &[&["dur", "dur_beats"]],
            AbilityKind::Wave | AbilityKind::Shockwave => &[&["speed"], &["radius"], &["dmg"], &["knock"]],
            AbilityKind::Slam => &[&["tele"], &["radius"], &["dmg"], &["knock"]],
            AbilityKind::Sustain => sustain::REQUIRED,
            AbilityKind::Arc => arc::REQUIRED,
            AbilityKind::Runoff => runoff::REQUIRED,
            AbilityKind::Beam => beam::REQUIRED,
            AbilityKind::Stun => stun::REQUIRED,
            AbilityKind::Rhapsody => rhapsody::REQUIRED,
            AbilityKind::Snip => snip::REQUIRED,
            AbilityKind::Endless => endless::REQUIRED,
            AbilityKind::FlashSpin => flash_spin::REQUIRED,
            AbilityKind::CompanyFront => company_front::REQUIRED,
            AbilityKind::Runway => runway::REQUIRED,
            AbilityKind::Subtone => subtone::REQUIRED,
            AbilityKind::Stagedive => stagedive::REQUIRED,
            AbilityKind::Octave => octave::REQUIRED,
            AbilityKind::Altissimo => altissimo::REQUIRED,
            AbilityKind::Encore => encore::REQUIRED,
            AbilityKind::Twin => twin::REQUIRED,
            AbilityKind::LightsOut => lights_out::REQUIRED,
            AbilityKind::Slap => slap::REQUIRED,
            AbilityKind::Stampede => stampede::REQUIRED,
            AbilityKind::Hook => hook::REQUIRED,
            AbilityKind::Mountain => mountain::REQUIRED,
            AbilityKind::Flick => flick::REQUIRED,
            AbilityKind::Whip => whip::REQUIRED,
            AbilityKind::Sweep => sweep::REQUIRED,
            AbilityKind::Fork => fork::REQUIRED,
            AbilityKind::Tapping => tapping::REQUIRED,
            AbilityKind::Smash => smash::REQUIRED,
            AbilityKind::Vibrato => vibrato::REQUIRED,
            AbilityKind::Prelude => prelude::REQUIRED,
            AbilityKind::Swan => swan::REQUIRED,
            AbilityKind::Heartbeat => heartbeat::REQUIRED,
            AbilityKind::DrumRoll => drum_roll::REQUIRED,
            AbilityKind::Cannons => cannons::REQUIRED,
            AbilityKind::Copy => copy::REQUIRED,
            AbilityKind::Barrage => barrage::REQUIRED,
            AbilityKind::Clamp => clamp::REQUIRED,
            AbilityKind::Rewind => rewind::REQUIRED,
            AbilityKind::Lash => lash::REQUIRED,
            AbilityKind::Spout => spout::REQUIRED,
            AbilityKind::Offbeat => offbeat::REQUIRED,
            AbilityKind::Derby => derby::REQUIRED,
            AbilityKind::Stoptime => stoptime::REQUIRED,
            AbilityKind::Snap => snap::REQUIRED,
            AbilityKind::DoubleStop => double_stop::REQUIRED,
            AbilityKind::Melody => melody::REQUIRED,
            AbilityKind::Joke => joke::REQUIRED,
            AbilityKind::WaterKey => water_key::REQUIRED,
            AbilityKind::HotPipes => hot_pipes::REQUIRED,
            AbilityKind::PipeBox => pipe_box::REQUIRED,
            AbilityKind::Tremolo => tremolo::REQUIRED,
            AbilityKind::DeadStroke => dead_stroke::REQUIRED,
            AbilityKind::FiveOctaves => five_octaves::REQUIRED,
            AbilityKind::OverBand => over_band::REQUIRED,
            AbilityKind::Shatter => shatter::REQUIRED,
            AbilityKind::Hive => hive::REQUIRED,
            AbilityKind::Buzz => buzz::REQUIRED,
            AbilityKind::Queen => queen::REQUIRED,
            AbilityKind::HornsUp => horns_up::REQUIRED,
            AbilityKind::PressBox => press_box::REQUIRED,
            AbilityKind::StadiumEcho => stadium_echo::REQUIRED,
            AbilityKind::PedalSlide => pedal_slide::REQUIRED,
            AbilityKind::FullSet => full_set::REQUIRED,
            AbilityKind::Flank => flank::REQUIRED,
            AbilityKind::TakeWing => take_wing::REQUIRED,
            AbilityKind::Flam => flam::REQUIRED,
            AbilityKind::Rimshot => rimshot::REQUIRED,
            AbilityKind::BuzzRoll => buzz_roll::REQUIRED,
            AbilityKind::FootPedal => foot_pedal::REQUIRED,
            AbilityKind::SevenLevers => seven_levers::REQUIRED,
            AbilityKind::BelowHearing => below_hearing::REQUIRED,
            AbilityKind::ShedSkin => shed_skin::REQUIRED,
            AbilityKind::Constrict => constrict::REQUIRED,
            AbilityKind::GreatSerpent => great_serpent::REQUIRED,
            AbilityKind::Flippers => flippers::REQUIRED,
            AbilityKind::Multiball => multiball::REQUIRED,
            AbilityKind::Tilt => tilt::REQUIRED,
            AbilityKind::River => river::REQUIRED,
            AbilityKind::StillWater => still_water::REQUIRED,
            AbilityKind::Neither => neither::REQUIRED,
            AbilityKind::Far => far::REQUIRED,
            AbilityKind::Record => record::REQUIRED,
            AbilityKind::Years => years::REQUIRED,
            AbilityKind::Shrink => shrink::REQUIRED,
            AbilityKind::World => world::REQUIRED,
            AbilityKind::Tiny => tiny::REQUIRED,
            AbilityKind::ValkyrieRide => valkyrie_ride::REQUIRED,
            AbilityKind::ShieldCharge => shield_charge::REQUIRED,
            AbilityKind::SplitAnvil => split_anvil::REQUIRED,
            AbilityKind::FretSlide => fret_slide::REQUIRED,
            AbilityKind::Headstock => headstock::REQUIRED,
            AbilityKind::Slingshot => slingshot::REQUIRED,
            AbilityKind::Inversion => inversion::REQUIRED,
            AbilityKind::Suspension => suspension::REQUIRED,
            AbilityKind::NotAEuphonium => not_a_euphonium::REQUIRED,
            AbilityKind::DooWop => doo_wop::REQUIRED,
            AbilityKind::WordSteps => word_steps::REQUIRED,
            AbilityKind::Wreath => wreath::REQUIRED,
            AbilityKind::Monument => monument::REQUIRED,
            AbilityKind::LastLaugh => last_laugh::REQUIRED,
            AbilityKind::Earthquake => earthquake::REQUIRED,
            AbilityKind::StuckLoop => stuck_loop::REQUIRED,
            AbilityKind::BadEdit => bad_edit::REQUIRED,
            AbilityKind::GreatestHits => greatest_hits::REQUIRED,
            AbilityKind::TakeANumber => take_a_number::REQUIRED,
            AbilityKind::Magnet => magnet::REQUIRED,
            AbilityKind::Shredder => shredder::REQUIRED,
            AbilityKind::MindGlass => mind_glass::REQUIRED,
            AbilityKind::WrongDoor => wrong_door::REQUIRED,
            AbilityKind::FullHouse => full_house::REQUIRED,
            AbilityKind::PrivateCloud => private_cloud::REQUIRED,
            AbilityKind::UpAndAway => up_and_away::REQUIRED,
            AbilityKind::OneDrop => one_drop::REQUIRED,
            AbilityKind::MusicalChairs => musical_chairs::REQUIRED,
            AbilityKind::ChairReaction => chair_reaction::REQUIRED,
            AbilityKind::FirstChair => first_chair::REQUIRED,
            AbilityKind::Hatchling => hatchling::REQUIRED,
            AbilityKind::Amber => amber::REQUIRED,
            AbilityKind::Meteor => meteor::REQUIRED,
            AbilityKind::MagicBells => magic_bells::REQUIRED,
            AbilityKind::Joust => joust::REQUIRED,
            AbilityKind::RingTheBell => ring_the_bell::REQUIRED,
            AbilityKind::TheWorks => the_works::REQUIRED,
            AbilityKind::HappyReturns => happy_returns::REQUIRED,
            AbilityKind::LastGrain => last_grain::REQUIRED,
            AbilityKind::CountingSheep => counting_sheep::REQUIRED,
            AbilityKind::VibeCheck => vibe_check::REQUIRED,
            AbilityKind::SweetDreams => sweet_dreams::REQUIRED,
            AbilityKind::Unsupported(_) => &[],
        }
    }

    /// Every key `fight.py` reads from an ability of this kind: `name`, `kind`, `every_bars` (the timer of an
    /// unlock), then the kind's own. An entry holding anything else is not this kind yet (`Unsupported`).
    pub(crate) fn allowed(&self) -> &'static [&'static str] {
        match self {
            AbilityKind::Haste => &["name", "kind", "every_bars", "mult", "dur", "dur_beats"],
            AbilityKind::Dance | AbilityKind::Shield => &["name", "kind", "every_bars", "dur", "dur_beats"],
            AbilityKind::Wave | AbilityKind::Shockwave => {
                &["name", "kind", "every_bars", "speed", "radius", "dmg", "knock", "slow"]
            }
            AbilityKind::Slam => &["name", "kind", "every_bars", "tele", "radius", "dmg", "knock"],
            AbilityKind::Sustain => sustain::ALLOWED,
            AbilityKind::Arc => arc::ALLOWED,
            AbilityKind::Runoff => runoff::ALLOWED,
            AbilityKind::Beam => beam::ALLOWED,
            AbilityKind::Stun => stun::ALLOWED,
            AbilityKind::Rhapsody => rhapsody::ALLOWED,
            AbilityKind::Snip => snip::ALLOWED,
            AbilityKind::Endless => endless::ALLOWED,
            AbilityKind::FlashSpin => flash_spin::ALLOWED,
            AbilityKind::CompanyFront => company_front::ALLOWED,
            AbilityKind::Runway => runway::ALLOWED,
            AbilityKind::Subtone => subtone::ALLOWED,
            AbilityKind::Stagedive => stagedive::ALLOWED,
            AbilityKind::Octave => octave::ALLOWED,
            AbilityKind::Altissimo => altissimo::ALLOWED,
            AbilityKind::Encore => encore::ALLOWED,
            AbilityKind::Twin => twin::ALLOWED,
            AbilityKind::LightsOut => lights_out::ALLOWED,
            AbilityKind::Slap => slap::ALLOWED,
            AbilityKind::Stampede => stampede::ALLOWED,
            AbilityKind::Hook => hook::ALLOWED,
            AbilityKind::Mountain => mountain::ALLOWED,
            AbilityKind::Flick => flick::ALLOWED,
            AbilityKind::Whip => whip::ALLOWED,
            AbilityKind::Sweep => sweep::ALLOWED,
            AbilityKind::Fork => fork::ALLOWED,
            AbilityKind::Tapping => tapping::ALLOWED,
            AbilityKind::Smash => smash::ALLOWED,
            AbilityKind::Vibrato => vibrato::ALLOWED,
            AbilityKind::Prelude => prelude::ALLOWED,
            AbilityKind::Swan => swan::ALLOWED,
            AbilityKind::Heartbeat => heartbeat::ALLOWED,
            AbilityKind::DrumRoll => drum_roll::ALLOWED,
            AbilityKind::Cannons => cannons::ALLOWED,
            AbilityKind::Copy => copy::ALLOWED,
            AbilityKind::Barrage => barrage::ALLOWED,
            AbilityKind::Clamp => clamp::ALLOWED,
            AbilityKind::Rewind => rewind::ALLOWED,
            AbilityKind::Lash => lash::ALLOWED,
            AbilityKind::Spout => spout::ALLOWED,
            AbilityKind::Offbeat => offbeat::ALLOWED,
            AbilityKind::Derby => derby::ALLOWED,
            AbilityKind::Stoptime => stoptime::ALLOWED,
            AbilityKind::Snap => snap::ALLOWED,
            AbilityKind::DoubleStop => double_stop::ALLOWED,
            AbilityKind::Melody => melody::ALLOWED,
            AbilityKind::Joke => joke::ALLOWED,
            AbilityKind::WaterKey => water_key::ALLOWED,
            AbilityKind::HotPipes => hot_pipes::ALLOWED,
            AbilityKind::PipeBox => pipe_box::ALLOWED,
            AbilityKind::Tremolo => tremolo::ALLOWED,
            AbilityKind::DeadStroke => dead_stroke::ALLOWED,
            AbilityKind::FiveOctaves => five_octaves::ALLOWED,
            AbilityKind::OverBand => over_band::ALLOWED,
            AbilityKind::Shatter => shatter::ALLOWED,
            AbilityKind::Hive => hive::ALLOWED,
            AbilityKind::Buzz => buzz::ALLOWED,
            AbilityKind::Queen => queen::ALLOWED,
            AbilityKind::HornsUp => horns_up::ALLOWED,
            AbilityKind::PressBox => press_box::ALLOWED,
            AbilityKind::StadiumEcho => stadium_echo::ALLOWED,
            AbilityKind::PedalSlide => pedal_slide::ALLOWED,
            AbilityKind::FullSet => full_set::ALLOWED,
            AbilityKind::Flank => flank::ALLOWED,
            AbilityKind::TakeWing => take_wing::ALLOWED,
            AbilityKind::Flam => flam::ALLOWED,
            AbilityKind::Rimshot => rimshot::ALLOWED,
            AbilityKind::BuzzRoll => buzz_roll::ALLOWED,
            AbilityKind::FootPedal => foot_pedal::ALLOWED,
            AbilityKind::SevenLevers => seven_levers::ALLOWED,
            AbilityKind::BelowHearing => below_hearing::ALLOWED,
            AbilityKind::ShedSkin => shed_skin::ALLOWED,
            AbilityKind::Constrict => constrict::ALLOWED,
            AbilityKind::GreatSerpent => great_serpent::ALLOWED,
            AbilityKind::Flippers => flippers::ALLOWED,
            AbilityKind::Multiball => multiball::ALLOWED,
            AbilityKind::Tilt => tilt::ALLOWED,
            AbilityKind::River => river::ALLOWED,
            AbilityKind::StillWater => still_water::ALLOWED,
            AbilityKind::Neither => neither::ALLOWED,
            AbilityKind::Far => far::ALLOWED,
            AbilityKind::Record => record::ALLOWED,
            AbilityKind::Years => years::ALLOWED,
            AbilityKind::Shrink => shrink::ALLOWED,
            AbilityKind::World => world::ALLOWED,
            AbilityKind::Tiny => tiny::ALLOWED,
            AbilityKind::ValkyrieRide => valkyrie_ride::ALLOWED,
            AbilityKind::ShieldCharge => shield_charge::ALLOWED,
            AbilityKind::SplitAnvil => split_anvil::ALLOWED,
            AbilityKind::FretSlide => fret_slide::ALLOWED,
            AbilityKind::Headstock => headstock::ALLOWED,
            AbilityKind::Slingshot => slingshot::ALLOWED,
            AbilityKind::Inversion => inversion::ALLOWED,
            AbilityKind::Suspension => suspension::ALLOWED,
            AbilityKind::NotAEuphonium => not_a_euphonium::ALLOWED,
            AbilityKind::DooWop => doo_wop::ALLOWED,
            AbilityKind::WordSteps => word_steps::ALLOWED,
            AbilityKind::Wreath => wreath::ALLOWED,
            AbilityKind::Monument => monument::ALLOWED,
            AbilityKind::LastLaugh => last_laugh::ALLOWED,
            AbilityKind::Earthquake => earthquake::ALLOWED,
            AbilityKind::StuckLoop => stuck_loop::ALLOWED,
            AbilityKind::BadEdit => bad_edit::ALLOWED,
            AbilityKind::GreatestHits => greatest_hits::ALLOWED,
            AbilityKind::TakeANumber => take_a_number::ALLOWED,
            AbilityKind::Magnet => magnet::ALLOWED,
            AbilityKind::Shredder => shredder::ALLOWED,
            AbilityKind::MindGlass => mind_glass::ALLOWED,
            AbilityKind::WrongDoor => wrong_door::ALLOWED,
            AbilityKind::FullHouse => full_house::ALLOWED,
            AbilityKind::PrivateCloud => private_cloud::ALLOWED,
            AbilityKind::UpAndAway => up_and_away::ALLOWED,
            AbilityKind::OneDrop => one_drop::ALLOWED,
            AbilityKind::MusicalChairs => musical_chairs::ALLOWED,
            AbilityKind::ChairReaction => chair_reaction::ALLOWED,
            AbilityKind::FirstChair => first_chair::ALLOWED,
            AbilityKind::Hatchling => hatchling::ALLOWED,
            AbilityKind::Amber => amber::ALLOWED,
            AbilityKind::Meteor => meteor::ALLOWED,
            AbilityKind::MagicBells => magic_bells::ALLOWED,
            AbilityKind::Joust => joust::ALLOWED,
            AbilityKind::RingTheBell => ring_the_bell::ALLOWED,
            AbilityKind::TheWorks => the_works::ALLOWED,
            AbilityKind::HappyReturns => happy_returns::ALLOWED,
            AbilityKind::LastGrain => last_grain::ALLOWED,
            AbilityKind::CountingSheep => counting_sheep::ALLOWED,
            AbilityKind::VibeCheck => vibe_check::ALLOWED,
            AbilityKind::SweetDreams => sweet_dreams::ALLOWED,
            AbilityKind::Unsupported(_) => &[],
        }
    }

    /// Whether this is a kind the engine runs (not [`AbilityKind::Unsupported`]).
    pub fn is_ported(&self) -> bool {
        !matches!(self, AbilityKind::Unsupported(_))
    }
}

/// A kit kind's own settings, read by its module once the kind's numbers and keys are checked.
fn settings(e: &Entry, prefix: &str, kind: &AbilityKind, ab: &Json) -> Result<AbilitySettings, RosterError> {
    Ok(match kind {
        AbilityKind::Haste
        | AbilityKind::Dance
        | AbilityKind::Wave
        | AbilityKind::Shockwave
        | AbilityKind::Slam
        | AbilityKind::Shield
        | AbilityKind::Unsupported(_) => AbilitySettings::Plain,
        AbilityKind::Sustain => AbilitySettings::Sustain(sustain::parse(e, prefix, ab)?),
        AbilityKind::Arc => AbilitySettings::Arc(arc::parse(e, prefix, ab)?),
        AbilityKind::Runoff => AbilitySettings::Runoff(runoff::parse(e, prefix, ab)?),
        AbilityKind::Beam => AbilitySettings::Beam(beam::parse(e, prefix, ab)?),
        AbilityKind::Stun => AbilitySettings::Stun(stun::parse(e, prefix, ab)?),
        AbilityKind::Rhapsody => AbilitySettings::Rhapsody(rhapsody::parse(e, prefix, ab)?),
        AbilityKind::Snip => AbilitySettings::Snip(snip::parse(e, prefix, ab)?),
        AbilityKind::Endless => AbilitySettings::Endless(endless::parse(e, prefix, ab)?),
        AbilityKind::FlashSpin => AbilitySettings::FlashSpin(flash_spin::parse(e, prefix, ab)?),
        AbilityKind::CompanyFront => AbilitySettings::CompanyFront(company_front::parse(e, prefix, ab)?),
        AbilityKind::Runway => AbilitySettings::Runway(runway::parse(e, prefix, ab)?),
        AbilityKind::Subtone => AbilitySettings::Subtone(subtone::parse(e, prefix, ab)?),
        AbilityKind::Stagedive => AbilitySettings::Stagedive(stagedive::parse(e, prefix, ab)?),
        AbilityKind::Octave => AbilitySettings::Octave(octave::parse(e, prefix, ab)?),
        AbilityKind::Altissimo => AbilitySettings::Altissimo(altissimo::parse(e, prefix, ab)?),
        AbilityKind::Encore => AbilitySettings::Encore(encore::parse(e, prefix, ab)?),
        AbilityKind::Twin => AbilitySettings::Twin(twin::parse(e, prefix, ab)?),
        AbilityKind::LightsOut => AbilitySettings::LightsOut(lights_out::parse(e, prefix, ab)?),
        AbilityKind::Slap => AbilitySettings::Slap(slap::parse(e, prefix, ab)?),
        AbilityKind::Stampede => AbilitySettings::Stampede(stampede::parse(e, prefix, ab)?),
        AbilityKind::Hook => AbilitySettings::Hook(hook::parse(e, prefix, ab)?),
        AbilityKind::Mountain => AbilitySettings::Mountain(mountain::parse(e, prefix, ab)?),
        AbilityKind::Flick => AbilitySettings::Flick(flick::parse(e, prefix, ab)?),
        AbilityKind::Whip => AbilitySettings::Whip(whip::parse(e, prefix, ab)?),
        AbilityKind::Sweep => AbilitySettings::Sweep(sweep::parse(e, prefix, ab)?),
        AbilityKind::Fork => AbilitySettings::Fork(fork::parse(e, prefix, ab)?),
        AbilityKind::Tapping => AbilitySettings::Tapping(tapping::parse(e, prefix, ab)?),
        AbilityKind::Smash => AbilitySettings::Smash(smash::parse(e, prefix, ab)?),
        AbilityKind::Vibrato => AbilitySettings::Vibrato(vibrato::parse(e, prefix, ab)?),
        AbilityKind::Prelude => AbilitySettings::Prelude(prelude::parse(e, prefix, ab)?),
        AbilityKind::Swan => AbilitySettings::Swan(swan::parse(e, prefix, ab)?),
        AbilityKind::Heartbeat => AbilitySettings::Heartbeat(heartbeat::parse(e, prefix, ab)?),
        AbilityKind::DrumRoll => AbilitySettings::DrumRoll(drum_roll::parse(e, prefix, ab)?),
        AbilityKind::Cannons => AbilitySettings::Cannons(cannons::parse(e, prefix, ab)?),
        AbilityKind::Copy => AbilitySettings::Copy(copy::parse(e, prefix, ab)?),
        AbilityKind::Barrage => AbilitySettings::Barrage(barrage::parse(e, prefix, ab)?),
        AbilityKind::Clamp => AbilitySettings::Clamp(clamp::parse(e, prefix, ab)?),
        AbilityKind::Rewind => AbilitySettings::Rewind(rewind::parse(e, prefix, ab)?),
        AbilityKind::Lash => AbilitySettings::Lash(lash::parse(e, prefix, ab)?),
        AbilityKind::Spout => AbilitySettings::Spout(spout::parse(e, prefix, ab)?),
        AbilityKind::Offbeat => AbilitySettings::Offbeat(offbeat::parse(e, prefix, ab)?),
        AbilityKind::Derby => AbilitySettings::Derby(derby::parse(e, prefix, ab)?),
        AbilityKind::Stoptime => AbilitySettings::Stoptime(stoptime::parse(e, prefix, ab)?),
        AbilityKind::Snap => AbilitySettings::Snap(snap::parse(e, prefix, ab)?),
        AbilityKind::DoubleStop => AbilitySettings::DoubleStop(double_stop::parse(e, prefix, ab)?),
        AbilityKind::Melody => AbilitySettings::Melody(melody::parse(e, prefix, ab)?),
        AbilityKind::Joke => AbilitySettings::Joke(joke::parse(e, prefix, ab)?),
        AbilityKind::WaterKey => AbilitySettings::WaterKey(water_key::parse(e, prefix, ab)?),
        AbilityKind::HotPipes => AbilitySettings::HotPipes(hot_pipes::parse(e, prefix, ab)?),
        AbilityKind::PipeBox => AbilitySettings::PipeBox(pipe_box::parse(e, prefix, ab)?),
        AbilityKind::Tremolo => AbilitySettings::Tremolo(tremolo::parse(e, prefix, ab)?),
        AbilityKind::DeadStroke => AbilitySettings::DeadStroke(dead_stroke::parse(e, prefix, ab)?),
        AbilityKind::FiveOctaves => AbilitySettings::FiveOctaves(five_octaves::parse(e, prefix, ab)?),
        AbilityKind::OverBand => AbilitySettings::OverBand(over_band::parse(e, prefix, ab)?),
        AbilityKind::Shatter => AbilitySettings::Shatter(shatter::parse(e, prefix, ab)?),
        AbilityKind::Hive => AbilitySettings::Hive(hive::parse(e, prefix, ab)?),
        AbilityKind::Buzz => AbilitySettings::Buzz(buzz::parse(e, prefix, ab)?),
        AbilityKind::Queen => AbilitySettings::Queen(queen::parse(e, prefix, ab)?),
        AbilityKind::HornsUp => AbilitySettings::HornsUp(horns_up::parse(e, prefix, ab)?),
        AbilityKind::PressBox => AbilitySettings::PressBox(press_box::parse(e, prefix, ab)?),
        AbilityKind::StadiumEcho => AbilitySettings::StadiumEcho(stadium_echo::parse(e, prefix, ab)?),
        AbilityKind::PedalSlide => AbilitySettings::PedalSlide(pedal_slide::parse(e, prefix, ab)?),
        AbilityKind::FullSet => AbilitySettings::FullSet(full_set::parse(e, prefix, ab)?),
        AbilityKind::Flank => AbilitySettings::Flank(flank::parse(e, prefix, ab)?),
        AbilityKind::TakeWing => AbilitySettings::TakeWing(take_wing::parse(e, prefix, ab)?),
        AbilityKind::Flam => AbilitySettings::Flam(flam::parse(e, prefix, ab)?),
        AbilityKind::Rimshot => AbilitySettings::Rimshot(rimshot::parse(e, prefix, ab)?),
        AbilityKind::BuzzRoll => AbilitySettings::BuzzRoll(buzz_roll::parse(e, prefix, ab)?),
        AbilityKind::FootPedal => AbilitySettings::FootPedal(foot_pedal::parse(e, prefix, ab)?),
        AbilityKind::SevenLevers => AbilitySettings::SevenLevers(seven_levers::parse(e, prefix, ab)?),
        AbilityKind::BelowHearing => AbilitySettings::BelowHearing(below_hearing::parse(e, prefix, ab)?),
        AbilityKind::ShedSkin => AbilitySettings::ShedSkin(shed_skin::parse(e, prefix, ab)?),
        AbilityKind::Constrict => AbilitySettings::Constrict(constrict::parse(e, prefix, ab)?),
        AbilityKind::GreatSerpent => AbilitySettings::GreatSerpent(great_serpent::parse(e, prefix, ab)?),
        AbilityKind::Flippers => AbilitySettings::Flippers(flippers::parse(e, prefix, ab)?),
        AbilityKind::Multiball => AbilitySettings::Multiball(multiball::parse(e, prefix, ab)?),
        AbilityKind::Tilt => AbilitySettings::Tilt(tilt::parse(e, prefix, ab)?),
        AbilityKind::River => AbilitySettings::River(river::parse(e, prefix, ab)?),
        AbilityKind::StillWater => AbilitySettings::StillWater(still_water::parse(e, prefix, ab)?),
        AbilityKind::Neither => AbilitySettings::Neither(neither::parse(e, prefix, ab)?),
        AbilityKind::Far => AbilitySettings::Far(far::parse(e, prefix, ab)?),
        AbilityKind::Record => AbilitySettings::Record(record::parse(e, prefix, ab)?),
        AbilityKind::Years => AbilitySettings::Years(years::parse(e, prefix, ab)?),
        AbilityKind::Shrink => AbilitySettings::Shrink(shrink::parse(e, prefix, ab)?),
        AbilityKind::World => AbilitySettings::World(world::parse(e, prefix, ab)?),
        AbilityKind::Tiny => AbilitySettings::Tiny(tiny::parse(e, prefix, ab)?),
        AbilityKind::ValkyrieRide => AbilitySettings::ValkyrieRide(valkyrie_ride::parse(e, prefix, ab)?),
        AbilityKind::ShieldCharge => AbilitySettings::ShieldCharge(shield_charge::parse(e, prefix, ab)?),
        AbilityKind::SplitAnvil => AbilitySettings::SplitAnvil(split_anvil::parse(e, prefix, ab)?),
        AbilityKind::FretSlide => AbilitySettings::FretSlide(fret_slide::parse(e, prefix, ab)?),
        AbilityKind::Headstock => AbilitySettings::Headstock(headstock::parse(e, prefix, ab)?),
        AbilityKind::Slingshot => AbilitySettings::Slingshot(slingshot::parse(e, prefix, ab)?),
        AbilityKind::Inversion => AbilitySettings::Inversion(inversion::parse(e, prefix, ab)?),
        AbilityKind::Suspension => AbilitySettings::Suspension(suspension::parse(e, prefix, ab)?),
        AbilityKind::NotAEuphonium => AbilitySettings::NotAEuphonium(not_a_euphonium::parse(e, prefix, ab)?),
        AbilityKind::DooWop => AbilitySettings::DooWop(doo_wop::parse(e, prefix, ab)?),
        AbilityKind::WordSteps => AbilitySettings::WordSteps(word_steps::parse(e, prefix, ab)?),
        AbilityKind::Wreath => AbilitySettings::Wreath(wreath::parse(e, prefix, ab)?),
        AbilityKind::Monument => AbilitySettings::Monument(monument::parse(e, prefix, ab)?),
        AbilityKind::LastLaugh => AbilitySettings::LastLaugh(last_laugh::parse(e, prefix, ab)?),
        AbilityKind::Earthquake => AbilitySettings::Earthquake(earthquake::parse(e, prefix, ab)?),
        AbilityKind::StuckLoop => AbilitySettings::StuckLoop(stuck_loop::parse(e, prefix, ab)?),
        AbilityKind::BadEdit => AbilitySettings::BadEdit(bad_edit::parse(e, prefix, ab)?),
        AbilityKind::GreatestHits => AbilitySettings::GreatestHits(greatest_hits::parse(e, prefix, ab)?),
        AbilityKind::TakeANumber => AbilitySettings::TakeANumber(take_a_number::parse(e, prefix, ab)?),
        AbilityKind::Magnet => AbilitySettings::Magnet(magnet::parse(e, prefix, ab)?),
        AbilityKind::Shredder => AbilitySettings::Shredder(shredder::parse(e, prefix, ab)?),
        AbilityKind::MindGlass => AbilitySettings::MindGlass(mind_glass::parse(e, prefix, ab)?),
        AbilityKind::WrongDoor => AbilitySettings::WrongDoor(wrong_door::parse(e, prefix, ab)?),
        AbilityKind::FullHouse => AbilitySettings::FullHouse(full_house::parse(e, prefix, ab)?),
        AbilityKind::PrivateCloud => AbilitySettings::PrivateCloud(private_cloud::parse(e, prefix, ab)?),
        AbilityKind::UpAndAway => AbilitySettings::UpAndAway(up_and_away::parse(e, prefix, ab)?),
        AbilityKind::OneDrop => AbilitySettings::OneDrop(one_drop::parse(e, prefix, ab)?),
        AbilityKind::MusicalChairs => AbilitySettings::MusicalChairs(musical_chairs::parse(e, prefix, ab)?),
        AbilityKind::ChairReaction => AbilitySettings::ChairReaction(chair_reaction::parse(e, prefix, ab)?),
        AbilityKind::FirstChair => AbilitySettings::FirstChair(first_chair::parse(e, prefix, ab)?),
        AbilityKind::Hatchling => AbilitySettings::Hatchling(hatchling::parse(e, prefix, ab)?),
        AbilityKind::Amber => AbilitySettings::Amber(amber::parse(e, prefix, ab)?),
        AbilityKind::Meteor => AbilitySettings::Meteor(meteor::parse(e, prefix, ab)?),
        AbilityKind::MagicBells => AbilitySettings::MagicBells(magic_bells::parse(e, prefix, ab)?),
        AbilityKind::Joust => AbilitySettings::Joust(joust::parse(e, prefix, ab)?),
        AbilityKind::RingTheBell => AbilitySettings::RingTheBell(ring_the_bell::parse(e, prefix, ab)?),
        AbilityKind::TheWorks => AbilitySettings::TheWorks(the_works::parse(e, prefix, ab)?),
        AbilityKind::HappyReturns => AbilitySettings::HappyReturns(happy_returns::parse(e, prefix, ab)?),
        AbilityKind::LastGrain => AbilitySettings::LastGrain(last_grain::parse(e, prefix, ab)?),
        AbilityKind::CountingSheep => AbilitySettings::CountingSheep(counting_sheep::parse(e, prefix, ab)?),
        AbilityKind::VibeCheck => AbilitySettings::VibeCheck(vibe_check::parse(e, prefix, ab)?),
        AbilityKind::SweetDreams => AbilitySettings::SweetDreams(sweet_dreams::parse(e, prefix, ab)?),
    })
}

/// A kit kind's own checks on an entry (at load time and in `FighterCfg::check`).
pub(crate) fn kind_check(e: &Entry, prefix: &str, ab: &AbilityCfg) -> Result<(), RosterError> {
    match &ab.kind {
        AbilityKind::Haste
        | AbilityKind::Dance
        | AbilityKind::Wave
        | AbilityKind::Shockwave
        | AbilityKind::Slam
        | AbilityKind::Shield
        | AbilityKind::Unsupported(_) => Ok(()),
        AbilityKind::Sustain => sustain::check(e, prefix, ab),
        AbilityKind::Arc => arc::check(e, prefix, ab),
        AbilityKind::Runoff => runoff::check(e, prefix, ab),
        AbilityKind::Beam => beam::check(e, prefix, ab),
        AbilityKind::Stun => stun::check(e, prefix, ab),
        AbilityKind::Rhapsody => rhapsody::check(e, prefix, ab),
        AbilityKind::Snip => snip::check(e, prefix, ab),
        AbilityKind::Endless => endless::check(e, prefix, ab),
        AbilityKind::FlashSpin => flash_spin::check(e, prefix, ab),
        AbilityKind::CompanyFront => company_front::check(e, prefix, ab),
        AbilityKind::Runway => runway::check(e, prefix, ab),
        AbilityKind::Subtone => subtone::check(e, prefix, ab),
        AbilityKind::Stagedive => stagedive::check(e, prefix, ab),
        AbilityKind::Octave => octave::check(e, prefix, ab),
        AbilityKind::Altissimo => altissimo::check(e, prefix, ab),
        AbilityKind::Encore => encore::check(e, prefix, ab),
        AbilityKind::Twin => twin::check(e, prefix, ab),
        AbilityKind::LightsOut => lights_out::check(e, prefix, ab),
        AbilityKind::Slap => slap::check(e, prefix, ab),
        AbilityKind::Stampede => stampede::check(e, prefix, ab),
        AbilityKind::Hook => hook::check(e, prefix, ab),
        AbilityKind::Mountain => mountain::check(e, prefix, ab),
        AbilityKind::Flick => flick::check(e, prefix, ab),
        AbilityKind::Whip => whip::check(e, prefix, ab),
        AbilityKind::Sweep => sweep::check(e, prefix, ab),
        AbilityKind::Fork => fork::check(e, prefix, ab),
        AbilityKind::Tapping => tapping::check(e, prefix, ab),
        AbilityKind::Smash => smash::check(e, prefix, ab),
        AbilityKind::Vibrato => vibrato::check(e, prefix, ab),
        AbilityKind::Prelude => prelude::check(e, prefix, ab),
        AbilityKind::Swan => swan::check(e, prefix, ab),
        AbilityKind::Heartbeat => heartbeat::check(e, prefix, ab),
        AbilityKind::DrumRoll => drum_roll::check(e, prefix, ab),
        AbilityKind::Cannons => cannons::check(e, prefix, ab),
        AbilityKind::Copy => copy::check(e, prefix, ab),
        AbilityKind::Barrage => barrage::check(e, prefix, ab),
        AbilityKind::Clamp => clamp::check(e, prefix, ab),
        AbilityKind::Rewind => rewind::check(e, prefix, ab),
        AbilityKind::Lash => lash::check(e, prefix, ab),
        AbilityKind::Spout => spout::check(e, prefix, ab),
        AbilityKind::Offbeat => offbeat::check(e, prefix, ab),
        AbilityKind::Derby => derby::check(e, prefix, ab),
        AbilityKind::Stoptime => stoptime::check(e, prefix, ab),
        AbilityKind::Snap => snap::check(e, prefix, ab),
        AbilityKind::DoubleStop => double_stop::check(e, prefix, ab),
        AbilityKind::Melody => melody::check(e, prefix, ab),
        AbilityKind::Joke => joke::check(e, prefix, ab),
        AbilityKind::WaterKey => water_key::check(e, prefix, ab),
        AbilityKind::HotPipes => hot_pipes::check(e, prefix, ab),
        AbilityKind::PipeBox => pipe_box::check(e, prefix, ab),
        AbilityKind::Tremolo => tremolo::check(e, prefix, ab),
        AbilityKind::DeadStroke => dead_stroke::check(e, prefix, ab),
        AbilityKind::FiveOctaves => five_octaves::check(e, prefix, ab),
        AbilityKind::OverBand => over_band::check(e, prefix, ab),
        AbilityKind::Shatter => shatter::check(e, prefix, ab),
        AbilityKind::Hive => hive::check(e, prefix, ab),
        AbilityKind::Buzz => buzz::check(e, prefix, ab),
        AbilityKind::Queen => queen::check(e, prefix, ab),
        AbilityKind::HornsUp => horns_up::check(e, prefix, ab),
        AbilityKind::PressBox => press_box::check(e, prefix, ab),
        AbilityKind::StadiumEcho => stadium_echo::check(e, prefix, ab),
        AbilityKind::PedalSlide => pedal_slide::check(e, prefix, ab),
        AbilityKind::FullSet => full_set::check(e, prefix, ab),
        AbilityKind::Flank => flank::check(e, prefix, ab),
        AbilityKind::TakeWing => take_wing::check(e, prefix, ab),
        AbilityKind::Flam => flam::check(e, prefix, ab),
        AbilityKind::Rimshot => rimshot::check(e, prefix, ab),
        AbilityKind::BuzzRoll => buzz_roll::check(e, prefix, ab),
        AbilityKind::FootPedal => foot_pedal::check(e, prefix, ab),
        AbilityKind::SevenLevers => seven_levers::check(e, prefix, ab),
        AbilityKind::BelowHearing => below_hearing::check(e, prefix, ab),
        AbilityKind::ShedSkin => shed_skin::check(e, prefix, ab),
        AbilityKind::Constrict => constrict::check(e, prefix, ab),
        AbilityKind::GreatSerpent => great_serpent::check(e, prefix, ab),
        AbilityKind::Flippers => flippers::check(e, prefix, ab),
        AbilityKind::Multiball => multiball::check(e, prefix, ab),
        AbilityKind::Tilt => tilt::check(e, prefix, ab),
        AbilityKind::River => river::check(e, prefix, ab),
        AbilityKind::StillWater => still_water::check(e, prefix, ab),
        AbilityKind::Neither => neither::check(e, prefix, ab),
        AbilityKind::Far => far::check(e, prefix, ab),
        AbilityKind::Record => record::check(e, prefix, ab),
        AbilityKind::Years => years::check(e, prefix, ab),
        AbilityKind::Shrink => shrink::check(e, prefix, ab),
        AbilityKind::World => world::check(e, prefix, ab),
        AbilityKind::Tiny => tiny::check(e, prefix, ab),
        AbilityKind::ValkyrieRide => valkyrie_ride::check(e, prefix, ab),
        AbilityKind::ShieldCharge => shield_charge::check(e, prefix, ab),
        AbilityKind::SplitAnvil => split_anvil::check(e, prefix, ab),
        AbilityKind::FretSlide => fret_slide::check(e, prefix, ab),
        AbilityKind::Headstock => headstock::check(e, prefix, ab),
        AbilityKind::Slingshot => slingshot::check(e, prefix, ab),
        AbilityKind::Inversion => inversion::check(e, prefix, ab),
        AbilityKind::Suspension => suspension::check(e, prefix, ab),
        AbilityKind::NotAEuphonium => not_a_euphonium::check(e, prefix, ab),
        AbilityKind::DooWop => doo_wop::check(e, prefix, ab),
        AbilityKind::WordSteps => word_steps::check(e, prefix, ab),
        AbilityKind::Wreath => wreath::check(e, prefix, ab),
        AbilityKind::Monument => monument::check(e, prefix, ab),
        AbilityKind::LastLaugh => last_laugh::check(e, prefix, ab),
        AbilityKind::Earthquake => earthquake::check(e, prefix, ab),
        AbilityKind::StuckLoop => stuck_loop::check(e, prefix, ab),
        AbilityKind::BadEdit => bad_edit::check(e, prefix, ab),
        AbilityKind::GreatestHits => greatest_hits::check(e, prefix, ab),
        AbilityKind::TakeANumber => take_a_number::check(e, prefix, ab),
        AbilityKind::Magnet => magnet::check(e, prefix, ab),
        AbilityKind::Shredder => shredder::check(e, prefix, ab),
        AbilityKind::MindGlass => mind_glass::check(e, prefix, ab),
        AbilityKind::WrongDoor => wrong_door::check(e, prefix, ab),
        AbilityKind::FullHouse => full_house::check(e, prefix, ab),
        AbilityKind::PrivateCloud => private_cloud::check(e, prefix, ab),
        AbilityKind::UpAndAway => up_and_away::check(e, prefix, ab),
        AbilityKind::OneDrop => one_drop::check(e, prefix, ab),
        AbilityKind::MusicalChairs => musical_chairs::check(e, prefix, ab),
        AbilityKind::ChairReaction => chair_reaction::check(e, prefix, ab),
        AbilityKind::FirstChair => first_chair::check(e, prefix, ab),
        AbilityKind::Hatchling => hatchling::check(e, prefix, ab),
        AbilityKind::Amber => amber::check(e, prefix, ab),
        AbilityKind::Meteor => meteor::check(e, prefix, ab),
        AbilityKind::MagicBells => magic_bells::check(e, prefix, ab),
        AbilityKind::Joust => joust::check(e, prefix, ab),
        AbilityKind::RingTheBell => ring_the_bell::check(e, prefix, ab),
        AbilityKind::TheWorks => the_works::check(e, prefix, ab),
        AbilityKind::HappyReturns => happy_returns::check(e, prefix, ab),
        AbilityKind::LastGrain => last_grain::check(e, prefix, ab),
        AbilityKind::CountingSheep => counting_sheep::check(e, prefix, ab),
        AbilityKind::VibeCheck => vibe_check::check(e, prefix, ab),
        AbilityKind::SweetDreams => sweet_dreams::check(e, prefix, ab),
    }
}

impl Entry<'_> {
    /// The numbers a ported ability kind cannot do without (`fight.py` reads them as `ab[name]`), the `every_bars` of
    /// an unlock, and a haste's factor, which the weapon's grid, a thrust and a lunge are divided by.
    pub(crate) fn ability_numbers(
        &self,
        prefix: &str,
        slot: &str,
        kind: &AbilityKind,
        params: &BTreeMap<String, f64>,
    ) -> Result<(), RosterError> {
        for group in kind.required() {
            if !group.iter().any(|k| params.contains_key(*k)) {
                return Err(self.err(&join(prefix, &group.join(" or ")), "missing"));
            }
        }
        if slot != "low" && !params.contains_key("every_bars") {
            return Err(self.err(&join(prefix, "every_bars"), "missing"));
        }
        // A haste divides its fighter's weapon grid, the time of a thrust and the time of a lunge by `mult`
        // (`ab_mult`): with 0 the Python fight raises (a division by zero) on the first 16th note of the haste,
        // where the engine would start a thrust that never ends; below 0 a thrust runs backwards for ever.
        if let (AbilityKind::Haste, Some(&mult)) = (kind, params.get("mult")) {
            if mult <= 0.0 {
                return Err(self.err(
                    &join(prefix, "mult"),
                    format!("{mult} is not above 0 (a haste divides the weapon's grid by it)"),
                ));
            }
            // So small that its inverse (a thrust's `thr_k = 1 / mult`) is infinite: Python's
            // `int(round(main16 / mult))` then raises `OverflowError` for any grid but 0, where the engine would
            // saturate and run on. The weapon's own grid is checked against it in `FighterCfg::check`.
            if !(1.0 / mult).is_finite() {
                return Err(self.err(
                    &join(prefix, "mult"),
                    format!(
                        "{mult:e} is too small (a haste divides the weapon's grid by it, and 1 / mult must be a \
                         finite number)"
                    ),
                ));
            }
        }
        Ok(())
    }

    /// One ability entry, `abilities.<slot>`.
    pub(crate) fn ability(&self, abilities: &Json, slot: &str) -> Result<AbilityCfg, RosterError> {
        let prefix = format!("abilities.{slot}");
        let ab = self.get(abilities, "abilities", slot)?;
        if !ab.is_object() {
            return Err(self.err(&prefix, "must be a table"));
        }
        let name = self.string(ab, &prefix, "name")?;
        let kind_name = self.string(ab, &prefix, "kind")?;
        let mut kind = AbilityKind::from_name(&kind_name);
        // A ported kind carrying an option the engine has not ported (OBOE's wave has `detune`) is not that kind:
        // it loads as `Unsupported("wave+detune")`, so it is never typed with the option silently dropped. The
        // option `detune` of a wave is let in once its module is ported.
        let mut allowed = kind.allowed().to_vec();
        if kind == AbilityKind::Wave && detune::PORTED {
            allowed.push("detune");
        }
        if let Some(extra) = unported_option(ab, &allowed) {
            kind = AbilityKind::Unsupported(format!("{kind_name}+{extra}"));
        }
        let mut params = BTreeMap::new();
        if let Some(obj) = ab.as_object() {
            for (k, v) in obj {
                if let Some(x) = v.as_f64() {
                    params.insert(k.clone(), x);
                }
            }
        }
        let supported = kind.is_ported();
        // `fight.py` asks `if ab.get('slow')` (and `if W.get('slow')` when the ring lands): Python's truth test, by
        // which an empty table, like no table at all, is no slow.
        let slow = match ab.get("slow") {
            Some(s) if !py_truthy(s) => None,
            None => None,
            Some(s) => {
                let mult = s.get("mult").and_then(Json::as_f64);
                let dur = s.get("dur").and_then(Json::as_f64);
                match (mult, dur) {
                    (Some(mult), Some(dur)) => Some(SlowCfg { mult, dur }),
                    _ if supported => {
                        return Err(self.err(&join(&prefix, "slow"), "must be a table with mult and dur"));
                    }
                    _ => None,
                }
            }
        };
        // `if ab.get('detune')` (2845): Python's truth test again
        let detune = match ab.get("detune") {
            Some(d) if kind == AbilityKind::Wave && py_truthy(d) => Some(detune::parse(self, &prefix, d)?),
            _ => None,
        };
        if supported {
            self.ability_numbers(&prefix, slot, &kind, &params)?;
        }
        let settings = settings(self, &prefix, &kind, ab)?;
        let cfg = AbilityCfg {
            name,
            kind,
            params,
            slow,
            detune,
            settings,
        };
        kind_check(self, &prefix, &cfg)?;
        Ok(cfg)
    }
}

/// Python's truth value of a JSON value (`if x:`): `None`, `False`, zero, `""`, `[]` and `{}` are false.
pub(crate) fn py_truthy(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64() != Some(0.0),
        Json::String(s) => !s.is_empty(),
        Json::Array(a) => !a.is_empty(),
        Json::Object(o) => !o.is_empty(),
    }
}

/// The first key of a ported ability kind's entry outside `allowed` (or inside its `slow`, outside `mult` and
/// `dur`), as `key` or `slow.key`. `None` for an unported kind (its `allowed` is empty and nothing is checked).
fn unported_option(ab: &Json, allowed: &[&str]) -> Option<String> {
    if allowed.is_empty() {
        return None;
    }
    let obj = ab.as_object()?;
    if let Some(k) = obj.keys().find(|k| !allowed.contains(&k.as_str())) {
        return Some(k.clone());
    }
    let slow = obj.get("slow").and_then(Json::as_object)?;
    slow.keys()
        .find(|k| !["mult", "dur"].contains(&k.as_str()))
        .map(|k| format!("slow.{k}"))
}
