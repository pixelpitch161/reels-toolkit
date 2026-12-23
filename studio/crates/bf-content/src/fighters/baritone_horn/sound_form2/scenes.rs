//! The three specials in the ear.
//!
//! POINT TAKEN: the refrain runs into a fence, and the note it owes comes out as wood. His hammer taps the bar again, the
//! propeller has the next one, and the enemy pays both at once: BONK. LOVE AT FIRST SIGHT: the Habanera, with a rose in the
//! bell for a mute, down by half steps for as long as somebody is adored, and sat on where it should end. THE ROSE: a music box,
//! all alone and always major, runs down before the last note; two beats of nothing whatever; and everybody plays it.

use bf_core::event::Event;
use bf_sound::voice::engine2::play::{Mute, Play, Technique, Vibrato};

use super::tune::{BOX, HABANERA, into};
use super::{ALONE, By, FOE, HORN, Plan, THIRD, TRUMPET, TUBA, Who};
use super::{crowd, foley, marked, num, plain, seed_at, short, slide, swell, whole};

/// Which one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fence,
    Bull,
    Rose,
}

/// One of them, by its events.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Scene {
    kind: Kind,
    pub(super) t0: f64,
    /// What happened, and its number if it has one.
    did: Vec<(String, f64, i64)>,
    /// The fight broke it off.
    off: Option<f64>,
}

impl Scene {
    /// When `what` happened, if it did.
    fn at(&self, what: &str) -> Option<f64> {
        self.did.iter().find(|d| d.0 == what).map(|d| d.1)
    }

    /// Every time `what` happened, with its number.
    fn every<'a>(&'a self, what: &'a str) -> impl Iterator<Item = (f64, i64)> + 'a {
        self.did.iter().filter(move |d| d.0 == what).map(|d| (d.1, d.2))
    }
}

/// The specials he played, in order.
pub(super) fn read(mine: &[&Event]) -> Vec<Scene> {
    let mut all: Vec<Scene> = Vec::new();
    for e in mine {
        let (kind, what) = match e.kind.split_once('_') {
            Some(("bhp", what)) => (Kind::Fence, what),
            Some(("bhl", what)) => (Kind::Bull, what),
            Some(("bhr", what)) => (Kind::Rose, what),
            _ => continue,
        };
        if what == "start" {
            all.push(Scene {
                kind,
                t0: num(e, 3),
                did: Vec::new(),
                off: None,
            });
        } else if let Some(s) = all.last_mut().filter(|s| s.kind == kind) {
            match what {
                "off" => s.off = s.off.or(Some(e.t)),
                "pose" => {}
                _ => s.did.push((what.to_string(), e.t, whole(e, 3))),
            }
        }
    }
    all
}

pub(super) fn play(p: &mut Plan, s: &Scene) {
    p.stop = s.off.unwrap_or(f64::INFINITY);
    match s.kind {
        Kind::Fence => fence(p, s),
        Kind::Bull => bull(p, s),
        Kind::Rose => rose(p, s),
    }
    p.stop = f64::INFINITY;
}

