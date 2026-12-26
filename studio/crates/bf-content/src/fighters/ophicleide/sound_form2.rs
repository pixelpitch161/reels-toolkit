//! OPHICLEIDE's part, form 2, THE MOST FAMOUS SNAKE IN THE WORLD (design:
//! `docs/studio/2026-12-23-ophicleide-rework-design.md`, section 6), from the events of its brain (`bf_sim::brain::ophi`).
//!
//! The *Dies irae*, which Berlioz wrote for this very horn, runs through the fight. When the snake plays dead the tune stops one
//! note short, and in that hole the eye opens; when Medusa rises the fourth note comes, and on it she opens hers; when it has
//! lost everybody waits for the eye, and what comes, late and very softly, is the note ([`loss`]). SNAKE is Grieg's Mountain
//! King, a note for every square. The bolt is Haydn's: a whisper, a silence, and the only major chord this snake ever gets.
//!
//! A clack of a key means one thing only: strike in one beat. (The keys clap otherwise only in one wave, when it has eaten the
//! enemy or the cup.) Where the design says "nothing" the band is out too ([`quiet`]). More intense is longer, denser and lower,
//! never higher: every move lands on the lowest octave there is.
//!
//! [`horn`] is how it plays, [`moves`] what, [`noises`] everything that is not a note.

use bf_core::event::Event;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::MusicCtx;
use bf_sound::music::player;
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};

mod horn;
mod moves;
mod noises;
mod quiet;

use super::OphicleideSound;
use super::ending::{self, lost, won};
use horn::{Desk, How, note};
use quiet::Dip;

/// How far to the side a place at the ropes is heard.
const WIDE: f64 = 0.5;
/// How long the K.O.'s own blow rings into the hit-stop, and how long the last blow of any other move goes on after it, seconds.
const KO_RINGS: f64 = 0.35;
const LAST_RINGS: f64 = 1.0;
/// How loud its ending is over its fight's notes (it is alone with a lighter band).
const ALONE: f64 = 1.2;

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 9973
}

/// Where a place of the ring is heard.
fn pan_of(x: f64, z: f64) -> f64 {
    let side = (x - z) * std::f64::consts::FRAC_1_SQRT_2 / 2.9;
    if side.is_finite() {
        side.clamp(-1.0, 1.0) * WIDE
    } else {
        0.0
    }
}

/// Where a move ends: with an event of its own, or with the K.O.; and how long what it has begun still rings then, seconds (not
/// at all, when it was broken off).
#[derive(Clone, Copy, Debug, PartialEq)]
struct End {
    t: f64,
    rings: f64,
}

/// Everything it did, up to the K.O.
struct Mine<'e> {
    all: Vec<&'e Event>,
    t_ko: f64,
}

impl<'e> Mine<'e> {
    fn of(ctx: &'e MusicCtx, k: usize) -> Mine<'e> {
        let t_ko = ctx.show.t_ko;
        let mine =
            |e: &&Event| e.who() == Some(k) && e.t <= t_ko + 0.01 && e.kind.starts_with("op") && e.kind != "op_pose";
        Mine {
            all: ctx.rec.events.iter().filter(mine).collect(),
            t_ko,
        }
    }

    /// Each event and what came after it.
    fn each(&self) -> impl Iterator<Item = (&'e Event, &[&'e Event])> {
        self.all.iter().enumerate().map(|(i, e)| (*e, &self.all[i + 1..]))
    }

    /// Where the move that `e` belongs to ends, as far as `rest` tells.
    fn end(&self, e: &Event, rest: &[&Event]) -> End {
        let own: &[&str] = match e.kind.as_bytes().get(..3) {
            Some(b"opa") => &["opa_end"],
            Some(b"opb") => &["opb_end"],
            Some(b"opc") => &["opc_end"],
            _ => &["op_stop", "op_dead", "opa_start", "opb_start", "opc_start"],
        };
        match rest.iter().find(|n| own.contains(&n.kind.as_str())) {
            Some(n) => {
                let broken = n.kind == "op_stop" || (n.kind.ends_with("_end") && n.i(3) != 1);
                End {
                    t: n.t,
                    rings: if broken { 0.0 } else { LAST_RINGS },
                }
            }
            None => End {
                t: self.t_ko,
                rings: KO_RINGS,
            },
        }
    }

    /// When its horn is busy with a move, so that a bass line of its own would be a second horn: from when, to when.
    fn busy(&self, beat: f64) -> Vec<(f64, f64)> {
        let of = |(e, rest): (&Event, &[&Event])| match e.kind.as_str() {
            "op_bar" => {
                let (end, bar) = (self.end(e, rest), e.f(3) + 4.0 * beat);
                Some((e.f(3), if end.rings > 0.0 { bar } else { bar.min(end.t) }))
            }
            "op_dead" => Some((e.f(3), e.f(5))),
            "opa_start" | "opb_start" => Some((e.f(3), self.end(e, rest).t)),
            // (she crumbles for two beats more, if she was there at all)
            "opc_start" => {
                let end = self.end(e, rest);
                let more = if end.rings > 0.0 { 2.0 * beat } else { 0.0 };
                Some((e.f(3), end.t + more))
            }
            _ => None,
        };
        self.each().filter_map(of).collect()
    }
}

