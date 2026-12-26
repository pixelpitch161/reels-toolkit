//! ENGLISH HORN with the bold effects (`picture.effects = "bold"`), built to the 1.9.0 standard: the shared effects
//! (S1 to S12, the side banners) come from the ring; these are its own moves. The hooks of `look.rs` hand over to
//! these when [`PictureCtx::bold`] is set; without it nothing here runs.
//!
//! - **THE SWAN**: where the water will end is marked on the floor as it runs out (S3), and the swan leaves a white
//!   wake as it glides; its strike is a white slash at its head. An enemy standing in the water shows slowed.
//! - **RIVER OF TUONELA**: as it opens, its two banks are dashed across the whole ring; the enemy in it shows slowed,
//!   and each cold beat it takes is a tap.
//! - **STILL WATER**: a ring closes in round the pool as the burst comes and the enemy's dark reflection shows under
//!   it in the water; the burst throws the reflection up through the enemy, a heavy hit.
//! - **NEITHER ENGLISH NOR A HORN**: its own side banner reads ENGLISH HORN, shakes, and NEITHER is stamped in red in
//!   front with the first stamp, NOR A with the second; the mark is a red target that follows the enemy and then
//!   holds; the bell is a heavy hit.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::bold::{self, BannerPlay, HitSize, Status, StatusKind};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::{EnglishHornLook, Row, SHEEN, STAMP, SWAN, how, unit};

/// Seconds the swan's strike slash shows.
const SLASH_S: f64 = 0.2;
/// Seconds the reflection takes to rise through the enemy.
const RISE_S: f64 = 0.35;
/// The banner of the low move, and where its two held-back runs are: NEITHER (its first 8 characters) and NOR A.
const JOKE: &str = "NEITHER ENGLISH NOR A HORN";
const NOR_A: (usize, usize) = (16, 22);

/// The roster numbers the bold moves read, taken in `setup_as` from its `cfg`.
#[derive(Clone, Debug, Default)]
pub(super) struct Nums {
    /// The water's half width, in ball radii.
    pub(super) wide: f64,
    /// The beats NEITHER ENGLISH NOR A HORN winds up for, and between its two stamps.
    wind: f64,
    gap: f64,
}

impl Nums {
    /// The numbers of the roster entry `cfg`.
    pub(super) fn of(cfg: &FighterCfg) -> Nums {
        let raw = &cfg.raw;
        Nums {
            wide: raw["weapon"]["wide"].as_f64().unwrap_or(0.9),
            wind: raw["abilities"]["low"]["wind_beats"].as_f64().unwrap_or(2.0),
            gap: raw["abilities"]["low"]["gap_beats"].as_f64().unwrap_or(1.0),
        }
    }
}

impl EnglishHornLook {
    /// The enemy shows slowed while it stands in this side's water.
    pub(super) fn bold_statuses(&self, p: &PictureCtx, t: f64) -> Vec<Status> {
        let rows = self.live(p, t);
        let o = 1 - self.k;
        if rows.is_empty() || !self.in_water(&rows, self.pos(p, o, t)) {
            return Vec::new();
        }
        vec![Status {
            who: o,
            kind: StatusKind::Slow,
            left: None,
        }]
    }

    /// The river's cold beats are taps; the reflection and the bell are heavy whatever their damage.
    pub(super) fn bold_hit(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        Some(match how(e) {
            "cold" => HitSize::Tap,
            "reflection" | "alto_oboe" => HitSize::Heavy,
            _ => by_damage,
        })
    }

    /// NEITHER ENGLISH NOR A HORN's banner: it reads ENGLISH HORN; NEITHER is stamped in front and then NOR A between,
    /// each after a shake, ahead of the two stamps on the enemy (at six tenths of their times, so the gag is done
    /// while the ribbon is up even when another move's ribbon follows soon).
    pub(super) fn bold_banner_play(&self, p: &PictureCtx, name: &str, u: f64) -> Option<BannerPlay> {
        self.banner_at(name, p.show.grid.beat, u)
    }

