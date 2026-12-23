//! ON POINTE as sound. Each attack is the next bar of the tune: three beats of it up on its toe, and on the fourth its own
//! four notes tumble down. The shoe is the low home note. The enemy bounces off the ropes into the sole that is still held
//! out, TOCK, and that is the note the run has cut off, in the enemy's own voice. After a miss it plays the same bar again.
//!
//! When the shoe meets nobody the run stops on its last note but one, and for half a beat nobody plays anything.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::voice::engine2::play::Technique::{Flutter, Normal, Slap, Subtone};

use super::STARTS;
use super::desk::{Desk, Mine, first, grow, hard, light, seed_at, slide, upto, waver};
use super::tune::{CUT_OFF, QUESTION, RUN, ask, click, high, home, low, runs};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// How long before the blow the question begins, and the answer, in beats.
const ASKS: f64 = 4.0;
const ANSWERS: f64 = 1.0;
/// The band under the question and under the answer: whoever has notes, and the drums. Then under the blow, and while it
/// holds its pose.
const LISTENS: (f64, f64) = (0.42, 0.85);
const WAITS: (f64, f64) = (0.28, 0.5);
const HITS: f64 = 0.55;
const POSES: f64 = 0.25;
/// How loud the first, the second and the third TOCK are.
const TOCKS: [f64; 3] = [0.5, 0.33, 0.22];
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
                let x = d.reed(&light(Flutter, low(d) + 7.0, 0.22 * d.beat, 0.95), 0.3 * d.beat)?;
                d.own(x, e.t, 0.34);
            }
            "bc_rope" => {
                let seed = seed_at(e.t);
                d.fx_at(body::boom(0.16, 170.0, 85.0, seed), e.t, 0.32, -d.pan);
                d.fx_at(body::creak(0.3 * d.beat, 44.0, 16.0, 420.0, seed), e.t, 0.14, -d.pan);
            }
            "bc_fall" if e.i(3) == 0 => home(d, e.t, 0.92, poses.at(e.t).1)?,
            "bc_fall" => d.fx(reed::whump(seed_at(e.t)), e.t, 0.5),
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
    let stop = of
        .iter()
        .find(|e| e.kind == "bc_off" || (e.kind == "bc_layer" && e.i(8) == 1))
        .map_or(until, |e| e.t)
        .min(until);
    let figure = first(of, "bc_figure");
    let due = figure.map_or(hoped, |f| f.f(7));
    // it asks
    let from = hoped - ASKS * beat;
    let answers = (due - ANSWERS * beat).min(stop);
    let layers = poses.at(peg).1;
    let mut asked = f64::MAX;
    for &(b, by, long) in QUESTION[bar] {
        let t = from + b * beat;
        // (what does not fit is left out at the front)
        if t < free + 0.1 * beat || t > stop - 0.05 {
            continue;
        }
        asked = asked.min(t);
        ask(d, t, by, long * beat, 0.37)?;
        if layers >= 3 {
            let x = d.reed(
                &light(Normal, high(d) - 12.0 + f64::from(by), 0.6 * long * beat, 0.7),
                long * beat,
            )?;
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
    d.listen(asked, answers, LISTENS, 0.3 * beat, 0.02);
    let Some(figure) = figure.filter(|f| f.t < stop) else {
        d.rest(asked, stop);
        return Ok(stop.min(hoped));
    };
    let turns = figure.i(4);
    if turns < 3 {
        // the peg slides out: it goes up
        for b in [1.5, 1.25] {
            let t = due - b * beat;
            if t > peg + 0.1 * beat && t < stop {
                d.fx(body::silver(74.0), t, 0.34);
            }
        }
    }
    let end = due.min(stop);
    answer(d, due, end, figure.i(3))?;
    for e in of.iter().filter(|e| e.kind == "bc_early") {
        early(d, e, due)?;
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

/// The answer to the blow at `due`: the leg comes round, and the run comes down with it. Everything is over at `end`.
fn answer(d: &mut Desk, due: f64, end: f64, figure: i64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t = due - ANSWERS * beat;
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
            runs(d, t, &RUN, 0.25 * beat, (0.34, 0.5), end)?;
            let x = body::air(beat, 300.0, 1400.0, true, seed_at(t));
            d.fx_until(x, t, 0.22, end);
        }
    }
    Ok(())
}

/// The shoe meets somebody on an early turn: that note of the run is slapped.
fn early(d: &mut Desk, e: &Event, due: f64) -> Result<(), MusicError> {
    let quarter = 0.25 * d.beat;
    let j = ((e.t - (due - ANSWERS * d.beat)) / quarter).round().clamp(0.0, 3.0);
    let t = near(due - ANSWERS * d.beat + j * quarter, e.t);
    let x = d.reed(
        &hard(Slap, low(d) + f64::from(RUN[j as usize]), 0.2 * d.beat),
        0.3 * d.beat,
    )?;
    d.own(x, t, 0.62);
    d.fx(reed::whump(seed_at(t)), t, 0.32);
    d.fx(body::boom(0.14, 180.0, 90.0, seed_at(t)), t, 0.36);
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
    let mut back = e.f(16);
    let mut last = t + 0.6 * beat;
    let mut first_tock = f64::MAX;
    for (j, tock) in of.iter().filter(|e| e.kind == "bc_tock").enumerate() {
        let at = near(back, tock.t);
        first_tock = first_tock.min(at);
        last = at + 0.4 * beat;
        let loud = TOCKS[j.min(2)];
        let x = d.enemy(high(d) + f64::from(CUT_OFF[bar]), 0.22 * beat)?;
        d.foe(x, at, loud);
        d.fx_at(body::wood(60.0), at, 1.1 * loud, -d.pan);
        d.fx_at(body::boom(0.14, 200.0, 95.0, seed_at(at)), at, 0.9 * loud, -d.pan);
        // (when it should be here again: as long there as back)
        back = 2.0 * tock.f(8) - tock.t;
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
    let after = (t + 0.5 * beat).min(until);
    d.dip(t, after, 0.0);
    let m = low(d);
    match what {
        0 => {
            // round and round on the same notes, slower and slower and out of tune
            let falls = first(of, "bc_fall").map_or(over, |e| e.t).min(over);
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
            // the peg slides away under it, a click at a time, and the last note goes with it
            let secs = (over - after).max(0.1);
            d.fx_until(body::ratchet(secs, 9, 62.0, false), after, 0.3, over);
            let p = slide(grow(light(Normal, m + 2.0, secs, 0.8), 1.0, 0.15), -170.0, secs);
            let x = d.reed(&p, secs + 0.05)?;
            d.own_until(x, after, 0.32, over);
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

    #[test]
    fn a_blow_that_comes_as_planned_is_on_the_beat() {
        assert_eq!(near(10.0, 10.02), 10.0);
        assert_eq!(near(10.0, 10.4), 10.4);
    }
}
