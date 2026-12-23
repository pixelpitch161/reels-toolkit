//! OLÉ! in the ear. One pass is one bar: the horn from LOCK to the crash, the enemy on the crash. What the ladder adds to the
//! picture it adds here too: a cow's bell from the third pass on, tubas and a second horn from the seventh, a whole band from
//! the tenth; a held note that leans with the curve, three notes crammed into one beat when nobody was called, a yawn; and when
//! the cape hangs on the rope he does not play at all, and the cow's bell has the tune.
//!
//! The castanets are strict from the call on, and everything the enemy does before LOCK is beside the beat: two wills.

use bf_core::event::Event;
use bf_sound::voice::engine2::play::{Mute, Play, Technique, Vibrato};

use super::tune::{Note, REFRAIN, into};
use super::{ALONE, FOE, HORN, Plan, THIRD, TRUMPET, TUBA, Who};
use super::{crowd, foley, marked, num, plain, seed_at, short, slide, swell, whole};

/// When his puff leaves him after a long call begins, and the enemy's two scrapes before LOCK, long call or short (beats): where
/// the picture has them (`form2/temper.rs`).
const PUFF: f64 = 0.9;
const SCRAPES: [[f64; 2]; 2] = [[0.42, 0.10], [0.62, 0.20]];
/// Two passes closer than this (beats from FREE to the next call) are one phrase: his written line does not come in between.
const PHRASE: f64 = 2.3;

/// One pass, by its events.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Pass {
    /// When it was called, and for how many beats.
    call: Option<(f64, i64)>,
    /// When its LOCK is or would have been.
    lock: f64,
    locked: bool,
    rung: i64,
    /// 0 called, 1 a link, 2 nobody called; and 0 it lands, 1 it runs past, 2 at HIM.
    kind: i64,
    how: i64,
    go: f64,
    cloth: f64,
    yank: Option<f64>,
    /// The crash, and whether it was the corner's post.
    crash: Option<(f64, bool)>,
    ole: Option<f64>,
    /// He is tossed, and lands.
    toss: Option<(f64, f64)>,
    /// The fight broke it off: before LOCK, after it.
    off: Option<f64>,
}

impl Pass {
    pub(super) fn from(&self) -> f64 {
        self.call.map_or(self.lock, |c| c.0)
    }

    /// Straight off the rope again: the enemy's note is still ringing where the horn's first one would be.
    fn linked(&self) -> bool {
        self.kind == 1
    }

    /// He did not see it coming.
    fn startled(&self) -> bool {
        self.rung == 9 && self.kind == 2
    }
}

/// His passes, in order.
pub(super) fn read(mine: &[&Event]) -> Vec<Pass> {
    let mut all: Vec<Pass> = Vec::new();
    for e in mine {
        let t = e.t;
        match e.kind.as_str() {
            "bh_call" => all.push(Pass {
                call: Some((t, whole(e, 4))),
                lock: num(e, 3),
                rung: whole(e, 5),
                ..Pass::default()
            }),
            "bh_lock" => {
                let called = all
                    .last()
                    .is_some_and(|p| !p.locked && p.off.is_none() && t - p.lock < 0.5);
                if !called {
                    all.push(Pass::default());
                }
                if let Some(p) = all.last_mut() {
                    p.lock = t;
                    p.locked = true;
                    p.rung = whole(e, 3);
                    p.kind = whole(e, 4);
                    p.go = num(e, 19);
                    p.cloth = num(e, 20);
                    p.how = whole(e, 23);
                }
            }
            kind => {
                let Some(p) = all.last_mut() else {
                    continue;
                };
                match kind {
                    "bh_yank" => p.yank = Some(t),
                    "bh_crash" => p.crash = Some((t, whole(e, 7) == 1)),
                    "bh_ole" => p.ole = Some(t),
                    "bh_toss" => p.toss = Some((t, num(e, 7))),
                    "bh_drop" | "bh_off" if p.crash.is_none() && p.toss.is_none() => p.off = p.off.or(Some(t)),
                    _ => {}
                }
            }
        }
    }
    all
}

