//! ON POINTE as sound. Each attack is the next bar of the tune: three beats of it up on its toe, and on the fourth its own
//! four notes tumble down. The shoe is the low home note. The enemy bounces off the ropes into the sole that is still held
//! out, TOCK, and that is the note the run has cut off, in the enemy's own voice. After a miss it plays the same bar again.
//!
//! When the shoe meets nobody the run stops on its last note but one, and for half a beat nobody plays anything.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::voice::engine2::play::Technique::{Normal, Slap, Subtone};

use super::STARTS;
use super::desk::{Desk, Mine, first, grow, hard, light, seed_at, slide, upto, waver};
use super::tune::{CUT_OFF, LONGER, QUESTION, RUN, ask, click, high, home, low, runs};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// How long before the blow the question begins, in beats.
const ASKS: f64 = 4.0;
/// How long the tutu is over its head, in beats.
const BLIND: f64 = 1.5;
/// The band under the question and under the answer: whoever has notes, and the drums. Then under the blow, and while it
/// holds its pose.
const LISTENS: (f64, f64) = (0.34, 0.8);
const WAITS: (f64, f64) = (0.28, 0.5);
const HITS: f64 = 0.55;
const POSES: f64 = 0.25;
/// How loud the first, the second and the third TOCK are: the enemy's note, and the wood.
const TOCKS: [(f64, f64); 3] = [(0.36, 0.55), (0.28, 0.4), (0.2, 0.28)];
/// The figures.
const LEAP: i64 = 1;
const BOW: i64 = 2;

/// `planned`, if what was planned came when it should have; else when it came.
pub(super) fn near(planned: f64, came: f64) -> f64 {
    if (planned - came).abs() < 0.06 { planned } else { came }
}

/// How it stood, all fight long: when, what it did, how many layers its tutu had.
struct Poses(Vec<(f64, i64, i64)>);

impl Poses {
    fn of(d: &Desk) -> Poses {
        Poses(
            d.ctx
                .rec
                .events
                .iter()
                .filter(|e| e.kind == "bc_pose" && e.who() == Some(d.k))
                .map(|e| (e.t, e.i(3), e.i(10)))
                .collect(),
        )
    }

    fn at(&self, t: f64) -> (i64, i64) {
        let i = self.0.partition_point(|p| p.0 <= t + 0.01);
        i.checked_sub(1)
            .and_then(|i| self.0.get(i))
            .map_or((0, 1), |p| (p.1, p.2))
    }
}

/// Everything it did that is no special, in the order of the fight.
pub(super) fn play(d: &mut Desk, mine: &Mine) -> Result<(), MusicError> {
    let poses = Poses::of(d);
    let mut free = d.ctx.show.grid.t_fight;
    for (i, e) in mine.0.iter().enumerate() {
        match e.kind.as_str() {
            "bc_tok" => {
                let of = mine.after(i, &STARTS);
                let until = mine.0.get(i + 1 + of.len()).map_or(d.t_ko, |e| e.t).min(d.t_ko);
                free = attack(d, e, of, until, free, &poses)?;
            }
            "bc_layer" => layer(d, e),
            "bc_frill" => d.fx(body::sand(0.14, 0.8, 0.0, seed_at(e.t)), e.t, 0.3),
            "bc_wound" => {
                // it is wound up: a tooth for every turn it is going to make
                let turns = e.i(3).clamp(1, 4) as usize;
                let x = body::ratchet(0.07 * (turns + 1) as f64, turns + 1, 55.0, true);
                d.fx(x, e.t, 0.3);
            }
            "bc_rope" => {
                let seed = seed_at(e.t);
                d.fx_at(body::boom(0.16, 170.0, 85.0, seed), e.t, 0.32, -d.pan);
                d.fx_at(body::creak(0.3 * d.beat, 44.0, 16.0, 420.0, seed), e.t, 0.14, -d.pan);
            }
            "bc_fall" if e.i(3) == 0 => {
                home(d, e.t, 0.85, poses.at(e.t).1)?;
                d.dip_slow(e.t, e.t + 0.4 * d.beat, HITS, 0.001, 0.1);
            }
            "bc_fall" => {
                d.fx(reed::whump(seed_at(e.t)), e.t, 0.9);
                d.fx(body::boom(0.18, 160.0, 80.0, seed_at(e.t)), e.t, 0.5);
            }
            "bcc_end" | "bcn_end" | "bct_end" | "bc_off" => free = free.max(e.t),
            _ => {}
        }
    }
    Ok(())
}

