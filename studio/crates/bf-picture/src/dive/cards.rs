//! The cards (design 6.2 VS2, VS1, RN2, KO1, KO2, WN2; the kit's `vsCard13`, `card7`, `koWall13`, `photo13`):
//!
//! - the line-up card on bar 1 (the cover frame): both sides with VS and a coin that lands on beat 4 on the side that
//!   starts, the red STAGE DIVE stamp and the requester's comment pinned as boxing's card draws it; a Free For All
//!   lists every fighter in its drawn turn order instead. Each fighter lifts off the card and flies in an arc to its
//!   start square, landing as turn 1 starts. Over the last bar the card comes back and the fighters still on the
//!   stage fly back onto it, so the last frame meets frame 0;
//! - the round card over the dimmed stage for a one on one's round card turn: ROUND 2 or 3 and the score;
//! - the K.O. on the LED wall (in the world): gold, flashing K.O. as the last dive lands, then naming the winners
//!   once the camera has closed in on them;
//! - the team photo plate under the winners' close-up: each winner with the pushes it landed and the fighters it
//!   put out, a star on the one that put out the most; with a request, CALLED IT or NOT TODAY and the end ask.
//!
//! The words are filed in the draw log while they stand still; none is ever outside the safe zone. The LED wall's
//! words are part of the stage, as the specials' takeovers are, and are not filed.

use bf_core::dmath;
use bf_core::fightfile::Opening;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TurnPlay};

use super::banner::{TOP_BAR, clip};
use super::fighters::{Fighters, seg};
use super::hud::{
    Align, BAR_BG, GOLD, INK, Paint, RED, VS_GOLD, WHITE, bump, cut_to, ease, ease_out, note, screen, side_name, write,
};
use super::pen::{Pen, View};
use super::places::Places;
use super::sprites::RequestArt;
use super::stage::{Geo, LED_TOP};
use crate::bold::opening::look::chat_card;
use crate::bold::opening::{OpeningFx, clean, fit, mask, width};
use crate::camera::V3;
use crate::config::{H, SAFE, W};
use crate::img::Rgb8;
use crate::ui::DrawLog;

/// The line-up card's left and right edges.
const CARD_X0: f64 = 24.0;
const CARD_X1: f64 = 336.0;
/// The middles of the two sides' columns on the card.
const COL_X: [f64; 2] = [92.0, 268.0];
/// The card's top.
const CARD_TOP: f64 = TOP_BAR + 4.0;
/// The stamp's tilt.
const STAMP_TILT: f64 = -0.06;
/// The words on the card keep clear of the apps' buttons: below this, no further right than [`BUTTONS_X`].
const BUTTONS_Y: f64 = SAFE_BUTTONS_Y as f64;
const SAFE_BUTTONS_Y: i32 = crate::config::SAFE_BUTTONS.1;
const BUTTONS_X: f64 = crate::config::SAFE_BUTTONS.0 as f64 - 2.0;
/// The team photo's plate: its sides and its foot.
const PHOTO_X0: f64 = 24.0;
const PHOTO_X1: f64 = 296.0;
const PHOTO_FOOT: f64 = SAFE.3 as f64 - 4.0;
const GREY: V3 = [184.0, 182.0, 200.0];
const PALE: V3 = [200.0, 194.0, 224.0];

/// Where everything stands on the line-up card.
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    /// The stamp's middle up and down.
    stamp_y: f64,
    /// The pinned comment, its middle up and down, and its words for the log.
    chat: Option<(OpeningFx, f64, String)>,
    /// The names' top (two sides) or the order's first row's middle (a Free For All).
    names_y: f64,
    /// VS's top, the coin's middle, the starter's line's top.
    vs_y: f64,
    coin_y: f64,
    start_y: f64,
    /// A Free For All's rows: each fighter in turn order and its row's middle.
    rows: Vec<(usize, f64)>,
    /// Each fighter's ball on the card, and the balls' radius.
    spots: Vec<(f64, f64)>,
    r: f64,
    /// The card's foot.
    bottom: f64,
}

/// A winner on the team photo.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Winner {
    pub who: usize,
    /// The pushes it landed on other fighters.
    pub pushes: u32,
    /// The enemies it put out.
    pub put_out: u32,
}

