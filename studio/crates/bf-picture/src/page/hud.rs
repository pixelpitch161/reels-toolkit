//! What sits on the screen over the page through the match (design 6.2, TB2, TU1, CO2, KO1): the top bar, the beat
//! dots, the damage numbers and the K.O.
//!
//! - The top bar (rows 100 to 146): an ink panel a side, side A's on the left, each with its colour lit on its outer
//!   edge: the side's name in it; its total HP beside a bar per ball, in its colour, the piece a hit took staying light
//!   for a moment as it drains, the whole bar hot at a quarter of the ball's HP or less and cracked once it has popped;
//!   the shooter's bar edged in lit red through its turn, until the K.O.; its LV2, LV3 and LOW pills, lit while that
//!   special is ready (LV2 and LV3 from 0:12 and 0:24 until fired, then again once the side has played a turn
//!   without it; LOW while the side is under 250 HP and has not fired it; none from the K.O. on), and glowing in a
//!   cream box while the side fires it. At the K.O. the bars the blow emptied break; those empty before stay as they
//!   are, cracked and dark.
//! - Eight beat dots under it count the turn's two bars, a dot a beat: the beat now lit, the others hollow, the fifth
//!   (the one) red. Hidden on the line-up and from the K.O. on.
//! - A damage number jumps off each ball a hit took HP from, in the hit impact look
//!   ([`crate::bold::hits::draw_number`]): sized by its damage among the match's own (two, three or four font pixels a
//!   pixel) and by the number size slider, a size up for its first two frames; friendly fire's in red. A newer number
//!   on the same ball sends the older away. They run on the video's time, so the one's number lands while the hit stop
//!   holds the picture.
//! - The K.O.: K.O.! slams in in gold poster letters over the ball that goes, and on the next beat under it, as big as
//!   the blow was, its number.
//!
//! It is drawn at Boxing's quality with the parts of [`super::skin`]: words outlined on ink panels the page shows dark
//! through, a side's colour lifted so a near-black side reads. Every word and panel is filed in the draw log, inside
//! the safe zone. A part of the screen that comes and goes fades as one [`layer`]; that and the small drawing helpers
//! here serve the cards too.

use bf_barfight::kit::Level;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side};
use bf_core::dmath;

use super::balls::drawn_r;
use super::letters::{KO_GOLD, Poster};
use super::lit::lifted;
use super::paint::{self, Ink, Letters, Stand};
use super::skin::{self, RED, rect};
use super::{BarPicture, camera};
use crate::bold::hits::{self, draw_number, shown, sized};
use crate::bold::{self, ease_out, opening, px};
use crate::boxlook::text::OUTLINE;
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS, ease};
use crate::img::Rgb8;
use crate::ui::{self, DrawLog, Kind};

