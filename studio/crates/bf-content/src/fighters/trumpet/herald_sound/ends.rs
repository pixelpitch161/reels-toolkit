//! The VS card and the two ends of the fight, on the clock the picture has too ([`When`]).

use super::*;
use crate::composed_parts::UNPITCHED;
use crate::fighters::trumpet::when::{OUT, TAKES, TO};

/// The VS card: its carpet rolls over the line between the two, and bumps into the enemy's side: from when to when, in seconds
/// after beat 2 (both names are up by then).
pub(super) const ROLLS_OVER: (f64, f64) = (0.1, 0.36);

impl Plan<'_> {
    /// It has won: a carpet, a very small king, and a crown with two feet under it that walks out of the picture.
    fn won(&mut self, w: &When) -> Result<(), MusicError> {
        let (rolls, lies) = (w.rolls(), w.lies());
        self.bed(
            "rumble",
            rolls,
            foley::rumble(lies - rolls, 5.0, (0.5, 1.0), 61),
            0.5,
            lies,
        );
        self.thing("flap", lies, foley::flap(1.1, 62), 0.8);
        for i in 0..TO {
            let left = i.is_multiple_of(2);
            self.thing("slipper", w.step(i), foley::squeak(left, 70 + i as u64), 0.3);
        }
        // off the enemy's head, and over his
        self.thing(
            "lifts",
            w.there() + 0.2 / w.hurry,
            foley::swish(TAKES / w.hurry, 63),
            0.4,
        );
        self.thing("crowned", w.crowned(), foley::clank(1.25, 64), 1.2);
        for i in 0..OUT {
            let far = 1.0 - 0.85 * i as f64 / OUT as f64;
            let left = i.is_multiple_of(2);
            self.thing(
                "crown walks",
                w.leaves(i),
                foley::bucket(left, 80 + i as u64),
                0.42 * far,
            );
        }
        Ok(())
    }

    /// It has lost: its last carpet is for the winner, and there are two notes left in it.
    fn lost(&mut self, w: &When) -> Result<(), MusicError> {
        let (a, z) = w.last();
        self.bed("rumble", a, foley::rumble(z - a, 5.0, (0.5, 1.0), 61), 0.5, z);
        self.thing("flap", z, foley::flap(1.0, 62), 0.7);
        for i in 0..2 {
            let m = self.goodbye(w)?[i];
            let secs = 0.75 * (w.note(1) - w.note(0));
            self.cracks("cracked", w.note(i), m, secs, 1.6 - 0.2 * i as f64);
            self.thing("air", w.note(i), foley::pfff(0.6 * secs, 65 + i as u64), 0.12);
        }
        self.thing("crown", w.note(2), foley::clank(0.7, 64), 0.8);
        Ok(())
    }

    /// The last three notes, on the chord of the third.
    fn goodbye(&self, w: &When) -> Result<[i32; 3], MusicError> {
        let ch = self.chord(w.note(2));
        tune::fitted(self.harmony, &tune::LAST, [ch; 2], ch).map_err(bad)
    }

    /// The third of them is the winner's, on its own instrument, as low or as high as that is (`within`); if it has no notes,
    /// a soft one from far away.
    fn theirs(&mut self, w: &When, within: Option<(i32, i32)>) -> Result<(), MusicError> {
        let (t, secs) = (w.note(2), 1.6 * self.beat);
        let far = self.goodbye(w)?[2];
        let Some((lo, hi)) = within else {
            self.horn("DO", t, soft(far, secs, 0.8), 0.55);
            return Ok(());
        };
        let m = self.member(t, 0, (lo + hi) / 2)?;
        let m = if m < lo { m + 12 } else { m };
        let m = if m > hi { m - 12 } else { m };
        self.cue("DO", t, Make::Foe(Box::new(tone(m.clamp(lo, hi), secs, 0.9))), 1.8);
        Ok(())
    }
}

impl HeraldPart {
    /// A plan of what comes when the fight is over.
    fn after<'a>(&self, ctx: &'a MusicCtx) -> Plan<'a> {
        Plan::new(&ctx.harmony, ctx.show.grid.beat, f64::INFINITY, 0.0)
    }

    /// The VS card: a soft roll, and a soft THUMP.
    pub(in crate::fighters::trumpet) fn title(&self, ctx: &MusicCtx, mix: &mut Mix) {
        let (a, z) = ROLLS_OVER;
        let t = 2.0 * self.beat(ctx);
        let rolls = foley::rumble(z - a, 7.0, (0.4, 1.0), 40);
        mix.place("fx", &Sig::Mono(rolls), t + a, 0.4, self.pan());
        mix.place("fx", &Sig::Mono(foley::thump(0.75, 41)), t + z, 1.0, -self.pan());
    }

    /// The end, if it has won; its own fanfare is at `tw`.
    pub(in crate::fighters::trumpet) fn won(&self, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
        let mut plan = self.after(ctx);
        plan.won(&Self::when(ctx))?;
        let top = plan.member(tw, 0, 74)?;
        plan.trumpets("fanfare", (tw, top, 2), 0.9, |m| tone(m, 0.5, 1.0))?;
        self.sound(ctx, mix, "solo", &plan.cues)
    }

    /// The end, if it has lost.
    pub(in crate::fighters::trumpet) fn lost(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.after(ctx);
        plan.lost(&Self::when(ctx))?;
        self.sound(ctx, mix, bus, &plan.cues)
    }

    /// The note it had none left for: the winner plays it, in the middle of its solo (which has to be in the mix by now).
    pub(in crate::fighters::trumpet) fn finished(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let w = Self::when(ctx);
        let t = w.note(2);
        if t > w.away - self.beat(ctx) {
            return Ok(());
        }
        let foe = ctx.cfg[1 - self.k];
        let within = (!UNPITCHED.contains(&foe.pp.as_str())).then_some(foe.register);
        let mut plan = self.after(ctx);
        plan.theirs(&w, within)?;
        // (it lets the two cracked ones through, and is itself again after the third)
        let rests = [(w.note(0), t, 0.55), (t, t + 1.4 * self.beat(ctx), 0.2)].map(|(a, z, to)| Dip {
            a: a - GOES,
            z,
            to,
            hush: false,
        });
        mix.settle();
        give(mix.bus_mut("solo"), &rests);
        self.sound(ctx, mix, "solo", &plan.cues)
    }

    fn beat(&self, ctx: &MusicCtx) -> f64 {
        ctx.show.grid.beat
    }
}
