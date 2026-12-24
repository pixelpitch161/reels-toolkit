//! The fight rework's ground rules (Studio only, 2026-12-08; `fight.py` has none of this): footwork, the fighters'
//! brains, the pacing rules and tells. Design: `docs/studio/2026-12-08-fight-rework-ground-rules-design.md`.
//!
//! Everything here is behind `rules.rework`. Without it [`State::on`] is false, every entry point returns at once,
//! and the engine takes the code path it took before this module existed.
//!
//! - this module: a fighter's body and mind, and footwork ([`drive`]): the ball's real velocity eases toward what
//!   its brain wants, within its body's limits;
//! - [`blocks`]: the kit of moves a brain is made of;
//! - [`pacing`]: exchanges, follow-ups, heat, dead air, heavy knocks, rope slams and the specials' set-up;
//! - [`tells`]: what a fighter announces before it attacks, which the picture draws and the enemy's brain reads;
//! - [`starter`]: the starter brain of every fighter (form 1).
//!
//! Determinism: only the fight's own state, its generator and `bf_core::dmath` are used.

pub mod accordion;
pub mod acoustic;
pub mod alto;
pub mod alto_clarinet;
pub mod baritone;
pub mod bclar;
pub mod bdrum;
pub mod bflute;
pub mod blocks;
pub mod boboe;
pub mod btrombone;
pub mod btrumpet;
pub mod cbclar;
pub mod cello;
pub mod cfagott;
pub mod cimbasso;
pub mod contralto;
pub mod drumkit;
pub mod electric;
pub mod euphonium;
pub mod flugel;
pub mod flute;
pub mod glockenspiel;
pub mod harp;
pub mod horn;
pub mod lab;
pub mod marimba;
pub mod ophi;
pub mod pacing;
pub mod piano;
pub mod piccolo;
pub mod recorder;
pub mod sarrus;
pub mod soprillo;
pub mod starter;
pub mod subsax;
pub mod tells;
pub mod tenor;
#[cfg(test)]
mod tests;
pub mod timpani;
pub mod trombone;
pub mod trumpet;
pub mod tuba;
pub mod ukulele;
pub mod vibraphone;
pub mod violin;
pub mod voice;

use bf_core::dmath;

use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::WeaponCfg;
use crate::rules::Rules;

/// A knockback boost above this leaves a fighter no control: it flies along the knock until the boost has decayed
/// below it.
pub const STAGGER: f64 = 0.45;
/// The slowest a steered ball goes, as a multiple of the shared speed: never zero, so its heading survives (the
/// weapon kinds read a ball's velocity for its direction).
pub const MIN_PACE: f64 = 0.02;
/// How near the enemy's body (in ring units, between the two surfaces) a steered ball stops pressing toward it.
const BODY_GAP: f64 = 0.08;
/// How near a rope (in ring units) a steered ball starts to turn its course along it.
const ROPE_MARGIN: f64 = 0.6;

/// A fighter's body: what its footwork can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Top speed, as a multiple of the brain's wanted pace.
    pub speed: f64,
    /// How fast the pace changes, as a multiple of the move's own rate.
    pub accel: f64,
    /// How fast it turns, as a multiple of the move's own rate.
    pub turn: f64,
    /// Its weight in a bump between the two balls.
    pub weight: f64,
}

/// What a brain wants for this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    /// The direction to go (a unit vector).
    pub dir: V2,
    /// The pace, as a multiple of the shared speed `V`.
    pub pace: f64,
    /// The turn rate, in degrees per second.
    pub turn: f64,
    /// How fast the pace may change, per second.
    pub accel: f64,
    /// Whether the fighter keeps off the ropes (false: it means to use them, and bounces).
    pub ropes: bool,
}

