//! What sits on the screen over the page through the match (design 6.2, TB2, TU1, CO2, KO1): the top bar, the beat
//! dots, the damage numbers and the K.O.
//!
//! - The top bar (rows 100 to 146): a light plate a side, side A's on the left, each with its colour on its outer
//!   edge: the side's name; its total HP beside a bar per ball, in its colour, the piece a hit took staying light for
//!   a moment as it drains; the shooter's bar edged red through its turn; its LV2, LV3 and LOW pills, lit while that
//!   special is ready (LV2 and LV3 from 0:12 and 0:24 until fired, then again once the side has played a turn
//!   without it; LOW while the side is under 250 HP and has not fired it; none from the K.O. on). At the K.O. the
//!   losing side's bars break.
//! - Eight beat dots under it count the turn's two bars, a dot a beat: the beat now filled, the fifth (the one) red.
//!   Hidden on the line-up and from the K.O. on.
//! - A damage number jumps off each ball a hit took HP from, in the hit impact look
//!   ([`crate::bold::hits::draw_number`]): sized by its damage among the match's own (two, three or four font pixels a
//!   pixel) and by the number size slider, a size up for its first two frames; friendly fire's in red. A newer number
//!   on the same ball sends the older away. They run on the video's time, so the one's number lands while the hit stop
//!   holds the picture.
//! - The K.O.: the finishing blow's number slams in big and gold with an ink edge, and stands for 40 frames (gone by
//!   the winner card at the latest).
//!
//! Words are ink on a light plate, or white with an ink edge; every word and plate is filed in the draw log, inside
//! the safe zone. A part of the screen that comes and goes fades as one [`layer`]; that and the small drawing helpers
//! here serve the cards and the mini-map too.

use bf_barfight::kit::Level;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side};
use bf_core::dmath;

use super::balls::drawn_r;
use super::looks::INK_COL;
use super::{BarPicture, camera};
use crate::bold::hits::{self, draw_number, shown, sized};
use crate::bold::{GOLD, ease_out, opening, pale, px};
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS};
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

/// The top bar's rows.
pub(crate) const TOP: (i32, i32) = (100, 146);
/// Each side's plate across: side A's, side B's.
const PLATES: [(i32, i32); 2] = [(20, 176), (184, 340)];
/// The widest a side's total may be (four digits at two font pixels a pixel), and the room round the plate's words.
const TOTAL_W: i32 = 46;
const PAD: i32 = 8;
/// The bars' rows, and the gap between two bars.
const BARS_Y: (i32, i32) = (116, 128);
const BAR_GAP: f64 = 3.0;
/// The pills' row, and a pill's size.
const PILLS_Y: i32 = 133;
const PILL: (i32, i32) = (23, 11);
/// The beat dots' plate, the middle of their row and how far apart they are.
pub(crate) const DOTS: [i32; 4] = [124, 149, 236, 165];
const DOTS_Y: f64 = 157.0;
const DOTS_STEP: f64 = 13.0;
/// The first row of the screen clear of the top bar and the beat dots, a little under the dots: the highest a damage
/// number's box stands, and the top of the part of the screen the camera frames what it shows into (ruling R41).
pub(crate) const UNDER_DOTS: i32 = DOTS[3] + 3;
/// The light plates.
pub(crate) const PLATE: V3 = [252.0, 249.0, 241.0];
/// The screen's red: the shooter's edge and the one's dot.
pub(crate) const RED: V3 = [255.0, 59.0, 48.0];
/// A frame of the series' 30 fps: the numbers' clock (60 fps shows the same).
const F: f64 = 1.0 / 30.0;
/// How long a number shows, and fades at its end; how long an older one takes to go when a newer comes on its ball.
const NUM_LIFE: f64 = 20.0 * F;
const NUM_FADE: f64 = 6.0 * F;
const GIVE_WAY: f64 = 3.0 * F;
/// How long the K.O. number shows at most, and fades at its end; the top of its box.
const KO_LIFE: f64 = 40.0 * F;
const KO_FADE: f64 = 8.0 * F;
const KO_TOP: f64 = 186.0;
/// How long the losing side's bars take to break, and a hit's piece of a bar to drain.
const BREAK_S: f64 = 0.6;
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