/// The cards over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Cards {
    kind: MatchKind,
    geo: Geo,
    bar: f64,
    beat: f64,
    /// When the last bar starts.
    last: f64,
    /// The K.O., and when the camera has closed in on the winners.
    t_ko: Option<f64>,
    t_close: f64,
    /// The fighters' names, by fighter, and each side's name.
    names: Vec<String>,
    sides: Vec<u8>,
    side_names: Vec<String>,
    /// The side that opens.
    opener: u8,
    layout: Layout,
    /// When each fighter lifts off the card.
    lift: Vec<f64>,
    /// A one on one's round cards: start, end, the round, the score.
    rounds: Vec<(f64, f64, u8, [u8; 2])>,
    /// The winners' side, what the K.O. calls them, and the team photo.
    winner: Option<u8>,
    win_name: String,
    winners: Vec<Winner>,
    /// With a request: CALLED IT or NOT TODAY, and whether the pick won.
    answer: Option<(String, bool)>,
}

/// The end ask on the team photo with a request.
pub(super) const END_ASK: &str = "COMMENT THE NEXT STAGE DIVE";

impl Cards {
    /// The cards of the recorded match `m` on the stage `geo`, with the fighters' `names` and colours, and the
    /// request if it was asked for.
    pub fn new(m: &Match, geo: &Geo, names: &[String], colors: &[V3], request: Option<&RequestArt>) -> Cards {
        let bar = m.clock.bar;
        let beat = bar / 4.0;
        let n = m.fighters.len();
        let names: Vec<String> = (0..n)
            .map(|f| names.get(f).cloned().unwrap_or_else(|| m.fighters[f].name.clone()))
            .collect();
        let sides: Vec<u8> = m.fighters.iter().map(|f| f.side).collect();
        let side_names: Vec<String> = (0..2).map(|s| side_name(m, &names, s)).collect();
        let fx = request.map(|r| (opening_fx(r, &names, colors), r.comment.clone()));
        let layout = layout(m, fx);
        // they lift off the card one after another over beat 4, and all land as turn 1 starts
        let lift = (0..n).map(|j| 3.0 * beat + 0.45 * beat * j as f64 / n as f64).collect();
        let rounds = m
            .turns
            .iter()
            .filter_map(|t| match t.play {
                TurnPlay::RoundCard { round, score } => Some((t.t_start, t.t_end, round, score)),
                _ => None,
            })
            .collect();
        let winners: Vec<Winner> = m
            .winner
            .map(|w| (0..n).filter(|&f| sides[f] == w).map(|f| winner(m, f)).collect())
            .unwrap_or_default();
        let win_name = m.winner.map_or(String::new(), |w| {
            let name = if m.kind == MatchKind::FreeForAll {
                names[sides.iter().position(|&s| s == w).unwrap_or(0)].clone()
            } else {
                side_names[w as usize].clone()
            };
            let one = sides.iter().filter(|&&s| s == w).count() == 1;
            format!("{name} {}", if one { "WINS" } else { "WIN" })
        });
        let answer = request.and_then(|r| {
            let pick = r.pick?;
            let handle = clean(r.handles.first()?, 31);
            let won = m.winner.is_some_and(|w| sides.get(pick) == Some(&w));
            Some((
                format!("{} {handle}", if won { "CALLED IT," } else { "NOT TODAY," }),
                won,
            ))
        });
        let t_close = m.t_ko.map_or(f64::INFINITY, |k| ((k / bar + 1e-9).floor() + 1.0) * bar);
        Cards {
            kind: m.kind,
            geo: *geo,
            bar,
            beat,
            last: (f64::from(m.clock.bars) - 1.0) * bar,
            t_ko: m.t_ko,
            t_close,
            names,
            sides,
            side_names,
            opener: m.order.first().copied().unwrap_or(0),
            layout,
            lift,
            rounds,
            winner: m.winner,
            win_name,
            winners,
            answer,
        }
    }

    /// The team photo's winners.
    #[cfg(test)]
    pub(super) fn winners(&self) -> &[Winner] {
        &self.winners
    }

    /// When the fighters stand on the stage: from turn 1's start (landing from the card) until the last bar, when
    /// the card takes them back.
    pub fn on_stage(&self) -> (f64, f64) {
        (self.bar, self.last)
    }