/// POINT TAKEN, seven beats.
fn fence(p: &mut Plan, s: &Scene) {
    let (q, key) = (p.f.q, p.f.key);
    let at = |b: f64| s.t0 + b * q;
    let thunk = s.at("thunk").unwrap_or(at(2.0));
    let snap = s.at("snap").unwrap_or(at(5.5));
    let bonk = s.at("bonk").unwrap_or(at(6.0));
    let back = bonk + ALONE * q;
    // the theme: a third under the run; next to nothing from the THUNK on; and nothing at all while it hangs there
    p.dip(Who::Band, (at(0.0) - 0.02, thunk), THIRD, (0.10, 0.10));
    p.dip(Who::Band, (thunk - 0.012, back), 0.05, (0.012, 0.16));
    p.dip(Who::Foe, (at(0.0) - 0.05, thunk), FOE, (0.08, 0.08));
    p.dip(Who::Foe, (thunk - 0.012, back), 0.0, (0.012, 0.12));
    p.dip(Who::Own, (at(0.0) - 0.05, at(7.0)), 0.0, (0.05, 0.15));
    p.dip(Who::Fx, (thunk - 0.012, snap), 0.25, (0.012, 0.1));
    p.hush((snap - 0.012, back), 0.0, (0.02, 0.12));

    // the 5 the bar begins with, and how
    let rude = Play {
        technique: Technique::Flutter,
        bend: slide(-150.0, 0.22 * q, 0.25 * q),
        ..plain(key.at(-2), 0.5 * q, 0.85)
    };
    p.horn("raspberry", at(0.0), rude, 0.9);
    p.thing("raspberry", at(0.0), foley::raspberry(0.5 * q, seed_at(s.t0)), 0.36);
    p.its("scrape", at(0.42), foley::scrape(0.24 * q, 31), 0.22);
    p.its("scrape", at(0.78), foley::scrape(0.14 * q, 32), 0.20);
    for (b, high) in [
        (0.0, false),
        (0.5, true),
        (0.75, true),
        (1.0, false),
        (1.5, true),
        (1.75, true),
    ] {
        p.thing("castanet", at(b), foley::castanet(high, seed_at(at(b))), 0.16);
    }
    for (step, g) in [(-6, 0.45), (-2, 0.35)] {
        let hum = Play {
            technique: Technique::SoftTongue,
            swell: swell(0.5, 0.9, 1.9 * q),
            ..plain(key.at(step), 1.94 * q, 0.5)
        };
        p.band("drone", at(0.0), &TUBA, hum, g, 0.0);
    }
    p.horn("tune", at(1.0), marked(key.at(6), 0.69 * q, 0.9), 1.35);
    p.horn("tune", at(1.75), short(key.at(5), 0.2 * q, 0.95), 1.35);
    let go = s.at("go").unwrap_or(at(1.0));
    for j in 0..8 {
        let u = f64::from(j) / 8.0;
        let t = go + (thunk - go) * (1.0 - (1.0 - u) * (1.0 - u));
        p.its("hoof", t, foley::hoof(j % 2 == 1, seed_at(t)), 0.14 + 0.14 * u);
    }
    if let Some(t) = s.at("whisk") {
        p.thing("whisk", t, foley::flap(seed_at(t)), 0.24);
    }
    if s.at("thunk").is_some() {
        p.its("thunk", thunk, foley::thunk(seed_at(thunk)), 0.85);
        p.rings();
    }
    for (t, i) in s.every("tap") {
        let step = [5, 6, 5][(i.clamp(0, 2)) as usize];
        p.its(
            "tap",
            t,
            foley::tink(f64::from(into(key.at(step) + 24, (76, 90))), seed_at(t)),
            0.50,
        );
    }
    if let Some(t) = s.at("crack") {
        let tug = 0.42 * q;
        p.its("tug", t - tug, foley::creak(0.95 * tug, 26.0, 95.0, 260.0, 83), 0.30);
        p.its("crack", t, foley::snap(1.0, seed_at(t)), 0.62);
        p.rings();
    }
    if let Some(t) = s.at("rotor") {
        let secs = (snap - t).max(0.1);
        p.its("rotor", t, foley::rotor(secs, 7.0, 23.0, 89), 0.34);
        // the next bar, twice as fast, and it stops on the note before
        for (b, step, long) in [(0.0, 3, 0.2), (0.25, 2, 0.2), (0.5, 3, 0.2), (0.75, 4, 0.25)] {
            let play = Play {
                swell: swell(0.8, 1.0, 0.2 * q),
                ..marked(key.at(step), long * q, 0.7 + 0.2 * b)
            };
            p.horn("tune", t + b * q, play, 1.15);
        }
    }
    if let Some(t) = s.at("snap") {
        p.its("snap", t, foley::snap(0.7, seed_at(t)), 0.48);
        p.rings();
        if s.at("bonk").is_some() {
            p.its("falls", bonk - 0.2 * q, foley::fly(0.19 * q, 1500.0, 380.0, 91), 0.2);
        }
    }
    if s.at("bonk").is_some() {
        p.owed(bonk, key, 3, 1.1 * q, 1.0);
        let m = into(key.at(3), (57, 69));
        p.its("bonk", bonk, foley::bonk(f64::from(m), seed_at(bonk)), 0.6);
        p.rings();
        p.bar = 2;
    }
    if let Some(t) = s.at("half") {
        p.its("half", t, foley::clatter(3, 0.2, 330.0, false, 97), 0.34);
        p.rings();
        p.stands("laugh", t + 0.12 * q, crowd::laugh(22, 0.16, 99), 0.2);
        p.rings();
    }
}