/// The top bar's rows.
pub(crate) const TOP: (i32, i32) = (100, 146);
/// Each side's panel across: side A's, side B's.
const PLATES: [(i32, i32); 2] = [(20, 176), (184, 340)];
/// How much of the page shows through the screen's panels.
pub(crate) const SEE: f64 = 0.22;
/// The widest a side's total may be (four digits at two font pixels a pixel), and the room round the panel's words.
const TOTAL_W: i32 = 46;
const PAD: i32 = 8;
/// The bars' rows, and the gap between two bars.
const BARS_Y: (i32, i32) = (116, 128);
const BAR_GAP: f64 = 3.0;
/// The pills' row, a pill's size, and how lit a ready one is (an active one is all lit).
const PILLS_Y: i32 = 133;
const PILL: (i32, i32) = (23, 11);
const READY: f64 = 0.85;
/// How far an active pill's colour is lit toward white.
const ACTIVE_LIT: f64 = 0.18;
/// The light round the shooter's bar and round an active pill: how far it reaches and how strong it is.
const SHOOTER_GLOW: (f64, f64) = (11.0, 0.25);
const ACTIVE_GLOW: (f64, f64) = (11.0, 0.35);
/// The light line on the top of the shooter's red edge.
const RED_LIT: V3 = [255.0, 170.0, 150.0];
/// The beat dots' panel, the middle of their row and how far apart they are.
pub(crate) const DOTS: [i32; 4] = [124, 149, 236, 165];
const DOTS_Y: f64 = 157.0;
const DOTS_STEP: f64 = 13.0;
/// The first row of the screen clear of the top bar and the beat dots, a little under the dots: the highest a damage
/// number's box stands, and the top of the part of the screen the camera frames what it shows into (ruling R41).
pub(crate) const UNDER_DOTS: i32 = DOTS[3] + 3;
/// A frame of the series' 30 fps: the numbers' clock (60 fps shows the same).
const F: f64 = 1.0 / 30.0;
/// How long a number shows, and fades at its end; how long an older one takes to go when a newer comes on its ball.
const NUM_LIFE: f64 = 20.0 * F;
const NUM_FADE: f64 = 6.0 * F;
const GIVE_WAY: f64 = 3.0 * F;
/// K.O.!: its letters and its middle; from how much bigger it slams in and how long that takes; and its punch on every
/// beat after the first.
const KO: Poster = Poster {
    size: 113.0,
    wide: 0.86,
    gap: 5,
    arc: 0.0,
    depth: 8,
    turn: -0.06,
    tones: KO_GOLD,
};
const KO_AT: (f64, f64) = (184.0, 230.0);
const KO_SLAMS: (f64, f64) = (0.75, 0.10);
const KO_PUNCH: (f64, f64) = (0.05, 0.07);
/// The blow's number under it: its middle, its letters' size, on which beat after the blow it comes, and from how much
/// bigger.
const KO_NUMBER: ((f64, f64), u32, f64, f64) = ((176.0, 404.0), 6, 1.0, 0.7);
/// How many beats before the winners' headline the two leave, how long that takes, and how far the word flies up and
/// the number down.
const KO_LEAVES: (f64, f64, (f64, f64)) = (0.7, 0.45, (330.0, 260.0));
/// How hard the K.O. shakes the picture, in pixels.
const KO_SHAKE: f64 = 8.0;
/// How long the bars the K.O. blow emptied take to break, how long their pieces are white-hot and how long they fade at
/// the end, about how wide a piece is, and how far off the bars they fly at the most (up, down and to each side).
const BREAK_S: f64 = 0.6;
const BREAK_HOT: f64 = 3.0 * F;
const BREAK_FADE: f64 = 8.0 * F;
const PIECE_W: f64 = 7.5;
const PIECES: (i32, i32, i32) = (22, 80, 30);
/// How long a hit's piece of a bar takes to drain.
const DRAIN_S: f64 = 0.4;

/// The screen frame drawn on at strength `a`: every mix and every light `a` times as strong, so a whole part of the
/// screen fades as one.
pub(crate) struct Faded<'a> {
    pub(crate) img: &'a mut Rgb8,
    pub(crate) a: f64,
}

impl px::Surface for Faded<'_> {
    fn size(&self) -> (usize, usize) {
        px::Surface::size(&*self.img)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.img.mix(x, y, col, a * self.a);
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.img.add(x, y, col, a * self.a);
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        self.img.dim(x, y, 1.0 - (1.0 - k) * self.a);
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        self.img.grey(x, y, k * self.a);
    }
}

/// Draws `draw` on the screen frame `img` as one layer at strength `a`: straight on it at full strength; else on a
/// copy, whose pixels in `region` are then mixed into `img` at `a`, so a part of the screen fades as a whole (no ink
/// under a plate showing through it as it comes and goes).
pub(crate) fn layer(img: &mut Rgb8, a: f64, region: [i32; 4], draw: impl FnOnce(&mut Rgb8)) {
    if a >= 1.0 {
        draw(img);
        return;
    }
    if a <= 0.0 {
        return;
    }
    let mut top = img.clone();
    draw(&mut top);
    let (w, h) = (img.w as i32, img.h as i32);
    for y in region[1].max(0)..region[3].min(h) {
        for x in region[0].max(0)..region[2].min(w) {
            let (c, under) = (top.px(x as usize, y as usize), img.px(x as usize, y as usize));
            if c != under {
                let c = [c[0], c[1], c[2]].map(f64::from);
                px::Surface::mix(img, x, y, c, a);
            }
        }
    }
}

/// Files the box `b` in `log` as `kind`, named `info`.
pub(crate) fn note(log: &mut DrawLog, [x0, y0, x1, y1]: [i32; 4], kind: Kind, info: &str) {
    log.note(x0, y0, x1, y1, kind, info);
}

