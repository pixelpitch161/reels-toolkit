//! What the blows of the fight leave on the stage's floor: the burnt boards where a special struck, and the scrapes of
//! somebody sliding over them.
//!
//! Over the last bar all of it fades, so the stage behind the returning line-up card is the first frame's clean stage
//! again and the video loops. Every time here is the picture's time.

use bf_core::dmath;
use bf_dive::kit::Slot;

use super::cue::{Act, Cues, Sq};
use super::fighters::{ease_out, seg, slides};
use super::fx::{along, polar};
use super::geo::Geo;
use super::pen::{INK, mix};
use super::sheet::Sheet;
use crate::bold::px::rnd;
use crate::camera::V3;

const WHITE: V3 = [255.0, 255.0, 255.0];
/// Bare wood where the boards are scratched open.
const SCRATCH: V3 = [196.0, 180.0, 206.0];

/// Everything the fight leaves on the floor, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorMarks {
    geo: Geo,
    beat: f64,
    /// The specials' marks: where, from when, whose.
    marks: Vec<(Sq, f64, usize)>,
    /// The scrapes a slide leaves in the boards: the squares slid over, from when, how long the slide took.
    scrapes: Vec<(Vec<Sq>, f64, f64)>,
    /// When the last bar starts: the marks fade from then, and the fighters have left the stage.
    last: f64,
    /// When the marks fade for the winners' close-up, and how long that takes.
    swept: Option<(f64, f64)>,
}

/// What a special's mark keeps of its strength as each newer mark lands.
const KEPT: f64 = 0.6;

/// The least a special's mark fades to: it stays until the last bar.
const FADED: f64 = 0.25;

/// How long the marks take to fade over the last bar, in beats.
const CLEAN_BEATS: f64 = 1.0;

/// How long after the K.O. they start to fade for the winners' close-up, and how long that takes, seconds.
const SWEPT: (f64, f64) = (0.7, 1.8);

impl FloorMarks {
    /// What the fight of `cues` leaves on the floor of the stage `geo`.
    pub fn new(cues: &Cues, geo: &Geo) -> FloorMarks {
        let last = (f64::from(cues.clock.bars) - 1.0) * cues.clock.bar;
        let ko = cues.ko().map(|o| o.lands);
        let mut marks = FloorMarks {
            geo: *geo,
            beat: cues.beat(),
            marks: Vec::new(),
            scrapes: Vec::new(),
            last,
            swept: ko
                .filter(|k| k + SWEPT.0 + SWEPT.1 < last)
                .map(|k| (k + SWEPT.0, SWEPT.1)),
        };
        for act in &cues.acts {
            marks.act(act);
        }
        marks
    }

    /// What `act` leaves on the floor.
    fn act(&mut self, act: &Act) {
        for h in act.does.iter().filter(|h| h.path.len() > 1) {
            self.scrapes.push((h.path.clone(), h.t, slides(h, self.beat)));
        }
        if act.plays.is_some_and(Slot::special)
            && let Some(sq) = struck_at(act)
        {
            self.marks.push((sq, act.t_one, act.who));
        }
    }

    /// How much of the marks is left at `t`: all of it until the last bar, then fading to none over its first beat; or
    /// until the K.O., gone as the camera closes in on the winners.
    fn kept(&self, t: f64) -> f64 {
        let swept = self.swept.map_or(0.0, |(from, long)| seg(t, from, from + long));
        (1.0 - seg(t, self.last, self.last + CLEAN_BEATS * self.beat)) * (1.0 - swept)
    }

    /// How strong special mark `i` is at `t`, 1 at most: it keeps [`KEPT`] of its strength as each newer mark
    /// lands, never under [`FADED`].
    fn mark_strength(&self, i: usize, t: f64) -> f64 {
        let newer = self.marks.iter().skip(i + 1).filter(|m| t >= m.1);
        let kept = newer.fold(1.0, |k, m| k * (1.0 - (1.0 - KEPT) * seg(t, m.1, m.1 + 0.4)));
        kept.max(FADED)
    }