/// One attack from its first step on: `of` is what came of it, `until` when the next thing begins, `free` when it was done
/// with the last. When it is done with this one.
fn attack(d: &mut Desk, e: &Event, of: &[&Event], until: f64, free: f64, poses: &Poses) -> Result<f64, MusicError> {
    let beat = d.beat;
    let (peg, hoped) = (e.f(3), e.f(8));
    let bar = e.i(9).clamp(0, 3) as usize;
    let stop = of.iter().find(|e| e.kind == "bc_off").map_or(until, |e| e.t).min(until);
    let figure = first(of, "bc_figure");
    let due = figure.map_or(hoped, |f| f.f(7));
    let run = Run::of(figure, due, beat);
    let answers = run.t0.min(stop);
    // it asks. If the tutu goes over its head it stops where it is, and asks the rest when it can see again; if the
    // enemy is not there yet, it asks the last bit once more
    let blind = first(of, "bc_layer").filter(|e| e.i(8) == 1).map(|e| e.t);
    let sees = blind.map_or(f64::MIN, |t| t + BLIND * beat);
    let hides = blind.unwrap_or(f64::MAX);
    let layers = poses.at(peg).1;
    let mut notes: Vec<(f64, i32, f64)> = Vec::new();
    for &(b, by, long) in QUESTION[bar] {
        let early = hoped + (b - ASKS) * beat;
        if early < hides {
            notes.push((early, by, (long * beat).min(hides - early)));
        }
        let late = due + (b - ASKS) * beat;
        if late > sees && blind.is_some() {
            notes.push((late, by, long * beat));
        }
    }
    if let (None, Some(&(_, by, _))) = (blind, QUESTION[bar].last()) {
        let mut t = hoped - beat;
        while t < answers - 0.75 * beat {
            notes.push((t, by, 0.4 * beat));
            t += beat;
        }
    }
    let mut asked = f64::MAX;
    for (t, by, long) in notes {
        // (what does not fit is left out at the front)
        if t < free + 0.1 * beat || t > answers - 0.05 {
            continue;
        }
        asked = asked.min(t);
        let long = long.min(answers - t);
        ask(d, t, by, long, 0.42)?;
        if layers >= 3 {
            let p = light(Normal, high(d) - 12.0 + f64::from(by), 0.6 * long, 0.7);
            let x = d.reed(&p, long + 0.05)?;
            d.beside(x, t, 0.1, -d.pan);
        }
    }
    steps(d, free, asked.min(peg - 0.4 * beat).min(stop), layers, poses)?;
    let asked = asked.min(peg - 0.5 * beat).max(free);
    if peg < stop {
        d.fx(body::wood(48.0), peg, 0.75);
        d.fx(body::boom(0.12, 190.0, 90.0, seed_at(peg)), peg, 0.3);
        click(d, peg, 0, 0.6)?;
    }
    d.listen(asked, answers.min(hides), LISTENS, 0.3 * beat, 0.02);
    if blind.is_some() {
        d.listen(sees, answers, LISTENS, 0.3 * beat, 0.02);
    }
    let Some(figure) = figure.filter(|f| f.t < stop) else {
        d.rest(asked, stop);
        return Ok(stop.min(hoped));
    };
    if figure.i(4) < 3 {
        // the peg slides out: it goes up
        for b in [1.5, 1.25] {
            let t = due - b * beat;
            if t > peg + 0.1 * beat && t < stop {
                d.fx(body::silver(74.0), t, 0.34);
            }
        }
    }
    let end = due.min(stop);
    answer(d, &run, end, figure.i(3))?;
    for e in of.iter().filter(|e| e.kind == "bc_early") {
        early(d, e, &run)?;
    }
    d.listen(answers, end, WAITS, 0.1 * beat, 0.004);
    if let Some(e) = first(of, "bc_hit") {
        let t = near(due, e.t);
        let over = hits(d, e, of, t, until)?;
        d.rest(asked, over);
        return Ok(over);
    }
    if let Some(e) = first(of, "bc_miss") {
        let t = near(due, e.t);
        let over = misses(d, e, of, t, until)?;
        d.rest(asked, over);
        return Ok(over);
    }
    d.rest(asked, end);
    Ok(end)
}

/// Its feet while it has nothing to play: a click on every half beat it is on tiptoe.
fn steps(d: &mut Desk, from: f64, to: f64, layers: i64, poses: &Poses) -> Result<(), MusicError> {
    let half = 0.5 * d.beat;
    let mut j = (from / half).ceil();
    while j * half < to - 0.3 * half {
        let t = j * half;
        if poses.at(t).0 == 0 {
            let by = if j as i64 % 2 == 0 { 0 } else { 7 };
            click(d, t, by, if layers >= 2 { 0.5 } else { 0.36 })?;
        }
        j += 1.0;
    }
    Ok(())
}