/// Where the damage number off the ball standing at the page point (`x`, `y`) hangs from on the screen through the
/// camera `view`: the middle of its foot as it jumps off, 4 pixels over the ball as it is drawn ([`drawn_r`]), before
/// the safe zone's edges move it. It rises from there.
pub(crate) fn number_foot(view: (f64, f64, f64), x: f64, y: f64) -> (f64, f64) {
    let (bx, by) = camera::to_screen(view, x, y);
    (bx, by - drawn_r(view.2) - 4.0)
}

/// Where the HP bar of the `k`th of side `s`'s `n` balls is on its panel, ball 1's on the panel's outer side (its frame
/// is a pixel round it).
pub(crate) fn bar_box(s: usize, k: usize, n: usize) -> [i32; 4] {
    let (x0, x1) = PLATES[s];
    let (lo, hi) = if s == 0 {
        (x0 + PAD + TOTAL_W + 6, x1 - 6)
    } else {
        (x0 + 6, x1 - PAD - TOTAL_W - 6)
    };
    let (k, n) = (k as f64, n.max(1) as f64);
    let bw = (f64::from(hi - lo) - BAR_GAP * (n - 1.0)) / n;
    let bx = if s == 0 {
        f64::from(lo) + k * (bw + BAR_GAP)
    } else {
        f64::from(hi) - (k + 1.0) * bw - k * BAR_GAP
    };
    [bx.round() as i32, BARS_Y.0, (bx + bw).round() as i32, BARS_Y.1]
}

/// What the blow `h` was worth, in HP: the number a pop shows is never what little the ball had left.
fn worth(h: &bf_barfight::Hit) -> f64 {
    h.damage
}

/// A side's HP as its total shows it: whole, and never 0 while it has any.
fn shown_hp(hp: f64) -> i64 {
    if hp <= 0.0 { 0 } else { (hp.round() as i64).max(1) }
}

/// A change of a ball's HP: when, which ball, by how much (a hit's damage less, a heal's more), and whether the hit
/// popped it (to 0 exactly, whatever the sum comes to).
struct Change {
    t: f64,
    ball: usize,
    by: f64,
    pops: bool,
}

/// A damage number: a hit that took HP from a ball.
struct Num {
    t: f64,
    ball: usize,
    value: i64,
    hitter: Side,
    friendly: bool,
    /// Its size, in font pixels a pixel, before the slider: 2, 3 or 4 by its damage among the match's.
    base: u32,
}

/// The K.O. blow: when it lands, what it was worth, who struck it and the balls it popped (the beaten side's last).
struct Ko {
    t: f64,
    value: i64,
    hitter: Side,
    popped: Vec<usize>,
}

/// A turn as the screen reads it: when it aims and when it ends, its shooter, and the special it fires (whose, and of
/// which level).
struct TurnOn {
    t_aim: f64,
    t_end: f64,
    ball: Option<usize>,
    fires: Option<(Side, Level)>,
}

/// How one of a side's pills shows ([`Hud::pill`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pill {
    /// Its special is not ready: dark.
    Locked,
    /// Its special is ready: lit.
    Ready,
    /// The side is firing it: lit, glowing, in a cream box.
    Active,
}

/// What the screen shows of the match while it is on, worked out from the record once.
pub(crate) struct Hud {
    /// Each side's balls, in their order.
    team: [Vec<usize>; 2],
    /// Every change of a ball's HP, in time order.
    changes: Vec<Change>,
    /// When each side's LV2 and LV3 are ready: from, until.
    ready: [[Vec<(f64, f64)>; 2]; 2],
    /// When each side fired its low special, if it did.
    low_fired: [Option<f64>; 2],
    nums: Vec<Num>,
    ko: Option<Ko>,
    /// The turns, in order.
    turns: Vec<TurnOn>,
}

