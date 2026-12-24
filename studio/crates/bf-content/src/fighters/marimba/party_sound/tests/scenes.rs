//! Made-up scenes of the second form: the events its engine is to send, as the design's table has them.

use bf_core::event::{Event, Value};

/// An event of the Marimba's, on side 0; whole numbers are read as either.
pub(super) fn event(t: f64, kind: &str, rest: &[f64]) -> Event {
    let value = |x: &f64| {
        if x.fract() == 0.0 {
            Value::Int(*x as i64)
        } else {
            Value::Float(*x)
        }
    };
    Event {
        t,
        kind: kind.to_string(),
        fields: [Value::Int(0)].into_iter().chain(rest.iter().map(value)).collect(),
    }
}

/// A move's events as its scene is written down: beats from `t`, a kind, and its numbers.
struct Scene {
    t: f64,
    beat: f64,
    events: Vec<Event>,
}

impl Scene {
    fn new(t: f64, beat: f64) -> Scene {
        Scene {
            t,
            beat,
            events: Vec::new(),
        }
    }

    fn at(&self, b: f64) -> f64 {
        self.t + b * self.beat
    }

    fn add(mut self, b: f64, kind: &str, rest: &[f64]) -> Scene {
        self.events.push(event(self.at(b), kind, rest));
        self
    }
}

/// A bar of NO PEEKING whose whack comes on `b` and hits `what`; as many cones as `cones` says after it.
pub(super) fn bar(n: usize, t: f64, beat: f64, b: f64, what: i64, cones: i64) -> Vec<Event> {
    let s = Scene::new(t, beat);
    let lands = s.at(b);
    let mut s = s
        .add(0.0, "mb_bar", &[n as f64, 0.0, t, t + 3.0 * beat, 1.0, 0.3])
        .add(4.0 / 3.0, "mb_poke", &[0.0, 1.0, 0.5, 0.0])
        .add(5.0 / 3.0, "mb_poke", &[1.0, 1.0, 0.5, 1.0])
        .add(b - 1.0, "mb_wind", &[1.0, 0.5, lands, what as f64, 1.0])
        .add(b - 0.5, "mb_lock", &[1.0, 0.5, lands])
        .add(b, "mb_whack", &[1.0, 0.5, what as f64, 1.0, 0.0]);
    if what == 1 || what == 2 {
        s = s.add(b, "mb_cone", &[cones as f64, 1.0, 0.5, 0.0, 0.0]);
        for j in 0..2 {
            let lies = lands + (0.6 + 0.3 * f64::from(j)) * beat;
            s = s.add(b, "mb_sweet", &[f64::from(j), 1.0, 0.5, 1.5, 0.2, f64::from(j), lies]);
        }
    }
    if what == 2 {
        s = s.add(b, "mb_burst", &[1.0, 0.5, 1.0, 1.0]);
        for j in 0..14 {
            let lies = lands + (0.5 + 0.1 * f64::from(j)) * beat;
            s = s.add(b, "mb_sweet", &[f64::from(j), 1.0, 0.5, 1.5, 0.2, f64::from(j), lies]);
        }
    }
    if what == 3 {
        s = s.add(b, "mb_boing", &[1.0, 2.0, 0.0, 1.0]);
    }
    if what == 4 {
        s = s.add(b, "mb_dad", &[1.0, 2.0, 0.0, 0.0, lands + 2.0 * beat]);
    }
    s.add(3.5, "mb_feel", &[1.0, 0.5]).events
}