/// Every note and noise of the fight.
pub(super) fn play(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let mine = Mine::of(ctx, part.k());
    let busy = mine.busy(ctx.show.grid.beat);
    part.rounds(ctx, mix, &|t| busy.iter().any(|&(a, z)| a - 1e-6 <= t && t < z - 1e-6))?;
    let mut d = Desk::new(part, ctx, mix, &part.bus(ctx))?;
    // (when the enemy left as a spinning top)
    let mut t_top = 0.0;
    for (e, rest) in mine.each() {
        let end = mine.end(e, rest);
        (d.until, d.rings) = (end.t, end.rings);
        match e.kind.as_str() {
            "op_bar" => moves::bar(&mut d, e)?,
            "op_bite" => moves::bite(&mut d, e, rest)?,
            "op_crack" => {
                if e.i(8) == 2 {
                    t_top = e.t;
                }
                moves::crack(&mut d, e)?;
            }
            "op_spin" => moves::spin(&mut d, e, t_top)?,
            "op_miss" => moves::miss(&mut d, e)?,
            "op_back" => moves::back(&mut d, e)?,
            "op_dead" => moves::dead(&mut d, e)?,
            "op_skin" => moves::skin(&mut d, e),
            "opa_start" => moves::fruit(&mut d, e, rest)?,
            "opb_start" => moves::game(&mut d, e, rest)?,
            "opc_start" => moves::hair(&mut d, e, rest)?,
            "opc_end" => {
                (d.until, d.rings) = (mine.t_ko, KO_RINGS);
                moves::crumbles(&mut d, e)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// The silences, and the enemy's own instrument in the one chord that everybody plays.
pub(super) fn give_way(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let mine = Mine::of(ctx, part.k());
    let dips = quiet::of_the_fight(&mine, ctx.show.grid.beat, mine.t_ko);
    let (own, foe) = (part.bus(ctx), ctx.bus_of(&ctx.show.names[1 - part.k()]));
    quiet::hush(mix, &dips, &own, &foe);
    let mut d = Desk::new(part, ctx, mix, &own)?;
    (d.until, d.rings) = (mine.t_ko, KO_RINGS);
    for (e, _) in mine.each().filter(|(e, _)| e.kind == "opa_bolt") {
        moves::joins(&mut d, e)?;
    }
    Ok(())
}

/// It has lost ([`lost`]): it rears up, and flops down exactly as when it played dead. The same three notes. Everybody waits
/// for the eye. One key lifts, and shuts. Then comes the note that was missing.
pub(super) fn loss(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let clock = ending::loss(ctx.show);
    let mut d = Desk::new(part, ctx, mix, &part.bus(ctx))?;
    let seed = seed_at(clock.t0);
    let pan = d.pan;
    let rears = clock.beat * (lost::FLOPS - lost::REARS);
    d.fx(noises::springs(0.6 * rears, seed), clock.at(lost::REARS), 0.22, pan);
    d.fx(noises::slide(0.9 * rears, seed + 1), clock.at(lost::REARS), 0.24, pan);
    moves::flopped(&mut d, clock.at(lost::FLOPS), lost::NOTE * clock.beat, 1.15)?;
    d.fx(noises::soft_key(seed + 2), clock.at(lost::LIFTS), 0.75, pan);
    d.fx(noises::clack(0.25, seed + 3), clock.at(lost::SHUTS), 0.42, pan);
    let t = clock.at(lost::LAST);
    let last = note(d.home(t)?, (lost::DARK - lost::LAST) * clock.beat, How::Veiled, 1.1);
    d.play(last.fades(0.06), t)
}

/// The band leaves room for one key and one note of a snake that has lost; the winner on its `solo` bus sings as it likes.
pub(super) fn a_little_room(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) {
    let clock = ending::loss(ctx.show);
    let dip = Dip {
        band: 0.45,
        foe: 1.0,
        own: 1.0,
        fx: 1.0,
        go: 0.5 * clock.beat,
        back: clock.beat,
        ..Dip::nothing(clock.at(lost::LIFTS - 0.5), clock.at(lost::DARK - 0.5))
    };
    quiet::hush(mix, &[dip], &part.bus(ctx), "solo");
}

/// Its name on the screen: a silver cup drops in front of it.
pub(super) fn stinger(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let clock = ending::win(ctx.show);
    let mut d = Desk::new(part, ctx, mix, "solo")?;
    let t = clock.at(won::CUP);
    d.fx(noises::cup(seed_at(t)), t, 0.55, 0.0);
    d.fx(synth::thud(0.2, 190.0, 80.0, seed_at(t) + 1), t, 0.30, 0.0);
    d.play(note(d.tonic() + 12, 0.3 * clock.beat, How::Short, ALONE), t)
}

/// Mountain King once more, as the lump pops the keys up one by one: in the major, turned home.
const EATEN: [i32; won::KEYS] = [0, 2, 4, 5, 7, 4, 7, 9, 7, 4, 0];

/// It has won ([`won`]): it swallows the cup whole, the lump pops up key after key, and there is one hiccup. The rest of the
/// evening it plays the solo it has been given, from the next bar on.
pub(super) fn win(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix) -> Played {
    let clock = ending::win(ctx.show);
    let on = |b: f64| clock.at(b);
    let beat = clock.beat;
    // everybody holds their breath, the hall too
    let hushed = |a: f64, z: f64, band: f64, fx: f64| Dip {
        band,
        foe: band,
        own: 1.0,
        fx,
        ..Dip::nothing(on(a), on(z))
    };
    let dips = [
        hushed(won::NOTHING, won::GULPS, 0.0, 0.3),
        hushed(won::GULPS, won::NOTHING_AGAIN, 0.1, 0.5),
        hushed(won::NOTHING_AGAIN, won::RESTS, 0.0, 0.3),
    ];
    quiet::hush(mix, &dips, "solo", "");
    let mut d = Desk::new(part, ctx, mix, "solo")?;
    let (home, seed) = (d.tonic(), seed_at(clock.t0));
    d.fx(noises::gulp(seed), on(won::GULPS), 0.60, 0.0);
    let down = (won::LUMP - won::GULPS) * beat;
    let glide = note(home + 12, down, How::Held, ALONE).slides(home, 0.15 * down, 0.8 * down);
    d.play(glide, on(won::GULPS))?;
    for (i, &by) in EATEN.iter().enumerate() {
        let (t, u) = (on(won::key(i)), i as f64 / won::KEYS as f64);
        d.play(note(home + by, 0.7 * won::KEY * beat, How::Short, ALONE), t)?;
        d.fx(noises::clack(0.2 + 0.3 * u, seed + 10 + i as u64), t, 0.26, 0.5 - u);
        if i % 4 == 0 {
            d.fx(noises::pizz(f64::from(home), 0.35, seed + 30), t, 0.32, 0.0);
        }
    }
    // (what still rings of its own is let down too)
    let own = Dip {
        band: 1.0,
        foe: 1.0,
        fx: 1.0,
        ..Dip::nothing(on(won::NOTHING_AGAIN), on(won::HICCUP))
    };
    quiet::hush(d.mix, &[own], "solo", "");
    d.fx(noises::hiccup(seed + 40), on(won::HICCUP), 0.42, 0.0);
    d.play(note(home + 12, 0.16 * beat, How::Short, 0.9 * ALONE), on(won::HICCUP))?;
    let t = on(won::RESTS);
    let rests = note(d.home(t)?, (won::ENDS - won::RESTS) * beat, How::Held, ALONE);
    d.play(rests.fades(0.5), t)?;
    let bar = ctx.show.grid.bar;
    evening(part, ctx, d.mix, (on(won::ENDS) / bar - 0.01).ceil() * bar)
}

/// The rest of the evening from `from` on: the composer's solo for it, or the fight file's.
fn evening(part: &OphicleideSound, ctx: &MusicCtx, mix: &mut Mix, from: f64) -> Played {
    let grid = &ctx.show.grid;
    let end = grid.t_reassemble - 0.05;
    let name = part.name(ctx);
    if let Some(score) = ctx.written.as_ref().and_then(|w| w.parts.get(name)) {
        for n in score.solo.iter().filter(|n| (from - 0.01..=end).contains(&n.t)) {
            let (x, level) = player::part_note(ctx, part, &n.play, n.cap, n.t, score.own_levels)?;
            let g = ALONE * part.written_gain() * level * bf_core::dmath::pow(10.0, n.db / 20.0);
            mix.note("solo", &Sig::Mono(x.to_vec()), n.t, g, 0.0, ctx.one_voice(name));
        }
        return Ok(());
    }
    part.sing(ctx, mix, ctx.show.t_solo, from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cup_goes_down_to_the_mountain_king_in_the_major() {
        // the same steps as the fight's tune, the third a half step up, and home at the end
        for (a, b) in EATEN.iter().zip(&moves::KING).take(7) {
            assert_eq!(*a, if *b == 3 { 4 } else { *b });
        }
        assert_eq!((EATEN[0], EATEN[won::KEYS - 1]), (0, 0));
    }

    #[test]
    fn a_place_is_heard_where_it_is() {
        assert_eq!(pan_of(0.0, 0.0), 0.0);
        assert!(pan_of(2.4, -2.4) > 0.4 && pan_of(-2.4, 2.4) < -0.4);
        assert_eq!(pan_of(f64::NAN, 1.0), 0.0);
    }
}