/// Writes `s` down; the next pass begins at `next`.
pub(super) fn play(p: &mut Plan, s: &mut Pass, next: f64) {
    let q = p.f.q;
    p.stop = s.off.unwrap_or(f64::INFINITY);
    // from where his own line is silent, and until when
    let from = s
        .call
        .map_or(s.lock - 0.05, |(t, c)| t + if c >= 2 { 0.5 * q } else { 0.0 });
    call(p, s);
    if s.locked {
        // the bar the refrain is at. (Twice on the last rung it is the end of the phrase: that is the one that gets him.)
        let bar = match (s.rung, s.linked(), s.how) {
            (_, _, 2) => 3,
            (12, true, _) => 2,
            _ => p.bar,
        };
        // the crash, or where it would be
        let end = s.crash.map_or(s.lock + 2.0 * q, |c| c.0);
        let end = s.toss.map_or(end, |t| t.0);
        let free = end + ALONE * q;
        p.dip(Who::Band, (s.lock - 0.02, free), THIRD, (0.10, 0.16));
        p.dip(Who::Foe, (s.lock - 0.05, free), FOE, (0.08, 0.10));
        p.dip(
            Who::Own,
            (from, if next - free < PHRASE * q { next + 0.1 } else { free }),
            0.0,
            (0.05, 0.15),
        );
        run(p, s, bar);
        // (whoever plays under the enemy's way is silent when it gets there)
        let off = p.stop;
        p.stop = off.min(end);
        tune(p, s, bar, end);
        backing(p, s, bar, end);
        p.stop = off;
        if let Some((t, post)) = s.crash {
            crash(p, s, bar, t, post);
            p.bar = (bar + 1) % 4;
        }
        if let Some((t, land)) = s.toss {
            tossed(p, bar, t, land);
            p.bar = 0;
        }
    }
    if let Some(t) = s.off {
        if !s.locked {
            p.dip(Who::Own, (from, t), 0.0, (0.05, 0.05));
        }
        p.stop = f64::INFINITY;
        cough(p, t, s.locked);
    }
    p.stop = f64::INFINITY;
}

/// The strict one: a beat of castanets (an eighth and two sixteenths), the low valve and the high ones.
fn castanets(p: &mut Plan, t: f64, g: f64) {
    for (b, high, k) in [(0.0, false, 1.0), (0.5, true, 0.7), (0.75, true, 0.8)] {
        let at = t + b * p.f.q;
        p.thing("castanet", at, foley::castanet(high, seed_at(at)), g * k);
    }
}

/// The call: castanets, the cape on the eighths, his puff (four times on the ladder it is a raspberry); and beside the beat a
/// snort and two scrapes.
fn call(p: &mut Plan, s: &Pass) {
    let Some((t, c)) = s.call else {
        return;
    };
    let q = p.f.q;
    let long = c >= 2;
    let blow = t + if long { PUFF * q } else { 0.0 };
    for b in 1..=c.clamp(0, 8) {
        let at = s.lock - b as f64 * q;
        castanets(p, at, 0.07 + 0.05 / b as f64);
        p.thing("cape", at + 0.5 * q, foley::flap(seed_at(at)), 0.09);
    }
    if long && s.rung % 3 == 1 {
        let secs = 0.5 * q;
        let m = p.f.key.at(-2);
        let rude = Play {
            technique: Technique::Flutter,
            bend: slide(-170.0, 0.45 * secs, 0.5 * secs),
            ..plain(m, secs, 0.8)
        };
        p.horn("raspberry", blow, rude, 0.8);
        p.thing("raspberry", blow, foley::raspberry(secs, seed_at(blow)), 0.34);
    } else {
        p.thing("puff", blow, foley::puff(seed_at(blow)), 0.12);
    }
    if s.rung == 10 && c >= 3 {
        // (he is bored)
        let secs = 1.15 * q;
        let yawn = Play {
            technique: Technique::HalfValve,
            scoop: slide(-650.0, 0.02, 0.45 * secs),
            bend: slide(-900.0, 0.6 * secs, 0.4 * secs),
            swell: swell(0.35, 1.0, 0.5 * secs),
            ..plain(p.f.key.at(3), secs, 0.6)
        };
        p.horn("yawn", s.lock - 2.0 * q, yawn, 0.7);
    }
    if s.rung == 11 {
        for (b, g) in [(0.80, 0.10), (0.56, 0.13)] {
            let x = foley::fly(0.13, 700.0, 1900.0, seed_at(s.lock - b));
            p.its("sniff", s.lock - b * q, x, g);
        }
    }
    let [one, two] = SCRAPES[usize::from(long)];
    let snort = s.lock - 0.5 * (one + two) * q;
    p.its("snort", snort, foley::snort(seed_at(snort)), 0.16);
    let low = p.f.foe.0 + 2;
    p.foe("snort", snort, short(low, 0.13, 0.7), 0.45);
    p.its(
        "scrape",
        s.lock - one * q,
        foley::scrape(0.7 * (one - two) * q, 31),
        0.22,
    );
    p.its("scrape", s.lock - two * q, foley::scrape(0.8 * two * q, 32), 0.20);
}