    /// The LED wall at the K.O. at `t`, in the world through `pen`: gold, flashing on the landing and pulsing on the
    /// beat, with K.O. on it until the camera has closed in on the winners, then their name. It fades under the
    /// line-up card over the last bar.
    pub fn draw_ko_wall(&self, pen: &mut Pen, t: f64) {
        let Some(k) = self.t_ko.filter(|_| self.winner.is_some()) else {
            return;
        };
        if t < k {
            return;
        }
        let a = 1.0 - seg(t, self.last, self.last + self.beat);
        if a <= 0.0 {
            return;
        }
        let (x0, x1, y0, y1) = (46.0, 314.0, LED_TOP, self.geo.led_bottom());
        let fl = bump(seg(t, k, k + 0.3));
        let pulse = 1.0 - (t / self.beat).rem_euclid(1.0);
        pen.rect(x0, y0, x1 - x0, y1 - y0, GOLD, 0.92 * a);
        pen.rect(x0, y0, x1 - x0, y1 - y0, WHITE, (0.6 * fl + 0.12 * pulse) * a);
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        for i in 0..12 {
            let an = f64::from(i) * dmath::TAU / 12.0 + t * 0.6;
            let tri = [
                (mx, my),
                (mx + dmath::cos(an - 0.09) * 200.0, my + dmath::sin(an - 0.09) * 200.0),
                (mx + dmath::cos(an + 0.09) * 200.0, my + dmath::sin(an + 0.09) * 200.0),
            ];
            let cut = clip(&tri, (x0, y0, x1, y1));
            if cut.len() >= 3 {
                pen.poly(&cut, WHITE, 0.22 * a);
            }
        }
        // the words stand in the part of the wall the top bar leaves showing (at the whole stage's view)
        let text = if t < self.t_close {
            "K.O."
        } else {
            self.win_name.as_str()
        };
        let m = mask(text, 1);
        let top = y0.max(TOP_BAR + 2.0);
        let cell = ((y1 - top) * 0.7 / m.h as f64)
            .min((x1 - x0 - 90.0) / m.w as f64)
            .min(5.0);
        let cell = cell * (1.0 + 0.2 * fl);
        let at = (mx - m.w as f64 * cell / 2.0, (top + y1) / 2.0 - m.h as f64 * cell / 2.0);
        pen.mask(&m, at, cell, INK, a);
    }