/// One fighter's mind: its starter row and what its moves remember.
#[derive(Clone, Debug)]
pub struct Mind {
    /// Its starter row (body, plan and numbers).
    pub row: starter::Starter,
    /// Its pace now, as a multiple of the shared speed.
    pub pace: f64,
    /// Which hand it strafes to: 1.0 or -1.0.
    pub side: f64,
    /// When it last changed hands.
    pub t_flip: f64,
    /// Whether a hunter has started to close for its coming strike.
    pub closing: bool,
    /// A charge's phase: 0 none, 1 winding up, 2 dashing.
    pub mode: u8,
    /// A dash's direction.
    pub dir: V2,
    /// The charge cycle it last started.
    pub cycle: i64,
    /// A charge forced by dead air: when it started (`None`: none).
    pub forced: Option<f64>,
    /// When it last announced a dodge.
    pub t_dodge: f64,
    /// When the danger it is in was first noticed (`None`: no danger).
    pub danger_since: Option<f64>,
    /// Whether it misread that danger (it then stays in it).
    pub danger_missed: bool,
    /// Whether the last step was steered (so the ropes stop it instead of bouncing it).
    pub keeps_off_ropes: bool,
    /// Whether it reads the enemy's tells and steps out (every fighter; of the TARGET DUMMY only its dodging
    /// behaviour).
    pub dodges: bool,
    /// A strafer's burst: until when, and its pace.
    pub jink: (f64, f64),
}

impl Mind {
    fn new(row: starter::Starter, side: f64) -> Mind {
        Mind {
            row,
            pace: 1.0,
            side,
            t_flip: f64::NEG_INFINITY,
            closing: false,
            mode: 0,
            dir: [0.0, 0.0],
            cycle: i64::MIN,
            forced: None,
            t_dodge: f64::NEG_INFINITY,
            danger_since: None,
            danger_missed: false,
            keeps_off_ropes: false,
            dodges: row.name != starter::DUMMY || row.plan == starter::Plan::Dodge,
            jink: (f64::NEG_INFINITY, 1.0),
        }
    }
}