impl Hud {
    /// The screen's reading of the match `m`.
    pub(crate) fn new(m: &Match) -> Hud {
        let team = [Side::A, Side::B].map(|side| {
            let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
            balls.sort_by_key(|&i| m.balls[i].idx);
            balls
        });
        let mut changes = Vec::new();
        for turn in &m.turns {
            changes.extend((turn.hits.iter()).filter(|h| h.damage > 0.0).map(|h| Change {
                t: h.t,
                ball: h.ball,
                by: -h.damage,
                pops: h.popped,
            }));
            for st in &turn.status {
                if let StatusKind::Healed(given) | StatusKind::Returned(given) = st.what {
                    changes.push(Change {
                        t: st.t,
                        ball: st.ball,
                        by: given,
                        pops: false,
                    });
                }
            }
        }
        // a stable sort: changes at one time keep the record's order
        changes.sort_by(|a, b| a.t.total_cmp(&b.t));
        // the finishing blow: the hit that popped the loser's last ball
        let ko = (m.t_ko.zip(m.ko_turn)).and_then(|(t_ko, n)| {
            let turn = m.turns.iter().find(|turn| turn.n == n)?;
            let pops = || turn.hits.iter().filter(|h| h.popped && h.t == t_ko);
            let h = pops().next_back()?;
            // all the turn's blows on that ball together: the K.O. is as big as what brought it
            let worth: f64 = (turn.hits.iter())
                .filter(|o| o.ball == h.ball && o.by == h.by)
                .map(worth)
                .sum();
            Some((
                h,
                Ko {
                    t: t_ko,
                    value: shown(worth, 1.0),
                    hitter: m.balls[h.by].side,
                    popped: pops().map(|h| h.ball).collect(),
                },
            ))
        });
        let ko_hit = ko.as_ref().map(|(h, _)| *h);
        // every other hit that took HP, sized among them: the lightest third small, the heaviest third big
        let hits: Vec<&bf_barfight::Hit> = (m.turns.iter().flat_map(|turn| &turn.hits))
            .filter(|h| h.damage > 0.0 && !ko_hit.is_some_and(|k| std::ptr::eq(k, *h)))
            .collect();
        let mut sorted: Vec<f64> = hits.iter().map(|h| h.damage).collect();
        sorted.sort_by(f64::total_cmp);
        let cut = |k: usize| sorted.get(k * sorted.len() / 3).copied().unwrap_or(0.0);
        let (light, heavy) = (cut(1), cut(2));
        let mut nums: Vec<Num> = hits
            .iter()
            .map(|h| Num {
                t: h.t,
                ball: h.ball,
                value: shown(worth(h), 1.0),
                hitter: m.balls[h.by].side,
                friendly: h.friendly,
                base: if h.damage < light {
                    2
                } else if h.damage > heavy {
                    4
                } else {
                    3
                },
            })
            .collect();
        nums.sort_by(|a, b| a.t.total_cmp(&b.t));
        Hud {
            ready: [Side::A, Side::B].map(|side| [Level::Lv2, Level::Lv3].map(|level| ready_spans(m, side, level))),
            low_fired: [Side::A, Side::B].map(|side| {
                (m.turns.iter())
                    .find(|turn| turn.side == side && matches!(turn.play, Play::Special { level: Level::Low, .. }))
                    .map(|turn| turn.t_aim)
            }),
            turns: (m.turns.iter())
                .map(|turn| TurnOn {
                    t_aim: turn.t_aim,
                    t_end: turn.t_end,
                    ball: turn.ball,
                    fires: match turn.play {
                        Play::Special { level, .. } => Some((turn.side, level)),
                        _ => None,
                    },
                })
                .collect(),
            team,
            changes,
            nums,
            ko: ko.map(|(_, k)| k),
        }
    }

    /// The ball's HP at `t`: its changes taken in turn, as the match took them, and 0 once it has popped.
    fn hp(&self, m: &Match, ball: usize, t: f64) -> f64 {
        let hp0 = m.balls[ball].hp0;
        let k = self.changes.partition_point(|c| c.t <= t);
        (self.changes[..k].iter())
            .filter(|c| c.ball == ball)
            .fold(hp0, |hp, c| if c.pops { 0.0 } else { (hp + c.by).clamp(0.0, hp0) })
    }

