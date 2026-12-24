//! What the second form plays when it does not fight. Its name, the count-in, a win and a loss: everything there is on the
//! fifth, and nothing ends. And then the last bars, in which the A is played after all ([`crate::fighters::piano::ending`] has
//! the times, for the picture and for this): somebody goes down the row, G F E D C, there is a beat of nothing, then the B,
//! then two beats in which nothing at all is to be heard.

use std::collections::BTreeSet;

use bf_sound::mix::{Mix, Ride, Sig};
use bf_sound::music::MusicCtx;
use bf_sound::synth;
use bf_sound::traits::Played;

use super::super::noises;
use super::{Desk, dares_not, key, touch};
use crate::fighters::piano::ending::{AFTER_WORDS, Ending, Kind, POP, PUFF};

/// Its name: the fifth on top of itself, without the note that would clash with the band's home chord.
const NAME: [i32; 5] = [40, 47, 52, 59, 62];
/// It has won: up the same fifth, once for every clap of its lid.
const PROUD: [i32; 4] = [52, 59, 64, 71];
/// It has lost: two neighbours at the bottom, with the lid.
const BEATEN: [i32; 2] = [52, 53];

/// The count-in's last three.
const COUNT: [i32; 3] = [75, 76, 75];

/// The band and the winner's solo while somebody comes down the row.
const THIN: f64 = 0.4;

/// The row, by its keys, as the last bars go down it; and as it plays its eight notes once more.
fn down(k: i64) -> i32 {
    match k {
        key::G => 67,
        key::F => 65,
        key::E => 64,
        key::D => 62,
        key::C => 60,
        _ => 59,
    }
}

fn tune(k: i64) -> i32 {
    match k {
        key::E => 76,
        key::DS => 75,
        key::D => 74,
        key::C => 72,
        _ => 71,
    }
}

/// Every note there is in here before the last one.
#[cfg(test)]
pub(super) fn before_the_a() -> Vec<i32> {
    let row = [key::G, key::F, key::E, key::DS, key::D, key::C, key::B];
    [NAME.as_slice(), &PROUD, &BEATEN, &COUNT]
        .concat()
        .into_iter()
        .chain(row.into_iter().flat_map(|k| [down(k), tune(k)]))
        .collect()
}

/// Its name on the card: all of the fifth, and the dampers fall on it after a beat.
pub(in crate::fighters::piano::sound) fn title_blast(ctx: &MusicCtx, mix: &mut Mix, bus: &str, t: f64) -> Played {
    let mut d = Desk::new(ctx, mix, bus);
    for m in NAME {
        d.key(m, t, touch(0.9, 0.95, 0.0))?;
    }
    d.fx(noises::lid(0.6, 450), t, 1.1, 0.0);
    Ok(())
}

/// 3: the lid. 2, 1, and: D# E D#. FIGHT is the E.
pub(in crate::fighters::piano::sound) fn count_in(ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
    let mut d = Desk::new(ctx, mix, bus);
    let c = &ctx.show.grid.count;
    d.fx(noises::lid(0.3, 451), c[0].0, 1.2, 0.0);
    for (m, t) in COUNT.into_iter().zip([c[1].0, c[2].0, c[2].0 + d.beat]) {
        d.key(m, t, touch(0.4, 0.6, -3.0))?;
    }
    Ok(())
}

/// It has lost: the lid falls on two keys at once.
pub(in crate::fighters::piano::sound) fn fall_apart(ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
    let mut d = Desk::new(ctx, mix, bus);
    let t = ctx.show.t_hs;
    for m in BEATEN {
        d.key(m, t, touch(1.5, 0.9, 1.0).rings())?;
    }
    d.fx(noises::lid(1.0, 452), t, 1.8, 0.0);
    Ok(())
}

/// It has won: it laughs with its lid.
pub(in crate::fighters::piano::sound) fn stinger(ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
    let mut d = Desk::new(ctx, mix, "solo");
    for (i, m) in PROUD.into_iter().enumerate() {
        let t = tw + 0.5 * i as f64 * d.beat;
        d.key(m, t, touch(0.35, 0.8, 0.0))?;
        d.fx(noises::lid(0.1, 453 + i as u64), t, 0.8, 0.0);
    }
    Ok(())
}

/// The last bars, when all the rest of the music is there: the way down, the silence, the A.
pub(in crate::fighters::piano::sound) fn last_bar(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    if !dares_not(ctx, k) {
        return Ok(());
    }
    super::all_the_same(ctx, mix, k, bus)?;
    let e = Ending::of(ctx.show, &ctx.rec.events, k);
    let way = e.way();
    let quiet = e.at(-AFTER_WORDS).max(e.hs);
    // the band thins out as somebody comes down the row; for the B and the A everything stops, the effects and its own strings
    // too
    let thin = way.first().map_or(quiet, |n| e.at(n.0)).min(quiet);
    let rides = [
        Ride {
            from: thin,
            to: e.a,
            gain: THIN,
        },
        Ride {
            from: quiet,
            to: e.a,
            gain: 0.0,
        },
    ];
    // (Composed: the master does it, so what the enemy still has to play in its own last bar is turned down as well)
    let foe = ctx.bus_of(&ctx.show.names[1 - k]);
    let mut names: BTreeSet<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    names.extend([foe, "fx".to_string(), "solo".to_string()]);
    for name in names {
        let from = usize::from(name == "fx");
        if name != bus && ctx.composed_on() {
            mix.ride(&name, &rides[from..]);
        } else {
            Ride::over(&rides[from..], mix.bus_mut(&name));
        }
    }

    let mut d = Desk::new(ctx, mix, bus);
    let last = way.last().map_or(0.0, |n| n.0);
    for (b, which) in way {
        let t = e.at(b);
        match e.kind {
            Kind::Falls => d.key(tune(which), t, touch(0.6, 0.5, -3.0))?,
            _ => {
                let db = if b == last { -4.0 } else { -6.0 };
                d.key(down(which), t, touch(0.6, 0.5, db))?;
            }
        }
    }
    match e.kind {
        Kind::Cat | Kind::Dares => super::the_a(&mut d, e.a)?,
        Kind::Falls | Kind::Hits => {
            d.key(57, e.a, touch(0.3, 0.9, 4.0))?;
            let f = synth::mtof(f64::from(69 + d.by));
            d.fx(noises::bonk(f), e.a, 2.5, 0.0);
        }
    }
    if e.kind == Kind::Falls {
        // its foot on the stump, before; and after, the fuse that is still alight, up to the last sample: then the video
        // begins again
        d.fx(noises::pff(0.35, 454), e.at(PUFF), 0.8, 0.0);
        let burns = ctx.show.grid.dur - e.at(1.0);
        d.mix.place("fx", &Sig::Mono(noises::fuse(burns)), e.at(1.0), 0.9, 0.0);
    }
    if e.kind == Kind::Hits {
        d.fx(noises::bang(0.4, 455), e.at(POP), 0.85, 0.0);
    }
    // and it is back at the start of the piece: both hands tremble on the fifth, louder and louder, into the card's slam
    // (else the video would end a good deal quieter than it begins)
    let from = e.at(POP);
    let n = ((ctx.show.grid.dur - from) / (0.25 * d.beat)).round().max(1.0);
    for i in 0..n as usize {
        let up = i as f64 / n;
        let how = touch(0.3, 0.35 + 0.6 * up, -13.0 + 14.0 * up);
        let two = if i % 2 == 0 { [40, 52] } else { [47, 59] };
        for m in two {
            d.key(m, from + 0.25 * d.beat * i as f64, how)?;
        }
    }
    Ok(())
}
