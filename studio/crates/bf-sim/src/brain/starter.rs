//! The starter brains: form 1 of every fighter. Today's attacks, a body class, and a plain plan made from the kit
//! ([`super::blocks`]) by one table row. Plain on purpose: each fighter's own hand-made style replaces its row in
//! its rework (form 2 and up). A row is frozen once it has shipped: a fight made with it must replay.
//!
//! The rhythm numbers come from each weapon's roster entry (`every`, `off16`), the distances from its reach.

use super::blocks::{self, Charge, Hunt, View};
use super::{Body, Want, pacing};
use crate::fight::Fight;

/// A body class, by the size of the real instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Small and quick.
    Light,
    /// In between.
    Middle,
    /// Big, slow to turn, hard to shove.
    Heavy,
}

/// What a starter does with its footwork.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    /// Its weapon moves it, or it has no row: the engine moves it as it always has.
    Own,
    /// It stands where it is (the TARGET DUMMY: the still-target check).
    Still,
    /// It stands where it is until the enemy announces an attack there, then steps out (the TARGET DUMMY).
    Dodge,
    /// It strafes round the enemy at `d` in bursts, changing hands and pace at odd moments (the TARGET DUMMY).
    Strafe {
        /// The distance it holds.
        d: f64,
    },
    /// GM1.
    Hunt(Hunt),
    /// GM2: hold `d` at `pace`.
    Keep {
        /// The distance it holds.
        d: f64,
        /// Its pace.
        pace: f64,
    },
    /// GM3: orbit at `d` at `pace`.
    Circle {
        /// The distance it orbits at.
        d: f64,
        /// Its pace.
        pace: f64,
    },
    /// GM4: cut the enemy off, stop `reach` from it; back off to `out` while an exchange rests.
    CutOff {
        /// The distance it stops at.
        reach: f64,
        /// Its pace.
        pace: f64,
        /// The distance it rests at.
        out: f64,
    },
    /// GM7: press from the centre side, `stand` from the enemy; back off to `out` while an exchange rests.
    Herd {
        /// The distance it presses from.
        stand: f64,
        /// Its fastest pace.
        burst: f64,
        /// The distance it rests at.
        out: f64,
    },
    /// GM5.
    Charge(Charge),
}

impl Plan {
    /// Whether the brain steers the ball under this plan.
    pub fn steers(&self) -> bool {
        !matches!(self, Plan::Own)
    }
}

/// What a starter's strength costs it (GP9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cost {
    /// Nothing more than its plan already costs (a charge cannot turn).
    None,
    /// A shooter: it slows to this share of its pace for half a beat round each shot.
    FireSlow(f64),
    /// A heavy hitter: it is slow for this many beats after its strike.
    Recover(f64),
}

/// One fighter's starter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Starter {
    /// The fighter (empty: no row, see [`row`]).
    pub name: &'static str,
    /// Its body class.
    pub class: Class,
    /// Its plan.
    pub plan: Plan,
    /// Beats between its weapon's strikes.
    pub every: f64,
    /// Beats its strike comes after the grid's own beat.
    pub lead: f64,
    /// What its strength costs it.
    pub cost: Cost,
}

impl Starter {
    /// The body of its class.
    pub fn body(&self) -> Body {
        match self.class {
            Class::Light => Body {
                speed: 1.15,
                accel: 1.3,
                turn: 1.25,
                weight: 1.0,
            },
            Class::Middle => Body {
                speed: 1.0,
                accel: 1.0,
                turn: 1.0,
                weight: 2.0,
            },
            Class::Heavy => Body {
                speed: 0.85,
                accel: 0.75,
                turn: 0.7,
                weight: 4.0,
            },
        }
    }
}

use Class::{Heavy, Light, Middle};

const fn hunt(name: &'static str, class: Class, every: f64, lead: f64, reach: f64, cost: Cost) -> Starter {
    let plan = Plan::Hunt(Hunt {
        every,
        lead,
        win: 0.5,
        appr: 0.8,
        reach,
        out: reach + 1.2,
        burst: 1.45,
    });
    Starter {
        name,
        class,
        plan,
        every,
        lead,
        cost,
    }
}