    /// The HP the ball lost in the last [`DRAIN_S`] before `t`, each hit's piece draining as it ages.
    fn draining(&self, ball: usize, t: f64) -> f64 {
        let k = self.changes.partition_point(|c| c.t <= t);
        (self.changes[..k].iter().rev())
            .take_while(|c| c.t > t - DRAIN_S)
            .filter(|c| c.ball == ball && c.by < 0.0)
            .map(|c| -c.by * (1.0 - (t - c.t) / DRAIN_S))
            .sum()
    }

    /// Whether the side's special of `level` is ready at `t`: never from the K.O. on.
    pub(crate) fn ready(&self, m: &Match, side: Side, level: Level, t: f64) -> bool {
        let s = side.index();
        if self.ko.as_ref().is_some_and(|ko| t >= ko.t) {
            return false;
        }
        match level {
            Level::Lv2 | Level::Lv3 => {
                let spans = &self.ready[s][usize::from(level == Level::Lv3)];
                spans.iter().any(|&(t0, t1)| t0 <= t && t < t1)
            }
            Level::Low => {
                let total: f64 = self.team[s].iter().map(|&i| self.hp(m, i, t)).sum();
                !self.low_fired[s].is_some_and(|t0| t0 <= t) && total > 0.0 && total < bf_barfight::time::LOW_UNDER
            }
        }
    }

    /// How the side's pill of `level` shows at `t`: active through the whole turn that fires that special, whatever its
    /// unlock says (damage that goes off at a turn's aim can bring a side's low special, which it then fires at that
    /// same aim: it is ready at no time before), else as it is ready or not.
    pub(crate) fn pill(&self, m: &Match, side: Side, level: Level, t: f64) -> Pill {
        if self.turn_at(t).is_some_and(|turn| turn.fires == Some((side, level))) {
            Pill::Active
        } else if self.ready(m, side, level, t) {
            Pill::Ready
        } else {
            Pill::Locked
        }
    }

    /// The turn on at `t`.
    fn turn_at(&self, t: f64) -> Option<&TurnOn> {
        self.turns.iter().find(|turn| turn.t_aim <= t && t < turn.t_end)
    }

    /// The damage numbers showing at `t`, through the camera `view`: each over the ball it hit, rising, inside the
    /// safe zone under the beat dots and clear of the apps' buttons.
    pub(crate) fn numbers(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        for (j, n) in self.nums.iter().enumerate() {
            let u = t - n.t;
            if !(0.0..NUM_LIFE).contains(&u) {
                continue;
            }
            let mut a = ((NUM_LIFE - u) / NUM_FADE).clamp(0.0, 1.0);
            // a newer number on the same ball sends this one away
            if let Some(o) = self.nums[j + 1..].iter().find(|o| o.ball == n.ball && o.t <= t) {
                a *= (1.0 - (t - o.t) / GIVE_WAY).clamp(0.0, 1.0);
            }
            if a <= 0.0 {
                continue;
            }
            let sc = sized(n.base, pic.art.number_size) + u32::from(u < 2.0 * F);
            let text = format!("-{}", n.value);
            let (w, h) = hits::text_size(&text, sc);
            // the dark line outside the edge
            let (w, h) = (w + 2.0, h + 2.0);
            let ball = &pic.m.balls[n.ball];
            let (bx, foot) = number_foot(view, ball.x, ball.y);
            let rise = 14.0 * ease_out(u / (7.0 * F)) + 0.4 * u / F;
            let top = (foot - h - rise).clamp(f64::from(UNDER_DOTS), f64::from(SAFE.3) - 2.0 - h);
            let right = if top + h > f64::from(SAFE_BUTTONS.1) {
                SAFE_BUTTONS.0
            } else {
                SAFE.2
            };
            let cx = bx.clamp(f64::from(SAFE.0) + 2.0 + w / 2.0, f64::from(right) - 2.0 - w / 2.0);
            let o = (f64::from(sc) * 0.6).round().max(1.0);
            let hitter = pic.art.colors[n.hitter.index()];
            let size = f64::from(sc) / 3.0;
            draw_number(
                &mut Faded { img: &mut *img, a },
                log,
                cx,
                top + 1.0 + o,
                n.value,
                hitter,
                size,
                n.friendly,
            );
        }
    }