    /// The cards' screen at `t` on `img`, their words in `log`: the round card, the team photo and the line-up card
    /// with the fighters flying off it and back. `cam` is the camera's view, `fighters` and `places` say where the
    /// fighters are on the stage.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        cam: &View,
        fighters: &Fighters,
        places: &Places,
        paint: &Paint,
    ) {
        self.draw_round_card(img, log, t);
        self.draw_photo(img, log, t, paint);
        self.draw_line_up(img, log, t, cam, fighters, places, paint);
    }

    /// The round card, if one stands at `t`: the stage dims under ROUND 2 or 3 and the score.
    fn draw_round_card(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let Some(&(t0, t1, round, score)) = self.rounds.iter().find(|r| t >= r.0 && t < r.1) else {
            return;
        };
        let a = ease_out(seg(t, t0, t0 + 0.35)).min(1.0 - seg(t, t1 - 0.3, t1));
        let mut pen = Pen::new(img, screen());
        pen.rect(0.0, TOP_BAR, W as f64, H as f64 - TOP_BAR, [0.0; 3], 0.55 * a);
        let (cx, y0) = (W as f64 / 2.0, 266.0);
        pen.rrect(cx - 110.0, y0 - 2.0, 220.0, 70.0, 9.0, WHITE, a);
        pen.rrect(cx - 108.0, y0, 216.0, 66.0, 8.0, BAR_BG, a);
        let still = a >= 0.999;
        let title = format!("ROUND {round}");
        let b = write(&mut pen, &title, 3, (cx, y0 + 10.0), Align::Centre, WHITE, None, a);
        note(still.then_some(&mut *log), b, &title);
        let [l, r] = [0, 1].map(|s| self.side_names[s].as_str());
        let whole = format!("{l} {} - {} {r}", score[0], score[1]);
        let line = if width(&whole, 1) <= 200 {
            whole
        } else {
            format!("{} - {}", score[0], score[1])
        };
        let b = write(&mut pen, &line, 1, (cx, y0 + 42.0), Align::Centre, GREY, None, a);
        note(still.then_some(log), b, &line);
    }

    /// The team photo under the winners' close-up, from when the camera has closed in until the last bar: it rises
    /// from below and sinks away again.
    fn draw_photo(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(side) = self.winner else {
            return;
        };
        if self.winners.is_empty() || t < self.t_close || t >= self.last + 0.3 {
            return;
        }
        let up = ease_out(seg(t, self.t_close, self.t_close + 0.35)) * (1.0 - ease(seg(t, self.last, self.last + 0.3)));
        let h = self.photo_h();
        let y0 = PHOTO_FOOT - h + (1.0 - up) * (h + 60.0);
        let still = up >= 0.999;
        let mut log = still.then_some(log);
        let mut pen = Pen::new(img, screen());
        let w = PHOTO_X1 - PHOTO_X0;
        pen.rrect(PHOTO_X0 - 2.0, y0 - 2.0, w + 4.0, h + 4.0, 10.0, WHITE, 1.0);
        pen.rrect(PHOTO_X0, y0, w, h, 9.0, BAR_BG, 0.97);
        let cx = (PHOTO_X0 + PHOTO_X1) / 2.0;
        let col = self
            .sides
            .iter()
            .position(|&s| s == side)
            .map_or(GOLD, |f| paint.ring(f));
        let (title, s) = fit(&self.win_name, (w - 16.0) as i32, &[2, 1]);
        let b = write(&mut pen, &title, s, (cx, y0 + 8.0), Align::Centre, col, Some(INK), 1.0);
        note(log.as_deref_mut(), b, &title);
        let best = self
            .winners
            .iter()
            .enumerate()
            .filter(|(_, w)| w.put_out > 0)
            .fold(None, |b: Option<(usize, u32)>, (i, w)| match b {
                Some((_, n)) if n >= w.put_out => b,
                _ => Some((i, w.put_out)),
            })
            .map(|(i, _)| i);
        let k = self.winners.len() as f64;
        let colw = w / k;
        for (i, win) in self.winners.iter().enumerate() {
            let x = PHOTO_X0 + colw * (i as f64 + 0.5);
            let y = y0 + 44.0;
            paint.ball(&mut pen, win.who, (x, y), 13.0, 1.0);
            if Some(i) == best {
                let pts = crate::bold::px::star_points((x + 15.0, y - 13.0), 7.0, 3.2, 5, -0.3);
                pen.poly(&pts, INK, 1.0);
                let pts = crate::bold::px::star_points((x + 15.0, y - 13.0), 5.5, 2.4, 5, -0.3);
                pen.poly(&pts, VS_GOLD, 1.0);
            }
            let pushes = format!("PUSHES {}", win.pushes);
            let outs = format!("PUT OUT {}", win.put_out);
            let b1 = write(&mut pen, &pushes, 1, (x, y + 22.0), Align::Centre, WHITE, None, 1.0);
            let b2 = write(&mut pen, &outs, 1, (x, y + 32.0), Align::Centre, GREY, None, 1.0);
            let both = [b1[0].min(b2[0]), b1[1], b1[2].max(b2[2]), b2[3]];
            note(
                log.as_deref_mut(),
                both,
                &format!("{}: {pushes}, {outs}", self.names[win.who]),
            );
        }
        if let Some((line, won)) = &self.answer {
            let y = y0 + 90.0;
            let (line, s) = fit(line, (w - 24.0) as i32, &[1]);
            let lw = f64::from(width(&line, s));
            pen.rrect(
                cx - lw / 2.0 - 6.0,
                y - 3.0,
                lw + 12.0,
                13.0,
                3.0,
                if *won { GOLD } else { PALE },
                1.0,
            );
            let b = write(&mut pen, &line, s, (cx, y), Align::Centre, INK, None, 1.0);
            note(log.as_deref_mut(), b, &line);
            let b = write(&mut pen, END_ASK, 1, (cx, y + 17.0), Align::Centre, WHITE, None, 1.0);
            note(log, b, END_ASK);
        }
    }

    /// The team photo's height: with a request, two lines more.
    fn photo_h(&self) -> f64 {
        if self.answer.is_some() { 122.0 } else { 86.0 }
    }

    /// The line-up card at `t` (bar 1, and back over the last bar) with the fighters flying off and onto it.
    #[allow(clippy::too_many_arguments)]
    fn draw_line_up(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        cam: &View,
        fighters: &Fighters,
        places: &Places,
        paint: &Paint,
    ) {
        let (a, opening) = if t < self.bar {
            (1.0 - seg(t, 3.5 * self.beat, 4.0 * self.beat), true)
        } else if t >= self.last {
            (ease(seg(t, self.last, self.last + self.beat)), false)
        } else {
            return;
        };
        let n = self.sides.len();
        // which fighters are on the card, and which are flying
        let mut flying: Vec<(usize, f64, (f64, f64), f64)> = Vec::new();
        let mut on_card = vec![true; n];
        for (f, card) in on_card.iter_mut().enumerate() {
            let Some((world, r)) = fighters.ball(f, if opening { self.bar } else { self.last }) else {
                continue;
            };
            let (from, to) = if opening {
                (self.lift[f], self.bar)
            } else {
                if places.at(f, self.last).is_none() {
                    continue;
                }
                let b0 = self.last + 0.06 * f as f64;
                (b0, b0 + 0.6 * self.bar)
            };
            let stage_at = cam.at(world);
            let stage_r = r * cam.z;
            if t >= from && t < to {
                let u = ease(seg(t, from, to));
                let (p, q, rp, rq) = if opening {
                    (self.layout.spots[f], stage_at, self.layout.r, stage_r)
                } else {
                    (stage_at, self.layout.spots[f], stage_r, self.layout.r)
                };
                let at = (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u - 70.0 * bump(u));
                flying.push((f, u, at, rp + (rq - rp) * u));
            }
            *card = if opening { t < from } else { t >= to };
        }
        if a > 0.0 {
            self.card(img, log, t, a, opening, &on_card, paint);
        }
        let mut pen = Pen::new(img, screen());
        for (f, _, at, r) in flying {
            paint.ball(&mut pen, f, at, r, 1.0);
        }
    }

    /// The card itself in `a`: `on_card` says which fighters stand on it; `opening` whether this is bar 1 (with the
    /// coin's toss) or the card coming back.
    #[allow(clippy::too_many_arguments)]
    fn card(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, a: f64, opening: bool, on_card: &[bool], paint: &Paint) {
        let l = &self.layout;
        let still = a >= 0.999;
        let mut log = still.then_some(log);
        let mut pen = Pen::new(img, screen());
        let w = CARD_X1 - CARD_X0;
        pen.rrect(CARD_X0, CARD_TOP, w, l.bottom - CARD_TOP, 10.0, WHITE, a);
        pen.rrect(
            CARD_X0 + 2.5,
            CARD_TOP + 2.5,
            w - 5.0,
            l.bottom - CARD_TOP - 5.0,
            8.0,
            BAR_BG,
            0.97 * a,
        );
        // the stamp
        let b = stamp(&mut pen, (W as f64 / 2.0, l.stamp_y), a);
        note(log.as_deref_mut(), b, "STAGE DIVE");
        // the pinned comment, as boxing's card draws it
        if let Some((fx, cy, words)) = &l.chat {
            let c = ((W / 2) as i32, cy.round() as i32);
            let mut boxed = None;
            pen.raw(|s| boxed = chat_card(s, fx, c, a));
            if let Some(r) = boxed {
                note(log.as_deref_mut(), [r[0] - 1, r[1] - 1, r[2] + 3, r[3] + 4], words);
            }
        }
        let side_col = |s: u8| self.sides.iter().position(|&x| x == s).map_or(WHITE, |f| paint.ring(f));
        if self.kind == MatchKind::FreeForAll {
            for (i, &(f, y)) in l.rows.iter().enumerate() {
                let num = format!("{}", i + 1);
                write(&mut pen, &num, 2, (44.0, y - 7.0), Align::Centre, VS_GOLD, Some(INK), a);
                if on_card[f] {
                    paint.ball(&mut pen, f, l.spots[f], l.r, a);
                }
                let (name, s) = fit(&self.names[f], (BUTTONS_X - 98.0) as i32, &[2, 1]);
                let b = write(
                    &mut pen,
                    &name,
                    s,
                    (98.0, y - 3.5 * f64::from(s)),
                    Align::Left,
                    paint.ring(f),
                    Some(INK),
                    a,
                );
                note(log.as_deref_mut(), b, &format!("{} {name}", i + 1));
            }
        } else {
            for side in 0..2u8 {
                let (name, s) = fit(&self.side_names[side as usize], 136, &[2, 1]);
                let nw = f64::from(width(&name, s));
                let mut x = COL_X[side as usize];
                if side == 1 && l.names_y + 7.0 * f64::from(s) + 2.0 > BUTTONS_Y {
                    x = x.min(BUTTONS_X - nw / 2.0);
                }
                let b = write(
                    &mut pen,
                    &name,
                    s,
                    (x, l.names_y),
                    Align::Centre,
                    side_col(side),
                    Some(INK),
                    a,
                );
                note(log.as_deref_mut(), b, &name);
            }
            for f in (0..self.sides.len()).filter(|&f| on_card[f]) {
                paint.ball(&mut pen, f, l.spots[f], l.r, a);
            }
            let b = write(
                &mut pen,
                "VS",
                4,
                (W as f64 / 2.0, l.vs_y),
                Align::Centre,
                VS_GOLD,
                Some(INK),
                a,
            );
            note(log.as_deref_mut(), b, "VS");
            // the coin: tossed from beat 2, it lands on beat 4 on the side that starts
            let u = if opening {
                ease(seg(t, self.beat, 3.0 * self.beat))
            } else {
                0.0
            };
            let ang = if self.opener == 1 { 5.0 } else { 6.0 } * dmath::PI * u;
            let face = ((ang / dmath::PI + 1e-6).floor() as i64 % 2) as u8;
            let showing = if u <= 0.0 { 0 } else { face };
            let sx = dmath::cos(ang).abs().max(0.08);
            let c = (
                W as f64 / 2.0,
                l.coin_y - 30.0 * bump(seg(t, self.beat, 3.0 * self.beat)) * f64::from(opening),
            );
            pen.ellipse(c, 17.0 * sx, 17.0, INK, a);
            pen.ellipse(c, 15.0 * sx, 15.0, side_col(showing), a);
            pen.ellipse(c, 11.0 * sx, 11.0, WHITE, 0.8 * a);
            pen.ellipse(c, 9.5 * sx, 9.5, side_col(showing), a);
            if opening && t >= 3.0 * self.beat {
                let one = self.sides.iter().filter(|&&s| s == self.opener).count() == 1;
                let line = cut_to(
                    &format!(
                        "{} {}",
                        self.side_names[self.opener as usize],
                        if one { "STARTS" } else { "START" }
                    ),
                    260,
                    1,
                );
                let k = ((t - 3.0 * self.beat) / 0.15).clamp(0.0, 1.0);
                let b = write(
                    &mut pen,
                    &line,
                    1,
                    (W as f64 / 2.0, l.start_y),
                    Align::Centre,
                    side_col(self.opener),
                    Some(INK),
                    a * k,
                );
                note(log.filter(|_| k >= 1.0), b, &line);
            }
        }
    }
}