    /// [`EnglishHornLook::bold_banner_play`] at `beat` seconds a beat.
    fn banner_at(&self, name: &str, beat: f64, u: f64) -> Option<BannerPlay> {
        if name != JOKE {
            return None;
        }
        let s1 = (self.nums.wind * beat * 0.6).max(0.3);
        let s2 = s1 + (self.nums.gap * beat * 0.6).max(0.2);
        let shaking = (s1 - 0.25..s1).contains(&u) || (s2 - 0.25..s2).contains(&u);
        let shake = match (shaking, ((u * 30.0).floor() as i64) % 2 == 0) {
            (false, _) => 0.0,
            (true, true) => 3.0,
            (true, false) => -3.0,
        };
        let down = |s: f64| (u >= s).then(|| ((u - s) / 0.12).clamp(0.0, 1.0));
        Some(BannerPlay {
            hide: 8,
            shake,
            stamp: down(s1),
            more: Some((NOR_A.0, NOR_A.1, down(s2))),
        })
    }

    pub(super) fn bold_canvas(&self, p: &PictureCtx, ic: &mut [bf_picture::camera::V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let t = c.t;
        let rows = self.live(p, t);
        for r in &rows {
            match r.kind {
                // the water running out: where it will end is marked, closing as it gets there
                1 if r.v[0] < 1.0 => {
                    floor::target(ic, c, r.v[5], r.v[6], 0.3, r.v[0], bold::light(SHEEN));
                }
                // the river opening: its two banks dashed right across the ring
                2 if r.v[6] < 1.0 => {
                    let d = unit([r.v[3], r.v[4]]);
                    let n = [-d[1], d[0]];
                    for side in [-1.0, 1.0] {
                        let o = [r.v[1] + n[0] * r.v[5] * side, r.v[2] + n[1] * r.v[5] * side];
                        let a = [o[0] - d[0] * 9.0, o[1] - d[1] * 9.0];
                        let b = [o[0] + d[0] * 9.0, o[1] + d[1] * 9.0];
                        floor::dashes(ic, c, a, b, 0.05, 0.22, t * 4.0, bold::light(SHEEN), 0.5 + 0.4 * r.v[6]);
                    }
                }
                // the pool: a ring closing in on it as the burst comes
                3 => {
                    let ch = r.v[4].clamp(0.0, 1.0);
                    let rad = r.v[3] * (1.6 - 0.6 * bold::ease_in(ch));
                    floor::ring(ic, c, r.v[1], r.v[2], rad, 0.05, bold::light(SHEEN), 0.4 + 0.8 * ch);
                }
                // the joke's mark: a red target following the enemy, then held as the bell falls
                4 if r.v[0] >= 2.0 => {
                    let u = if r.v[0] >= 3.0 {
                        0.5 + 0.5 * r.v[6]
                    } else {
                        0.5 * r.v[6]
                    };
                    floor::target(ic, c, r.v[1], r.v[2], R * 1.6, u, bold::light(STAMP));
                }
                _ => {}
            }
        }
    }

    pub(super) fn bold_after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t);
        let rows = self.live(p, t);
        // the swan's wake: two white lines spreading behind it as it glides
        if let Some(r) = rows.iter().find(|r: &&Row| r.kind == 0) {
            let d = [dmath::cos(r.v[3]), dmath::sin(r.v[3])];
            let n = [-d[1], d[0]];
            let tail = bold::at(f.cam, r.v[1] - d[0] * 0.2, r.v[2] - d[1] * 0.2, 0.02);
            for side in [-1.0, 1.0] {
                let q = [
                    r.v[1] - d[0] * 0.75 + n[0] * 0.3 * side,
                    r.v[2] - d[1] * 0.75 + n[1] * 0.3 * side,
                ];
                let end = bold::at(f.cam, q[0], q[1], 0.0);
                px::line(img, tail, end, 1.6, bold::pale(SWAN), 0.55);
            }
        }
        // a strike: a white slash where the swan's head came down
        for g in self
            .glides
            .iter()
            .filter(|g| g.landed.is_some() && g.strike <= t && t < g.strike + SLASH_S)
        {
            let u = (t - g.strike) / SLASH_S;
            let at = bold::at(f.cam, g.to[0], g.to[1], R * 0.6);
            let w = if g.landed == Some(true) { 4.0 } else { 2.0 };
            px::ink_arc(
                img,
                at,
                14.0 + 10.0 * u,
                w * (1.0 - u) + 1.0,
                -2.4,
                -0.6,
                bold::WHITE,
                1.0 - u,
            );
        }
        let Some(e) = drawn.iter().find(|d| d.k == 1 - k) else {
            return;
        };
        let dark = p.col[1 - k].map(|c| c * 0.35 + 10.0);
        // STILL WATER: the enemy's dark reflection waits under it, then rises up through it at the burst
        for s in &self.stills {
            if s.t0 <= t && t < s.burst {
                let ch = ((t - s.t0) / (s.burst - s.t0).max(1e-6)).clamp(0.0, 1.0);
                let under = (e.s.0, e.s.1 + e.rp * 0.9);
                px::disc(img, under, e.rp * 0.8, dark, 0.25 + 0.45 * ch);
                px::ring(img, under, e.rp * 0.8, 1.2, SHEEN, 0.3 + 0.5 * ch);
            } else if s.burst <= t && t < s.burst + RISE_S {
                let u = (t - s.burst) / RISE_S;
                let at = (e.s.0, e.s.1 + e.rp * 0.9 - e.rp * 2.4 * bold::ease_out(u));
                px::disc(img, at, e.rp * (0.8 + 0.3 * u), dark, 0.85 * (1.0 - u));
                px::ring(img, at, e.rp * (0.8 + 0.3 * u), 2.0, bold::WHITE, 1.0 - u);
                px::speed_lines(img, at, e.rp * 0.6, (0.0, -1.0), 18.0, 4, SHEEN, 0.8 * (1.0 - u));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banner_reads_english_horn_then_neither_and_nor_a_are_stamped() {
        let look = EnglishHornLook {
            nums: Nums {
                wide: 0.9,
                wind: 2.0,
                gap: 1.0,
            },
            ..EnglishHornLook::default()
        };
        assert_eq!(&JOKE[..8], "NEITHER ");
        assert_eq!(&JOKE[NOR_A.0..NOR_A.1], "NOR A ");
        // 2 beats then 1 at 0.5 s a beat, at six tenths: NEITHER comes down at 0.6 s, NOR A at 0.9 s
        let play = |u: f64| look.banner_at(JOKE, 0.5, u).expect("its banner");
        assert_eq!((play(0.1).hide, play(0.1).shake, play(0.1).stamp), (8, 0.0, None));
        assert_eq!(play(0.1).more, Some((16, 22, None)));
        assert!(play(0.5).shake != 0.0);
        assert_eq!(play(0.6).stamp, Some(0.0));
        assert_eq!(play(0.7).more, Some((16, 22, None)));
        assert!(play(0.8).shake != 0.0);
        assert_eq!(play(1.1).stamp, Some(1.0));
        assert_eq!(play(1.1).more, Some((16, 22, Some(1.0))));
        assert!(look.banner_at("STILL WATER", 0.5, 0.2).is_none());
    }

    #[test]
    fn its_hits_pop_in_their_sizes() {
        use bf_core::event::Value;
        let look = EnglishHornLook::default();
        let hit = |how: &str| Event {
            t: 1.0,
            kind: "hit".to_string(),
            fields: vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(1.0),
                Value::Float(0.0),
                Value::Float(0.0),
                Value::Str(how.to_string()),
            ],
        };
        assert_eq!(look.bold_hit(&hit("cold"), HitSize::Solid), Some(HitSize::Tap));
        assert_eq!(look.bold_hit(&hit("alto_oboe"), HitSize::Solid), Some(HitSize::Heavy));
        assert_eq!(look.bold_hit(&hit("reflection"), HitSize::Tap), Some(HitSize::Heavy));
        assert_eq!(look.bold_hit(&hit("swan"), HitSize::Solid), Some(HitSize::Solid));
    }
}