const fn keep(name: &'static str, class: Class, every: f64, lead: f64, d: f64) -> Starter {
    let plan = Plan::Keep { d, pace: 1.0 };
    Starter {
        name,
        class,
        plan,
        every,
        lead,
        cost: Cost::FireSlow(0.6),
    }
}

const fn circle(name: &'static str, class: Class, every: f64, d: f64) -> Starter {
    let plan = Plan::Circle { d, pace: 1.0 };
    Starter {
        name,
        class,
        plan,
        every,
        lead: 0.0,
        cost: Cost::None,
    }
}

const fn cut_off(name: &'static str, class: Class, every: f64, lead: f64, reach: f64) -> Starter {
    let plan = Plan::CutOff {
        reach,
        pace: 1.2,
        out: reach + 1.2,
    };
    Starter {
        name,
        class,
        plan,
        every,
        lead,
        cost: Cost::Recover(1.0),
    }
}

const fn herd(name: &'static str, class: Class, every: f64, stand: f64) -> Starter {
    let plan = Plan::Herd {
        stand,
        burst: 1.5,
        out: stand + 1.2,
    };
    Starter {
        name,
        class,
        plan,
        every,
        lead: 0.0,
        cost: Cost::None,
    }
}

const fn charge(name: &'static str, class: Class, every: f64, out: f64) -> Starter {
    let plan = Plan::Charge(Charge {
        every,
        wind: 1.0,
        run: 1.1,
        dash: 2.7,
        out,
    });
    Starter {
        name,
        class,
        plan,
        every,
        lead: 0.0,
        cost: Cost::None,
    }
}

const fn own(name: &'static str, class: Class) -> Starter {
    Starter {
        name,
        class,
        plan: Plan::Own,
        every: 4.0,
        lead: 0.0,
        cost: Cost::None,
    }
}

/// How long before its own attack lands a fighter stops dodging, in beats.
pub const COMMIT_BEATS: f64 = 0.5;
/// The charge both fighters commit to after dead air (GP6).
pub const DEAD_AIR_CHARGE: Charge = Charge {
    every: 4.0,
    wind: 1.0,
    run: 1.1,
    dash: 2.4,
    out: 2.4,
};
/// The pace of a follow-up (GP4).
pub const FOLLOW_PACE: f64 = 1.8;