/// The enemy's way: hooves that quicken, the cloth, the hem, the air.
fn run(p: &mut Plan, s: &Pass, bar: usize) {
    let q = p.f.q;
    let (go, cloth) = (s.go.max(s.lock), s.cloth.max(s.lock + 0.1));
    if s.how != 2 {
        castanets(p, s.lock, 0.17);
    }
    let bell = s.rung >= 4;
    let hops = 7;
    for j in 0..hops {
        let u = f64::from(j) / f64::from(hops);
        let at = go + (cloth - go) * (1.0 - (1.0 - u) * (1.0 - u));
        p.its("hoof", at, foley::hoof(j % 2 == 1, seed_at(at)), 0.12 + 0.12 * u);
        if bell && s.rung != 11 && j % 3 == 1 {
            clonk(p, at + 0.02, 5, 0.09);
        }
    }
    if s.rung == 11 {
        // the tune is the bell's
        for &(b, step, _) in REFRAIN[bar].notes {
            clonk(p, s.lock + b * q, step, 0.60);
        }
    }
    if s.how == 2 {
        return;
    }
    if let Some(t) = s.yank {
        p.its("cloth", cloth, foley::into_cloth(seed_at(cloth)), 0.30);
        p.its(
            "under",
            cloth + 0.06,
            foley::under((t - cloth - 0.08).max(0.05), 53),
            0.12,
        );
        p.its("crack", t, foley::crack(seed_at(t)), 0.46);
        p.rings();
        p.its("yank", t, foley::blow(0.3, seed_at(t) + 1), 0.24);
        p.rings();
        if s.rung == 3 {
            // (so that is where it was)
            clonk(p, t + 0.05, 5, 0.30);
        }
    }
    let up = s.yank.unwrap_or(cloth);
    let end = s.crash.map_or(s.lock + 2.0 * q, |c| c.0);
    if end - up > 0.08 {
        p.its(
            "flies",
            up + 0.03,
            foley::fly(end - up - 0.03, 260.0, 1500.0, seed_at(up)),
            0.16,
        );
    }
}

/// The cow's bell, with step `step` of the tune (between crashes it knows only the 5).
fn clonk(p: &mut Plan, t: f64, step: i32, g: f64) {
    let m = into(p.f.key.at(step) + 12, (64, 80));
    p.its(
        "bell",
        t,
        foley::cowbell(f64::from(m), (2.5 * g).clamp(0.35, 1.0), seed_at(t)),
        g,
    );
}

/// Where the bar begins: on LOCK, or, when the enemy is at HIM sooner than a pass takes, as much before the end as a bar is long.
fn zero(p: &Plan, s: &Pass, end: f64) -> f64 {
    if s.how == 2 { end - 2.0 * p.f.q } else { s.lock }
}

/// The horn's bar, up to `end`.
fn tune(p: &mut Plan, s: &Pass, bar: usize, end: f64) {
    let (q, key) = (p.f.q, p.f.key);
    let t0 = zero(p, s, end);
    if s.rung == 11 {
        return;
    }
    let notes = REFRAIN[bar].notes;
    if s.startled() {
        // a squeak; and then the bar all in one beat
        let what = Play {
            technique: Technique::HalfValve,
            scoop: slide(-700.0, 0.0, 0.16),
            ..short(key.at(5), 0.2, 0.9)
        };
        p.horn("squeak", s.lock + 0.04, what, 0.9);
        let gone = notes.len() - 3;
        for (n, (b, long)) in notes[gone..].iter().zip([(1.0, 0.4), (1.5, 0.22), (1.75, 0.2)]) {
            p.horn("tune", t0 + b * q, short(key.at(n.1), long * q, 1.0), 1.35);
        }
        return;
    }
    let first = if s.linked() || s.how == 2 { 1.0 } else { 0.0 };
    let mut was: Option<i32> = None;
    for (j, &(b, step, long)) in notes.iter().enumerate().filter(|(_, n)| n.0 >= first) {
        let m = key.at(step);
        let last = j + 1 == notes.len();
        let mut play = if long < 0.5 {
            short(m, 0.8 * long * q, 0.95)
        } else {
            marked(m, 0.92 * long * q, 0.9)
        };
        if j == 0 && bar == 1 && s.rung != 10 {
            // (its little note from above, before the beat)
            p.horn("grace", t0 - 0.075, short(key.at(4), 0.06, 0.85), 1.0);
        }
        match s.rung {
            // it runs a curve, and the held note leans with it
            6 if b >= 1.0 && !last => {
                play.vibrato = Some(Vibrato {
                    cents: 55.0,
                    hz: 4.6,
                    wait: 0.0,
                });
            }
            // he yawns it: one note slides into the next
            10 => {
                play = Play {
                    technique: Technique::SoftTongue,
                    slur_from: was.map(f64::from),
                    bend: was.map(|_| slide(0.0, 0.0, 0.13)).unwrap_or_default(),
                    scoop: if was.is_none() { slide(-350.0, 0.03, 0.2) } else { None },
                    tie: !last,
                    ..plain(m, (if last { 0.8 } else { 1.0 }) * long * q, 0.75)
                };
            }
            _ => {}
        }
        was = Some(m);
        p.horn("tune", t0 + b * q, play, 1.35);
    }
}