/// YOUR TURN, the long one or the short one, or the long one that wraps a post.
pub(super) fn your_turn(t: f64, beat: f64, short: bool, miss: bool) -> Vec<Event> {
    let s = Scene::new(t, beat);
    let (swing, bonk) = if short { (4.0, 5.0) } else { (9.0, 10.0) };
    let (wraps, home) = (s.at(1.5), s.at(bonk + 1.0));
    let mut s = s
        .add(0.0, "mba_start", &[f64::from(u8::from(short))])
        .add(0.5, "mba_throw", &[1.0, 1.0, wraps])
        .add(1.5, "mba_wrap", &[1.0, 1.0, f64::from(u8::from(!miss)), 2.0]);
    let given = s.at(2.5);
    s = s.add(2.0, "mba_give", &[0.5, 0.5, 1.0, 1.0, given]);
    if miss {
        let (goes, hits) = (s.at(4.0), s.at(4.5));
        return s
            .add(3.0, "mba_bend", &[2.0, goes])
            .add(4.0, "mba_spring", &[1.0, 1.0, hits])
            .add(5.5, "mba_home", &[1.0, 1.0, home, 0.0, 0.0])
            .add(6.0, "mba_end", &[])
            .events;
    }
    let taps: &[f64] = if short { &[3.0] } else { &[3.0, 4.0, 5.0, 7.0, 8.0, 9.0] };
    for (j, b) in taps.iter().enumerate() {
        if *b == 7.0 {
            s = s
                .add(6.0, "mba_post", &[1.5, 1.5, 2.0])
                .add(6.5, "mba_face", &[1.5, 1.5]);
        }
        s = s.add(*b, "mba_tap", &[j as f64, 0.0, 0.0]);
    }
    let (began, lands, dad) = (s.at(swing), s.at(bonk), s.at(bonk + 0.75));
    s.add(swing, "mba_lean", &[1.0, 0.0])
        .add(swing, "mba_swing", &[began, lands, 1.0, 1.0])
        .add(bonk, "mba_bonk", &[1.0, 0.0])
        .add(bonk + 0.5, "mba_home", &[1.0, 1.0, home, 1.0, dad])
        .add(bonk + 1.0, "mba_end", &[])
        .events
}

pub(super) fn grandma(t: f64, beat: f64, miss: bool) -> Vec<Event> {
    let s = Scene::new(t, beat);
    let pulled = s.at(1.0);
    let there = s.at(5.0);
    let mut s = s.add(0.0, "mbb_start", &[]).add(0.5, "mbb_lock", &[1.0, 1.0, pulled]);
    if miss {
        s = s
            .add(1.0, "mbb_empty", &[1.0, 1.0, 1.0])
            .add(2.0, "mbb_in", &[1.0, 3.0, 1.0, 2.0, s_at(t, beat, 4.0)])
            .add(4.0, "mbb_look", &[1.0, 1.0])
            .add(5.0, "mbb_shoe", &[1.0, 1.0])
            .add(6.0, "mbb_throw", &[1.0, 1.0]);
        for j in 0..40 {
            s = s.add(6.0 + 0.1 * f64::from(j), "mbb_fly", &[1.0, 1.0, 1.0]);
        }
        return s.add(10.0, "mbb_slap", &[1.0, 1.0]).events;
    }
    let (rises, lands, gone) = (s.at(4.0), s.at(10.4), s.at(13.0));
    s = s
        .add(1.0, "mbb_caught", &[1.0, 1.0, 1.0])
        .add(2.0, "mbb_whiff", &[1.0, 1.0])
        .add(2.0, "mb_dad", &[2.0, 1.0, 1.0, 2.0, rises])
        .add(3.0, "mbb_in", &[1.0, 3.0, 1.0, 2.0, there])
        .add(5.0, "mbb_bag", &[1.0, 2.0])
        .add(6.0, "mbb_take", &[1.0, 2.0])
        .add(7.0, "mbb_shoulder", &[1.0, 2.0])
        .add(8.0, "mbb_waits", &[1.0, 2.0])
        .add(9.0, "mbb_bonk", &[1.0, 1.0, 3.0]);
    let round = [s.at(9.5), s.at(10.0)];
    s.add(9.05, "mbb_round", &[0.0, round[0]])
        .add(9.5, "mbb_round", &[1.0, round[1]])
        .add(10.0, "mbb_snap", &[1.0, 1.0, 2.0, 2.0, lands])
        .add(10.4, "mbb_crash", &[2.0, 2.0])
        .add(10.5, "mbb_back", &[1.0, 1.0])
        .add(11.0, "mbb_one", &[3.0, 1.0, 1.0])
        .add(11.0, "mbb_out", &[1.0, 1.0, 1.0, 3.0, gone])
        .events
}

fn s_at(t: f64, beat: f64, b: f64) -> f64 {
    t + b * beat
}