/// The starter rows, in roster order.
pub const ROWS: [Starter; 61] = [
    keep("PIANO", Heavy, 1.0, 0.0, 2.8),
    hunt("DRUMS", Middle, 1.0, 0.0, 1.3, Cost::None),
    circle("VIOLIN", Light, 1.0, 1.9),
    // its weapon is its charge (it inflates, then flies itself at the enemy): between flights it circles
    charge("BAGPIPES", Middle, 4.0, 2.0),
    hunt("ACCORDION", Middle, 2.0, 0.0, 1.3, Cost::Recover(1.0)),
    herd("TUBA", Heavy, 4.0, 1.5),
    circle("FLUTE", Light, 1.0, 1.8),
    hunt("TROMBONE", Middle, 2.0, 0.0, 1.9, Cost::Recover(1.0)),
    herd("HORN", Middle, 1.0, 1.5),
    keep("ORGAN", Heavy, 2.0, 0.0, 3.0),
    // strings stand where they are laid: it circles close, weaving them round the enemy, then barges it through
    charge("HARP", Heavy, 4.0, 1.7),
    hunt("UKULELE", Light, 2.0, 0.0, 1.3, Cost::None),
    cut_off("ACOUSTIC", Middle, 2.0, 0.0, 1.5),
    hunt("TRUMPET", Light, 2.0, 0.0, 1.5, Cost::None),
    cut_off("TURNTABLES", Middle, 4.0, 0.0, 1.2),
    keep("SYNTH", Middle, 2.0, 0.0, 2.2),
    hunt("CLARINET", Light, 1.0, 0.0, 1.7, Cost::None),
    herd("OBOE", Light, 4.0, 1.5),
    hunt("BASS CLARINET", Middle, 4.0, 0.0, 1.3, Cost::Recover(1.0)),
    keep("EUPHONIUM", Heavy, 2.0, 0.0, 2.8),
    own("BASSOON", Middle),
    circle("BARI SAX", Heavy, 4.0, 2.0),
    hunt("VIOLA", Light, 4.0, 0.0, 0.9, Cost::Recover(1.0)),
    herd("ELECTRIC", Middle, 4.0, 1.3),
    hunt("CELLO", Middle, 4.0, 0.0, 1.3, Cost::None),
    own("CONTRABASS", Heavy),
    keep("ALTO SAX", Light, 4.0, 0.0, 2.4),
    keep("TENOR SAX", Middle, 4.0, 0.0, 2.2),
    own("SOUSAPHONE", Heavy),
    herd("BASS DRUM", Heavy, 4.0, 1.5),
    circle("CORNET", Light, 2.0, 1.5),
    herd("CONTRABASS CLARINET", Heavy, 4.0, 1.7),
    keep("MARIMBA", Middle, 1.0, 0.0, 1.6),
    keep("PICCOLO", Light, 1.0, 0.0, 3.3),
    keep("SOPRANO SAX", Light, 4.0, 0.0, 3.0),
    keep("MELLOPHONE", Middle, 2.0, 0.0, 2.6),
    own("TIMPANI", Heavy),
    charge("CONTRABASSOON", Heavy, 4.0, 2.0),
    hunt("FLUGELHORN", Middle, 2.0, 0.0, 1.2, Cost::Recover(1.0)),
    hunt("SNARE DRUM", Light, 1.0, 0.0, 1.7, Cost::None),
    hunt("OCTOBASS", Heavy, 2.0, 0.0, 1.3, Cost::None),
    cut_off("BASS GUITAR", Middle, 2.0, 0.0, 1.5),
    herd("OPHICLEIDE", Heavy, 1.0, 1.5),
    hunt("BARITONE HORN", Middle, 4.0, 0.0, 1.3, Cost::None),
    own("BASS SAX", Heavy),
    keep("ENGLISH HORN", Middle, 2.0, 0.0, 3.0),
    // a rework fighter from the start: its footwork is its own (`super::subsax::want`), this row only its class
    herd(super::subsax::NAME, Heavy, 4.0, 2.3),
    // a rework fighter from the start: its footwork is its own (`super::soprillo::want`), this row only its class
    circle(super::soprillo::NAME, Light, 1.0, 1.9),
    // a rework fighter from the start: its footwork is its own (`super::btrumpet::want`), this row only its class
    circle(super::btrumpet::NAME, Middle, 1.0, 2.5),
    // a developer fighter on the try-out workbench: a hopper, its weapon moves it (`super::voice`), this row only its class
    circle(super::voice::NAME, Light, 1.0, 1.9),
    // a rework fighter from the start: its footwork is its own (`super::recorder::want`), this row only its class
    circle(super::recorder::NAME, Middle, 1.0, 2.5),
    // a rework fighter from the start: its footwork is its own (`super::contralto::want`), this row only its class
    circle(super::contralto::NAME, Middle, 1.0, 2.45),
    // a rework fighter from the start: its footwork is its own (`super::cimbasso::want`), this row only its class
    circle(super::cimbasso::NAME, Heavy, 1.0, 2.7),
    // a rework fighter from the start: its footwork is its own (`super::bflute::want`), this row only its class
    circle(super::bflute::NAME, Middle, 1.0, 2.5),
    // a rework fighter from the start: its footwork is its own (`super::btrombone::want`), this row only its class
    circle(super::btrombone::NAME, Heavy, 4.0, 2.9),
    // a rework fighter from the start: its footwork is its own (`super::alto_clarinet::want`), this row only its class
    circle(super::alto_clarinet::NAME, Middle, 1.0, 2.3),
    // a rework fighter from the start: it walks in strides of its own (`super::sarrus`), this row only its class
    circle(super::sarrus::NAME, Heavy, 1.0, 1.9),
    // a rework fighter from the start: a hopper, its weapon moves it (`super::glockenspiel`), this row only its class
    circle(super::glockenspiel::NAME, Light, 1.0, 1.9),
    // a rework fighter from the start: it stands and steps on the beat (`super::boboe`), this row only its class
    circle(super::boboe::NAME, Middle, 1.0, 1.75),
    // a rework fighter from the start: its footwork is its own (`super::vibraphone::want`), this row only its class
    circle(super::vibraphone::NAME, Middle, 1.0, 2.6),
    Starter {
        name: "TARGET DUMMY",
        class: Middle,
        plan: Plan::Still,
        every: 4.0,
        lead: 0.0,
        cost: Cost::None,
    },
];