/// The rework's state of a fight.
#[derive(Clone, Debug)]
pub struct State {
    /// Whether the ground rules are on (`rules.rework`).
    pub on: bool,
    /// The two minds, left corner first.
    pub minds: [Mind; 2],
    /// The pacing rules' state.
    pub pacing: pacing::Pacing,
    /// The tells in force.
    pub tells: Vec<tells::Tell>,
    /// What a TUBA in its second form remembers, per fighter.
    pub tuba: [tuba::State; 2],
    /// What a EUPHONIUM in its second form remembers, per fighter.
    pub euph: [euphonium::State; 2],
    /// What a SOPRILLO SAX remembers, per fighter.
    pub soprillo: [soprillo::State; 2],
    /// What a FLUTE in its second form remembers, per fighter.
    pub flute: [flute::State; 2],
    /// What a SUB-CONTRABASS SAX remembers, per fighter.
    pub subsax: [subsax::State; 2],
    /// What a FRENCH HORN in its second form remembers, per fighter.
    pub horn: [horn::State; 2],
    /// What a VIOLIN in its second form remembers, per fighter, and its specials.
    pub violin: [violin::State; 2],
    pub violin_sp: [violin::specials::Sp; 2],
    /// What a PICCOLO in its second form remembers, per fighter, with its specials.
    pub piccolo: [piccolo::State; 2],
    /// What a BASS TRUMPET on the try-out workbench remembers, per fighter.
    pub btrumpet: [btrumpet::State; 2],
    /// What a VOICE on the try-out workbench remembers, per fighter.
    pub voice: [voice::State; 2],
    /// What a BASS RECORDER remembers, per fighter, with its specials.
    pub recorder: [recorder::State; 2],
    /// What a CONTRA-ALTO CLARINET remembers, per fighter, with its specials.
    pub contralto: [contralto::State; 2],
    /// What a CIMBASSO remembers, per fighter.
    pub cimbasso: [cimbasso::State; 2],
    /// What a BASS FLUTE remembers, per fighter, with its specials.
    pub bflute: [bflute::State; 2],
    /// What a BASS TROMBONE remembers, per fighter, with its specials.
    pub btrombone: [btrombone::State; 2],
    /// What an ALTO CLARINET remembers, per fighter.
    pub altcl: [alto_clarinet::State; 2],
    /// What a SARRUSOPHONE remembers, per fighter.
    pub sarrus: [sarrus::State; 2],
    /// What a GLOCKENSPIEL remembers, per fighter, with its specials.
    pub glock: [glockenspiel::State; 2],
    /// What a BASS OBOE remembers, per fighter.
    pub boboe: [boboe::State; 2],
    /// What a VIBRAPHONE remembers, per fighter, with its specials.
    pub vibraphone: [vibraphone::State; 2],
    /// What a UKULELE in its second form remembers, per fighter, with its specials.
    pub ukulele: [ukulele::State; 2],
    /// What a BASS CLARINET in its second form remembers, per fighter, with its specials.
    pub bclar: [bclar::State; 2],
    /// What a CELLO in its second form remembers, per fighter, with its specials.
    pub cello: [cello::State; 2],
    /// What each BARITONE HORN of the second form remembers ([`baritone`]).
    pub baritone: [baritone::State; 2],
    /// What an ALTO SAX in its second form remembers, per fighter, with its specials.
    pub alto: [alto::State; 2],
    /// What a CONTRABASSOON in its second form remembers, per fighter, with its specials.
    pub cfagott: [cfagott::State; 2],
    /// The second form's TENOR SAX ([`tenor`]).
    pub tenor: [tenor::State; 2],
    /// What a BASS DRUM in its second form remembers, per fighter, with its specials.
    pub bdrum: [bdrum::State; 2],
    /// What a DRUMS in its second form remembers, per fighter, with its specials.
    pub drumkit: [drumkit::State; 2],
    /// What a TIMPANI in its second form remembers, per fighter, with its cow and its specials.
    pub timpani: [timpani::State; 2],
    /// What a HARP in its second form remembers, per fighter, with its specials.
    pub harp: [harp::State; 2],
    /// What an OPHICLEIDE in its second form remembers, per fighter, with its specials.
    pub ophi: [ophi::State; 2],
    /// What a CONTRABASS CLARINET in its second form remembers, per fighter, with its specials.
    pub cbclar: [cbclar::State; 2],
    /// The ACOUSTIC's second form ([`acoustic`]).
    pub acoustic: [acoustic::State; 2],
    /// What a PIANO in its second form remembers, per fighter, with its specials.
    pub piano: [piano::State; 2],
    /// What a TROMBONE in its second form remembers, per fighter, with its specials.
    pub trombone: [trombone::State; 2],
    /// What an ACCORDION in its second form remembers ([`accordion`]).
    pub accordion: [accordion::State; 2],
    /// What an ELECTRIC in its second form remembers, per fighter, with its specials.
    pub electric: [electric::State; 2],
    /// What a TRUMPET in its second form remembers, per fighter, with its specials.
    pub trumpet: [trumpet::State; 2],
    /// What a FLUGELHORN in its second form remembers, per fighter, with its specials.
    pub flugel: [flugel::State; 2],
    /// The state of a MARIMBA in its second form.
    pub marimba: [marimba::State; 2],
}