    /// The K.O. at `t`: the word slams in with the blow, on the next beat the blow's number under it, and before the
    /// winners come the one flies up and the other down. Both punch on every beat.
    pub(crate) fn ko(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let Some(ko) = &self.ko else {
            return;
        };
        let u = t - ko.t;
        let beat = pic.m.clock.bar / 4.0;
        let (b, long) = (u / beat, pic.screen.times.ko_lasts() / beat);
        let (before, takes, (up, down)) = KO_LEAVES;
        let gone = ease((b - (long - before)) / takes);
        if u < 0.0 || gone >= 1.0 {
            return;
        }
        let punch = if b >= 1.0 { KO_PUNCH.0 * dmath::exp(-b.fract() * beat / KO_PUNCH.1) } else { 0.0 };
        let slam = if u < KO_SLAMS.1 {
            KO_SLAMS.0 * dmath::pow(1.0 - u / KO_SLAMS.1, 1.4)
        } else {
            0.05 * dmath::exp(-(u - KO_SLAMS.1) / 0.06)
        };
        let word = Poster {
            size: KO.size * (1.0 + slam) * (1.0 + punch),
            ..KO
        };
        let on = word.write(img, "K.O.!", (KO_AT.0, KO_AT.1 - up * gone), 1.0);
        // (on its way out it is not there to be read)
        if gone <= 0.0 {
            note(log, on, Kind::Label, "K.O.!");
        }
        // a K.O. later in its bar leaves less time: its number comes sooner
        let ((x, y), size, comes, big) = KO_NUMBER;
        let v = (b - comes.min(long / 4.0)) * beat;
        if v >= 0.0 {
            let letters = Letters {
                size,
                face: ([255.0, 238.0, 150.0], [255.0, 190.0, 60.0]),
                ink: 3,
                drop: Some(((2, 5), Ink::of(pic.art.colors)[ko.hitter.index()].col)),
                turn: 2.0,
                grow: 1.0 + big * dmath::exp(-v / 0.05) + punch,
            };
            let text = format!("-{}", ko.value);
            let on = letters.write(img, &text, (x, y + down * gone), Stand::Middle, 1.0);
            if gone <= 0.0 {
                note(log, on, Kind::Label, &format!("K.O. {text}"));
            }
        }
        let (dx, dy) = paint::shake(u, KO_SHAKE, 3);
        paint::jolt(img, (dx.round() as i32, dy.round() as i32));
    }

    /// The top bar at `t`, at strength `a`.
    pub(crate) fn top_bar(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, a: f64) {
        // the panels with their shadows, and the broken bars' pieces flying off them
        let (up, down, across) = PIECES;
        let region = [PLATES[0].0 - across, TOP.0 - up, PLATES[1].1 + across, TOP.1 + down];
        layer(img, a, region, |img| self.top_bar_whole(img, log, pic, t));
    }