/// The pixels `x0..x1`, `y0..y1` mixed toward `col` at strength `a`.
pub(crate) fn rect<S: px::Surface + ?Sized>(s: &mut S, [x0, y0, x1, y1]: [i32; 4], col: V3, a: f64) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.mix(x, y, col, a);
        }
    }
}

/// A plate filling `x0..x1`, `y0..y1` with `fill`, inside an ink edge a pixel wide.
pub(crate) fn plate<S: px::Surface + ?Sized>(s: &mut S, [x0, y0, x1, y1]: [i32; 4], fill: V3) {
    rect(s, [x0, y0, x1, y1], INK_COL, 1.0);
    rect(s, [x0 + 1, y0 + 1, x1 - 1, y1 - 1], fill, 1.0);
}

/// `text` in the 5 x 7 font (with the `@` and `_` handles need, [`opening::mask`]), `scale` pixels a font pixel, its
/// top left at (`x`, `y`), in `col` at strength `a`; its box.
pub(crate) fn words<S: px::Surface + ?Sized>(
    s: &mut S,
    text: &str,
    scale: u32,
    (x, y): (i32, i32),
    col: V3,
    a: f64,
) -> [i32; 4] {
    let m = opening::mask(text, scale);
    for my in 0..m.h {
        for (mx, &on) in m.row(my).iter().enumerate() {
            if on != 0 {
                s.mix(x + mx as i32, y + my as i32, col, a);
            }
        }
    }
    [x, y, x + m.w as i32, y + m.h as i32]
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

/// The K.O. blow: when it lands, its number, the side it beat and until when it shows.
struct Ko {
    t: f64,
    value: i64,
    loser: Side,
    until: f64,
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
    /// Each turn: when it aims, when it ends and its shooter.
    turns: Vec<(f64, f64, Option<usize>)>,
}

impl Hud {
    /// The screen's reading of the match `m`, the K.O. number showing at most until `ko_until` (the winner card).
    pub(crate) fn new(m: &Match, ko_until: f64) -> Hud {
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
                if let StatusKind::Healed(given) = st.what {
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
        let ko = (m.t_ko.zip(m.ko_turn).zip(m.winner)).and_then(|((t_ko, n), winner)| {
            let turn = m.turns.iter().find(|turn| turn.n == n)?;
            let h = turn.hits.iter().rev().find(|h| h.popped && h.t == t_ko)?;
            Some((
                h,
                Ko {
                    t: t_ko,
                    value: shown(h.damage, 1.0),
                    loser: winner.other(),
                    until: ko_until.min(t_ko + KO_LIFE),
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
                value: shown(h.damage, 1.0),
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
            turns: m.turns.iter().map(|turn| (turn.t_aim, turn.t_end, turn.ball)).collect(),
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

    /// Whether the side's special of `level` is ready at `t` (its pill lit): never from the K.O. on.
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

    /// The turn on at `t`: when it aims, when it ends and its shooter.
    fn turn_at(&self, t: f64) -> Option<(f64, f64, Option<usize>)> {
        self.turns.iter().copied().find(|&(t0, t1, _)| t0 <= t && t < t1)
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

    /// The K.O. number at `t`: the finishing blow's, slamming in big and shaking for a moment, gold with an ink edge,
    /// over the middle of the screen under the top bar; it fades as its time ends.
    pub(crate) fn ko(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let Some(ko) = &self.ko else {
            return;
        };
        let u = t - ko.t;
        if u < 0.0 || t >= ko.until {
            return;
        }
        let a = ((ko.until - t) / KO_FADE).clamp(0.0, 1.0);
        let frames = (u / F + 1e-6).floor() as i64;
        let sc = if u < 3.0 * F { 9 - frames.clamp(0, 3) as u32 } else { 6 };
        let jx = match (u < 8.0 * F, frames % 2 == 1) {
            (true, true) => 3.0,
            (true, false) => -3.0,
            _ => 0.0,
        };
        let text = format!("-{}", ko.value);
        let (x0, y0, x1, y1) = hits::text_ex(
            &mut Faded { img: &mut *img, a },
            &text,
            180.0 + jx,
            KO_TOP,
            sc,
            GOLD,
            INK_COL,
            None,
            1.0,
        );
        log.note(
            x0 as i32,
            y0 as i32,
            x1 as i32,
            y1 as i32,
            Kind::Label,
            &format!("K.O. {text}"),
        );
    }

    /// The top bar at `t`, at strength `a`.
    pub(crate) fn top_bar(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, a: f64) {
        // the plates, and the broken bars' pieces falling under them
        let region = [PLATES[0].0, TOP.0, PLATES[1].1, TOP.1 + 40];
        layer(img, a, region, |img| self.top_bar_whole(img, log, pic, t));
    }

    /// The top bar at `t` at full strength on `f`.
    fn top_bar_whole(&self, f: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let m = &pic.m;
        let shooter = self.turn_at(t).and_then(|turn| turn.2);
        for (s, side) in [Side::A, Side::B].into_iter().enumerate() {
            let (x0, x1) = PLATES[s];
            let (y0, y1) = TOP;
            let col = pic.art.colors[s].map(f64::from);
            plate(f, [x0, y0, x1, y1], PLATE);
            rect(
                f,
                if s == 0 {
                    [x0 + 1, y0 + 1, x0 + 5, y1 - 1]
                } else {
                    [x1 - 5, y0 + 1, x1 - 1, y1 - 1]
                },
                col,
                1.0,
            );
            // flush to the plate's outer side, past its colour edge
            let at = |w: i32| if s == 0 { x0 + PAD } else { x1 - PAD - w };
            let (name, _) = opening::fit(&opening::clean(&pic.art.names[s], 40), x1 - x0 - 2 * PAD, &[1]);
            let b = words(f, &name, 1, (at(opening::width(&name, 1)), y0 + 4), INK_COL, 1.0);
            note(log, b, Kind::Label, &name);
            let total: f64 = self.team[s].iter().map(|&i| self.hp(m, i, t)).sum();
            let shown_total = shown_hp(total).to_string();
            let b = words(
                f,
                &shown_total,
                2,
                (at(opening::width(&shown_total, 2)), y0 + 15),
                INK_COL,
                1.0,
            );
            note(log, b, Kind::Label, &shown_total);
            self.bars(f, pic, s, side, t, shooter);
            for (k, (level, word)) in [(Level::Lv2, "LV2"), (Level::Lv3, "LV3"), (Level::Low, "LOW")]
                .into_iter()
                .enumerate()
            {
                let step = PILL.0 + 3;
                let px0 = if s == 0 {
                    x0 + PAD + k as i32 * step
                } else {
                    x1 - PAD - (3 - k as i32) * step + 3
                };
                let pill = [px0, PILLS_Y, px0 + PILL.0, PILLS_Y + PILL.1];
                let lit = self.ready(m, side, level, t);
                if lit {
                    plate(f, pill, col);
                } else {
                    rect(f, pill, INK_COL, 0.25);
                    rect(f, [pill[0] + 1, pill[1] + 1, pill[2] - 1, pill[3] - 1], PLATE, 1.0);
                }
                let b = words(f, word, 1, (px0 + 3, PILLS_Y + 2), INK_COL, if lit { 1.0 } else { 0.3 });
                note(log, b, Kind::Label, word);
            }
            note(log, [x0, y0, x1, y1], Kind::Panel, &format!("top bar {name}"));
        }
    }

    /// Side `s`'s bars at `t` on `f`, the shooter's edged red; at the K.O. the loser's break and are gone.
    fn bars(&self, f: &mut Rgb8, pic: &BarPicture, s: usize, side: Side, t: f64, shooter: Option<usize>) {
        let m = &pic.m;
        let (x0, x1) = PLATES[s];
        let (lo, hi) = if s == 0 {
            (x0 + PAD + TOTAL_W + 6, x1 - 6)
        } else {
            (x0 + 6, x1 - PAD - TOTAL_W - 6)
        };
        let n = self.team[s].len().max(1) as f64;
        let bw = (f64::from(hi - lo) - BAR_GAP * (n - 1.0)) / n;
        let col = pic.art.colors[s].map(f64::from);
        let trough = [0, 1, 2].map(|k| PLATE[k] + (INK_COL[k] - PLATE[k]) * 0.18);
        let broke = self
            .ko
            .as_ref()
            .filter(|ko| ko.loser == side && t >= ko.t)
            .map(|ko| t - ko.t);
        for (k, &ball) in self.team[s].iter().enumerate() {
            // ball 1 on the plate's outer side
            let bx = if s == 0 {
                f64::from(lo) + k as f64 * (bw + BAR_GAP)
            } else {
                f64::from(hi) - (k as f64 + 1.0) * bw - k as f64 * BAR_GAP
            };
            let (y0, y1) = (f64::from(BARS_Y.0), f64::from(BARS_Y.1));
            if let Some(since) = broke {
                if since < BREAK_S {
                    shatter(f, (bx, y0, bx + bw, y1), trough, since / BREAK_S, k);
                }
                continue;
            }
            let hp0 = m.balls[ball].hp0.max(1e-9);
            let hp = self.hp(m, ball, t) / hp0;
            let lost = (self.draining(ball, t) / hp0).min(1.0 - hp);
            let r = |u0: f64, u1: f64| -> [i32; 4] {
                // filled from the bar's outer end
                let (a, b) = if s == 0 {
                    (bx + bw * u0, bx + bw * u1)
                } else {
                    (bx + bw * (1.0 - u1), bx + bw * (1.0 - u0))
                };
                [a.round() as i32, y0 as i32, b.round() as i32, y1 as i32]
            };
            let whole = r(0.0, 1.0);
            rect(
                f,
                [whole[0] - 1, whole[1] - 1, whole[2] + 1, whole[3] + 1],
                INK_COL,
                1.0,
            );
            rect(f, whole, trough, 1.0);
            rect(f, r(hp, hp + lost), pale(col), 1.0);
            rect(f, r(0.0, hp), col, 1.0);
            if shooter == Some(ball) {
                // the red edge, two pixels wide outside the ink one
                let [a0, b0, a1, b1] = [whole[0] - 3, whole[1] - 3, whole[2] + 3, whole[3] + 3];
                for band in [
                    [a0, b0, a1, b0 + 2],
                    [a0, b1 - 2, a1, b1],
                    [a0, b0 + 2, a0 + 2, b1 - 2],
                    [a1 - 2, b0 + 2, a1, b1 - 2],
                ] {
                    rect(f, band, RED, 1.0);
                }
            }
        }
    }

    /// The beat dots at `t`, at strength `a`: the turn now's eight beats, the beat now filled and the fifth red; none
    /// between turns, on the line-up and from the K.O. on.
    pub(crate) fn dots(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, a: f64) {
        let Some((t0, t1, _)) = self.turn_at(t) else {
            return;
        };
        if a <= 0.0 || self.ko.as_ref().is_some_and(|ko| t >= ko.t) {
            return;
        }
        let beat = (t1 - t0) / 8.0;
        let now = ((t - t0) / beat).floor() as i64;
        layer(img, a, DOTS, |f| {
            plate(f, DOTS, PLATE);
            for k in 0..8 {
                let c = (180.0 + (k as f64 - 3.5) * DOTS_STEP, DOTS_Y);
                let col = if k == 4 { RED } else { INK_COL };
                if k == now {
                    px::disc(f, c, 4.0, col, 1.0);
                } else {
                    px::ring(f, c, 3.5, 1.5, col, 1.0);
                }
            }
        });
        note(log, DOTS, Kind::Panel, "beat dots");
    }
}

/// A bar `(x0, y0, x1, y1)` breaking as `u` runs from 0 to 1: three pieces falling, turning and fading, the `k`th
/// bar's turning its own way.
fn shatter(f: &mut Rgb8, (x0, y0, x1, y1): (f64, f64, f64, f64), col: V3, u: f64, k: usize) {
    let w = (x1 - x0) / 3.0;
    for i in 0..3 {
        let side = i as f64 - 1.0;
        let (cx, cy) = (
            x0 + w * (i as f64 + 0.5) + side * 10.0 * u,
            (y0 + y1) / 2.0 + 30.0 * u * u,
        );
        let turn = (side + if k.is_multiple_of(2) { 0.5 } else { -0.5 }) * 1.2 * u;
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let (hw, hh) = (w / 2.0 - 0.5, (y1 - y0) / 2.0);
        let corners: Vec<(f64, f64)> = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
            .iter()
            .map(|&(dx, dy)| (cx + dx * c - dy * s, cy + dx * s + dy * c))
            .collect();
        px::ink_poly(f, &corners, col, 1.0 - u);
    }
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