impl State {
    /// The state at the launch: on exactly when the rules say so, each fighter with its starter row.
    pub fn new(rules: &Rules, names: [&str; 2]) -> State {
        State {
            on: rules.reworked(),
            minds: [
                Mind::new(starter::row_for(names[0], rules.form(0)), 1.0),
                Mind::new(starter::row_for(names[1], rules.form(1)), -1.0),
            ],
            pacing: pacing::Pacing::new(),
            tells: Vec::new(),
            tuba: [tuba::State::default(), tuba::State::default()],
            euph: [euphonium::State::default(), euphonium::State::default()],
            soprillo: [soprillo::State::default(), soprillo::State::default()],
            flute: [flute::State::default(), flute::State::default()],
            subsax: [subsax::State::default(), subsax::State::default()],
            horn: [horn::State::default(), horn::State::default()],
            violin: [violin::State::default(), violin::State::default()],
            violin_sp: [violin::specials::Sp::default(), violin::specials::Sp::default()],
            piccolo: [piccolo::State::default(), piccolo::State::default()],
            btrumpet: [btrumpet::State::default(), btrumpet::State::default()],
            voice: [voice::State::default(), voice::State::default()],
            recorder: [recorder::State::default(), recorder::State::default()],
            contralto: [contralto::State::default(), contralto::State::default()],
            cimbasso: [cimbasso::State::default(), cimbasso::State::default()],
            bflute: [bflute::State::default(), bflute::State::default()],
            btrombone: [btrombone::State::default(), btrombone::State::default()],
            altcl: [alto_clarinet::State::default(), alto_clarinet::State::default()],
            sarrus: [sarrus::State::default(), sarrus::State::default()],
            glock: [glockenspiel::State::default(), glockenspiel::State::default()],
            boboe: [boboe::State::default(), boboe::State::default()],
            vibraphone: [vibraphone::State::default(), vibraphone::State::default()],
            ukulele: [ukulele::State::default(), ukulele::State::default()],
            bclar: [bclar::State::default(), bclar::State::default()],
            cello: [cello::State::default(), cello::State::default()],
            baritone: [baritone::State::default(), baritone::State::default()],
            alto: [alto::State::default(), alto::State::default()],
            cfagott: [cfagott::State::default(), cfagott::State::default()],
            tenor: [tenor::State::default(), tenor::State::default()],
            bdrum: [bdrum::State::default(), bdrum::State::default()],
            drumkit: [drumkit::State::default(), drumkit::State::default()],
            timpani: [timpani::State::default(), timpani::State::default()],
            harp: [harp::State::default(), harp::State::default()],
            ophi: [ophi::State::default(), ophi::State::default()],
            cbclar: [cbclar::State::default(), cbclar::State::default()],
            acoustic: [acoustic::State::default(), acoustic::State::default()],
            piano: [piano::State::default(), piano::State::default()],
            trombone: [trombone::State::default(), trombone::State::default()],
            accordion: [accordion::State::default(), accordion::State::default()],
            electric: [electric::State::default(), electric::State::default()],
            trumpet: [trumpet::State::default(), trumpet::State::default()],
            flugel: [flugel::State::default(), flugel::State::default()],
            marimba: [marimba::State::default(), marimba::State::default()],
        }
    }
}

/// `v / |v|`, or `v` itself when it has no length.
pub(crate) fn unit(v: V2) -> V2 {
    let n = geom::norm(v);
    if n > 1e-12 { geom::div(v, n) } else { v }
}

/// `v` turned a quarter turn to the left.
pub(crate) fn perp(v: V2) -> V2 {
    [-v[1], v[0]]
}

/// `x` held between `lo` and `hi`.
pub(crate) fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// How far enemy `o` will have moved `secs` from now, as seen from `from` (the rework's aim, GL6). A fighter flying
/// from a knock keeps its line. One in control of its footwork is steering: what it does across the line of sight
/// is taken as circling (it keeps its arc at its distance), and what it does along it as closing or opening that
/// keeps half its speed.
pub fn lead(f: &Fight, from: V2, o: usize, secs: f64) -> V2 {
    let b = &f.balls[o];
    if !in_control(f, o) {
        return geom::scale(b.v, secs);
    }
    let r = geom::sub(b.p, from);
    let d = geom::norm(r);
    if d < 0.3 {
        return geom::scale(b.v, secs);
    }
    let u = geom::div(r, d);
    let along = geom::dot(b.v, u);
    let across = geom::dot(b.v, perp(u));
    let ang = across * secs / d;
    let (c, s) = (dmath::cos(ang), dmath::sin(ang));
    let d1 = (d + along * secs * 0.5).max(0.3);
    let to = geom::add(from, geom::scale([c * u[0] - s * u[1], s * u[0] + c * u[1]], d1));
    geom::sub(to, b.p)
}

/// Whether fighter `k` has control of its footwork now: the rework is on, its plan steers, no other step drives
/// it, and it is not staggered.
pub fn in_control(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    // a weapon that speeds its fighter up is flying it (THE EMBRACE's rush, BAGPIPES' flight): hands off
    let flown = b.vmul.is_some_and(|m| m > 1.0);
    f.brain.on
        && f.brain.minds[k].row.plan.steers()
        && !b.hopper
        && !b.walker
        && !b.carried
        && !flown
        && b.boost <= staggers(f, k)
}

