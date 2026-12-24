//! TOUGH NUT as sound: a wooden soldier has one note, and a drummer's rhythm to it, long, three short ones, long, long.
//! On the last of them the enemy is kicked between his teeth. CRACK; CRACK, lower; then nobody plays while the enemy is
//! out of the picture, but for one tooth. The last CRACK is the home note.

use bf_core::event::Event;
use bf_sound::music::MusicError;
use bf_sound::voice::engine2::play::Technique::Slap;

use super::desk::{Desk, first, hard, seed_at};
use super::toe::near;
use super::tune::{RUN, home, low};
use crate::fighters::alto_clarinet::sound::foley as reed;
use crate::fighters::bass_oboe::sound::foley as body;

/// The rhythm: on which beat, how loud, whether it is one of the short ones.
const MARCH: [(f64, f64, bool); 5] = [
    (0.0, 0.6, false),
    (1.0, 0.42, true),
    (4.0 / 3.0, 0.42, true),
    (5.0 / 3.0, 0.46, true),
    (2.0, 0.64, false),
];
/// The band while he marches, and between his bites.
const MARCHES: f64 = 0.36;
const BITES: f64 = 0.3;
/// The two notes of the bites that are not the last one: down, and further down.
const DOWN: [i32; 2] = [RUN[0], RUN[2]];

/// The soldier's one note, `by` half steps over the low home.
fn drum(d: &mut Desk, t: f64, by: i32, loud: f64, short: bool) -> Result<(), MusicError> {
    let beat = d.beat;
    let long = if short { 0.22 } else { 0.45 };
    let x = d.reed(&hard(Slap, low(d) + f64::from(by), long * beat), (long + 0.2) * beat)?;
    d.own(x, t, loud);
    if short {
        d.fx(body::wood(55.0), t, 0.7 * loud);
    } else {
        d.fx(body::wood(43.0), t, 0.7 * loud);
        d.fx(body::boom(0.3, 120.0, 50.0, seed_at(t)), t, 0.8 * loud);
    }
    Ok(())
}

pub(super) fn play(d: &mut Desk, e: &Event, of: &[&Event], end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let t0 = e.f(3);
    let at = |b: f64| t0 + b * beat;
    let by = RUN[0];
    for (b, loud, short) in MARCH {
        if at(b) < end {
            drum(d, at(b), by, loud, short)?;
        }
    }
    if at(2.0) < end {
        // his jaw drops
        d.fx(body::creak(0.7 * beat, 20.0, 46.0, 260.0, seed_at(t0)), at(2.0), 0.2);
    }
    if first(of, "bcn_miss").is_some() {
        return bites_wood(d, t0, end);
    }
    let Some(kick) = first(of, "bcn_kick").filter(|e| e.t < end) else {
        d.dip_slow(t0, at(3.0).min(end), MARCHES, 0.1 * beat, 0.01);
        d.rest(t0, at(3.0).min(end));
        return Ok(());
    };
    let t = near(at(3.0), kick.t);
    drum(d, t, by, 0.62, false)?;
    d.fx(reed::whump(seed_at(t)), t, 0.4);
    if at(4.0) < end {
        d.fx(body::wood(50.0), at(4.0), 1.0);
        d.fx(body::wood(38.0), at(4.0) + 0.02, 1.0);
        d.fx(body::boom(0.2, 170.0, 75.0, seed_at(at(4.0))), at(4.0), 0.6);
    }
    let cracks: Vec<&Event> = of
        .iter()
        .filter(|e| e.kind == "bcn_crack" && e.t <= end + 0.01)
        .copied()
        .collect();
    let first_crack = cracks.first().map_or(at(5.0), |e| e.t).min(end);
    d.dip_slow(t0, first_crack, MARCHES, 0.1 * beat, 0.01);
    let mut over = first_crack;
    for (j, c) in cracks.iter().enumerate() {
        let t = near(t0 + ((c.t - t0) / beat).round() * beat, c.t);
        over = t;
        let seed = seed_at(t);
        if c.i(4) == 1 {
            home(d, t, 1.15, 4)?;
            d.fx(body::crunch(1.0, seed), t, 0.55);
            d.dip_slow(t, (t + 0.5 * beat).min(end), 0.5, 0.001, 0.1);
            // the two halves of the shell
            for (b, m, pan) in [(0.25, 64.0, -0.5), (0.5, 60.0, 0.5)] {
                if t + b * beat < end {
                    d.fx_at(body::wood(m), t + b * beat, 0.24, pan);
                }
            }
            continue;
        }
        let x = d.reed(&hard(Slap, low(d) + f64::from(DOWN[j.min(1)]), 0.35 * beat), 0.6 * beat)?;
        d.own(x, t, [0.54, 0.64][j.min(1)]);
        d.fx(body::cracks(0.15, 5, seed), t, 0.6);
        d.fx(reed::snap(1.0, seed), t, 0.55);
        d.fx(body::boom(0.2, 150.0, 60.0, seed), t, 0.5);
        d.dip_slow(t, t + 0.3 * beat, 0.5, 0.001, 0.02);
        if let Some(next) = cracks.get(j + 1) {
            d.dip_slow(t + 0.3 * beat, next.t, BITES, 0.1 * beat, 0.01);
            if next.i(4) == 1 && next.t - t < 1.5 * beat {
                // (he bites only twice)
                d.fx(reed::tink(), t + 0.5 * beat, 0.26);
            }
        }
    }
    if let Some(out) = first(of, "bcn_out").filter(|e| e.t < end) {
        // out of the picture; nobody whistles for it coming down
        let gone = out.t + 0.75 * beat;
        let back = out.f(3).min(end);
        let x = body::air(0.65 * beat, 500.0, 3200.0, true, seed_at(out.t));
        d.fx_until(x, out.t + 0.1 * beat, 0.34, gone.min(back));
        d.dip(gone, back, 0.0);
        if at(7.0) < back {
            d.fx(reed::tink(), at(7.0), 0.3);
        }
    }
    if let Some(t) = first(of, "bcn_spit").map(|e| e.f(5)).filter(|&t| t < end) {
        d.fx_at(reed::whump(seed_at(t)), t, 0.42, -d.pan);
        d.fx_at(body::boom(0.18, 140.0, 70.0, seed_at(t)), t, 0.36, -d.pan);
    }
    d.rest(t0, (over + beat).min(end));
    Ok(())
}

/// He has bitten the corner post.
fn bites_wood(d: &mut Desk, t0: f64, end: f64) -> Result<(), MusicError> {
    let beat = d.beat;
    let at = |b: f64| t0 + b * beat;
    let bites = at(4.0).min(end);
    d.dip_slow(t0, bites, MARCHES, 0.1 * beat, 0.01);
    d.rest(t0, at(5.5).min(end));
    if at(3.0) < end {
        d.fx(body::air(0.5 * beat, 400.0, 1600.0, true, seed_at(t0)), at(3.0), 0.24);
    }
    if at(4.0) < end {
        d.fx(body::wood(43.0), bites, 0.6);
        d.fx(body::brass(40.0, 0.6), bites, 0.42);
        d.dip(bites + 0.12, at(5.0).min(end), 0.0);
    }
    if at(4.75) < end {
        d.fx(reed::tink(), at(4.75), 0.28);
    }
    if at(5.0) < end {
        d.fx(reed::clank(300.0, 0.4), at(5.0), 0.34);
    }
    Ok(())
}
