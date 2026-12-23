//! The Cello's second form as sound, WILLIAM TELL: which of its events is which move's. [`super::shot`] is HOLD STILL,
//! [`super::love`] LOVE AT FIRST SHOT, [`super::bow`] TAKE A BOW, [`super::last`] LAST TRY, HONEST, [`super::ends`] all
//! that is not the fight.
//!
//! The galop everybody knows is kept back: nothing sounds like it until the low special plays it.

use bf_core::event::Event;
use bf_sound::mix::Mix;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::traits::Played;

use super::desk::{Desk, Mine};
use super::{bow, last, love, shot};

/// Whether the fighter on side `k` fights in its second form.
pub(super) fn tells(ctx: &MusicCtx, k: usize) -> bool {
    ctx.rec.events.iter().any(|e| e.kind == "ce_pose" && e.who() == Some(k))
}

/// What it did up to the K.O., without how it stood.
fn mine<'a>(ctx: &'a MusicCtx, k: usize) -> Mine<'a> {
    let own = |e: &&Event| {
        e.who() == Some(k)
            && ["ce_", "cea_", "ceb_", "cec_"].iter().any(|p| e.kind.starts_with(p))
            && e.kind != "ce_pose"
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

/// The whole fight.
pub(super) fn fight(ctx: &MusicCtx, mix: &mut Mix, k: usize, pan: f64) -> Played {
    let mine = mine(ctx, k);
    let mut d = Desk::new(ctx, k, pan)?;
    shot::play(&mut d, &mine)?;
    for (i, e) in mine.0.iter().enumerate() {
        let play = match e.kind.as_str() {
            "cea_start" => love::play,
            "ceb_start" => bow::play,
            "cec_start" => last::play,
            _ => continue,
        };
        let of = mine.after(i, &["ce_plant", "ce_wood", "cea_start", "ceb_start", "cec_start"]);
        let until = mine.0.get(i + 1 + of.len()).map_or(f64::MAX, |e| e.t);
        // (something took hold of it in the middle)
        let off = of.iter().find(|e| e.kind == "ce_off").map_or(f64::MAX, |e| e.t);
        play(&mut d, e, of, until.min(off))?;
    }
    d.perform(mix);
    Ok(())
}

/// Something outside the fight: `f` writes it down, and nothing is over at the K.O.
pub(super) fn around(
    ctx: &MusicCtx,
    mix: &mut Mix,
    k: usize,
    pan: f64,
    f: impl FnOnce(&mut Desk) -> Result<(), MusicError>,
) -> Played {
    let mut d = Desk::new(ctx, k, pan)?;
    d.t_ko = f64::MAX;
    f(&mut d)?;
    d.perform(mix);
    Ok(())
}