/// The request as boxing's opening hooks hold it: the requesters, the comment and the pick, with the picked fighter
/// (or the first) first, in its colour.
fn opening_fx(r: &RequestArt, names: &[String], colors: &[V3]) -> OpeningFx {
    let first = r.pick.filter(|&p| p < names.len()).unwrap_or(0);
    let other = if first == 0 { 1 } else { 0 };
    let name = |f: usize| names.get(f).cloned().unwrap_or_default();
    let col = |f: usize| colors.get(f).copied().unwrap_or([200.0; 3]);
    let o = Opening {
        together: true,
        requested_by: r.handles.clone(),
        comment: r.comment.clone(),
        pick: r.pick.map(|_| name(first)),
        count: r.handles.len() as u32,
        ..Opening::default()
    };
    OpeningFx::new(&o, &[name(first), name(other)], [col(first), col(other)])
}

/// Where everything stands on the line-up card of `m`, with the pinned comment `fx` if there is a requester.
fn layout(m: &Match, fx: Option<(OpeningFx, String)>) -> Layout {
    let n = m.fighters.len();
    let mut y = CARD_TOP + 16.0;
    let stamp_y = y;
    y += 20.0;
    let chat = fx
        .and_then(|(fx, words)| {
            let h = chat_h(&fx)?;
            Some((fx, h, words))
        })
        .map(|(fx, h, words)| {
            // its foot (with its shadow) above the apps' buttons
            let cy = (y + h / 2.0).min(BUTTONS_Y - 6.0 - h / 2.0);
            y = cy + h / 2.0 + 8.0;
            (fx, cy, words)
        });
    let mut spots = vec![(0.0, 0.0); n];
    let mut rows = Vec::new();
    let (names_y, vs_y, coin_y, start_y, r, bottom);
    if m.kind == MatchKind::FreeForAll {
        let order: Vec<usize> = m
            .order
            .iter()
            .filter_map(|&s| m.fighters.iter().position(|f| f.side == s))
            .collect();
        let room = PHOTO_FOOT - 8.0 - y;
        let step = (room / order.len().max(1) as f64).min(32.0);
        r = (step * 0.4).min(12.0);
        names_y = y + step / 2.0;
        for (i, &f) in order.iter().enumerate() {
            let ry = y + step * (i as f64 + 0.5);
            rows.push((f, ry));
            spots[f] = (74.0, ry);
        }
        bottom = y + step * order.len() as f64 + 6.0;
        (vs_y, coin_y, start_y) = (0.0, 0.0, 0.0);
    } else {
        names_y = y;
        y += 22.0;
        let most = (0..2u8)
            .map(|s| m.fighters.iter().filter(|f| f.side == s).count())
            .max()
            .unwrap_or(1)
            .max(1);
        let step = ((PHOTO_FOOT - 10.0 - y) / most as f64).min(36.0);
        r = (step * 0.42).min(15.0);
        for side in 0..2u8 {
            for (k, f) in (0..n).filter(|&f| m.fighters[f].side == side).enumerate() {
                spots[f] = (COL_X[side as usize], y + step * (k as f64 + 0.5));
            }
        }
        vs_y = y;
        coin_y = y + 28.0 + 26.0;
        start_y = coin_y + 26.0;
        bottom = (y + step * most as f64).max(start_y + 7.0) + 10.0;
    }
    Layout {
        stamp_y,
        chat,
        names_y,
        vs_y,
        coin_y,
        start_y,
        rows,
        spots,
        r,
        bottom,
    }
}