/// What is under the horn up to `end`: a drone on 1 and 5, later the bass and a second horn a third below, later a band.
fn backing(p: &mut Plan, s: &Pass, bar: usize, end: f64) {
    let (q, key) = (p.f.q, p.f.key);
    let t0 = zero(p, s, end);
    let first = if s.linked() || s.startled() || s.how == 2 {
        1.0
    } else {
        0.0
    };
    let low = key.home_from(36) - key.home;
    let notes = || REFRAIN[bar].notes.iter().filter(move |n: &&Note| n.0 >= first);
    if s.rung < 7 {
        // 1 and 5, and nothing that could be a chord
        let long = (1.94 - first) * q;
        for (m, g) in [(key.at(1) + low, 0.45), (key.at(5) + low, 0.35)] {
            let hum = Play {
                technique: Technique::SoftTongue,
                swell: swell(0.5, 0.9, long),
                ..plain(m, long, 0.5)
            };
            p.band("drone", t0 + first * q, &TUBA, hum, g, 0.0);
        }
        return;
    }
    for (b, step) in [0.0, 1.0].into_iter().zip(REFRAIN[bar].bass).filter(|x| x.0 >= first) {
        p.band(
            "bass",
            t0 + b * q,
            &TUBA,
            marked(key.at(step) + low, 0.55 * q, 0.85),
            0.95,
            0.0,
        );
    }
    if s.rung == 11 {
        return;
    }
    for &(b, step, long) in notes() {
        let play = marked(key.at(step - 2), 0.85 * long * q, 0.8);
        p.band("second", t0 + b * q, &HORN, play, 0.75, -0.5 * p.f.pan);
        if s.rung >= 10 {
            let play = Play {
                mute: Mute::Straight,
                ..marked(into(key.at(step) + 12, (58, 80)), 0.8 * long * q, 0.75)
            };
            p.band("trumpet", t0 + b * q, &TRUMPET, play, 0.55, 0.3);
        }
    }
    if s.rung >= 10 {
        for b in [0.0, 0.5, 0.75, 1.0, 1.25] {
            if b >= first {
                let g = if b == 0.0 { 0.16 } else { 0.09 };
                p.thing("drum", t0 + b * q, bf_sound::synth::snare(0.09), g);
            }
        }
    }
}

/// The missing note.
fn crash(p: &mut Plan, s: &Pass, bar: usize, t: f64, post: bool) {
    let (q, key) = (p.f.q, p.f.key);
    let step = REFRAIN[bar].owed;
    p.owed(t, key, step, 0.95 * q, if post { 0.75 } else { 0.55 });
    if post {
        let m = into(key.at(step), (57, 69));
        p.its("dong", t, foley::post(f64::from(m), 2.0), 0.40);
        p.rings();
        p.its("twang", t + 0.14 * q, foley::twang(f64::from(m - 12), 1.7 * q), 0.22);
    }
    if s.rung >= 3 {
        clonk(p, t + 0.52 * q, 5, 0.17);
        clonk(p, t + 0.86 * q, 5, 0.08);
    }
    if let Some(ole) = s.ole {
        // (the stands are fuller every time; the LÉ is on the beat)
        let o = (0.36 * q).min(0.17);
        let n = 12 + 2 * s.rung.clamp(1, 12) as usize;
        let x = crowd::ole(n, o, 0.62, 600 + s.rung as u64);
        p.stands("ole", ole - o, x, 0.42 + 0.02 * s.rung.clamp(1, 12) as f64);
    }
    if s.rung == 11 {
        for j in 0..7 {
            let at = t + (0.55 + 0.34 * f64::from(j) - 0.012 * f64::from(j * j)) * q;
            p.thing("applause", at, foley::clap(seed_at(at)), 0.15);
        }
    }
}