/// LOVE AT FIRST SIGHT, nine beats.
fn bull(p: &mut Plan, s: &Scene) {
    let (q, key) = (p.f.q, p.f.key);
    let at = |b: f64| s.t0 + b * q;
    let look = s.at("look").unwrap_or(at(1.0));
    let sit = s.at("sit").unwrap_or(at(7.0));
    let hearts = s.every("heart").next().map_or(at(2.0), |h| h.0);
    let back = sit + ALONE * q;
    p.dip(Who::Band, (at(0.0) - 0.02, look), THIRD, (0.08, 0.08));
    // nose to nose: nothing; then the theme is somewhere far off for as long as it lasts
    p.hush((look - 0.03, hearts - 0.1 * q), 0.0, (0.06, 0.2));
    p.dip(Who::Band, (look, back), 0.06, (0.05, 0.3));
    p.dip(Who::Foe, (at(0.0) - 0.05, back), 0.0, (0.08, 0.2));
    p.dip(Who::Own, (at(0.0) - 0.05, at(9.0)), 0.0, (0.05, 0.2));
    p.hush((sit - 0.24 * q, back), 0.0, (0.05, 0.3));

    for (t, i) in s.every("thump") {
        let big = i >= 2;
        p.thing("thump", t, foley::landing(big, seed_at(t)), if big { 0.8 } else { 0.5 });
        if big {
            let secs = (look - t - 0.05).clamp(0.08, 0.5);
            p.thing("skid", t + 0.05, foley::scrape(secs, 103), 0.32);
            p.thing("skid", t + 0.05, foley::creak(secs, 130.0, 60.0, 520.0, 104), 0.12);
        }
    }
    if let Some(t) = s.at("clonk") {
        clonk(p, t, key.at(5), 0.30);
    }
    if let Some(t) = s.at("wreath") {
        p.its("wreath", t, foley::rustle(0.34, 107), 0.2);
    }
    for (t, i) in s.every("heart") {
        let big = i >= 1;
        p.thing("heart", t, foley::heart(big), if big { 0.17 } else { 0.12 });
    }

    // the Habanera, from the first heart on, an octave where the horn is sweet
    let h = if key.home + 12 > 69 { key.home - 12 } else { key.home };
    let bolt = s.at("bolt");
    for &(b, m, long) in &HABANERA {
        let t = hearts + b * q;
        if (0.9..1.9).contains(&b) {
            // (its own bell has these three, on the run)
            if bolt.is_some() {
                clonk(p, t, h + m, 0.32);
            }
            continue;
        }
        let lick = (2.9..3.9).contains(&b);
        let sweet = Play {
            mute: Mute::Cup,
            technique: Technique::SoftTongue,
            vibrato: Some(Vibrato {
                cents: 20.0,
                hz: 5.4,
                wait: 0.07,
            }),
            // (the three under the tongue slide up into place)
            scoop: if lick { slide(-280.0, 0.0, 0.7 * long * q) } else { None },
            ..plain(h + m, 0.94 * long * q, 0.72)
        };
        p.horn("habanera", t, sweet, 1.3);
    }
    // and the bass everybody knows, until the tongue comes out
    let low = key.home_from(36) - key.home;
    for bar in 0..2 {
        for (b, step, long) in [(0.0, 1, 0.6), (0.75, 5, 0.2), (1.0, 3, 0.4), (1.5, 5, 0.4)] {
            let b = 2.0 * f64::from(bar) + b;
            if b < 2.9 {
                let play = Play {
                    technique: Technique::SoftTongue,
                    ..plain(key.at(step) + low, long * q, 0.7)
                };
                p.band("bass", hearts + b * q, &TUBA, play, 0.8, 0.0);
            }
        }
    }
    if let Some(t) = bolt {
        let end = s.at("slurp").unwrap_or(t + 2.0 * q);
        let n = 11;
        for j in 0..n {
            let t = t + (end - t) * f64::from(j) / f64::from(n);
            p.its("hoof", t, foley::hoof(j % 2 == 1, seed_at(t)), 0.15);
        }
    }
    for (t, _) in s.every("hoof") {
        p.thing("bull's hoof", t, foley::bull_hoof(seed_at(t)), 0.36);
    }
    if let Some(t) = s.at("slurp") {
        p.its("slurp", t, foley::slurp(0.92 * q, 109), 0.46);
        p.its("slurp", t, foley::blow(0.1, 110), 0.2);
        p.stands("aww", t + 0.35 * q, crowd::aww(20, 1.0, 111), 0.13);
    }
    for (t, i) in s.every("wiggle") {
        p.thing("wiggle", t, foley::castanet(i % 2 == 1, seed_at(t)), 0.13);
    }
    if s.at("sit").is_some() {
        // the note it owes, from under half a ton
        let last = p.last_blow(sit);
        if !last {
            let play = Play {
                accent: 0.7,
                bend: slide(-60.0, 0.5 * q, 0.5 * q),
                ..plain(p.for_foe(key.at(3)), 1.05 * q, 0.95)
            };
            p.cue("owed", sit, By::Foe(play, 1100.0), 2.4 * p.f.foe_gain(), -p.f.pan);
            p.rings();
            p.dip(Who::Foe, (sit, sit + 0.75 * q), 0.0, (0.012, 0.1));
        }
        p.its("whump", sit, foley::whump(113), 0.95);
        p.rings();
    }
    if let Some(t) = s.at("up") {
        p.its("up", t, foley::heart(true), 0.3);
        p.its("up", t + 0.04, foley::rustle(0.2, 115), 0.14);
        clonk(p, t + 0.12, key.at(5), 0.14);
    }
    if let Some(t) = s.at("moo") {
        let m = into(key.at(5), (41, 52));
        p.thing("moo", t, foley::moo(f64::from(m), 1.05, 117), 0.46);
    }
}