    /// The top bar at `t` at full strength on `f`.
    fn top_bar_whole(&self, f: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let m = &pic.m;
        let since_ko = self.ko.as_ref().map(|ko| t - ko.t).filter(|&u| u >= 0.0);
        let shooter = (self.turn_at(t).filter(|_| since_ko.is_none())).and_then(|turn| turn.ball);
        // the balls the K.O. blow popped: their bars have broken
        let broken: &[usize] = match &self.ko {
            Some(ko) if since_ko.is_some() => &ko.popped,
            _ => &[],
        };
        for (s, side) in [Side::A, Side::B].into_iter().enumerate() {
            let (x0, x1) = PLATES[s];
            let (y0, y1) = TOP;
            let inside = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
            let col = lifted(pic.art.colors[s].map(f64::from));
            skin::ink_panel(f, [x0, y0, x1, y1], SEE);
            let pills =
                [(0, Level::Lv2, "LV2"), (1, Level::Lv3, "LV3"), (2, Level::Low, "LOW")].map(|(k, level, word)| {
                    let step = PILL.0 + 3;
                    let px0 = if s == 0 {
                        x0 + PAD + k * step
                    } else {
                        x1 - PAD - (3 - k) * step + 3
                    };
                    let b = [px0, PILLS_Y, px0 + PILL.0, PILLS_Y + PILL.1];
                    (b, word, self.pill(m, side, level, t))
                });
            // the light on the panel first, under all that is on it: round the shooter's bar and round an active pill
            let n = self.team[s].len();
            if let Some(k) = self.team[s].iter().position(|&ball| shooter == Some(ball)) {
                let (r, k_glow) = SHOOTER_GLOW;
                skin::halo(f, inside, grown(bar_box(s, k, n), 3), r, RED, k_glow);
            }
            for (b, _, _) in pills.iter().filter(|(_, _, state)| *state == Pill::Active) {
                let (r, k_glow) = ACTIVE_GLOW;
                skin::halo(f, inside, grown(*b, 1), r, col, k_glow);
            }
            let edge = if s == 0 { [x0 + 1, x0 + 5] } else { [x1 - 5, x1 - 1] };
            skin::lit_edge(f, [edge[0], y0 + 1, edge[1], y1 - 1], col);
            // flush to the panel's outer side, past its colour edge
            let at = |w: i32| if s == 0 { x0 + PAD } else { x1 - PAD - w };
            let (name, _) = opening::fit(&opening::clean(&pic.art.names[s], 40), x1 - x0 - 2 * PAD, &[1]);
            let x = at(opening::width(&name, 1));
            ui::label(f, log, &name, x, y0 + 4, skin::written(col), 1, Some(OUTLINE));
            let total: f64 = self.team[s].iter().map(|&i| self.hp(m, i, t)).sum();
            let shown_total = shown_hp(total).to_string();
            let x = at(opening::width(&shown_total, 2));
            ui::label(f, log, &shown_total, x, y0 + 15, skin::CREAM, 2, Some(OUTLINE));
            self.bars(f, m, s, col, t, shooter, broken);
            for (b, word, state) in pills {
                let (ink, edge) = match state {
                    Pill::Locked => {
                        skin::dark_pill(f, b);
                        (skin::LOCKED, OUTLINE)
                    }
                    Pill::Ready => {
                        skin::lit_pill(f, b, col, READY);
                        (skin::HOT, skin::deep(col))
                    }
                    Pill::Active => {
                        // brighter than a ready one, its hue kept
                        skin::lit_pill(f, b, col.map(|v| v + (255.0 - v) * ACTIVE_LIT), 1.0);
                        (skin::HOT, skin::deep(col))
                    }
                };
                ui::label(f, log, word, b[0] + 3, b[1] + 2, ink, 1, Some(edge));
                if state == Pill::Active {
                    skin::band(f, grown(b, 1), 1, skin::HOT.map(f64::from), 0.9);
                }
            }
            note(log, [x0, y0, x1, y1], Kind::Panel, &format!("top bar {name}"));
        }
        // the bars the blow emptied breaking, their pieces over all
        if let Some(since) = since_ko.filter(|&since| since < BREAK_S) {
            for (s, team) in self.team.iter().enumerate() {
                let col = lifted(pic.art.colors[s].map(f64::from));
                for (k, _) in team.iter().enumerate().filter(|(_, ball)| broken.contains(ball)) {
                    shatter(f, bar_box(s, k, team.len()), col, since, k as u64);
                }
            }
        }
    }

    /// Side `s`'s bars at `t` on `f` in its colour `col`, the shooter's edged in lit red; those of the balls `broken`,
    /// which the K.O. blow popped, are empty and cracked at once, what was in them flying off as pieces ([`shatter`]).
    #[allow(clippy::too_many_arguments)]
    fn bars(&self, f: &mut Rgb8, m: &Match, s: usize, col: V3, t: f64, shooter: Option<usize>, broken: &[usize]) {
        let n = self.team[s].len();
        let bar = if s == 0 { skin::hp_bar } else { skin::hp_bar_from_right };
        for (k, &ball) in self.team[s].iter().enumerate() {
            let hp0 = m.balls[ball].hp0.max(1e-9);
            let hp = self.hp(m, ball, t) / hp0;
            let drain = if broken.contains(&ball) {
                0.0
            } else {
                hp + self.draining(ball, t) / hp0
            };
            bar(f, bar_box(s, k, n), hp, drain, col, hp <= 0.0);
        }
        // the shooter's red edge, two pixels wide outside the ink one, over its neighbours' frames
        if let Some(k) = self.team[s].iter().position(|&ball| shooter == Some(ball)) {
            let b = grown(bar_box(s, k, n), 3);
            skin::band(f, b, 2, RED, 1.0);
            rect(f, [b[0] + 1, b[1], b[2] - 1, b[1] + 1], RED_LIT, 1.0);
        }
    }