/// The starter of the fighter called `name`. A name with no row (a test's bare fighter) gets a row with an empty
/// name whose plan is [`Plan::Own`]: the engine moves it as it always has, and only the pacing rules touch it.
pub fn row(name: &str) -> Starter {
    ROWS.iter().find(|r| r.name == name).copied().unwrap_or(own("", Middle))
}

/// The newest form of the fighter called `name`: what the Studio writes into a new fight's `forms`, so the fight
/// keeps replaying with the fighter it was made with after a later rework of it ships. 1 is the starter (today's
/// attacks, a starter brain); a fighter's rework raises its number here when it merges.
pub fn latest_form(name: &str) -> i64 {
    match name {
        "TUBA" => super::tuba::FORM,
        "EUPHONIUM" => super::euphonium::FORM,
        "FLUTE" => super::flute::FORM,
        "HORN" => super::horn::FORM,
        "VIOLIN" => super::violin::FORM,
        "TROMBONE" => super::trombone::FORM,
        "PIANO" => super::piano::FORM,
        super::accordion::NAME => super::accordion::FORM,
        "ELECTRIC" => super::electric::FORM,
        super::trumpet::NAME => super::trumpet::FORM,
        "FLUGELHORN" => super::flugel::FORM,
        "PICCOLO" => super::piccolo::FORM,
        "ALTO SAX" => super::alto::FORM,
        "UKULELE" => super::ukulele::FORM,
        "CONTRABASSOON" => super::cfagott::FORM,
        "TENOR SAX" => super::tenor::FORM,
        "CELLO" => super::cello::FORM,
        super::bclar::NAME => super::bclar::FORM,
        super::bdrum::NAME => super::bdrum::FORM,
        super::drumkit::NAME => super::drumkit::FORM,
        "BARITONE HORN" => super::baritone::FORM,
        "TIMPANI" => super::timpani::FORM,
        "HARP" => super::harp::FORM,
        "OPHICLEIDE" => super::ophi::FORM,
        "ACOUSTIC" => super::acoustic::FORM,
        super::cbclar::NAME => super::cbclar::FORM,
        "MARIMBA" => super::marimba::FORM,
        _ => 1,
    }
}

/// The dev fighter the checks aim at.
pub const DUMMY: &str = "TARGET DUMMY";

/// What the TARGET DUMMY does, by its form (`forms` in the fight's rules; 1 when absent): the kinds of movement a
/// new attack is checked against.
pub const DUMMY_BEHAVIOURS: [(&str, Plan); 6] = [
    ("still", Plan::Still),
    ("straight", Plan::Own),
    ("strafing", Plan::Strafe { d: 2.2 }),
    (
        "charging",
        Plan::Charge(Charge {
            every: 4.0,
            wind: 1.0,
            run: 1.1,
            dash: 2.7,
            out: 2.4,
        }),
    ),
    ("keep-away", Plan::Keep { d: 3.0, pace: 1.0 }),
    ("dodging", Plan::Dodge),
];

/// The starter of the fighter called `name` in its form `form`: [`row`], and for the TARGET DUMMY the behaviour of
/// that form (a form past the last is the last).
pub fn row_for(name: &str, form: i64) -> Starter {
    let mut r = row(name);
    if name == DUMMY {
        let at = (form.max(1) as usize - 1).min(DUMMY_BEHAVIOURS.len() - 1);
        r.plan = DUMMY_BEHAVIOURS[at].1;
    }
    r
}

/// `x` modulo `m`, never negative.
fn modulo(x: f64, m: f64) -> f64 {
    let r = x - m * (x / m).floor();
    if r < 0.0 { r + m } else { r }
}