/// The cow's bell at the note `m`, an octave where a bell is a bell.
fn clonk(p: &mut Plan, t: f64, m: i32, g: f64) {
    let m = f64::from(into(m + 12, (64, 80)));
    p.its("bell", t, foley::cowbell(m, 0.9, seed_at(t)), g);
}

/// THE ROSE, ten beats and a half.
fn rose(p: &mut Plan, s: &Scene) {
    let q = p.f.q;
    let key = p.f.key.major();
    let at = |b: f64| s.t0 + b * q;
    let bud = s.at("bud").unwrap_or(at(6.0));
    let bloom = s.at("bloom").unwrap_or(at(8.0));
    let shut = s.at("shut").unwrap_or(at(9.0));
    let post = s.at("post").unwrap_or(at(9.5));
    // everything is out: the band, the tunes, the stands
    p.hush((at(0.0) - 0.05, post + ALONE * q), 0.0, (0.10, 0.35));

    p.thing("winding", at(0.0) - 0.36 * q, foley::winding(4, 0.3 * q, 121), 0.10);
    for &(b, step, _) in &BOX {
        // (a damper on every tine before the nothing: it has to be nothing)
        let t = at(b);
        let m = f64::from(key.at(step) + 24);
        let ring = (bud - 0.06 - t).max(0.05);
        p.thing("music box", t, foley::tine(m, ring), 0.52);
    }
    if let Some(t) = s.at("rag") {
        p.thing("rag", t, foley::into_cloth(123), 0.10);
    }
    if let Some(t) = s.at("yank") {
        p.its("yank", t, foley::pins(0.55 * q, 125), 0.40);
        p.its("yank", t, foley::blow(0.3, 126), 0.20);
    }
    if let Some(t) = s.at("over") {
        let secs = (s.at("down").unwrap_or(t + q) - t).max(0.2);
        p.thing("sail", t, foley::sail(secs, 127), 0.24);
    }
    if let Some(t) = s.at("down") {
        p.its("down", t, foley::flump(129), 0.32);
        let run = (s.at("ram").unwrap_or(t + q) - t - 0.14).max(0.1);
        p.its("under", t + 0.12, foley::under(run, 131), 0.18);
    }
    if let Some(t) = s.at("ram") {
        p.its("ram", t, foley::blow(0.6, 133), 0.34);
        // (the rope has the box's own note)
        p.its("ram", t, foley::rope(f64::from(into(key.at(3), (41, 53))), 0.8), 0.16);
    }
    if let Some(t) = s.at("spin") {
        let secs = (bud - 0.05 - t).max(0.1);
        p.its("spin", t, foley::whirl(secs, (4.0, 15.0), (240.0, 1500.0), 135), 0.27);
        p.its("spin", t, foley::blow(0.3, 136), 0.18);
    }
    if s.at("bloom").is_some() {
        everybody(p, key, bloom, shut);
    }
    if let Some(t) = s.at("shut") {
        p.its("shut", t, foley::fist(137), 0.62);
        // the end of the phrase, quickly, before it spits
        for (b, step) in [(0.0, -1), (0.25, 2)] {
            p.horn("tune", t + b * q, short(key.at(step), 0.2 * q, 1.0), 1.5);
            p.band(
                "second",
                t + b * q,
                &HORN,
                short(key.at(step - 2), 0.2 * q, 0.9),
                0.9,
                0.0,
            );
        }
    }
    if let Some(t) = s.at("spit") {
        p.its("spit", t, foley::spit(139), 0.42);
        p.its("spit", t, foley::fly((post - t).max(0.08), 420.0, 2100.0, 140), 0.22);
    }
    if s.at("post").is_some() {
        p.owed(post, key, -2, 1.1 * q, 1.0);
        let m = into(key.at(5), (57, 68));
        p.its("dong", post, foley::post(f64::from(m), 2.4), 0.5);
        p.rings();
        p.its("twang", post + 0.14 * q, foley::twang(f64::from(m - 12), 1.8 * q), 0.22);
        p.bar = 0;
    }
    if let Some(t) = s.at("ole") {
        // (not over the DONG)
        let (o, t) = ((0.36 * q).min(0.17), t.max(post + 0.75 * q));
        p.stands("ole", t - o, crowd::ole(36, o, 0.85, 141), 0.36);
    }
}