/// The answer: the notes it comes down on, from when, and how long each is.
struct Run {
    notes: &'static [i32],
    t0: f64,
    secs: f64,
}

impl Run {
    /// The answer to the blow at `due`. One turn, or two, is a beat, and its four notes; three and four turns take a
    /// quarter of a beat more each, and a kick on the way always has a note of its own.
    fn of(figure: Option<&Event>, due: f64, beat: f64) -> Run {
        let turns = figure.filter(|f| f.i(3) == 0).map_or(1, |f| f.i(4));
        let (notes, beats): (&[i32], f64) = match turns {
            3 => (&LONGER, 1.25),
            4.. => (&RUN, 1.5),
            _ => (&RUN, 1.0),
        };
        Run {
            notes,
            t0: due - beats * beat,
            secs: beats * beat / notes.len() as f64,
        }
    }
}

/// The leg comes round, and the run comes down with it. Everything is over at `end`.
fn answer(d: &mut Desk, run: &Run, end: f64, figure: i64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t = run.t0;
    let m = low(d);
    match figure {
        LEAP => {
            // it hangs in the air on the first note, and the others tumble
            let p = grow(light(Normal, m + f64::from(RUN[0]), 0.5 * beat, 0.95), 0.5, 1.1);
            let x = d.reed(&p, 0.55 * beat)?;
            d.own_until(x, t, 0.4, end);
            runs(d, t + 0.5 * beat, &RUN[1..], beat / 6.0, (0.4, 0.52), end)?;
            let x = body::air(beat, 260.0, 1500.0, true, seed_at(t));
            d.fx_across(upto(x, end - t, 0.02), t, 0.36, d.pan, -d.pan);
        }
        BOW => {
            // politeness itself
            for (j, by) in RUN.into_iter().enumerate() {
                let at = t + 0.25 * beat * j as f64;
                if at < end - 0.03 {
                    let x = d.reed(&light(Subtone, m + f64::from(by), 0.2 * beat, 0.8), 0.25 * beat)?;
                    d.own_until(x, at, 0.26, end);
                }
            }
        }
        _ => {
            runs(d, t, run.notes, run.secs, (0.34, 0.5), end)?;
            let long = run.secs * run.notes.len() as f64;
            let x = body::air(long, 300.0, 1400.0, true, seed_at(t));
            d.fx_until(x, t, 0.22, end);
        }
    }
    Ok(())
}

/// The shoe meets somebody on an early turn: that note of the run is slapped.
fn early(d: &mut Desk, e: &Event, run: &Run) -> Result<(), MusicError> {
    let last = run.notes.len().max(1) - 1;
    let j = ((e.t - run.t0) / run.secs).round().clamp(0.0, last as f64);
    let t = near(run.t0 + j * run.secs, e.t);
    let by = run.notes.get(j as usize).copied().unwrap_or(0);
    let long = 0.9 * run.secs;
    let x = d.reed(&hard(Slap, low(d) + f64::from(by), long), long + 0.05)?;
    d.own(x, t, 0.62);
    d.fx(reed::whump(seed_at(t)), t, 0.36);
    d.fx(body::boom(0.14, 180.0, 90.0, seed_at(t)), t, 0.4);
    Ok(())
}

/// The shoe, at `t`, and what comes back. When it takes its leg down.
fn hits(d: &mut Desk, e: &Event, of: &[&Event], t: f64, until: f64) -> Result<f64, MusicError> {
    let beat = d.beat;
    let bow = e.i(3) == BOW;
    home(d, t, 1.0, e.i(10))?;
    if bow {
        d.fx(reed::snap(1.0, seed_at(t)), t, 0.45);
    }
    // the tutu settles
    d.fx(body::sand(0.3, 0.5, 0.0, seed_at(t)), t + 0.1, 0.12);
    let bar = e.i(19).clamp(0, 3) as usize;
    // (when it will be back is what the shoe and the ropes said; the event itself comes with the next step of the fight)
    let mut backs = vec![e.f(16)];
    backs.extend(of.iter().filter(|e| e.kind == "bc_rope").map(|e| e.f(6)));
    let mut last = t + 0.6 * beat;
    let mut first_tock = f64::MAX;
    for (j, tock) in of.iter().filter(|e| e.kind == "bc_tock").enumerate() {
        let at = backs
            .iter()
            .copied()
            .find(|b| (b - tock.t).abs() < 0.06)
            .unwrap_or(tock.t);
        first_tock = first_tock.min(at);
        last = at + 0.4 * beat;
        let (loud, wood) = TOCKS[j.min(2)];
        let x = d.enemy(high(d) + f64::from(CUT_OFF[bar]), 0.22 * beat)?;
        d.foe(x, at, loud);
        d.fx_at(body::wood(60.0), at, wood, -d.pan);
        d.fx_at(body::boom(0.14, 200.0, 95.0, seed_at(at)), at, 0.8 * wood, -d.pan);
    }
    let holds = first_tock.min(t + beat).min(until);
    d.dip_slow(t, (t + 0.25 * beat).min(until), HITS, 0.001, 0.02);
    d.dip_slow(t + 0.25 * beat, holds, POSES, 0.1 * beat, 0.01);
    if let Some(e) = first(of, "bc_down") {
        // a rose
        d.fx(reed::tink(), e.t, 0.14);
    }
    Ok(last.min(until))
}

