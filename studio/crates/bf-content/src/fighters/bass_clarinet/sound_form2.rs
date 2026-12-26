//! The Bass Clarinet's second form as sound, THE PRIMA BALLERINA: which of its events is which move's. [`toe`] is ON POINTE,
//! [`catch`] CATCH ME, [`nut`] TOUGH NUT, [`timber`] TIMBER, [`ends`] all that is not the fight; [`tune`] is what it plays.
//!
//! One law holds all fight long. Up on its toe it asks: a bar of the Dance of the Sugar Plum Fairy, high and small. Down
//! it answers: four notes down the scale, and the shoe is the last one, its low home note. When nothing of its lands,
//! there is no home note, and the run hangs on the note before.

use bf_core::event::Event;
use bf_sound::mix::Mix;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::traits::Played;

use desk::{Desk, Mine};

mod catch;
mod desk;
mod ends;
mod nut;
mod timber;
mod toe;
mod tune;

/// What ends whatever it has going on: the next attack, or a special.
const STARTS: [&str; 4] = ["bc_tok", "bcc_start", "bcn_start", "bct_start"];

/// Whether the fighter on side `k` fights in its second form.
pub(super) fn dances(ctx: &MusicCtx, k: usize) -> bool {
    ctx.rec.events.iter().any(|e| e.kind == "bc_pose" && e.who() == Some(k))
}

/// What it did up to the K.O., without how it stood.
fn mine<'a>(ctx: &'a MusicCtx, k: usize) -> Mine<'a> {
    let own = |e: &&Event| {
        e.who() == Some(k)
            && ["bc_", "bcc_", "bcn_", "bct_"].iter().any(|p| e.kind.starts_with(p))
            && e.kind != "bc_pose"
    };
    Mine(
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(own)
            .collect(),
    )
}

/// Where it stands in the stereo picture: a little to its own side.
fn pan(k: usize) -> f64 {
    if k == 0 { -0.18 } else { 0.18 }
}

/// The whole fight.
pub(super) fn fight(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    let mine = mine(ctx, k);
    let mut d = Desk::new(ctx, k, pan(k))?;
    toe::play(&mut d, &mine)?;
    for (i, e) in mine.0.iter().enumerate() {
        let play = match e.kind.as_str() {
            "bcc_start" => catch::play,
            "bcn_start" => nut::play,
            "bct_start" => timber::play,
            _ => continue,
        };
        let of = mine.after(i, &STARTS);
        let until = mine.0.get(i + 1 + of.len()).map_or(f64::MAX, |e| e.t);
        // (something took hold of it in the middle)
        let off = of
            .iter()
            .find(|e| e.kind == "bc_off" && e.i(3) == 0)
            .map_or(f64::MAX, |e| e.t);
        play(&mut d, e, of, until.min(off).min(ctx.show.t_ko))?;
    }
    d.perform(mix);
    Ok(())
}

/// Its name on the card, at `t`.
pub(super) fn card(ctx: &MusicCtx, mix: &mut Mix, k: usize, t: f64) -> Played {
    around(ctx, mix, k, |d| ends::card(d, t))
}

/// The last beat of the video, into its name on the card.
pub(super) fn round_again(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    around(ctx, mix, k, ends::round_again)
}

/// The count.
pub(super) fn count(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    around(ctx, mix, k, ends::count)
}

/// It has won.
pub(super) fn won(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    around(ctx, mix, k, ends::won)
}

/// It has lost, and its pieces fly together again.
pub(super) fn again(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    around(ctx, mix, k, ends::again)
}

/// It has lost.
pub(super) fn lost(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    around(ctx, mix, k, ends::lost)
}

/// Something outside the fight: `f` writes it down, and nothing is over at the K.O.
fn around(ctx: &MusicCtx, mix: &mut Mix, k: usize, f: impl FnOnce(&mut Desk) -> Result<(), MusicError>) -> Played {
    let mut d = Desk::new(ctx, k, pan(k))?;
    d.t_ko = f64::MAX;
    f(&mut d)?;
    d.perform(mix);
    Ok(())
}