/// The missing note, by everybody: the whole band, the stands, and on top of it the enemy, from `t` until the petals shut.
fn everybody(p: &mut Plan, key: super::tune::Key, t: f64, shut: f64) {
    let long = (shut - t - 0.03).max(0.15);
    let low = key.home_from(36) - key.home;
    let big = |m: i32, vel: f64| Play {
        accent: 0.7,
        swell: swell(0.75, 1.0, 0.8 * long),
        ..plain(m, long, vel)
    };
    p.foe("owed", t, big(p.for_foe(key.at(3)), 0.95), 2.0 * p.f.foe_gain());
    p.band("bloom", t, &TUBA, big(key.at(1) + low, 0.95), 1.4, 0.0);
    p.band("bloom", t, &TUBA, big(key.at(5) + low, 0.9), 0.9, 0.0);
    p.horn("bloom", t, big(key.at(3), 1.0), 1.7);
    p.band("bloom", t, &HORN, big(key.at(5), 0.95), 1.2, -p.f.pan);
    p.band("bloom", t, &HORN, big(key.at(-2), 0.9), 0.9, p.f.pan);
    for (m, g, pan) in [(key.at(10), 1.2, 0.25), (key.at(8), 0.7, -0.25), (key.at(5), 0.6, 0.1)] {
        p.band("bloom", t, &TRUMPET, big(m, 0.95), g, pan);
    }
    p.thing("bloom", t, bf_sound::synth::crash(1.4), 0.10);
    p.thing("bloom", t, foley::blow(1.0, 143), 0.4);
    p.stands("aah", t + 0.05, crowd::aww(28, 1.1, 145), 0.2);
    for (j, step) in [10, 12, 15, 17].into_iter().enumerate() {
        let m = f64::from(key.at(step) + 12);
        p.thing("sparkle", t + 0.03 + 0.045 * j as f64, foley::tine(m, long - 0.2), 0.12);
    }
}
