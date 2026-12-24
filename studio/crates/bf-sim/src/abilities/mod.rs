//! The abilities, one module per kind: free functions taking `&mut Fight`, ports of `fight.py`'s `trigger` (2830 to
//! 2988), `ab_dur` (2823 to 2825) and `effects_step` (3055 to 3113) for the five kinds FLUTE and TROMBONE use, and
//! `shield`.
//!
//! - [`haste`]: the fighter's weapon grid runs faster for a while (FLUTTER TONGUE, POWER SLIDE).
//! - [`dance`]: the cobras leave their baskets and chase the enemy (SNAKE DANCE).
//! - [`wave`]: a ring spreads from the fighter and hits the enemy its front passes (PICCOLO).
//! - [`shockwave`]: the same ring under its own name, and the slow it puts on the enemy it hits (SAD TROMBONE).
//! - [`slam`]: a strike called on where the enemy is heading, landing some beats later (PEDAL TONE).
//! - [`shield`]: hits on the fighter are blocked for a while (TUBA, HORN, ORGAN).
//!
//! The kit's other ability kinds each have a module here too (or live in their weapon's module, as `trigger` says
//! below), owned by their fighter's port: stubs until then, already called from [`trigger`]'s dispatch and from
//! every other place `fight.py` calls them.
//!
//! `Fight::abilities_step` decides WHEN an ability fires (levels, the low-HP turn, the unlock timers) and calls
//! [`trigger`]; [`crate::schedule`] calls [`effects_step`] once per step, after the weapons and before
//! `abilities_step`, so a ring or a slam made in a step first moves in the next one.
//!
//! None of this code draws from the fight's generator.

pub mod arc;
pub mod beam;
pub mod clamp;
pub mod copy;
pub mod dance;
pub mod flick;
pub mod haste;
pub mod hook;
pub mod joke;
pub mod lash;
pub mod lights_out;
pub mod prelude;
pub mod rewind;
pub mod runoff;
pub mod shield;
pub mod shockwave;
pub mod slam;
pub mod slap;
pub mod smash;
pub mod snap;
pub mod snip;
pub mod stampede;
pub mod stun;
pub mod sustain;
pub mod swan;
pub mod twin;
pub mod vibrato;
pub mod wave;
pub mod x33;

use bf_core::event::Value;

use crate::ball::Slot;
use crate::fight::Fight;
use crate::kinds::{
    bumpers, crowd, drill, jump, kettles, levers, lightning, mallets, mortar, needle, pick, plumbing, plunger, rests,
    roll_charge, serpent, slapback, spotlight, sticks, swarm, tiptoe, triad, tune, tuonela, wingbeat, wrecking,
};
use crate::roster::{AbilityCfg, AbilityKind};

/// `ab[name]`: a number of an ability's roster entry that its kind cannot do without.
///
/// In a fight the number is always there: `Fight::new` (through `FighterCfg::check`) refuses an ability of a ported
/// kind that lacks one of its kind's numbers, and an unlock of any kind without `every_bars`, where Python raises
/// `KeyError`. Only an entry changed by a test after the check could get to the panic.
pub(crate) fn param(ab: &AbilityCfg, name: &str) -> f64 {
    ab.get(name)
        .unwrap_or_else(|| panic!("the ability {} has no {name} (Fight::new refuses that)", ab.name))
}

/// `ab_dur(ab)`: an ability's duration in seconds: its `dur`, else its `dur_beats` beats at this fight's tempo.
///
/// # Panics
/// When the entry has neither (Python raises `KeyError`). Never for an ability of the fight's own fighters: a haste
/// or a dance without either is refused by `Fight::new`.
pub fn ab_dur(fight: &Fight, ab: &AbilityCfg) -> f64 {
    match ab.get("dur") {
        Some(dur) => dur,
        None => param(ab, "dur_beats") * fight.rules.beat,
    }
}