    /// The marks on the stage's `sheet` at `t`, under the fighters and lit as the boards are; `colors` by fighter.
    pub fn draw(&self, sheet: &mut Sheet, t: f64, colors: &[V3]) {
        let kept = self.kept(t);
        if kept <= 0.0 {
            return;
        }
        // the specials' marks, under the scrapes
        for (i, &(sq, t0, f)) in self.marks.iter().enumerate().filter(|(_, m)| t >= m.1) {
            let a = seg(t, t0, t0 + 0.4) * self.mark_strength(i, t) * kept;
            let col = colors.get(f).copied().unwrap_or([200.0; 3]);
            burnt(sheet, self.mid(sq), col, a, i as u64 * 7 + 3);
        }
        for (i, (path, t0, slide)) in self.scrapes.iter().enumerate().filter(|(_, s)| t >= s.1) {
            let newer = self.scrapes.iter().skip(i + 1).filter(|s| t >= s.1).count().min(20) as i32;
            let worn = (0..newer).fold(1.0f64, |k, _| k * 0.84).max(0.22);
            self.scrape(sheet, path, ease_out(seg(t, *t0, t0 + slide)), worn * kept, i as u64);
        }
    }

    /// The middle of square `q`.
    fn mid(&self, q: Sq) -> (f64, f64) {
        self.geo.tc(f64::from(q.c), f64::from(q.r))
    }

    /// The scrape a slide leaves along `path`, slid `far` of the way: rubbed boards with scratches in them.
    fn scrape(&self, sheet: &mut Sheet, path: &[Sq], far: f64, a: f64, seed: u64) {
        let (Some(&p), Some(&q)) = (path.first(), path.last()) else {
            return;
        };
        let (p, q) = (self.mid(p), self.mid(q));
        let q = along(p, q, far);
        let l = dmath::hypot(q.0 - p.0, q.1 - p.1);
        if l < 4.0 {
            return;
        }
        let d = ((q.0 - p.0) / l, (q.1 - p.1) / l);
        let at = |u: f64, v: f64| (p.0 + d.0 * u - d.1 * v, p.1 + d.1 * u + d.0 * v);
        let mut pen = sheet.paint();
        for (w, k) in [(30.0, 0.12), (19.0, 0.16)] {
            pen.poly(
                &[
                    at(6.0, -w * 0.5),
                    at(l, -w),
                    at(l + 8.0, 0.0),
                    at(l, w),
                    at(6.0, w * 0.5),
                ],
                [22.0, 17.0, 30.0],
                k * a,
            );
        }
        for i in 0..7u64 {
            let v = (i as f64 - 3.0) * 6.6 + 4.0 * (rnd(seed, i) - 0.5);
            let (u0, u1) = (l * 0.42 * rnd(seed, 20 + i), l * (0.62 + 0.36 * rnd(seed, 40 + i)));
            pen.line(at(u0 + 1.0, v + 1.8), at(u1 + 1.0, v + 1.8), 2.2, INK, 0.45 * a);
            pen.line(at(u0, v), at(u1, v), 1.0 + 1.4 * rnd(seed, 60 + i), SCRATCH, 0.34 * a);
        }
    }
}

/// Where a special's mark goes: where its first hit found somebody, else where its fighter struck from.
fn struck_at(act: &Act) -> Option<Sq> {
    let hit = act.does.first().and_then(|h| h.path.first().copied());
    hit.or_else(|| act.steps.last().map(|s| s.to))
}

/// What a special leaves where it struck: the boards burnt dark in a ragged patch, flecks of the fighter's colour still
/// glowing in it.
fn burnt(sheet: &mut Sheet, at: (f64, f64), col: V3, a: f64, seed: u64) {
    let patch = |r: f64, k: u64| -> Vec<(f64, f64)> {
        (0..28u64)
            .map(|i| {
                let long = if i % 2 == 0 {
                    0.74 + 0.26 * rnd(seed + k, i)
                } else {
                    0.50 + 0.2 * rnd(seed + k, i)
                };
                polar(at, i as f64 * dmath::TAU / 28.0, r * long)
            })
            .collect()
    };
    let mut pen = sheet.paint();
    for (r, k) in [(112.0, 0.16), (86.0, 0.2), (56.0, 0.24)] {
        pen.poly(&patch(r, 0), [17.0, 12.0, 22.0], k * a);
    }
    pen.poly(&patch(44.0, 5), mix(col, INK, 0.45), 0.34 * a);
    for i in 0..22u64 {
        let (an, r) = (i as f64 * 2.4, 14.0 + 88.0 * rnd(seed, 40 + i));
        let p = polar(at, an, r);
        let size = 1.6 + 2.4 * rnd(seed, 70 + i);
        sheet.paint().disc(p, size + 1.6, INK, 0.5 * a);
        sheet.paint().disc(p, size, mix(col, WHITE, 0.3), 0.9 * a);
        sheet.light().disc(p, size, col, 0.4 * a);
    }
}