/// The boost above which fighter `k` has lost its footing: [`STAGGER`]. A CONTRABASSOON gets a little more than that
/// off its own pipes, which is a push and no knock: from the second edition of the ground rules on it keeps its
/// footing then. (Between a pipe and its enemy the bounces never end, and it stood there for seconds.)
fn staggers(f: &Fight, k: usize) -> f64 {
    match &f.balls[k].cfg.weapon {
        WeaponCfg::Plumbing(w) if f.rules.edition() >= 2 => STAGGER.max(w.own_boost),
        _ => STAGGER,
    }
}

/// Footwork for ball `k` this step. `s` is the speed the engine would move it at (the shared speed with its
/// knockback boost, slows and speed factors). `None`: the engine moves the ball as it always has (the rework is
/// off, the fighter's weapon moves it, or it is staggered and flies). `Some(speed)`: the ball's heading has been
/// turned toward what its brain wants, and it moves at `speed`.
pub fn drive(f: &mut Fight, k: usize, dt: f64, s: f64) -> Option<f64> {
    if !f.brain.on {
        return None;
    }
    let t = f.t;
    f.brain.tells.retain(|tell| t <= tell.t_hit + 0.05);
    f.brain.minds[k].keeps_off_ropes = false;
    if !in_control(f, k) {
        // flying from a knock (or driven by its weapon): the pace it lands with is the shared speed
        f.brain.minds[k].pace = 1.0;
        return None;
    }
    let mut w = starter::want(f, k);
    let body = f.brain.minds[k].row.body();
    w.pace *= body.speed * pacing::heat(f, k);
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, k);
    if w.ropes {
        // the ropes: slide along them instead of flying into them
        let mut d = w.dir;
        for ax in 0..2 {
            let room = lim - me[ax].abs();
            if room < ROPE_MARGIN && d[ax] * me[ax] > 0.0 {
                d[ax] *= clamp(room / ROPE_MARGIN, 0.0, 1.0);
            }
        }
        if geom::norm(d) < 0.15 {
            // a dead end (a corner): cut back toward the middle
            d = geom::scale(me, -1.0);
        }
        w.dir = unit(d);
    }
    // the enemy's body: go round it, not through it (a ball that kept pushing would clash on every step)
    let to_foe = geom::sub(f.balls[1 - k].p, me);
    let gap = geom::norm(to_foe) - radius(f, 0) - radius(f, 1);
    if gap < BODY_GAP {
        let u = unit(to_foe);
        let into = geom::dot(w.dir, u);
        if into > 0.0 {
            let slide = geom::sub(w.dir, geom::scale(u, into));
            w.dir = if geom::norm(slide) > 0.1 {
                unit(slide)
            } else {
                geom::scale(perp(u), f.brain.minds[k].side)
            };
        }
    }
    let v_shared = f.rules.v;
    let boost = f.balls[k].boost;
    let ball = &mut f.balls[k];
    let have = dmath::atan2(ball.v[1], ball.v[0]);
    let want = dmath::atan2(w.dir[1], w.dir[0]);
    let d = geom::wrap(want - have);
    let step = geom::radians(w.turn * body.turn) * dt;
    let turn = clamp(d, -step, step);
    let (c, sn) = (dmath::cos(turn), dmath::sin(turn));
    ball.v = [c * ball.v[0] - sn * ball.v[1], sn * ball.v[0] + c * ball.v[1]];
    let mind = &mut f.brain.minds[k];
    let da = w.accel * body.accel * dt;
    mind.pace += clamp(w.pace - mind.pace, -da, da);
    if mind.pace < MIN_PACE {
        mind.pace = MIN_PACE;
    }
    mind.keeps_off_ropes = w.ropes;
    // the slows and speed factors the engine applied to `s`
    let factor = s / (v_shared * (1.0 + boost));
    Some(v_shared * (mind.pace + boost) * factor)
}