/// Whether fighter `k` has an ability of this kind in any slot (Python's `any(a['kind'] == kind for a in
/// B.cfg['abilities'].values())`, the lists `run()` makes of snippers, hookers, flickers, ...). A kind not ported is
/// [`AbilityKind::Unsupported`] in the roster, so no fighter has it yet.
///
/// The engine asks this for every kind on every step, so it compares the kinds' tags (a kind not ported, which
/// carries its name, is compared whole).
#[inline]
pub fn has(fight: &Fight, k: usize, kind: &AbilityKind) -> bool {
    let cfg = fight.balls[k].cfg;
    let tag = std::mem::discriminant(kind);
    let whole = matches!(kind, AbilityKind::Unsupported(_));
    [&cfg.unlock1.kind, &cfg.unlock2.kind, &cfg.low.kind]
        .into_iter()
        .any(|own| std::mem::discriminant(own) == tag && (!whole || own == kind))
}

/// Whether fighter `k`'s ability `ab` would do nothing if it fired now, because another of its fighter's is under way
/// and has what it needs (or the fighter is held, for one that takes its whole body). Its module lets it pass, after
/// [`trigger`] has announced it and used it up. From the second edition of the fight rework's ground rules on it waits
/// for a later beat instead ([`Fight::abilities_step`]).
pub fn in_the_way(fight: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    crate::brain::flute::taken(fight, k, ab)
        || crate::brain::horn::taken(fight, k, ab)
        || crate::brain::violin::taken(fight, k, ab)
        || crate::brain::piccolo::taken(fight, k, ab)
        || crate::brain::voice::taken(fight, k, ab)
        || crate::brain::recorder::taken(fight, k, ab)
        || crate::brain::recorder::holds(fight, 1 - k)
        || crate::brain::contralto::taken(fight, k, ab)
        || crate::brain::cimbasso::taken(fight, k, ab)
        || crate::brain::bflute::taken(fight, k, ab)
        || crate::brain::bflute::hushes(fight, k)
        || crate::brain::btrombone::taken(fight, k, ab)
        || crate::brain::btrombone::holds(fight, 1 - k)
        || crate::brain::alto_clarinet::taken(fight, k, ab)
        || crate::brain::sarrus::taken(fight, k, ab)
        || crate::brain::glockenspiel::taken(fight, k, ab)
        || crate::brain::glockenspiel::holds(fight, 1 - k)
        || crate::brain::boboe::taken(fight, k, ab)
        || crate::brain::boboe::holds(fight, 1 - k)
        || crate::brain::vibraphone::taken(fight, k, ab)
        || crate::brain::vibraphone::holds(fight, 1 - k)
        || crate::brain::ukulele::taken(fight, k, ab)
        || crate::brain::ukulele::holds(fight, 1 - k)
        || crate::brain::cfagott::taken(fight, k, ab)
        || crate::brain::cfagott::holds(fight, 1 - k)
        || crate::brain::tenor::taken(fight, k, ab)
        || crate::brain::tenor::holds(fight, 1 - k)
        || crate::brain::cello::taken(fight, k, ab)
        || crate::brain::cello::holds(fight, 1 - k)
        || crate::brain::bclar::taken(fight, k, ab)
        || crate::brain::bclar::holds(fight, 1 - k)
        || crate::brain::bdrum::taken(fight, k, ab)
        || crate::brain::bdrum::holds(fight, 1 - k)
        || crate::brain::drumkit::taken(fight, k, ab)
        || crate::brain::drumkit::holds(fight, 1 - k)
        || crate::brain::timpani::taken(fight, k, ab)
        || crate::brain::timpani::holds(fight, 1 - k)
        || crate::brain::baritone::taken(fight, k, ab)
        || crate::brain::baritone::holds(fight, 1 - k)
        || crate::brain::harp::taken(fight, k, ab)
        || crate::brain::harp::holds(fight, 1 - k)
        || crate::brain::ophi::taken(fight, k, ab)
        || crate::brain::ophi::holds(fight, 1 - k)
        || crate::brain::cbclar::taken(fight, k, ab)
        || crate::brain::cbclar::holds(fight, 1 - k)
        || crate::brain::acoustic::taken(fight, k, ab)
        || crate::brain::acoustic::holds(fight, 1 - k)
        || crate::brain::piano::taken(fight, k, ab)
        || crate::brain::piano::holds(fight, 1 - k)
        || crate::brain::trombone::taken(fight, k, ab)
        || crate::brain::trombone::holds(fight, 1 - k)
        || crate::brain::accordion::taken(fight, k, ab)
        || crate::brain::accordion::holds(fight, 1 - k)
        || crate::brain::electric::taken(fight, k, ab)
        || crate::brain::electric::holds(fight, 1 - k)
        || crate::brain::trumpet::taken(fight, k, ab)
        || crate::brain::trumpet::holds(fight, 1 - k)
        || crate::brain::flugel::taken(fight, k, ab)
        || crate::brain::flugel::holds(fight, 1 - k)
        || crate::brain::marimba::taken(fight, k, ab)
        || crate::brain::marimba::holds(fight, 1 - k)
        || match ab.kind {
            AbilityKind::FretSlide | AbilityKind::Slingshot => !pick::can_dash(fight, k),
            AbilityKind::Runway => fight.balls[k].dive.is_some(),
            AbilityKind::Constrict => !crate::brain::ophi::on(fight, k) && !serpent::can_constrict(fight, k),
            _ => false,
        }
}

