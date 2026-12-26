//! EVERYBODY'S TURN: the piñata's song without its last step, a silence with one sweet in it, and La Cucaracha.

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_sound::voice::engine2::play::{Mallet, Play, Technique};

use super::{BREATH, HELD, HELD_LONG, Plan, dead, first, foley, hard, int, num, over_by, roll, seed_at, tone};

/// When the song's syllables come, beats from the start of the move: "dale dale / dale" round the first blow of the big star,
/// and the climb round the second. The step that is missing is the CRACK.
const DALE: [(f64, usize); 9] = [
    (2.0, 0),
    (2.5, 1),
    (3.0, 2),
    (3.5, 3),
    (4.5, 4),
    (5.0, 4),
    (5.5, 5),
    (6.5, 6),
    (7.0, 7),
];
/// (and the last one it gets to)
const NEARLY: (f64, usize) = (7.5, 8);

fn soon(t: f64, a: f64) -> bool {
    t > a && t < a + 8.0
}

impl Plan<'_> {
    pub(super) fn everybody(&mut self, e: &Event, later: &[&Event]) -> Result<(), HarmonyError> {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        match e.kind.as_str() {
            // it sees, and leaps: up the bars with everything it has
            "mbc_start" => {
                self.hands = 3;
                self.fx("bandana", t, foley::cloth(0.3 * beat, seed), 0.28);
                let tik = first(later, &["mbc_tik"]).map_or(t + 1.5 * beat, |n| self.on(n.t));
                let from = t + 0.45 * beat;
                if tik > from {
                    self.gliss("leaps", from, 55, 91, tik - from - 0.02, 0.62)?;
                    self.air(tik, 0.5 * beat, 2600.0, 0.4);
                }
                self.dale(t, later)?;
            }
            // *Tik.*
            "mbc_tik" => {
                self.room(t - 0.3, t + 0.45 * beat, 0.12, 0.1);
                self.fx("tik", t, foley::tik(seed), 1.3);
            }
            "mbc_down" => {
                let down = num(e, 3);
                let secs = if soon(down, e.t) {
                    (down - e.t).min(3.0)
                } else {
                    1.5 * beat
                };
                self.fx("descends", e.t, foley::descent(secs, seed), 0.75);
                let low = self.tunes.root(t, 38)?;
                for m in [low, low + 12] {
                    self.bar("descends", t, roll(m, secs, 0.7, 0.2, 1.0), 0.42);
                }
            }
            // its own mallet sends the star on its way
            "mbc_send" => {
                let there = num(e, 8);
                let secs = if soon(there, e.t) {
                    (there - e.t).min(1.5)
                } else {
                    0.5 * beat
                };
                self.thwock(t, 0.9, 0.5);
                self.fx("wrecks", e.t, foley::swing(secs, seed), 0.8);
            }
            "mbc_bowl" => {
                let second = int(e, 3) == 1;
                let hit = int(e, 6) == 1;
                let low = self.tunes.root(t, 43)?;
                let fifth = self.tunes.tone(t, 2, low)?;
                let chord = if second {
                    [fifth, fifth + 12, low + 12]
                } else {
                    [low, fifth, low + 12]
                };
                self.breath(t, HELD, BREATH);
                self.bars("bowls", t, &chord, |m| hard(m, beat), if hit { 1.35 } else { 0.7 });
                self.fx("bowls", t, foley::bowl(seed), if hit { 2.0 } else { 0.8 });
                if hit {
                    self.thwock(t, 1.2, 1.0);
                }
            }
            "mbc_lock" => self.fx("cracks", t, foley::creak(0.45 * beat, 0.8, seed), 0.55),
            // CRACK: everything but the last step of the song
            "mbc_crack" => {
                let low = self.tunes.tone(t, 2, 40)?;
                let third = self.tunes.tone(t, 1, low + 9)?;
                let chord = [low, low + 12, third, self.tunes.tone(t, 2, third)?];
                self.breath(t, HELD_LONG, BREATH);
                if int(e, 5) == 1 {
                    // (whoever lies under it has little to say)
                    let z = first(later, &["mbc_end"]).map_or(t + 5.6 * beat, |n| n.t - 0.4 * beat);
                    self.room(t + 0.5 * beat, z.min(over_by(later)), 1.0, 0.3);
                }
                self.bars("crack", t, &chord, |m| hard(m, 1.4 * beat), 1.6);
                self.fx("crack", t, foley::burst(2.0, seed), 2.6);
                self.fx("crack", t, foley::crash(1.3, seed + 1), 1.2);
            }
            // the mountain, a load at a time
            "mbc_drop" => {
                let j = int(e, 3).rem_euclid(8);
                self.fx("mountain", t, foley::heap(0.3, seed), 0.75);
                let mut m = self.tunes.tone(t, 2, 74)?;
                for _ in 0..j {
                    m = self.tunes.under(t, m)?;
                }
                while m < 48 {
                    m += 12;
                }
                self.bar("mountain", t, tone(m, 0.25 * beat, 0.8), 0.62);
            }
            // nothing. One last sweet; and far away, feet
            "mbc_hush" => {
                let kids = first(later, &["mbc_kids"]);
                let there = kids.map(|n| num(n, 5)).filter(|z| soon(*z, e.t));
                let z = there
                    .or(kids.map(|n| n.t))
                    .or(first(later, &["mbc_tramp", "mbc_bare", "mbc_end"]).map(|n| n.t))
                    .unwrap_or(t + beat);
                let z = self.on(z).min(over_by(later));
                self.silence(t, z);
                let at = t + 0.5 * beat;
                if at < z {
                    self.fx("last", at, foley::sweet(0.6, seed), 0.5);
                    self.tiny(at, 0.55);
                }
            }
            "mbc_kids" => {
                let there = num(e, 5);
                let there = if soon(there, e.t) { self.on(there) } else { t };
                let bare = first(later, &["mbc_bare"]).map(|n| self.on(n.t));
                let bare = bare.unwrap_or(match num(e, 6) {
                    z if soon(z, there) => self.on(z),
                    _ => there + 2.0 * beat,
                });
                self.children(there, bare.min(over_by(later)))?;
            }
            "mbc_tramp" => {
                self.fx("tramp", e.t, foley::stamp(false, seed), 0.8);
                self.fx("tramp", e.t, foley::pat(seed), 0.85);
                let m = self.tunes.near(t, 55)?;
                self.bar("tramp", e.t, dead(m, 0.6), 0.4);
            }
            // the ring is bare, and there it is: the song's last note, as small as a sweet
            "mbc_bare" => {
                self.room(t, t + 0.9 * beat, 0.2, 0.2);
                let at = t + 0.5 * beat;
                self.fx("last", at, foley::sweet(0.3, seed), 0.8);
                let m = self.tunes.root(at, 72)?;
                let note = |m: i32| Play {
                    mallet: Some(Mallet::Rubber),
                    ..tone(m, 0.5 * beat, 0.6)
                };
                self.bar("last", at, note(m), 0.8);
            }
            _ => {}
        }
        Ok(())
    }

    /// The song everybody sings at a piñata, on the bars: only its rhythm, a falling third over and over and then a climb.
    fn dale(&mut self, t: f64, later: &[&Event]) -> Result<(), HarmonyError> {
        let beat = self.beat;
        let stops = first(later, &["mbc_crack", "mbc_hush", "mbc_end"]).map_or(f64::INFINITY, |n| n.t);
        let stops = stops.min(over_by(later));
        for (b, i) in DALE.into_iter().chain([NEARLY]) {
            let at = t + b * beat;
            if at > stops - 0.1 * beat {
                break;
            }
            let m = self.tunes.dale(i, at)?;
            let gain = 0.85 + 0.03 * b;
            self.bar("dale", at, tone(m, 0.42 * beat, 0.8), gain);
            self.bar("dale", at, tone(m + 12, 0.42 * beat, 0.7), 0.7 * gain);
        }
        Ok(())
    }

    /// The children, over all four ropes, from `a` until the ring is bare at `z`: feet from everywhere, and La Cucaracha,
    /// one hand, then two, then all of them. It is cut off before its long note.
    fn children(&mut self, a: f64, z: f64) -> Result<(), HarmonyError> {
        let beat = self.beat;
        let s = 0.25 * beat;
        let secs = (z - a).clamp(0.0, 8.0 * beat);
        // (little feet: more and more of them, not louder)
        let early = 0.75 * beat;
        let n = ((secs + early) / beat * 15.0) as u64;
        let mut at = a - early;
        for j in 0..n.max(1) {
            let u = ((at - (a - early)) / (secs + early)).clamp(0.0, 1.0);
            let few = ((at - (a - early)) / early).clamp(0.12, 1.0);
            let side = [-0.8, 0.75, -0.3, 0.35, 0.0, -0.6, 0.6][(j % 7) as usize];
            let x = foley::foot((j * 5 % 9) as f64 / 8.0, seed_at(at) + j);
            self.fx_at("feet", at, x, 0.85 * few, side);
            at += beat / 7.0 * (1.35 - 0.7 * u);
            if at > z - 0.02 {
                break;
            }
        }
        let click = |m: i32| Play {
            technique: Technique::Shaft,
            ..tone(m, 0.05, 0.8)
        };
        let mut turn = 0;
        loop {
            let long = a + 2.0 * beat * turn as f64;
            let c = self.tunes.cucaracha(turn, long)?;
            let all = c
                .before
                .iter()
                .copied()
                .chain([(long, c.long)])
                .chain(c.after.iter().copied());
            for (t, m) in all {
                if t > z - 0.5 * s {
                    continue;
                }
                let hands = 1 + usize::from(t > a - 1e-6) + usize::from(t > a + 0.7 * beat);
                let gain = if t < a { 0.5 } else { 0.95 };
                let secs = if t == long { 0.7 * beat } else { 0.9 * s };
                self.bar("cucaracha", t, tone(m, secs, 0.9), gain);
                self.bar("cucaracha", t, click(m + 12), 0.3 * gain);
                if hands > 1 {
                    let third = self.tunes.under(t, m)?;
                    self.bar("cucaracha", t, tone(third, secs, 0.8), 0.6 * gain);
                }
                if hands > 2 {
                    let low = self.tunes.root(t, 40)?;
                    let third = self.tunes.under(t, m)?;
                    for (n, g) in [(low, 0.6), (low + 12, 0.5)] {
                        if n != m && n != third {
                            self.bar("cucaracha", t, tone(n, secs, 0.8), g * gain);
                        }
                    }
                }
            }
            turn += 1;
            if a + 2.0 * beat * turn as f64 - 3.0 * s > z || turn > 8 {
                break;
            }
        }
        // (cut off in the middle of it)
        self.damp("cucaracha", z);
        Ok(())
    }
}
