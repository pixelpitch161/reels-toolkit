//! What goes on at a party while nobody whacks anything: the Dad films, somebody unwraps a sweet, and the Marimba feels about
//! for its enemy. Quietly, and never in a silence that is meant.

use bf_sound::SRF;

use super::{Make, Plan, dead, foley, seed_at};

impl Plan<'_> {
    /// Fills the gaps of the part, when all the rest of it is there.
    pub(super) fn meanwhile(&mut self) {
        let beat = self.beat;
        let mut heard: Vec<(f64, f64)> = self
            .cues
            .iter()
            // (a sweet that falls is no reason for the others to stop)
            .filter(|c| !matches!(c.what, "sweet" | "eaten"))
            .map(|c| {
                let secs = match &c.make {
                    Make::Bar(p) => p.dur,
                    // (the second half of a noise is hardly there)
                    Make::Foley(x) => 0.5 * x.len() as f64 / SRF,
                };
                (c.t, (c.t + secs).min(c.until))
            })
            .collect();
        heard.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(&(_, mut until)) = heard.first() else { return };
        heard.push((self.t_ko, self.t_ko));
        let mut n = 0;
        for (a, z) in heard {
            // the next half of a beat after the last of it, and then every beat and a half
            let mut at = ((until + 0.1 * beat) / (0.5 * beat)).ceil() * 0.5 * beat;
            while at < a - 0.45 * beat {
                if !self.silent(at) {
                    self.goes_on(n, at, a - at);
                    n += 1;
                }
                at += 1.5 * beat;
            }
            until = until.max(z);
        }
    }

    /// Number `n` of those things at `t`, with `room` seconds for it.
    fn goes_on(&mut self, n: u64, t: f64, room: f64) {
        let beat = self.beat;
        let seed = seed_at(t);
        match n % 3 {
            // the film runs
            0 => {
                let secs = (room - 0.1 * beat).clamp(0.12, 1.3 * beat);
                self.fx_at("meanwhile", t, foley::whirr(secs, seed), 0.24, -0.4);
            }
            // one is unwrapped
            1 => {
                self.fx_at("meanwhile", t, foley::wrapper(0.3 * beat, seed), 0.3, 0.4);
                if room > 0.8 * beat {
                    self.fx_at(
                        "meanwhile",
                        t + 0.5 * beat,
                        foley::wrapper(0.2 * beat, seed + 1),
                        0.22,
                        0.4,
                    );
                }
            }
            // is it there? No
            _ => {
                for j in 0..2u64 {
                    let at = t + 0.25 * j as f64 * beat;
                    self.fx("meanwhile", at, foley::pat(seed + j), 0.24 - 0.06 * j as f64);
                    self.bar("meanwhile", at, dead(55 - 5 * j as i32, 0.5), 0.3);
                }
            }
        }
    }
}