#[cfg(test)]
mod tests {
    use super::super::cue::{Extras, Hit};
    use super::super::fighters::slide_s;
    use super::*;
    use bf_dive::clock::Clock;
    use bf_dive::stage::StageMap;

    /// A stage with a pit in its middle and a bridge over it.
    fn pit() -> Geo {
        let rows = ["######", "##..##", "##==##", "##..##", "######", "######"];
        Geo::of(&StageMap::parse(&rows).unwrap())
    }

    /// The marks on [`pit`] of a fight in which `acts` happen.
    fn left_by(acts: Vec<Act>) -> FloorMarks {
        let cues = Cues {
            clock: Clock::of_tempo(118.0),
            fighters: Vec::new(),
            acts,
            extras: Extras::default(),
            outs: Vec::new(),
            winner: None,
            victory: None,
        };
        FloorMarks::new(&cues, &pit())
    }

    /// Fighter 0's special at `t`, which hits somebody on the first square of `path` and moves it to the last.
    fn special(sn: u32, t: f64, path: &[(i8, i8)]) -> Act {
        let path = path.iter().map(|&(c, r)| Sq::new(c, r)).collect();
        Act {
            sn,
            who: 0,
            t_start: t - 1.5,
            t_one: t,
            plays: Some(Slot::Lv2),
            steps: Vec::new(),
            does: vec![Hit { t, who: 1, path }],
        }
    }

    #[test]
    fn a_special_leaves_its_mark_where_it_hit_and_a_slide_its_scrape() {
        let marks = left_by(vec![
            special(1, 10.0, &[(0, 4), (1, 4), (2, 4)]),
            special(2, 12.0, &[(1, 1)]),
        ]);
        let slid = [(0, 4), (1, 4), (2, 4)].map(|(c, r)| Sq::new(c, r)).to_vec();
        assert_eq!(marks.scrapes, [(slid, 10.0, slide_s(3, marks.beat))]);
        let spots: Vec<_> = marks.marks.iter().map(|m| (m.0.c, m.0.r)).collect();
        assert_eq!(spots, [(0, 4), (1, 1)]);
    }

    /// The specials' marks stay to the end, but each fades as newer ones land, so a fight full of specials does not cover
    /// the stage and the winner's close-up with them.
    #[test]
    fn older_special_marks_fade_but_stay() {
        let acts = (0..6).map(|i| special(i, 10.0 + 2.0 * f64::from(i), &[(1, 1)]));
        let marks = left_by(acts.collect());
        assert_eq!(marks.mark_strength(0, 11.9), 1.0, "alone, at full strength");
        assert_eq!(marks.mark_strength(5, 60.0), 1.0, "the newest at full strength");
        assert_eq!(marks.mark_strength(0, 60.0), FADED);
        assert!(marks.mark_strength(4, 60.0) > marks.mark_strength(3, 60.0));
    }

    /// Over the last bar everything the fight did to the floor fades away, so the stage behind the returning line-up card is
    /// the first frame's clean stage.
    #[test]
    fn the_stage_is_clean_again_by_the_last_bar() {
        let marks = left_by(vec![special(1, 20.0, &[(4, 1), (4, 0)])]);
        let boards = Sheet::boards(&marks.geo);
        let marked = |t: f64| {
            let mut sheet = boards.clone();
            marks.draw(&mut sheet, t, &[]);
            sheet != boards
        };
        assert!(!marked(19.9) && marked(20.5) && marked(marks.last - 0.01));
        for t in [marks.last + marks.beat, 60.99] {
            assert!(!marked(t), "at {t:.2}");
        }
    }
}