/// It gets HIM: the note that is owed is his own, blown by nobody.
fn tossed(p: &mut Plan, bar: usize, t: f64, land: f64) {
    let (q, key) = (p.f.q, p.f.key);
    let land = if land > t + 0.1 { land } else { t + 1.5 * q };
    p.hush((t - 0.012, t + ALONE * q), 0.0, (0.012, 0.15));
    let blat = Play {
        technique: Technique::Growl,
        accent: 1.0,
        ..plain(key.at(REFRAIN[bar].owed), 0.42 * q, 1.0)
    };
    p.horn("his own", t, blat, 2.0);
    p.thing("tossed", t, foley::blow(0.8, seed_at(t)), 0.5);
    p.thing("tossed", t + 0.01, foley::clatter(3, 0.09, 760.0, true, 61), 0.26);
    let up = (land - t - 0.45 * q).max(0.2);
    let wail = Play {
        technique: Technique::HalfValve,
        scoop: slide(-900.0, 0.0, 0.42 * up),
        bend: slide(-1500.0, 0.55 * up, 0.45 * up),
        ..plain(key.at(5), up, 0.8)
    };
    p.horn("wail", t + 0.45 * q, wail, 0.8);
    p.stands("ooh", t + 0.15 * q, crowd::ooh(26, 1.0, 71), 0.30);
    p.thing("lands", land, foley::blow(0.5, seed_at(land)), 0.36);
    p.thing("lands", land + 0.02, foley::clatter(7, 0.55, 690.0, true, 62), 0.26);
    p.stands("laugh", land + 0.35 * q, crowd::laugh(20, 0.17, 73), 0.17);
}

/// It is off: the horn stops where it is and coughs. (The same bar is owed.)
fn cough(p: &mut Plan, t: f64, locked: bool) {
    let m = p.f.key.at(-2);
    p.dip(Who::Own, (t - 0.02, t + 0.32), 0.0, (0.02, 0.12));
    for (j, g) in [(0.0, 0.7), (0.17, 0.5)] {
        let hack = Play {
            technique: Technique::AirTone,
            mute: Mute::Choked,
            accent: 0.6,
            ..plain(m, 0.09, 0.8)
        };
        p.horn("cough", t + 0.05 + j, hack, if locked { g } else { 0.8 * g });
        p.thing("cough", t + 0.05 + j, foley::puff(seed_at(t + j)), 0.12);
    }
}

/// What is heard between the passes: his fan when it keeps somebody off, a rose on the canvas, and the cow's bell wherever the
/// enemy bounces by itself.
pub(super) fn between(p: &mut Plan, mine: &[&Event], ropes: &[f64]) {
    let q = p.f.q;
    let mut hung = f64::INFINITY;
    for e in mine {
        let t = e.t;
        match e.kind.as_str() {
            "bh_whirl" => {
                p.thing("fan", t, foley::castanets(9, 0.42 * q, seed_at(t)), 0.13);
                p.thing(
                    "fan",
                    t,
                    foley::whirl(0.5 * q, (9.0, 14.0), (300.0, 1300.0), seed_at(t)),
                    0.18,
                );
                if whole(e, 5) == 1 {
                    p.its("fan", t + 0.02, foley::blow(0.2, seed_at(t)), 0.24);
                }
            }
            "bh_rose" => p.thing("rose", t, foley::rustle(0.14, seed_at(t)), 0.035),
            "bh_pose" if whole(e, 11) == 1 && t < hung => hung = t,
            _ => {}
        }
    }
    // (not where a pass or a special has the floor, and once a bounce)
    let busy: Vec<(f64, f64)> = p.dips.iter().map(|d| (d.a - 0.5 * q, d.z + 0.5 * q)).collect();
    let mut last = f64::NEG_INFINITY;
    for &t in ropes {
        if t > hung && t - last > 0.6 * q && !busy.iter().any(|b| t > b.0 && t < b.1) {
            last = t;
            clonk(p, t + 0.02, 5, 0.07);
        }
    }
}