/// The shoe meets nobody, at `t`. When it is itself again.
fn misses(d: &mut Desk, e: &Event, of: &[&Event], t: f64, until: f64) -> Result<f64, MusicError> {
    let beat = d.beat;
    let what = e.i(4);
    let over = e.f(5).max(t).min(until);
    if what == 3 {
        // a shield: it rings, and throws the leg back
        d.fx(reed::clank(1250.0, 0.35), t, 0.5);
        d.fx(body::boink(64.0, 57.0), t, 0.3);
        return Ok((t + 0.5 * beat).min(until));
    }
    let falls = first(of, "bc_fall").map_or(over, |e| e.t).min(over);
    // (the split lands inside the silence, and that thump is all there is to hear)
    let half = (t + 0.5 * beat).min(until);
    let after = if what == 2 { half } else { half.min(falls) };
    d.dip(t, after, 0.0);
    let m = low(d);
    match what {
        0 => {
            // round and round on the same notes, slower and slower and out of tune
            let (mut at, mut long, mut j) = (after, 0.16 * beat, 0);
            while at + 0.6 * long < falls && j < 24 {
                let by = f64::from(RUN[j % 4]);
                let p = waver(light(Normal, m + by, long, 0.8), 130.0, 3.0);
                let x = d.reed(&p, long + 0.05)?;
                d.own_until(x, at, 0.36, falls);
                at += long;
                long *= 1.13;
                j += 1;
            }
        }
        1 => {
            // the peg slides away under it, a click at a time, and the last note goes with it, until it sits
            let secs = (falls - after).max(0.1);
            d.fx_until(body::ratchet(secs, 7, 62.0, false), after, 0.34, falls);
            let p = slide(grow(light(Normal, m + 2.0, secs, 0.8), 1.0, 0.15), -170.0, secs);
            let x = d.reed(&p, secs + 0.05)?;
            d.own_until(x, after, 0.32, falls);
        }
        _ => {
            // the split
            let secs = (0.5 * beat).min(0.4);
            d.fx(reed::squeak(secs, 700.0, 400.0), after, 0.3);
        }
    }
    Ok(over)
}

/// A layer is torn off; or the whole tutu is over its head.
fn layer(d: &mut Desk, e: &Event) {
    let seed = seed_at(e.t);
    d.fx(body::rip(0.2, seed), e.t, 0.5);
    if e.i(8) == 1 {
        d.fx(reed::whump(seed), e.t + 0.08, 0.5);
        d.fx(body::sand(0.4, 0.7, 0.0, seed), e.t + 0.08, 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kick on the way comes on a note of the run, however often it turns.
    #[test]
    fn every_turn_begins_on_a_note() {
        use bf_core::event::{Event, Value};
        for (turns, beats) in [(2, 1.0), (3, 1.25), (4, 1.5)] {
            let e = Event {
                t: 0.0,
                kind: "bc_figure".to_string(),
                fields: vec![Value::Int(0), Value::Int(0), Value::Int(turns)],
            };
            let run = Run::of(Some(&e), 10.0, 0.5);
            let long = run.secs * run.notes.len() as f64;
            assert!((long - beats * 0.5).abs() < 1e-9 && (run.t0 + long - 10.0).abs() < 1e-9);
            for j in 1..turns {
                let kick = j as f64 * long / turns as f64 / run.secs;
                assert!((kick - kick.round()).abs() < 1e-9, "{turns} turns, kick {j}");
            }
        }
    }

    #[test]
    fn a_blow_that_comes_as_planned_is_on_the_beat() {
        assert_eq!(near(10.0, 10.02), 10.0);
        assert_eq!(near(10.0, 10.4), 10.4);
    }
}