    /// The beat dots at `t`, at strength `a`: the turn now's eight beats, the beat now lit and the fifth red; none
    /// between turns, on the line-up and from the K.O. on.
    pub(crate) fn dots(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, a: f64) {
        let Some(&TurnOn {
            t_aim: t0, t_end: t1, ..
        }) = self.turn_at(t)
        else {
            return;
        };
        if a <= 0.0 || self.ko.as_ref().is_some_and(|ko| t >= ko.t) {
            return;
        }
        let beat = (t1 - t0) / 8.0;
        let now = ((t - t0) / beat).floor() as i64;
        layer(img, a, shaded(DOTS), |f| {
            skin::ink_panel(f, DOTS, SEE);
            for k in 0..8 {
                let c = (180.0 + (k as f64 - 3.5) * DOTS_STEP, DOTS_Y);
                skin::lit_pip(f, c, k == now, k == 4);
            }
        });
        note(log, DOTS, Kind::Panel, "beat dots");
    }
}

/// The bar `b` breaking, `u` seconds after it broke, as Boxing's loser's bar breaks: its pieces thrown up and out, each
/// at its own speed and turning its own way (`seed` for the bar's own dice), and falling, white-hot at first and then
/// in `col`, faded out by [`BREAK_S`].
fn shatter(f: &mut Rgb8, b: [i32; 4], col: V3, u: f64, seed: u64) {
    let [x0, y0, x1, y1] = b.map(f64::from);
    let n = ((x1 - x0) / PIECE_W).round().max(2.0) as u64;
    let (hw, hh) = ((x1 - x0) / n as f64 / 2.0, (y1 - y0) / 2.0);
    let col = if u < BREAK_HOT { bold::WHITE } else { col };
    let a = ((BREAK_S - u) / BREAK_FADE).clamp(0.0, 1.0);
    // its flight on the 30 fps clock, a moment after the blow
    let fr = (u / F - 2.0).max(0.0);
    for i in 0..n {
        let r = |j: u64| px::rnd(9001 + seed, i * 5 + j);
        let cx = x0 + hw * (2 * i + 1) as f64 + (r(0) - 0.5) * 3.0 * fr;
        let cy = y0 + hh - (2.0 + 3.0 * r(1)) * fr + 0.4 * fr * fr;
        let turn = (r(2) - 0.5) * 0.24 * fr;
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let corners =
            [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(dx, dy)| (cx + dx * c - dy * s, cy + dx * s + dy * c));
        px::ink_poly(f, &corners, col, a);
    }
}

/// The box `b` grown by `by` pixels each way.
fn grown([x0, y0, x1, y1]: [i32; 4], by: i32) -> [i32; 4] {
    [x0 - by, y0 - by, x1 + by, y1 + by]
}

/// The panel `b` with its drop shadow, two pixels down and right: all a panel draws on.
pub(crate) fn shaded([x0, y0, x1, y1]: [i32; 4]) -> [i32; 4] {
    [x0, y0, x1 + 2, y1 + 2]
}

/// When the side's special of `level` (LV2 or LV3) is ready, as spans of time: from its unlock until the side fires
/// it (its turn's aim), then again from the end of the side's next turn (it comes back after a turn without it), and
/// so on.
fn ready_spans(m: &Match, side: Side, level: Level) -> Vec<(f64, f64)> {
    let Some(unlock) = (m.unlocks.iter())
        .find(|u| u.side == side && u.level == level)
        .map(|u| u.t)
    else {
        return Vec::new();
    };
    let own: Vec<&bf_barfight::Turn> = m.turns.iter().filter(|turn| turn.side == side).collect();
    let mut spans = Vec::new();
    let mut from = Some(unlock);
    for (j, turn) in own.iter().enumerate() {
        if matches!(turn.play, Play::Special { level: l, .. } if l == level) {
            if let Some(t0) = from.take() {
                spans.push((t0, turn.t_aim));
            }
            from = own.get(j + 1).map(|next| next.t_end.max(unlock));
        }
    }
    if let Some(t0) = from {
        spans.push((t0, f64::INFINITY));
    }
    spans
}