pub(super) fn everybody(t: f64, beat: f64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    let mut s = Scene::new(t, beat)
        .add(0.0, "mbc_start", &[])
        .add(1.5, "mbc_tik", &[0.0, 2.0])
        .add(1.5, "mb_sweet", &[40.0, 0.0, 2.0, 0.0, 1.0, 4.0, at(2.0)])
        .add(2.0, "mbc_down", &[at(3.5)])
        .add(3.5, "mbc_send", &[0.0, 1.0, 1.0, 2.0, 2.0, at(4.0)])
        .add(4.0, "mbc_bowl", &[0.0, 1.0, 1.0, 1.0])
        .add(5.5, "mbc_send", &[1.0, 1.0, 1.0, 2.0, 2.0, at(6.0)])
        .add(6.0, "mbc_bowl", &[1.0, 1.0, 1.0, 1.0])
        .add(7.5, "mbc_lock", &[1.0, 1.0, at(8.0)])
        .add(8.0, "mbc_crack", &[1.0, 1.0, 1.0]);
    for j in 0..8 {
        s = s.add(8.2 + 0.2 * f64::from(j), "mbc_drop", &[f64::from(j), 1.0, 1.0]);
    }
    s = s
        .add(10.0, "mbc_hush", &[1.0, 1.0])
        .add(10.0, "mbc_kids", &[1.0, 1.0, at(11.0), at(13.0)]);
    for j in 0..10 {
        s = s.add(11.0 + 0.2 * f64::from(j), "mbc_tramp", &[f64::from(j), 1.0, 1.0]);
    }
    s.add(13.0, "mbc_bare", &[1.0, 1.0]).add(14.0, "mbc_end", &[]).events
}

/// A bar with open eyes: a whack every two beats.
pub(super) fn open_eyes(n: usize, t: f64, beat: f64) -> Vec<Event> {
    Scene::new(t, beat)
        .add(0.0, "mb_bar", &[n as f64, 3.0, t, t + beat, 1.0, 0.0])
        .add(1.0, "mb_whack", &[1.0, 1.0, 10.0, 1.0, 0.0])
        .add(1.0, "mb_cone", &[1.0 + (n % 5) as f64, 1.0, 1.0, 0.0, 0.0])
        .events
}

/// Four mallets at once, the bar after a burst.
pub(super) fn four(n: usize, t: f64, beat: f64) -> Vec<Event> {
    let mut s = Scene::new(t, beat).add(0.0, "mb_bar", &[n as f64, 2.0, t, t + beat, 1.0, 0.0]);
    for b in [1.0, 1.5, 2.0, 2.5] {
        s = s.add(b, "mb_whack", &[1.0, 1.0, 9.0, 1.0, 0.0]);
    }
    s.events
}

/// A whole evening from `t0` on: every kind of bar, every move. With `miss` YOUR TURN and GRANDMA'S TURN miss.
pub(super) fn party(t0: f64, beat: f64, miss: bool) -> Vec<Event> {
    let bar4 = 4.0 * beat;
    let mut all = Vec::new();
    let mut t = t0;
    let mut n = 0;
    for (b, what, cones) in [
        (3.0, 1, 1),
        (3.0, 0, 0),
        (3.0, 1, 2),
        (3.0, 3, 0),
        (3.0, 1, 3),
        (3.0, 4, 0),
    ] {
        all.extend(bar(n, t, beat, b, what, cones));
        t += bar4;
        n += 1;
    }
    all.extend(your_turn(t, beat, false, miss));
    t += 3.0 * bar4;
    for (b, what, cones) in [(3.0, 1, 4), (3.0, 1, 5), (3.0, 2, 0)] {
        all.extend(bar(n, t, beat, b, what, cones));
        t += bar4;
        n += 1;
    }
    all.extend(four(n, t, beat));
    t += bar4;
    n += 1;
    all.extend(grandma(t, beat, miss));
    t += 3.0 * bar4;
    for (b, what, cones) in [(3.0, 1, 1), (7.0 / 3.0, 7, 0), (3.0, 6, 0)] {
        all.extend(bar(n, t, beat, b, what, cones));
        t += bar4;
        n += 1;
    }
    all.extend(everybody(t, beat));
    t += 3.5 * bar4;
    for _ in 0..12 {
        all.extend(open_eyes(n, t, beat));
        t += 2.0 * beat;
        n += 1;
    }
    all.sort_by(|a, b| a.t.total_cmp(&b.t));
    all
}