/// What fighter `k`'s starter wants this step: a charge forced by dead air (GP6), else a follow-up (GP4), else
/// closing in for a special that waits (GP7), else its row's plan under the exchange rules (GP1); then its cost
/// (GP9); then a step out of an announced danger (GM8), unless it is winding up or dashing.
pub fn want(f: &mut Fight, k: usize) -> Want {
    let v = View::of(f, k);
    let row = f.brain.minds[k].row;
    if matches!(row.plan, Plan::Still | Plan::Dodge) {
        let w = Want {
            dir: v.u,
            pace: 0.0,
            turn: 0.0,
            accel: 20.0,
            ropes: true,
        };
        return if row.plan == Plan::Dodge {
            blocks::dodge(f, k, &v, w)
        } else {
            w
        };
    }
    if let Plan::Strafe { d } = row.plan {
        // a new burst at odd moments: either hand, a crawl or a sprint
        if f.t >= f.brain.minds[k].jink.0 {
            let (len, hand, pace) = (f.rng.uniform(0.25, 0.9), f.rng.random(), f.rng.uniform(0.3, 1.7));
            let mind = &mut f.brain.minds[k];
            mind.jink = (f.t + len, pace);
            if hand < 0.5 {
                mind.side = -mind.side;
            }
        }
        let v = View::of(f, k);
        return blocks::circle(&v, d, f.brain.minds[k].jink.1);
    }
    if let Some(w) = super::acoustic::sneaks(f, k, &v) {
        return w;
    }
    if let Some(w) = super::electric::runs(f, k, &v) {
        return w;
    }
    if let Some(w) = super::tuba::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::euphonium::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::recorder::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::btrumpet::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::cimbasso::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::btrombone::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::alto_clarinet::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::soprillo::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::bflute::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::flute::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::subsax::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::horn::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::violin::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::piccolo::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::alto::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::acoustic::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::tenor::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::contralto::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::cello::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::bclar::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::bdrum::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::drumkit::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::vibraphone::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::ukulele::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::baritone::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::trombone::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::accordion::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::electric::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::trumpet::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::flugel::want(f, k, &v) {
        return w;
    }
    if let Some(w) = super::marimba::want(f, k, &v) {
        return w;
    }
    if pacing::dead_air(f) {
        let t = f.t;
        for mind in &mut f.brain.minds {
            if mind.forced.is_none() && mind.mode == 0 {
                mind.forced = Some(t);
            }
        }
    }
    let forced = f.brain.minds[k].forced;
    let mut w = if let Some(t0) = forced {
        blocks::charge(f, k, &v, &DEAD_AIR_CHARGE, Some(t0))
    } else if pacing::may_follow(f, k) && f.brain.minds[k].mode == 0 {
        blocks::follow_up(&v, FOLLOW_PACE)
    } else if f.brain.pacing.setup[k].is_some() && f.brain.minds[k].mode == 0 {
        blocks::approach(&v, pacing::SETUP_REACH * 0.8, 1.5)
    } else {
        let engage = pacing::may_engage(f, k);
        match row.plan {
            Plan::Own | Plan::Still | Plan::Dodge | Plan::Strafe { .. } => {
                unreachable!("a plan that does not steer, or one handled above")
            }
            Plan::Hunt(p) => {
                let mut closing = f.brain.minds[k].closing;
                let w = blocks::hunt(&v, &p, engage, &mut closing);
                f.brain.minds[k].closing = closing;
                w
            }
            Plan::Keep { d, pace } => blocks::keep(&v, d, pace),
            Plan::Circle { d, pace } => blocks::circle(&v, if engage { d } else { d + 1.0 }, pace),
            Plan::CutOff { reach, pace, out } => {
                if engage {
                    blocks::cut_off(&v, reach, pace)
                } else {
                    blocks::back_off(&v, out)
                }
            }
            Plan::Herd { stand, burst, out } => {
                if engage {
                    blocks::herd(&v, stand, burst)
                } else {
                    blocks::back_off(&v, out)
                }
            }
            Plan::Charge(p) => blocks::charge(f, k, &v, &p, None),
        }
    };
    if f.brain.minds[k].mode != 0 {
        return w;
    }
    let ph = modulo(v.cyc - row.lead, row.every);
    match row.cost {
        Cost::None => {}
        Cost::FireSlow(slow) => {
            if ph < 0.25 || ph > row.every - 0.25 {
                w.pace *= slow;
            }
        }
        Cost::Recover(beats) => {
            if ph >= 0.5 && ph < 0.5 + beats && w.pace > 0.5 {
                w.pace = 0.5;
            }
        }
    }
    // committed to its own attack (the half beat before it lands): it does not flinch
    if ph > row.every - COMMIT_BEATS || ph < 0.15 || !f.brain.minds[k].dodges {
        return w;
    }
    blocks::dodge(f, k, &v, w)
}