/// `trigger(k, slot)`: fighter `k` fires the ability in `slot`. Event `ability`: its name, its kind, and 1 if this is
/// the first time that slot fires, else 0; the ability becomes the fighter's last (`B.last_ab`, what IDENTITY CRISIS
/// copies). Then the kind does its work ([`fire`]).
///
/// A kind the engine has not ported ([`AbilityKind::Unsupported`]) is announced and marked used like any other and
/// then does nothing, as `fight.py` does for a kind it has no branch for.
pub fn trigger(fight: &mut Fight, k: usize, slot: Slot) {
    let ab = slot.of(fight.balls[k].cfg);
    if crate::brain::horn::on(fight, k) && !crate::brain::horn::takes(fight, k, &ab.kind) {
        // the second form's Horn has its own three specials and no other
        return;
    }
    if crate::brain::piccolo::on(fight, k) && !crate::brain::piccolo::takes(fight, k, &ab.kind) {
        // the second form's Piccolo has its own three specials and no other
        return;
    }
    if crate::brain::violin::on(fight, k) && !crate::brain::violin::takes(fight, k, &ab.kind) {
        // the second form's Violin has its own three specials and no other
        return;
    }
    if crate::brain::piano::on(fight, k) && !crate::brain::piano::takes(&ab.kind) {
        // the second form's Piano has its own three specials and no other
        return;
    }
    if crate::brain::trombone::on(fight, k) && !crate::brain::trombone::takes(fight, k, &ab.kind) {
        // the second form's Trombone has its own three specials and no other
        return;
    }
    if crate::brain::electric::on(fight, k) && !crate::brain::electric::takes(fight, k, &ab.kind) {
        // the second form's Electric has its own three specials and no other
        return;
    }
    if crate::brain::trumpet::on(fight, k) && !crate::brain::trumpet::takes(fight, k, &ab.kind) {
        // the second form's Trumpet has its own three specials and no other
        return;
    }
    if crate::brain::flugel::on(fight, k) && !crate::brain::flugel::takes(&ab.kind) {
        // the second form's Flugelhorn has its own three specials and no other
        return;
    }
    if crate::brain::marimba::on(fight, k) && !crate::brain::marimba::takes(fight, k, &ab.kind) {
        // the second form's Marimba has its own three specials and no other
        return;
    }
    if crate::brain::alto::on(fight, k) && !crate::brain::alto::takes(fight, k, &ab.kind) {
        // the second form's Alto has its own three specials and no other
        return;
    }
    if crate::brain::ukulele::on(fight, k) && !crate::brain::ukulele::takes(fight, k, &ab.kind) {
        // the second form's Ukulele has its own three specials and no other
        return;
    }
    if crate::brain::tenor::on(fight, k) && !crate::brain::tenor::takes(&ab.kind) {
        // the second form's Tenor has its own three specials and no other
        return;
    }
    if crate::brain::cello::on(fight, k) && !crate::brain::cello::takes(fight, k, &ab.kind) {
        // the second form's Cello has its own three specials and no other
        return;
    }
    if crate::brain::bclar::on(fight, k) && !crate::brain::bclar::takes(&ab.kind) {
        // the second form's Bass Clarinet has its own three specials and no other
        return;
    }
    if crate::brain::bdrum::on(fight, k) && !crate::brain::bdrum::takes(fight, k, &ab.kind) {
        // the second form's Bass Drum has its own three specials and no other
        return;
    }
    if crate::brain::drumkit::on(fight, k) && !crate::brain::drumkit::takes(fight, k, &ab.kind) {
        // the second form's Drums has its own three specials and no other
        return;
    }
    if crate::brain::timpani::on(fight, k) && !crate::brain::timpani::takes(fight, k, &ab.kind) {
        // the second form's Timpani has its own three specials and no other
        return;
    }
    if crate::brain::baritone::on(fight, k) && !crate::brain::baritone::takes(&ab.kind) {
        // the second form's Baritone has its own three specials and no other
        return;
    }
    if crate::brain::harp::on(fight, k) && !crate::brain::harp::takes(fight, k, &ab.kind) {
        // the second form's Harp has its own three specials and no other
        return;
    }
    if crate::brain::ophi::on(fight, k) && !crate::brain::ophi::takes(fight, k, &ab.kind) {
        // the second form's Ophicleide has its own three specials and no other
        return;
    }
    if crate::brain::cbclar::on(fight, k) && !crate::brain::cbclar::takes(fight, k, &ab.kind) {
        // the second form's Contrabass Clarinet has its own three specials and no other
        return;
    }
    if crate::brain::acoustic::on(fight, k) && !crate::brain::acoustic::takes(fight, k, &ab.kind) {
        // the second form's Acoustic has its own three specials and no other
        return;
    }
    if crate::brain::accordion::on(fight, k) && !crate::brain::accordion::takes(fight, k, &ab.kind) {
        // the second form's Accordion has its own three specials and no other
        return;
    }
    fight.socket("trigger.ability");
    let b = &mut fight.balls[k];
    let first = !b.used[slot.index()];
    b.used[slot.index()] = true;
    let data = vec![
        // a rework form can show a move by another name (the second form's Horn: FLASHOVER)
        Value::Str(crate::brain::horn::shown(fight, k, ab).to_string()),
        Value::Str(ab.kind.name().to_string()),
        Value::Int(i64::from(first)),
    ];
    fight.ev("ability", k as i64, data);
    // fight.py 2840: what IDENTITY CRISIS would copy
    fight.socket("trigger.last_ab");
    fight.balls[k].last_ab = Some(ab);
    fire(fight, k, ab);
}