/// The pinned comment's height, if there is one to draw (drawn once off the frame to measure it).
fn chat_h(fx: &OpeningFx) -> Option<f64> {
    let mut scratch: Rgb8 = crate::img::Img::new(W, H, 3);
    let b = chat_card(&mut scratch, fx, (180, 320), 1.0)?;
    Some(f64::from(b[3] - b[1]))
}

/// The red STAGE DIVE stamp round `c`, tilted, in `a`: the words in a frame. Its box.
fn stamp(pen: &mut Pen, c: (f64, f64), a: f64) -> [i32; 4] {
    let m = mask("STAGE DIVE", 2);
    let (hw, hh) = (m.w as f64 / 2.0 + 6.0, m.h as f64 / 2.0 + 5.0);
    let (sn, cs) = (dmath::sin(STAMP_TILT), dmath::cos(STAMP_TILT));
    let turn = |x: f64, y: f64| (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs);
    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| turn(x, y));
    for i in 0..4 {
        pen.line(corners[i], corners[(i + 1) % 4], 2.5, RED, 0.95 * a);
    }
    for y in 0..m.h {
        for (x, &on) in m.row(y).iter().enumerate() {
            if on != 0 {
                let (x, y) = (x as f64 - m.w as f64 / 2.0, y as f64 - m.h as f64 / 2.0);
                let quad = [turn(x, y), turn(x + 1.0, y), turn(x + 1.0, y + 1.0), turn(x, y + 1.0)];
                pen.poly(&quad, RED, 0.95 * a);
            }
        }
    }
    let xs = corners.map(|p| p.0);
    let ys = corners.map(|p| p.1);
    let min = |v: [f64; 4]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let max = |v: [f64; 4]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    [
        min(xs).floor() as i32 - 1,
        min(ys).floor() as i32 - 1,
        max(xs).ceil() as i32 + 1,
        max(ys).ceil() as i32 + 1,
    ]
}

/// Fighter `f`'s pushes landed on other fighters and the enemies it put out over `m`.
fn winner(m: &Match, f: usize) -> Winner {
    let pushes = m
        .turns
        .iter()
        .filter(|t| t.mover == Some(f))
        .flat_map(|t| &t.events)
        .filter(|e| match &e.what {
            What::Moved(mv) | What::Thrown(mv) => mv.who != f,
            _ => false,
        })
        .count() as u32;
    let put_out = m
        .turns
        .iter()
        .flat_map(|t| &t.outs)
        .filter(|o| o.by == Some(f) && !o.friendly)
        .count() as u32;
    Winner {
        who: f,
        pushes,
        put_out,
    }
}