/// `trigger(k, 'copy', ab=src, quiet=True)` (`fight.py` 2830 to 2840, from `start_copy` 2815): fighter `k` fires
/// another fighter's ability on its own ball, with no `ability` event (the copy is announced by its own `copy`
/// event), no bookkeeping, and without becoming its last ability.
pub fn trigger_quiet<'a>(fight: &mut Fight<'a>, k: usize, ab: &'a AbilityCfg) {
    fight.socket("trigger.quiet");
    fire(fight, k, ab);
}

/// `trigger`'s dispatch (`fight.py` 2841 to 2988): the kind's own start, for fighter `k`. Every kit kind has its
/// branch, in Python's order; each goes to the module that owns the kind (its own, or its weapon's).
pub fn fire<'a>(fight: &mut Fight<'a>, k: usize, ab: &'a AbilityCfg) {
    fight.socket("trigger.dispatch");
    if crate::brain::tuba::fire(fight, k, ab)
        || crate::brain::euphonium::fire(fight, k, ab)
        || crate::brain::soprillo::fire(fight, k, ab)
        || crate::brain::flute::fire(fight, k, ab)
        || crate::brain::subsax::fire(fight, k, ab)
        || crate::brain::violin::fire(fight, k, ab)
        || crate::brain::piccolo::fire(fight, k, ab)
        || crate::brain::alto::sp::fire(fight, k, ab)
        || crate::brain::alto::sat::fire(fight, k, ab)
        || crate::brain::alto::cols::fire(fight, k, ab)
        || crate::brain::horn::fire(fight, k, ab)
        || crate::brain::btrumpet::fire(fight, k, ab)
        || crate::brain::voice::fire(fight, k, ab)
        || crate::brain::recorder::fire(fight, k, ab)
        || crate::brain::contralto::fire(fight, k, ab)
        || crate::brain::cimbasso::fire(fight, k, ab)
        || crate::brain::bflute::fire(fight, k, ab)
        || crate::brain::btrombone::fire(fight, k, ab)
        || crate::brain::alto_clarinet::fire(fight, k, ab)
        || crate::brain::sarrus::fire(fight, k, ab)
        || crate::brain::glockenspiel::fire(fight, k, ab)
        || crate::brain::boboe::fire(fight, k, ab)
        || crate::brain::vibraphone::fire(fight, k, ab)
        || crate::brain::ukulele::fire(fight, k, ab)
        || crate::brain::cfagott::fire(fight, k, ab)
        || crate::brain::tenor::fire(fight, k, ab)
        || crate::brain::cello::fire(fight, k, ab)
        || crate::brain::bclar::fire(fight, k, ab)
        || crate::brain::bdrum::fire(fight, k, ab)
        || crate::brain::drumkit::fire(fight, k, ab)
        || crate::brain::timpani::fire(fight, k, ab)
        || crate::brain::baritone::fire(fight, k, ab)
        || crate::brain::harp::fire(fight, k, ab)
        || crate::brain::ophi::fire(fight, k, ab)
        || crate::brain::cbclar::fire(fight, k, ab)
        || crate::brain::acoustic::fire(fight, k, ab)
        || crate::brain::piano::fire(fight, k, ab)
        || crate::brain::trombone::fire(fight, k, ab)
        || crate::brain::accordion::fire(fight, k, ab)
        || crate::brain::electric::fire(fight, k, ab)
        || crate::brain::trumpet::fire(fight, k, ab)
        || crate::brain::flugel::fire(fight, k, ab)
        || crate::brain::marimba::fire(fight, k, ab)
    {
        return;
    }
    match &ab.kind {
        // 2841 to 2846 (a wave's `detune` is the ring's: `wave::ring`)
        AbilityKind::Shockwave => shockwave::fire(fight, k, ab),
        AbilityKind::Wave => wave::fire(fight, k, ab),
        // 2847 to 2848
        AbilityKind::Shield => shield::start(fight, k, ab),
        // 2849 to 2851
        AbilityKind::Haste => haste::fire(fight, k, ab),
        // 2852 to 2858
        AbilityKind::Arc => arc::start(fight, k, ab),
        // 2859 to 2865
        AbilityKind::Slam => slam::fire(fight, k, ab),
        // 2866 to 2867 (milestone 4: TURNTABLES)
        AbilityKind::Rewind => rewind::start(fight, k, ab),
        // 2868 to 2869 (milestone 4: SYNTH)
        AbilityKind::Lash => lash::start(fight, k, ab),
        // 2870 to 2871
        AbilityKind::Beam => beam::start(fight, k, ab),
        // 2872 to 2873 (`spout`, the third kind of this branch: milestone 4, UKULELE)
        AbilityKind::Whip => x33::start(fight, k, ab, "whip"),
        AbilityKind::Sweep => x33::start(fight, k, ab, "sweep"),
        AbilityKind::Spout => x33::start(fight, k, ab, "spout"),
        // 2874 to 2875: charge (a frozen version's kind: SLOT)
        // 2876 to 2877 (milestone 4: ACCORDION)
        AbilityKind::Clamp => clamp::start(fight, k, ab),
        // 2878 to 2879
        AbilityKind::Dance => dance::fire(fight, k, ab),
        // 2880 to 2881
        AbilityKind::Flick => flick::start(fight, k, ab),
        // 2882 to 2883
        AbilityKind::Snip => snip::start(fight, k, ab),
        // 2884 to 2888
        AbilityKind::Endless => tune::start_endless(fight, k, ab),
        // 2889 to 2892
        AbilityKind::Stun => stun::start(fight, k, ab),
        // 2893 to 2894
        AbilityKind::Copy => copy::start(fight, k, ab),
        // 2895 to 2896
        AbilityKind::LightsOut => lights_out::start(fight, k, ab),
        // 2897 to 2899
        AbilityKind::Twin => twin::start(fight, k, ab),
        // 2900 to 2901
        AbilityKind::Barrage => mortar::start_barrage(fight, k, ab),
        // 2902 to 2910: quake (a frozen version's kind: SLOT)
        // 2911 to 2914 (milestone 4: BARI SAX's SKANK, in its weapon's module)
        AbilityKind::Offbeat => wrecking::start_offbeat(fight, k, ab),
        // 2915 to 2916
        AbilityKind::Hook => hook::start(fight, k, ab),
        // 2917 to 2918
        AbilityKind::Mountain => tiptoe::start_mountain(fight, k, ab),
        // 2919 to 2920 (milestone 4: BARI SAX)
        AbilityKind::Snap => snap::start(fight, k, ab),
        // 2921 to 2922 (milestone 4: VIOLA)
        AbilityKind::Joke => joke::start(fight, k, ab),
        // 2923 to 2927 (milestone 4: VIOLA's MELODY AT LAST, in its weapon's module)
        AbilityKind::Melody => rests::start_melody(fight, k, ab),
        // 2928 to 2929 (milestone 4: VIOLA's DOUBLE STOP, in its weapon's module)
        AbilityKind::DoubleStop => rests::start_double_stop(fight, k, ab),
        // CONTRABASSOON (made in the Studio), in its weapon's module
        AbilityKind::WaterKey => plumbing::start_water_key(fight, k, ab),
        AbilityKind::HotPipes => plumbing::start_hot_pipes(fight, k, ab),
        AbilityKind::PipeBox => plumbing::start_box(fight, k, ab),
        // 2930 to 2932
        AbilityKind::Rhapsody => jump::start_rhapsody(fight, k, ab),
        // 2933 to 2935
        AbilityKind::Fork => lightning::start_fork(fight, k, ab),
        // 2936 to 2938
        AbilityKind::Tapping => lightning::start_tapping(fight, k, ab),
        // 2939 to 2940
        AbilityKind::Smash => smash::start(fight, k, ab),
        // 2941 to 2943
        AbilityKind::Sustain => sustain::start(fight, k, ab),
        // 2944 to 2945
        AbilityKind::Runoff => runoff::start(fight, k, ab),
        // 2946 to 2947
        AbilityKind::Slap => slap::start(fight, k, ab),
        // 2948 to 2950
        AbilityKind::Prelude => prelude::start(fight, k, ab),
        // 2951 to 2952
        AbilityKind::Swan => swan::start(fight, k, ab),
        // 2953 to 2954
        AbilityKind::Stampede => stampede::start(fight, k, ab),
        // 2955 to 2957
        AbilityKind::Vibrato => vibrato::start(fight, k, ab),
        // 2958 to 2960
        AbilityKind::Octave => spotlight::start_octave(fight, k, ab),
        // 2961 to 2963
        AbilityKind::Altissimo => spotlight::start_altissimo(fight, k, ab),
        // 2964 to 2965
        AbilityKind::Encore => spotlight::start_encore(fight, k, ab),
        // 2966 to 2968 (`if B.dive is None`: the crowd's own test)
        AbilityKind::Runway => crowd::start_runway(fight, k, ab),
        // 2969 to 2972
        AbilityKind::Subtone => crowd::start_subtone(fight, k, ab),
        // 2973 to 2976
        AbilityKind::Stagedive => crowd::start_dive(fight, k, ab),
        // 2977 to 2979 (`if hasattr(B, 'march')`: the drill's own test)
        AbilityKind::FlashSpin => drill::start_flash(fight, k, ab),
        // 2980 to 2982 (the same)
        AbilityKind::CompanyFront => drill::start_front(fight, k, ab),
        // 2983 to 2984
        AbilityKind::Heartbeat => roll_charge::start_heartbeat(fight, k, ab),
        // 2985 to 2986
        AbilityKind::DrumRoll => roll_charge::start_drum_roll(fight, k, ab),
        // 2987 to 2988
        AbilityKind::Cannons => roll_charge::start_cannons(fight, k, ab),
        // CORNET (a from-scratch fighter, in its weapon's module)
        AbilityKind::Derby => plunger::start_derby(fight, k, ab),
        AbilityKind::Stoptime => plunger::start_stoptime(fight, k, ab),
        // MARIMBA's (Studio kinds, in its weapon's module)
        AbilityKind::Tremolo => mallets::start_tremolo(fight, k, ab),
        AbilityKind::DeadStroke => mallets::start_dead_stroke(fight, k, ab),
        AbilityKind::FiveOctaves => mallets::start_five_octaves(fight, k, ab),
        // PICCOLO's (Studio kinds, in its weapon's module)
        AbilityKind::OverBand => needle::start_over_band(fight, k, ab),
        AbilityKind::Shatter => needle::start_shatter(fight, k, ab),
        // SOPRANO SAX (a Studio kind, in its weapon's module)
        AbilityKind::Hive => swarm::start_hive(fight, k, ab),
        AbilityKind::Buzz => swarm::start_buzz(fight, k, ab),
        AbilityKind::Queen => swarm::start_queen(fight, k, ab),
        // MELLOPHONE's (Studio kinds, in its weapon's module)
        AbilityKind::HornsUp => slapback::start_horns_up(fight, k, ab),
        AbilityKind::PressBox => slapback::start_press_box(fight, k, ab),
        AbilityKind::StadiumEcho => slapback::start_stadium_echo(fight, k, ab),
        // TIMPANI's (Studio kinds, in its weapon's module)
        AbilityKind::PedalSlide => kettles::start_pedal_slide(fight, k, ab),
        AbilityKind::FullSet => kettles::start_full_set(fight, k, ab),
        // FLUGELHORN's (Studio kinds, in its weapon's module)
        AbilityKind::Flank => wingbeat::start_flank(fight, k, ab),
        AbilityKind::TakeWing => wingbeat::start_take_wing(fight, k, ab),
        // SNARE DRUM's (Studio kinds, in its weapon's module)
        AbilityKind::Flam => sticks::start_flam(fight, k, ab),
        AbilityKind::Rimshot => sticks::start_rimshot(fight, k, ab),
        AbilityKind::BuzzRoll => sticks::start_buzz_roll(fight, k, ab),
        // OCTOBASS's (Studio kinds, in its weapon's module)
        AbilityKind::FootPedal => levers::start_foot_pedal(fight, k, ab),
        AbilityKind::SevenLevers => levers::start_seven_levers(fight, k, ab),
        AbilityKind::BelowHearing => levers::start_below_hearing(fight, k, ab),
        // OPHICLEIDE's (Studio kinds, in its weapon's module)
        AbilityKind::ShedSkin => serpent::start_shed_skin(fight, k, ab),
        AbilityKind::Constrict => serpent::start_constrict(fight, k, ab),
        AbilityKind::GreatSerpent => serpent::start_great_serpent(fight, k, ab),
        // BASS SAX's (Studio kinds, in its weapon's module)
        AbilityKind::Flippers => bumpers::start_flippers(fight, k, ab),
        AbilityKind::Multiball => bumpers::start_multiball(fight, k, ab),
        AbilityKind::Tilt => bumpers::start_tilt(fight, k, ab),
        // ENGLISH HORN's (Studio kinds, in its weapon's module)
        AbilityKind::River => tuonela::start_river(fight, k, ab),
        AbilityKind::StillWater => tuonela::start_still_water(fight, k, ab),
        AbilityKind::Neither => tuonela::start_neither(fight, k, ab),
        // SUB-CONTRABASS SAX's three (Studio kinds): `brain::subsax::fire` above took them for the sax itself, and
        // they are its own body, so a fighter that copies one gets nothing
        AbilityKind::Far | AbilityKind::Record | AbilityKind::Years => {}
        // SOPRILLO SAX's three (Studio kinds): `brain::soprillo::fire` above took them for the sax itself, and they
        // are its own body, so a fighter that copies one gets nothing
        AbilityKind::Shrink | AbilityKind::World | AbilityKind::Tiny => {}
        // BASS TRUMPET's three (Studio kinds): `brain::btrumpet::fire` above took them for the horn itself, and they
        // are its own, so a fighter that copies one gets nothing
        AbilityKind::ValkyrieRide | AbilityKind::ShieldCharge | AbilityKind::SplitAnvil => {}
        // VOICE's (Studio kinds): `brain::voice::fire` above took them for the Voice itself, and its singers, its
        // word blocks and its mic are its own, so a fighter that copies one gets nothing
        AbilityKind::DooWop | AbilityKind::WordSteps | AbilityKind::Earthquake => {}
        // BASS RECORDER's (Studio kinds): `brain::recorder::fire` above took them for the recorder itself, and its reels,
        // its scissors and its tapes are its own, so a fighter that copies one gets nothing
        AbilityKind::StuckLoop | AbilityKind::BadEdit | AbilityKind::GreatestHits => {}
        // CONTRA-ALTO CLARINET's (Studio kinds): `brain::contralto::fire` above took them for the paperclip itself, and
        // its stamp, its magnet and its shredder are its own, so a fighter that copies one gets nothing
        AbilityKind::TakeANumber | AbilityKind::Magnet | AbilityKind::Shredder => {}
        // CIMBASSO's (Studio kinds): `brain::cimbasso::fire` above took them for the Cimbasso itself, and its scenery
        // is its own, so a fighter that copies one gets nothing
        AbilityKind::MindGlass | AbilityKind::WrongDoor | AbilityKind::FullHouse => {}
        // BASS FLUTE's (Studio kinds): `brain::bflute::fire` above took them for the flute itself, and its cloud, its
        // canopy and its crowd are its own, so a fighter that copies one gets nothing
        AbilityKind::PrivateCloud | AbilityKind::UpAndAway | AbilityKind::OneDrop => {}
        // BASS TROMBONE's (Studio kinds): `brain::btrombone::fire` above took them for the horn itself, and its stones
        // are its own, so a fighter that copies one gets nothing
        AbilityKind::Wreath | AbilityKind::Monument | AbilityKind::LastLaugh => {}
        // ALTO CLARINET's three, its brain file's
        AbilityKind::MusicalChairs | AbilityKind::ChairReaction | AbilityKind::FirstChair => {}
        // SARRUSOPHONE's (Studio kinds): `brain::sarrus::fire` above took them for the T. rex itself, and its egg, its
        // amber and its meteor are its own body's, so a fighter that copies one gets nothing
        AbilityKind::Hatchling | AbilityKind::Amber | AbilityKind::Meteor => {}
        // GLOCKENSPIEL's (Studio kinds): `brain::glockenspiel::fire` above took them for the Glockenspiel itself, and its bells,
        // its horses and its tower are its own, so a fighter that copies one gets nothing
        AbilityKind::MagicBells | AbilityKind::Joust | AbilityKind::RingTheBell => {}
        // BASS OBOE's (Studio kinds): `brain::boboe::fire` above took them for the oboe itself, and its gears, its
        // cake and its hourglass are its own, so a fighter that copies one gets nothing
        AbilityKind::TheWorks | AbilityKind::HappyReturns | AbilityKind::LastGrain => {}
        // VIBRAPHONE's (Studio kinds): `brain::vibraphone::fire` above took them for the Vibraphone itself, and its
        // sheep, its bow and its dream are its own, so a fighter that copies one gets nothing
        AbilityKind::CountingSheep | AbilityKind::VibeCheck | AbilityKind::SweetDreams => {}
        // BASS GUITAR's (Studio kinds, in its weapon's module)
        AbilityKind::FretSlide => pick::start_fret_slide(fight, k, ab),
        AbilityKind::Headstock => pick::start_headstock(fight, k, ab),
        AbilityKind::Slingshot => pick::start_slingshot(fight, k, ab),
        // BARITONE HORN's (Studio kinds, in its weapon's module)
        AbilityKind::Inversion => triad::start_inversion(fight, k, ab),
        AbilityKind::Suspension => triad::start_suspension(fight, k, ab),
        AbilityKind::NotAEuphonium => triad::start_not_a_euphonium(fight, k, ab),
        // no branch: Python announces it and does nothing else
        AbilityKind::Unsupported(_) => {}
    }
}

/// `effects_step(dt)`: what the abilities left in the ring moves on by one step: every ring spreads and hits, then
/// every slam whose time has come lands.
pub fn effects_step(fight: &mut Fight, dt: f64) {
    // fight.py 3057 to 3087
    fight.socket("effects.waves");
    wave::step(fight, dt);
    // fight.py 3088 to 3098
    fight.socket("effects.slams");
    slam::step(fight);
    // fight.py 3099 to 3113: the arcs emit their projectiles, after the slams (PIANO's arc)
    fight.socket("effects.arcs");
    if arc::live(fight) {
        arc::step(fight);
    }
}

#[cfg(test)]
mod tests;
