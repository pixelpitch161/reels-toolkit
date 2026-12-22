//! The cards (design 6.2 VS2, VS1, RN2, KO1, KO2, WN2; the kit's `vsCard13`, `card7`, `koWall13`, `photo13`):
//!
//! - the line-up card on bar 1 (the cover frame): both sides with VS and a coin that lands on beat 4 on the side that
//!   starts, the red STAGE DIVE stamp and the requester's comment pinned as boxing's card draws it; a Free For All
//!   lists every fighter in its drawn turn order instead. From beat 4 the card fades round its fighters, which leave
//!   it one after another and fly in planned arcs to their start squares, clear of the card's words, of each other
//!   and of the bar's pills, landing as turn 1 starts. Over the last bar the card comes back and the fighters still on the
//!   stage fly back onto it, so the last frame meets frame 0;
//! - the round card over the dimmed stage for a one on one's round card turn: ROUND 2 or 3 and the score;
//! - the K.O. on the LED wall (in the world): gold, flashing K.O. as the last dive lands, then naming the winners
//!   once the camera has closed in on them;
//! - the team photo plate under the winners' close-up: each winner with the pushes it landed and the fighters it
//!   put out, a star on the one that put out the most; with a request, CALLED IT or NOT TODAY and the end ask.
//!
//! The words are filed in the draw log while they stand still; none is ever outside the safe zone. The LED wall's
//! words stand on the screen in the part of the wall the frame shows below the top bar (Ruling 40), as the specials'
//! names do, and are filed too.

use bf_core::dmath;
use bf_core::fightfile::Opening;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TurnPlay};

use super::banner::{TOP_BAR, clip, wall_words};
use super::camera::{CamKey, cam_at};
use super::fighters::{Fighters, seg};
use super::geo::{Geo, Stands, on_screen};
use super::hud::{
    Align, BAR_BG, GOLD, INK, Paint, RED, TOKEN_RING, VS_GOLD, WHITE, bump, cut_to, ease, ease_out, note, screen,
    side_name, write,
};
use super::pen::Pen;
use super::places::Places;
use crate::bold::opening::look::chat_card;
use crate::bold::opening::{OpeningFx, clean, fit, mask, width};
use crate::bold::px::Surface;
use crate::boxlook::View;
use crate::camera::V3;
use crate::config::{H, SAFE, W};
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

/// The request's texts as the video shows them: who asked (on the sign held up in the crowd), the pinned comment,
/// and the fighter the first requester backs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestArt {
    /// The requesters' handles, the first one first.
    pub handles: Vec<String>,
    /// The first requester's comment, one line; empty for none.
    pub comment: String,
    /// The fighter (by index) the first requester backs.
    pub pick: Option<usize>,
}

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
/// Where a team photo's table of counts starts its winners' columns, from the plate's left: right of PUT OUT.
const TABLE_X: f64 = 102.0;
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
    /// Each fighter's flight off the card in bar 1.
    flights: Vec<Flight>,
    /// Each fighter's way back onto the card over the last bar.
    returns: Vec<Return>,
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
        let opener = m.order.first().copied().unwrap_or(0);
        let layout = layout(m, fx, &starts(&side_names, &sides, opener));
        // they lift off the card one after another from beat 4, and all land as turn 1 starts; until the flights are
        // planned ([`Cards::plan_flights`]) on a straight line
        let flights = (0..n)
            .map(|j| Flight {
                leave: leave_at(fade_beats(m.kind), beat, j, n),
                lift: 0.0,
                side: 0.0,
            })
            .collect();
        let last = (f64::from(m.clock.bars) - 1.0) * bar;
        // they fly back one after another as the last bar starts, and are home a tenth of a bar before the loop
        // meets frame 0; until planned, on a straight line
        let returns = (0..n)
            .map(|j| Return {
                leave: return_at(last, j),
                way: Vec::new(),
                r: 0.0,
            })
            .collect();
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
            last,
            t_ko: m.t_ko,
            t_close,
            names,
            sides,
            side_names,
            opener,
            layout,
            flights,
            returns,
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

    /// The K.O. wall's light at `t`: whether it stands, its strength (it fades under the line-up card over the last
    /// bar) and its flash as the last dive lands.
    fn ko_light(&self, t: f64) -> Option<(f64, f64)> {
        let k = self.t_ko.filter(|_| self.winner.is_some())?;
        if t < k {
            return None;
        }
        let a = 1.0 - seg(t, self.last, self.last + self.beat);
        (a > 0.0).then(|| (a, bump(seg(t, k, k + 0.3))))
    }

    /// The LED wall at the K.O. at `t`, on the wall's own page through `pen`, `size` wide and high: gold, flashing on the landing and pulsing on the
    /// beat, with turning rays. Its words are drawn on the screen ([`Cards::draw_ko_words`]).
    pub fn draw_ko_wall(&self, pen: &mut Pen, size: (f64, f64), t: f64) {
        let Some((a, fl)) = self.ko_light(t) else {
            return;
        };
        let (x0, y0, x1, y1) = (0.0, 0.0, size.0, size.1);
        let pulse = 1.0 - (t / self.beat).rem_euclid(1.0);
        pen.rect(x0, y0, x1 - x0, y1 - y0, GOLD, 0.92 * a);
        pen.rect(x0, y0, x1 - x0, y1 - y0, WHITE, (0.6 * fl + 0.12 * pulse) * a);
        let (mx, my) = ((x0 + x1) / 2.0, y1 - 0.12 * size.0);
        for i in 0..12 {
            let an = f64::from(i) * dmath::TAU / 12.0 + t * 0.6;
            let tri = [
                (mx, my),
                (mx + dmath::cos(an - 0.09) * size.0, my + dmath::sin(an - 0.09) * size.0),
                (mx + dmath::cos(an + 0.09) * size.0, my + dmath::sin(an + 0.09) * size.0),
            ];
            let cut = clip(&tri, (x0, y0, x1, y1));
            if cut.len() >= 3 {
                pen.poly(&cut, WHITE, 0.22 * a);
            }
        }
    }

    /// The K.O. wall's words at `t` on the frame `img`, over the world: K.O. until the camera has closed in on the
    /// winners, then their name, in the part of the wall the camera `view` shows below the top bar
    /// ([`wall_words`]), filed in `log` while they stand still.
    pub fn draw_ko_words(&self, img: &mut Rgb8, log: &mut DrawLog, view: &View, t: f64) {
        let Some((a, fl)) = self.ko_light(t) else {
            return;
        };
        let text = self.wall_text(t);
        let Some(w) = wall_words(
            &self.geo,
            view,
            TOP_BAR,
            text.chars().count(),
            5.0 * (1.0 + 0.2 * fl),
            false,
        ) else {
            return;
        };
        Pen::new(img, screen()).mask(&mask(text, 1), w.at, w.cell, INK, a);
        if a >= 0.999 {
            log.note(w.bx[0], w.bx[1], w.bx[2], w.bx[3], Kind::Label, text);
        }
    }

    /// The K.O. wall's words at `t`: K.O. until the camera has closed in on the winners, then their name.
    pub(super) fn wall_text(&self, t: f64) -> &str {
        if t < self.t_close {
            "K.O."
        } else {
            self.win_name.as_str()
        }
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
        self.draw_round_card(img, log, t, paint);
        self.draw_photo(img, log, t, paint);
        self.draw_line_up(img, log, t, cam, fighters, places, paint);
    }

    /// The round card, if one stands at `t`: the stage dims under ROUND 2 or 3 and the score, each side's name in
    /// its colour beside its rounds won.
    fn draw_round_card(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(&(t0, t1, round, score)) = self.rounds.iter().find(|r| t >= r.0 && t < r.1) else {
            return;
        };
        let a = ease_out(seg(t, t0, t0 + 0.35)).min(1.0 - seg(t, t1 - 0.3, t1));
        let mut pen = Pen::new(img, screen());
        pen.rect(0.0, TOP_BAR, W as f64, H as f64 - TOP_BAR, [0.0; 3], 0.55 * a);
        // above the apps' buttons: ROUND n, each side's name at its end of the card (in its colour), the score
        let (cx, y0) = (W as f64 / 2.0, 186.0);
        pen.rrect(cx - 142.0, y0 - 2.0, 284.0, 100.0, 9.0, WHITE, a);
        pen.rrect(cx - 140.0, y0, 280.0, 96.0, 8.0, BAR_BG, a);
        let still = a >= 0.999;
        let mut log = still.then_some(log);
        let title = format!("ROUND {round}");
        let b = write(&mut pen, &title, 3, (cx, y0 + 10.0), Align::Centre, WHITE, Some(INK), a);
        note(log.as_deref_mut(), b, &title);
        // both names at the scale that fits them both
        let room = ROUND_NAME_W as i32;
        let s = if self.side_names.iter().all(|n| width(n, 2) <= room) {
            2
        } else {
            1
        };
        for side in 0..2u8 {
            let name = cut_to(&self.side_names[side as usize], room, s);
            let col = self
                .sides
                .iter()
                .position(|&x| x == side)
                .map_or(GREY, |f| paint.ring(f));
            let (x, align) = if side == 0 {
                (cx - 128.0, Align::Left)
            } else {
                (cx + 128.0, Align::Right)
            };
            let y = y0 + 42.0 + 3.5 * f64::from(2 - s);
            let b = write(&mut pen, &name, s, (x, y), align, col, Some(INK), a);
            note(log.as_deref_mut(), b, &name);
        }
        let line = format!("{} - {}", score[0], score[1]);
        let b = write(
            &mut pen,
            &line,
            3,
            (cx, y0 + 64.0),
            Align::Centre,
            VS_GOLD,
            Some(INK),
            a,
        );
        note(log, b, &line);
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
        // the counts under each winner at scale 2 where they fit its column, else a table: PUSHES and PUT OUT once
        // on the left, each winner's numbers under its ball (stills #13)
        let columns = self.counts_fit_columns();
        let (left, right) = if columns {
            (PHOTO_X0, PHOTO_X1)
        } else {
            (PHOTO_X0 + TABLE_X, PHOTO_X1 - 8.0)
        };
        let y = y0 + 44.0;
        let rows = (y + 22.0, y + 40.0);
        if !columns {
            for (label, row, ink) in [("PUSHES", rows.0, WHITE), ("PUT OUT", rows.1, VS_GOLD)] {
                let b = write(
                    &mut pen,
                    label,
                    2,
                    (PHOTO_X0 + 10.0, row),
                    Align::Left,
                    ink,
                    Some(INK),
                    1.0,
                );
                note(log.as_deref_mut(), b, label);
            }
        }
        let colw = (right - left) / self.winners.len() as f64;
        for (i, win) in self.winners.iter().enumerate() {
            let x = left + colw * (i as f64 + 0.5);
            paint.ball(&mut pen, win.who, (x, y), 13.0, 1.0);
            if Some(i) == best {
                let pts = crate::bold::px::star_points((x + 17.0, y - 13.0), 10.0, 4.4, 5, -0.3);
                pen.poly(&pts, INK, 1.0);
                let pts = crate::bold::px::star_points((x + 17.0, y - 13.0), 8.0, 3.4, 5, -0.3);
                pen.poly(&pts, VS_GOLD, 1.0);
            }
            let (pushes, outs) = stat_lines(win);
            let (a, b) = if columns {
                (pushes.clone(), outs.clone())
            } else {
                (win.pushes.to_string(), win.put_out.to_string())
            };
            let b1 = write(&mut pen, &a, 2, (x, rows.0), Align::Centre, WHITE, Some(INK), 1.0);
            let b2 = write(&mut pen, &b, 2, (x, rows.1), Align::Centre, VS_GOLD, Some(INK), 1.0);
            let both = [b1[0].min(b2[0]), b1[1], b1[2].max(b2[2]), b2[3]];
            note(
                log.as_deref_mut(),
                both,
                &format!("{}: {pushes}, {outs}", self.names[win.who]),
            );
        }
        if let Some((line, won)) = &self.answer {
            let y = y0 + 106.0;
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
            let b = write(
                &mut pen,
                END_ASK,
                1,
                (cx, y + 17.0),
                Align::Centre,
                WHITE,
                Some(INK),
                1.0,
            );
            note(log, b, END_ASK);
        }
    }

    /// The team photo's height: with a request, two lines more.
    fn photo_h(&self) -> f64 {
        if self.answer.is_some() { 138.0 } else { 102.0 }
    }

    /// Whether every winner's counts fit under its ball at scale 2 (PUSHES n, PUT OUT n); else they stand in a
    /// table.
    fn counts_fit_columns(&self) -> bool {
        let colw = (PHOTO_X1 - PHOTO_X0) / self.winners.len().max(1) as f64;
        self.winners.iter().all(|w| {
            let (p, o) = stat_lines(w);
            f64::from(width(&p, 2).max(width(&o, 2))) <= colw - 8.0
        })
    }

    /// The coin at `t` on the card (`opening`: bar 1, else the card come back, the coin at rest): its middle, its
    /// radius, how wide it shows as it turns (1 face on) and the side whose face shows.
    fn coin_at(&self, t: f64, opening: bool) -> ((f64, f64), f64, f64, u8) {
        let toss = if opening {
            seg(t, COIN_TOSSED * self.beat, COIN_LANDS * self.beat)
        } else {
            0.0
        };
        let ang = if self.opener == 1 { 5.0 } else { 6.0 } * dmath::PI * ease(toss);
        let face = ((ang / dmath::PI + 1e-6).floor() as i64 % 2) as u8;
        let showing = if toss <= 0.0 { 0 } else { face };
        let up = bump(toss);
        (
            (W as f64 / 2.0, self.layout.coin_y - COIN_RISE * up),
            COIN_R * (1.0 + COIN_SWELL * up),
            dmath::cos(ang).abs().max(0.08),
            showing,
        )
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
        let Some((a, opening)) = self.line_up_a(t) else {
            return;
        };
        let (flying, on_card) = self.flyers(t, opening, cam, fighters, places);
        if a > 0.0 {
            self.card(img, log, t, a, opening, &on_card, paint);
        }
        // under the bar, as the fighters on the stage are: a token landing on a square the bar's foot cuts slides
        // under it, never over its pills
        let mut under = UnderBar(img);
        let mut pen = Pen::new(&mut under, screen());
        for (f, at, r) in flying {
            paint.ball(&mut pen, f, at, r, 1.0);
        }
    }

    /// How much of the line-up card shows at `t` and whether it is bar 1's (else the last bar's), if it is up: bar 1's
    /// fades over the half beat after beat 3, so it is gone before the fighters it held reach the stage; over the last
    /// bar it comes back over the first beat.
    fn line_up_a(&self, t: f64) -> Option<(f64, bool)> {
        if t < self.bar {
            let from = self.fade_from();
            Some((1.0 - seg(t, from, from + FADE * self.beat), true))
        } else if t >= self.last {
            Some((ease(seg(t, self.last, self.last + self.beat)), false))
        } else {
            None
        }
    }

    /// When bar 1's line-up card starts to fade ([`FADE_FROM`]), in seconds: from then on its fighters are drawn whole
    /// over it, waiting on their spots for their turn to leave.
    fn fade_from(&self) -> f64 {
        fade_beats(self.kind) * self.beat
    }

    /// Fighter `f`'s token on its flight `fl` off the card in bar 1 at `t`, through the camera's view `cam`, to its
    /// ball at `world` of radius `r` on the stage: its middle and radius on the screen. It waits on its spot until it
    /// leaves.
    fn opening_at(
        &self,
        f: usize,
        fl: Flight,
        t: f64,
        cam: &View,
        world: (f64, f64, f64),
        r: f64,
    ) -> ((f64, f64), f64) {
        let u = ease(seg(t, fl.leave, self.bar));
        let (p, rp) = (self.layout.spots[f], self.layout.r);
        let (q, rq) = on_screen(cam, world, r);
        let b = bump(u);
        (
            (p.0 + (q.0 - p.0) * u + fl.side * b, p.1 + (q.1 - p.1) * u - fl.lift * b),
            rp + (rq - rp) * u * u,
        )
    }

    /// Fighter `f`'s token on its way `ret` back onto the line-up card over the last bar at `t`, through the camera's
    /// view `cam`, from its ball at `world` of radius `r` on the stage: its middle and radius on the screen. It waits
    /// on its square until it leaves, then flies through its way's points to its spot (straight from its square when
    /// the way is not planned), shrinking to the card's size early on, and is home [`RETURN`] of a bar after it
    /// leaves.
    fn returning_at(&self, f: usize, ret: &Return, t: f64, cam: &View, world: (f64, f64, f64), r: f64) -> (Point, f64) {
        let here = on_screen(cam, world, r);
        if t < ret.leave {
            return here;
        }
        let u = ease(seg(t, ret.leave, ret.leave + RETURN * self.bar));
        let q = self.layout.spots[f];
        let (at, rp) = match ret.way.as_slice() {
            [] => {
                let p = here.0;
                ((p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u), here.1)
            }
            way => (along(way, u), ret.r),
        };
        let rq = self.layout.r;
        let grow = (1.0 - u / RETURN_SHRINK).max(0.0);
        (at, rq + (rp - rq) * grow * grow)
    }

    /// Plans every fighter's flight off the line-up card in bar 1 so that, in every frame, its token with its ring
    /// keeps clear of the card's words while the card shows and of the other tokens (flying or still on the card),
    /// and never rises above both the top bar's foot and its landing, so it keeps off the bar's pills (stills N1,
    /// R4). `keys` is the camera, `fighters` says where each lands, `places` who is on the stage.
    ///
    /// The fighters leave one after another in an order: fighter by fighter, each takes the first flight that is
    /// clear of those planned before it and of those still waiting for their turn: straight before swerving to a
    /// side, and for each swerve leaving at its turn, else a tenth of a beat later and so on, with an arc that lifts
    /// it a little, none or more.
    /// The orders tried are the fighters' own, the card's spots top to bottom and bottom to top, and the shortest and
    /// longest flights first; the first order that keeps every flight clear is taken, else the one that comes nearest.
    ///
    /// The ways back onto the card over the last bar are planned alike ([`Back`]): every token, waiting on its
    /// square and flying until it is home on its spot, keeps clear of the card's words while the card shows (one
    /// whose square lies under a word may fly off it, never back onto it nor onto another), of every other token
    /// and of the bar; all are home a tenth of a bar before the loop meets frame 0.
    pub fn plan_flights(&mut self, keys: &[CamKey], fighters: &Fighters, places: &Places) {
        let plan = Plan::new(self, keys, fighters);
        let far = |f: usize| {
            plan.lands[f].map_or(0.0, |(w, _)| {
                let q = plan.ticks.last().map_or((0.0, 0.0), |(_, v, _)| on_screen(v, w, 1.0).0);
                dmath::hypot(q.0 - self.layout.spots[f].0, q.1 - self.layout.spots[f].1)
            })
        };
        if let Some(flights) = self.best_order(&far, |order| plan.in_order(self, order)) {
            self.flights = flights;
        }
        let back = Back::new(self, keys, fighters, places);
        let far = |f: usize| {
            back.starts[f].map_or(0.0, |(w, _)| {
                let p = back
                    .ticks
                    .first()
                    .map_or((0.0, 0.0), |(_, v, _)| on_screen(v, w, 1.0).0);
                dmath::hypot(p.0 - self.layout.spots[f].0, p.1 - self.layout.spots[f].1)
            })
        };
        if let Some(returns) = self.best_order(&far, |order| back.in_order(self, order)) {
            self.returns = returns;
        }
    }

    /// The plan `run` makes in the first order that keeps every flight clear, else the one that comes nearest; `far`
    /// is how far each fighter flies.
    fn best_order<T>(&self, far: &dyn Fn(usize) -> f64, run: impl Fn(&[usize]) -> (f64, T)) -> Option<T> {
        let n = self.sides.len();
        let spots = &self.layout.spots;
        let by = |key: &dyn Fn(usize) -> f64| {
            let mut o: Vec<usize> = (0..n).collect();
            o.sort_by(|&a, &b| key(a).total_cmp(&key(b)));
            o
        };
        let orders = [
            (0..n).collect(),
            by(&|f| spots[f].1 * 1000.0 + spots[f].0),
            by(&|f| -spots[f].1 * 1000.0 + spots[f].0),
            by(far),
            by(&|f| -far(f)),
        ];
        let mut best: Option<(f64, T)> = None;
        for order in &orders {
            let (slack, plan) = run(order);
            let clear = slack >= PLAN_GAP;
            if best.as_ref().is_none_or(|b| slack > b.0) {
                best = Some((slack, plan));
            }
            if clear {
                break;
            }
        }
        best.map(|(_, plan)| plan)
    }

    /// The boxes of the words on the line-up card, as the card files them: bar 1's, or over the last bar when
    /// `back`.
    fn card_words(&self, back: bool) -> Vec<[f64; 4]> {
        let mut scratch: Rgb8 = crate::img::Img::new(W, H, 3);
        let mut log = DrawLog::new();
        let paint = Paint {
            colors: &[],
            rings: &[],
            kit: None,
        };
        let none = vec![false; self.sides.len()];
        let t = if back { self.last + self.beat } else { self.fade_from() };
        self.card(&mut scratch, &mut log, t, 1.0, !back, &none, &paint);
        log.boxes
            .iter()
            .map(|b| [f64::from(b.x0), f64::from(b.y0), f64::from(b.x1), f64::from(b.y1)])
            .collect()
    }

    /// The line-up card's fighters at `t` (`opening` in bar 1, else the last bar): each flying one's middle and
    /// radius on the screen, and which stand on the card. `cam` is the camera's view, `fighters` and `places` say
    /// where the fighters are on the stage.
    fn flyers(
        &self,
        t: f64,
        opening: bool,
        cam: &View,
        fighters: &Fighters,
        places: &Places,
    ) -> (Vec<Flyer>, Vec<bool>) {
        let n = self.sides.len();
        // which fighters are on the card, and which are flying
        let mut flying: Vec<Flyer> = Vec::new();
        let mut on_card = vec![true; n];
        for (f, card) in on_card.iter_mut().enumerate() {
            let Some((world, r)) = fighters.ball3(f, if opening { self.bar } else { self.last }) else {
                continue;
            };
            if opening {
                // off the card's fade on, the tokens are drawn whole: waiting on their spots, then flying
                let wait = self.fade_from();
                if t >= wait && t < self.bar {
                    let (at, r) = self.opening_at(f, self.flights[f], t, cam, world, r);
                    flying.push((f, at, r));
                }
                *card = t < wait;
                continue;
            }
            if places.at(f, self.last).is_none() {
                continue;
            }
            // from the last bar's start: waiting on its square, then flying home
            let ret = &self.returns[f];
            let to = ret.leave + RETURN * self.bar;
            if t < to {
                let (at, r) = self.returning_at(f, ret, t, cam, world, r);
                flying.push((f, at, r));
            }
            *card = t >= to;
        }
        (flying, on_card)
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
            // the coin: tossed in place under VS (it swells as it flips, never reaching up to VS), it lands on the
            // side that starts as beat 3 starts, so the starter's line stands a beat before the card fades
            let (c, r, sx, showing) = self.coin_at(t, opening);
            pen.ellipse(c, r * sx, r, INK, a);
            pen.ellipse(c, (r - 2.0) * sx, r - 2.0, side_col(showing), a);
            pen.ellipse(c, (r - 6.0) * sx, r - 6.0, WHITE, 0.8 * a);
            pen.ellipse(c, (r - 7.5) * sx, r - 7.5, side_col(showing), a);
            if opening && t >= COIN_LANDS * self.beat {
                let whole = starts(&self.side_names, &self.sides, self.opener);
                let (line, s) = start_fit(&whole, l.start_y);
                let k = ((t - COIN_LANDS * self.beat) / 0.15).clamp(0.0, 1.0);
                let b = write(
                    &mut pen,
                    &line,
                    s,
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

/// The line that says who starts: "<SIDE> START(S)".
fn starts(side_names: &[String], sides: &[u8], opener: u8) -> String {
    let one = sides.iter().filter(|&&s| s == opener).count() == 1;
    let name = side_names.get(opener as usize).map_or("", String::as_str);
    format!("{name} {}", if one { "STARTS" } else { "START" })
}

/// The starter's line `line` with its top at `y`, centred on the card: at scale 2 where it fits, else at scale 1
/// (cut at the last), in 260 pixels, or in the room left of the apps' buttons where it reaches below their top.
fn start_fit(line: &str, y: f64) -> (String, u32) {
    let avail = if y + 15.0 > BUTTONS_Y {
        260.0f64.min(2.0 * (BUTTONS_X - W as f64 / 2.0))
    } else {
        260.0
    };
    fit(line, avail as i32, &[2, 1])
}

/// Where everything stands on the line-up card of `m`, with the pinned comment `fx` if there is a requester and
/// `start` the line that says who starts (between the columns under the coin where it fits at scale 2, else under
/// the columns).
fn layout(m: &Match, fx: Option<(OpeningFx, String)>, start: &str) -> Layout {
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
        r = apart_r(step).min(12.0);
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
        let step = ((PHOTO_FOOT - 10.0 - y) / most as f64).min(44.0);
        r = apart_r(step).min(13.0);
        for side in 0..2u8 {
            for (k, f) in (0..n).filter(|&f| m.fighters[f].side == side).enumerate() {
                spots[f] = (COL_X[side as usize], y + step * (k as f64 + 0.5));
            }
        }
        vs_y = y;
        coin_y = y + COIN_BELOW_VS;
        let between = COL_X[1] - COL_X[0] - 2.0 * RING_OUT * r - 8.0;
        let under_coin = coin_y + COIN_R + 11.0;
        start_y = if f64::from(width(start, 2)) <= between {
            under_coin
        } else {
            under_coin.max(y + step * (most as f64 - 0.5) + RING_OUT * r + 6.0)
        };
        bottom = (y + step * most as f64).max(start_y + 16.0) + 10.0;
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

/// The widest a side's name is on the round card: half the card, less a gap in the middle.
const ROUND_NAME_W: f64 = 124.0;
/// The coin's radius, how far below VS's top its middle rests, how much it swells and rises at the top of its toss.
const COIN_R: f64 = 17.0;
const COIN_BELOW_VS: f64 = 60.0;
const COIN_SWELL: f64 = 0.25;
const COIN_RISE: f64 = 6.0;
/// The coin's toss, in beats from the start: from half a beat, landing as beat 3 starts.
const COIN_TOSSED: f64 = 0.5;
const COIN_LANDS: f64 = 2.0;
/// A ball's ring's outer edge on the screen, in its radius: the ring as [`super::fighters::ball`] draws it round a
/// token ([`TOKEN_RING`]), so the card's spacing follows the ring's size.
const RING_OUT: f64 = TOKEN_RING.0 + TOKEN_RING.1 / 2.0;
/// The gap kept between neighbouring balls' rings on the card.
const RING_GAP: f64 = 6.0;

/// A fighter flying off or onto the line-up card: who, its middle and radius on the screen.
type Flyer = (usize, (f64, f64), f64);

/// A token's flight off the line-up card in bar 1 ([`Cards::plan_flights`]): when it leaves its spot, and how far
/// its arc lifts it (up the screen) and swerves it (across) at its top, landing as turn 1 starts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    leave: f64,
    lift: f64,
    side: f64,
}

/// Bar 1's line-up card fades from beat 4 (3 beats in) over half a beat, so it is gone before the fighters land.
/// A Free For All's (with no coin to toss) half a beat sooner, so its fighters can fly across where its names stood.
const FADE_FROM: f64 = 3.0;
const FADE_FROM_FFA: f64 = 2.5;
const FADE: f64 = 0.5;
/// The latest a token leaves the card, in beats after its fade starts: a tenth of a beat after the card is gone (a
/// flight takes at least 0.4 of a beat).
const LAST_LEAVE: f64 = 0.6;
/// The arcs a planned flight tries, most liked first: how far it lifts, then how far it swerves, at its top. Only
/// when none of those is clear, the wider ones (a Free For All's column, leaving as its card fades).
const ARC_LIFTS: [f64; 3] = [20.0, 0.0, 40.0];
const ARC_SIDES: [f64; 7] = [0.0, -24.0, 24.0, -48.0, 48.0, -72.0, 72.0];
const WIDE_LIFTS: [f64; 4] = [20.0, 0.0, 40.0, 60.0];
const WIDE_SIDES: [f64; 9] = [0.0, -24.0, 24.0, -48.0, 48.0, -72.0, 72.0, -96.0, 96.0];
/// The curves a way back onto the card tries after the straight line, most liked first: where its bend lies (a
/// quadratic Bézier's control point) from its spot, up (down where negative), then across.
const RETURN_LIFTS: [f64; 6] = [40.0, -40.0, 80.0, -80.0, 160.0, -160.0];
const RETURN_SIDES: [f64; 5] = [0.0, -48.0, 48.0, -120.0, 120.0];
/// The grid, in pixels, a routed way back onto the card is found on, and how much room it keeps round its ring.
const ROUTE_STEP: f64 = 4.0;
const ROUTE_ROOM: f64 = 2.0;
/// The checks a flight's plan makes, a second; and the least gap, in pixels, it keeps.
const PLAN_FPS: f64 = 240.0;
const PLAN_GAP: f64 = 1.0;

/// When bar 1's line-up card of a match of `kind` starts to fade, in beats: a Free For All's [`FADE_FROM_FFA`],
/// another's [`FADE_FROM`].
fn fade_beats(kind: MatchKind) -> f64 {
    if kind == MatchKind::FreeForAll {
        FADE_FROM_FFA
    } else {
        FADE_FROM
    }
}

/// A token's flight back onto the card over the last bar, in bars; the step, in seconds, between one token's turn to
/// leave the stage and the next's; and the latest one leaves, in bars into the last bar, so all are home a tenth of
/// a bar before the loop meets frame 0.
const RETURN: f64 = 0.6;
const RETURN_STEP: f64 = 0.06;
const RETURN_LAST_LEAVE: f64 = 0.3;
/// How far along its way back a token has shrunk to the card's size.
const RETURN_SHRINK: f64 = 0.2;

/// When the `j`th fighter leaves the stage for the card at its turn, the last bar starting at `last`.
fn return_at(last: f64, j: usize) -> f64 {
    last + RETURN_STEP * j as f64
}

/// When the `j`th of `n` fighters leaves the card at its turn, its card fading from `from` beats: one after another
/// over the 0.45 of a beat from then, so none hangs on its spot once the card is gone.
fn leave_at(from: f64, beat: f64, j: usize, n: usize) -> f64 {
    (from + 0.45 * j as f64 / n as f64) * beat
}

/// A screen point.
type Point = (f64, f64);
/// A token's path over a plan's ticks: its middle and its ring's radius at each.
type Path = Vec<(Point, f64)>;

/// What a plan of the line-up's flights ([`Cards::plan_flights`]) checks them against.
struct Plan {
    /// The frames it checks: every [`PLAN_FPS`]th of a second while the tokens are off the card (so every frame at 30
    /// and 60 a second), each with the camera's view and how much of the card shows.
    ticks: Vec<(f64, View, f64)>,
    /// Each fighter's ball as it lands on the stage: its middle and radius.
    lands: Vec<Option<Stands>>,
    /// The card's words.
    words: Vec<[f64; 4]>,
}

impl Plan {
    fn new(c: &Cards, keys: &[CamKey], fighters: &Fighters) -> Plan {
        let ticks = ((c.fade_from() * PLAN_FPS).ceil() as u32..)
            .map(|k| f64::from(k) / PLAN_FPS)
            .take_while(|&t| t < c.bar)
            .map(|t| {
                (
                    t,
                    c.geo.view(cam_at(keys, t), (0.0, 0.0)),
                    c.line_up_a(t).map_or(0.0, |(a, _)| a),
                )
            })
            .collect();
        Plan {
            ticks,
            lands: (0..c.sides.len()).map(|f| fighters.ball3(f, c.bar)).collect(),
            words: c.card_words(false),
        }
    }

    /// Fighter `f`'s token on flight `fl`, tick by tick: its middle and its ring's radius.
    fn path(&self, c: &Cards, f: usize, fl: Flight) -> Path {
        let Some((world, r)) = self.lands[f] else {
            return Vec::new();
        };
        self.ticks
            .iter()
            .map(|(t, v, _)| {
                let (at, r) = c.opening_at(f, fl, *t, v, world, r);
                (at, RING_OUT * r)
            })
            .collect()
    }

    /// The flights with the fighters leaving in `order`, each the first clear one (or the nearest) given those
    /// before it, and the least gap any of them keeps (negative: some token meets something).
    fn in_order(&self, c: &Cards, order: &[usize]) -> (f64, Vec<Flight>) {
        let n = order.len();
        let mut flights = c.flights.clone();
        for (j, &f) in order.iter().enumerate() {
            flights[f].leave = leave_at(fade_beats(c.kind), c.beat, j, n);
        }
        let mut paths: Vec<Path> = Vec::new();
        let mut least = f64::INFINITY;
        for (j, &f) in order.iter().enumerate() {
            if self.lands[f].is_none() {
                continue;
            }
            let waiting: Vec<(f64, (f64, f64))> = order[j + 1..]
                .iter()
                .map(|&g| (flights[g].leave, c.layout.spots[g]))
                .collect();
            // a straight flight leaving late is liked better than a swerve: for each swerve, every leave, every lift
            let first = flights[f].leave;
            let leaves = move || {
                (0..)
                    .map(move |k| first + f64::from(k) * 0.1 * c.beat)
                    .take_while(|&l| l <= c.fade_from() + LAST_LEAVE * c.beat + 1e-9)
            };
            let arcs = |sides: &'static [f64], lifts: &'static [f64]| {
                sides.iter().flat_map(move |&side| {
                    leaves().flat_map(move |leave| lifts.iter().map(move |&lift| Flight { leave, lift, side }))
                })
            };
            let narrow = |fl: &Flight| ARC_SIDES.contains(&fl.side) && ARC_LIFTS.contains(&fl.lift);
            let tries = arcs(&ARC_SIDES, &ARC_LIFTS).chain(arcs(&WIDE_SIDES, &WIDE_LIFTS).filter(|fl| !narrow(fl)));
            let mut best: Option<(f64, Flight, Path)> = None;
            for fl in tries {
                let path = self.path(c, f, fl);
                let s = self.slack(c, f, &path, &paths, &waiting);
                let clear = s >= PLAN_GAP;
                if best.as_ref().is_none_or(|b| s > b.0) {
                    best = Some((s, fl, path));
                }
                if clear {
                    break;
                }
            }
            if let Some((s, fl, path)) = best {
                least = least.min(s);
                flights[f] = fl;
                paths.push(path);
            }
        }
        (least, flights)
    }

    /// How near fighter `f`'s token on `path` comes to what it must keep clear of: the card's words while it shows,
    /// above both the bar's foot and its landing, the tokens on the `planned` paths, and the `waiting`
    /// ones on their spots until they leave. Negative where it meets one.
    fn slack(
        &self,
        c: &Cards,
        f: usize,
        path: &[(Point, f64)],
        planned: &[Path],
        waiting: &[(f64, (f64, f64))],
    ) -> f64 {
        let Some((world, r)) = self.lands[f] else {
            return f64::INFINITY;
        };
        let wait_rr = RING_OUT * c.layout.r;
        let mut least = f64::INFINITY;
        for (k, &(at, rr)) in path.iter().enumerate() {
            let (t, v, a) = &self.ticks[k];
            if *a > 0.0 {
                least = self.words.iter().fold(least, |m, b| m.min(box_gap(at, rr, b)));
            }
            let (land, land_r) = on_screen(v, world, r);
            let land_top = land.1 - RING_OUT * land_r;
            least = least.min(at.1 - rr - land_top.min(TOP_BAR));
            for other in planned {
                let (o, orr) = other[k];
                least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - orr);
            }
            for &(_, o) in waiting.iter().filter(|w| *t < w.0) {
                least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - wait_rr);
            }
        }
        least
    }
}

/// A token's way back onto the line-up card over the last bar ([`Cards::plan_flights`]): when it leaves its square on
/// the stage, the screen points it flies through, from its square as it leaves to its spot (none: straight from its
/// square), and its radius as it leaves.
#[derive(Clone, Debug, PartialEq)]
struct Return {
    leave: f64,
    way: Vec<Point>,
    r: f64,
}

/// The point `u` of the way along the polyline `way`, by length.
fn along(way: &[Point], u: f64) -> Point {
    let lens: Vec<f64> = way
        .windows(2)
        .map(|s| dmath::hypot(s[1].0 - s[0].0, s[1].1 - s[0].1))
        .collect();
    let mut left = u.clamp(0.0, 1.0) * lens.iter().sum::<f64>();
    for (s, len) in way.windows(2).zip(&lens) {
        if left <= *len && *len > 0.0 {
            let k = left / len;
            return (s[0].0 + (s[1].0 - s[0].0) * k, s[0].1 + (s[1].1 - s[0].1) * k);
        }
        left -= len;
    }
    way[way.len() - 1]
}

/// A token over a plan's ticks of the last bar: at each, its middle, its ring's radius and where it is.
type Track = Vec<Option<(Point, f64, Phase)>>;

/// Where a token flying back onto the card is at a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Waiting on its square on the stage.
    Waiting,
    Flying,
    /// Home on its spot on the card.
    Home,
}

/// What a plan of the ways back onto the line-up card over the last bar ([`Cards::plan_flights`]) checks them
/// against.
struct Back<'a> {
    keys: &'a [CamKey],
    /// The frames it checks: every [`PLAN_FPS`]th of a second of the last bar, each with the camera's view and how
    /// much of the card shows.
    ticks: Vec<(f64, View, f64)>,
    /// Each fighter's ball on the stage as the last bar starts: its middle and radius; `None` for one that is
    /// not on the stage (home on the card from the start).
    starts: Vec<Option<Stands>>,
    /// The card's words.
    words: Vec<[f64; 4]>,
}

impl<'a> Back<'a> {
    fn new(c: &Cards, keys: &'a [CamKey], fighters: &Fighters, places: &Places) -> Back<'a> {
        let ticks = ((c.last * PLAN_FPS).ceil() as u32..)
            .map(|k| f64::from(k) / PLAN_FPS)
            .take_while(|&t| t < c.last + c.bar)
            .map(|t| {
                (
                    t,
                    c.geo.view(cam_at(keys, t), (0.0, 0.0)),
                    c.line_up_a(t).map_or(0.0, |(a, _)| a),
                )
            })
            .collect();
        Back {
            keys,
            ticks,
            starts: (0..c.sides.len())
                .map(|f| places.at(f, c.last).and(fighters.ball3(f, c.last)))
                .collect(),
            words: c.card_words(true),
        }
    }

    /// Fighter `f`'s token on its way `ret`, tick by tick.
    fn track(&self, c: &Cards, f: usize, ret: &Return) -> Track {
        let Some((world, r)) = self.starts[f] else {
            return Vec::new();
        };
        let home = ret.leave + RETURN * c.bar;
        self.ticks
            .iter()
            .map(|(t, v, _)| {
                let stage = if *t < ret.leave {
                    Phase::Waiting
                } else if *t < home {
                    Phase::Flying
                } else {
                    return Some((c.layout.spots[f], RING_OUT * c.layout.r, Phase::Home));
                };
                let (at, r) = c.returning_at(f, ret, *t, v, world, r);
                Some((at, RING_OUT * r, stage))
            })
            .collect()
    }

    /// The ways fighter `f` may take leaving at `leave`, most liked first: straight, then bent, then routed round
    /// the card's words, the `homes` (spots taken before it gets there) and the bar.
    fn ways(&self, c: &Cards, f: usize, leave: f64, homes: &[Point]) -> Vec<Return> {
        let Some((world, r)) = self.starts[f] else {
            return Vec::new();
        };
        let v = c.geo.view(cam_at(self.keys, leave), (0.0, 0.0));
        let (p, r) = on_screen(&v, world, r);
        let q = c.layout.spots[f];
        let mut ways = vec![vec![p, q]];
        for lift in RETURN_LIFTS {
            for side in RETURN_SIDES {
                let k = (q.0 + side, q.1 - lift);
                ways.push(
                    (0..=16)
                        .map(|i| {
                            let u = f64::from(i) / 16.0;
                            let (a, b, d) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
                            (a * p.0 + b * k.0 + d * q.0, a * p.1 + b * k.1 + d * q.1)
                        })
                        .collect(),
                );
            }
        }
        ways.extend(self.route(c, p, RING_OUT * r, q, homes));
        ways.into_iter().map(|way| Return { leave, way, r }).collect()
    }

    /// A way from `p` (its ring `rr` there) to the spot `q` on a grid of [`ROUTE_STEP`] pixels that keeps a token
    /// of the card's size, with [`ROUTE_ROOM`] to spare, clear of the card's words (but those its ring is on at
    /// `p`), of the `homes` and of the bar: the shortest, pulled straight between the turns it must make.
    fn route(&self, c: &Cards, p: Point, rr: f64, q: Point, homes: &[Point]) -> Option<Vec<Point>> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let room = RING_OUT * c.layout.r + ROUTE_ROOM;
        let words: Vec<&[f64; 4]> = self.words.iter().filter(|b| box_gap(p, rr, b) >= 0.0).collect();
        let free = |x: Point| {
            x.1 - room >= TOP_BAR
                && words.iter().all(|b| box_gap(x, room, b) >= 0.0)
                && homes
                    .iter()
                    .all(|h| dmath::hypot(x.0 - h.0, x.1 - h.1) >= room + RING_OUT * c.layout.r)
        };
        let (nx, ny) = ((W as f64 / ROUTE_STEP) as i32 + 1, (H as f64 / ROUTE_STEP) as i32 + 1);
        let node = |x: Point| ((x.0 / ROUTE_STEP).round() as i32, (x.1 / ROUTE_STEP).round() as i32);
        let at = |n: (i32, i32)| (f64::from(n.0) * ROUTE_STEP, f64::from(n.1) * ROUTE_STEP);
        let index = |n: (i32, i32)| (n.1 * nx + n.0) as usize;
        let (from, to) = (node(p), node(q));
        let mut cost = vec![f64::INFINITY; (nx * ny) as usize];
        let mut back = vec![usize::MAX; (nx * ny) as usize];
        let mut open = BinaryHeap::new();
        let guess = |n: (i32, i32)| {
            let x = at(n);
            dmath::hypot(x.0 - q.0, x.1 - q.1)
        };
        cost[index(from)] = 0.0;
        open.push(Reverse(((guess(from) * 1000.0) as u64, index(from))));
        // the start's own cells round the square are free to leave by, even where the grid's room says not
        let near_start = |x: Point| dmath::hypot(x.0 - p.0, x.1 - p.1) <= rr;
        while let Some(Reverse((_, i))) = open.pop() {
            let n = ((i as i32) % nx, (i as i32) / nx);
            if n == to {
                break;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let m = (n.0 + dx, n.1 + dy);
                if m.0 < 0 || m.1 < 0 || m.0 >= nx || m.1 >= ny {
                    continue;
                }
                let x = at(m);
                if m != to && !free(x) && !near_start(x) {
                    continue;
                }
                let step = if dx != 0 && dy != 0 {
                    std::f64::consts::SQRT_2
                } else {
                    1.0
                } * ROUTE_STEP;
                let k = cost[i] + step;
                if k < cost[index(m)] {
                    cost[index(m)] = k;
                    back[index(m)] = i;
                    open.push(Reverse((((k + guess(m)) * 1000.0) as u64, index(m))));
                }
            }
        }
        if back[index(to)] == usize::MAX {
            return None;
        }
        let mut cells = vec![q];
        let mut i = back[index(to)];
        while i != index(from) && i != usize::MAX {
            cells.push(at(((i as i32) % nx, (i as i32) / nx)));
            i = back[i];
        }
        cells.push(p);
        cells.reverse();
        // pulled straight: from each point on to the furthest one in clear sight
        let sight = |a: Point, b: Point| {
            let n = (dmath::hypot(b.0 - a.0, b.1 - a.1) / 2.0).ceil().max(1.0) as u32;
            (0..=n).all(|k| {
                let u = f64::from(k) / f64::from(n);
                let x = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                free(x) || near_start(x)
            })
        };
        let mut way = vec![p];
        let mut k = 0;
        while k + 1 < cells.len() {
            let next = (k + 1..cells.len())
                .rev()
                .find(|&j| sight(cells[k], cells[j]))
                .unwrap_or(k + 1);
            way.push(cells[next]);
            k = next;
        }
        Some(way)
    }

    /// The ways with the fighters leaving in `order`, each the first clear one (or the nearest) given those before
    /// it, and the least gap any of them keeps (negative: some token meets something).
    fn in_order(&self, c: &Cards, order: &[usize]) -> (f64, Vec<Return>) {
        let mut rets = c.returns.clone();
        for (j, &f) in order.iter().enumerate() {
            rets[f].leave = return_at(c.last, j);
            rets[f].way.clear();
        }
        let last_leave = c.last + RETURN_LAST_LEAVE * c.bar;
        // those not on the stage are home on the card from the start; a way is routed round those and the spots of
        // the tokens before it
        let homes: Vec<Point> = (0..c.sides.len())
            .filter(|&f| self.starts[f].is_none())
            .map(|f| c.layout.spots[f])
            .collect();
        let mut taken = homes.clone();
        let mut tracks: Vec<Track> = Vec::new();
        let mut least = f64::INFINITY;
        for (j, &f) in order.iter().enumerate() {
            if self.starts[f].is_none() {
                continue;
            }
            // those still to leave wait on their squares
            let waiting: Vec<Track> = order[j + 1..].iter().map(|&g| self.track(c, g, &rets[g])).collect();
            let first = rets[f].leave;
            let leaves = (0..)
                .map(|k| first + f64::from(k) * 0.1 * c.beat)
                .take_while(|&l| l <= last_leave + 1e-9);
            let mut best: Option<(f64, Return, Track)> = None;
            'tries: for leave in leaves {
                for ret in self.ways(c, f, leave, &taken) {
                    let track = self.track(c, f, &ret);
                    let s = self.slack(c, &track, &tracks, &waiting, &homes);
                    let clear = s >= PLAN_GAP;
                    if best.as_ref().is_none_or(|b| s > b.0) {
                        best = Some((s, ret, track));
                    }
                    if clear {
                        break 'tries;
                    }
                }
            }
            if let Some((s, ret, track)) = best {
                least = least.min(s);
                rets[f] = ret;
                tracks.push(track);
                taken.push(c.layout.spots[f]);
            }
        }
        (least, rets)
    }

    /// How near the token on `track` comes, waiting and flying, to what it must keep clear of: once it flies, the
    /// card's words while the card shows (but one its ring is on as it leaves its square, until it is first clear of
    /// it) and the bar; the tokens on the `planned` tracks (flying or home; two waiting on their squares are the
    /// stage's), those `waiting` to be planned on their squares, and the `homes` on the card from the start while it
    /// shows. Negative where it meets one.
    fn slack(&self, c: &Cards, track: &Track, planned: &[Track], waiting: &[Track], homes: &[Point]) -> f64 {
        let mut least = f64::INFINITY;
        let mut clear: Vec<bool> = Vec::new();
        for (k, step) in track.iter().enumerate() {
            let Some((at, rr, phase)) = *step else {
                continue;
            };
            if phase == Phase::Home {
                continue;
            }
            let (_, _, a) = &self.ticks[k];
            if phase == Phase::Flying && clear.is_empty() {
                clear = self.words.iter().map(|b| box_gap(at, rr, b) >= 0.0).collect();
            }
            for (b, clear) in self.words.iter().zip(clear.iter_mut()) {
                let g = box_gap(at, rr, b);
                *clear |= g >= 0.0;
                if *a > 0.0 && *clear {
                    least = least.min(g);
                }
            }
            if phase == Phase::Flying {
                least = least.min(at.1 - rr - TOP_BAR);
            }
            for other in planned.iter().chain(waiting) {
                if let Some((o, orr, os)) = other.get(k).copied().flatten()
                    && !(phase == Phase::Waiting && os == Phase::Waiting)
                    && (os != Phase::Home || *a > 0.0)
                {
                    least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - orr);
                }
            }
            if *a > 0.0 {
                for o in homes {
                    least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - RING_OUT * c.layout.r);
                }
            }
        }
        least
    }
}

/// The frame below the top bar's foot ([`TOP_BAR`]): what is drawn over the bar is left out.
struct UnderBar<'a>(&'a mut Rgb8);

impl UnderBar<'_> {
    fn below(y: i32) -> bool {
        f64::from(y) >= TOP_BAR
    }
}

impl Surface for UnderBar<'_> {
    fn size(&self) -> (usize, usize) {
        self.0.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if Self::below(y) {
            self.0.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if Self::below(y) {
            self.0.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if Self::below(y) {
            self.0.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if Self::below(y) {
            self.0.grey(x, y, k);
        }
    }
}

/// How far a ring round `c` of radius `rr` keeps from the box `b` (`[x0, y0, x1, y1]`, x1 and y1 one past its last
/// pixel); negative where they meet.
fn box_gap(c: (f64, f64), rr: f64, b: &[f64; 4]) -> f64 {
    let dx = (b[0] - c.0).max(c.0 - b[2]).max(0.0);
    let dy = (b[1] - c.1).max(c.1 - b[3]).max(0.0);
    (dx * dx + dy * dy).sqrt() - rr
}

/// The largest ball radius whose rings keep [`RING_GAP`] apart at `step` from middle to middle.
fn apart_r(step: f64) -> f64 {
    (step - RING_GAP) / (2.0 * RING_OUT)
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

/// A winner's two lines on the team photo: PUSHES n and PUT OUT n.
fn stat_lines(w: &Winner) -> (String, String) {
    (format!("PUSHES {}", w.pushes), format!("PUT OUT {}", w.put_out))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::camera::{cam_at, cam_plan};
    use crate::dive::tests::matches;

    fn cards(m: &Match, request: bool) -> Cards {
        let names: Vec<String> = m.fighters.iter().map(|f| f.name.clone()).collect();
        let colors = vec![[120.0, 140.0, 200.0]; names.len()];
        let r = RequestArt {
            handles: vec!["@stagediver_99".to_string()],
            comment: "push them all off".to_string(),
            pick: Some(0),
        };
        Cards::new(m, &Geo::new(m.stage), &names, &colors, request.then_some(&r))
    }

    /// The coin flips clear of VS all through its toss, at 60 frames a second (stills #14).
    #[test]
    fn coin_flips_clear_of_vs() {
        let mut seen = 0;
        for m in matches().iter().filter(|m| m.kind != MatchKind::FreeForAll) {
            for request in [false, true] {
                let c = cards(m, request);
                let vs = mask("VS", 4);
                // VS's box with its ink edge
                let vs_foot = c.layout.vs_y + vs.h as f64 + 1.0;
                let vs_x = (
                    W as f64 / 2.0 - vs.w as f64 / 2.0 - 1.0,
                    W as f64 / 2.0 + vs.w as f64 / 2.0 + 1.0,
                );
                for f in 0..=(c.bar * 60.0) as usize {
                    let ((x, y), r, sx, _) = c.coin_at(f as f64 / 60.0, true);
                    let clear = y - r >= vs_foot + 2.0 || x + r * sx < vs_x.0 || x - r * sx > vs_x.1;
                    assert!(
                        clear,
                        "frame {f}: the coin at {y:.1} r {r:.1} under VS's foot {vs_foot}"
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 1000);
    }

    /// The starter's line keeps clear of the balls' rings and of the coin (stills #13's FLUTES START).
    #[test]
    fn start_line_keeps_clear_of_the_balls() {
        for (i, m) in matches()
            .iter()
            .enumerate()
            .filter(|(_, m)| m.kind != MatchKind::FreeForAll)
        {
            for request in [false, true] {
                let c = cards(m, request);
                let l = &c.layout;
                let (line, s) = start_fit(&starts(&c.side_names, &c.sides, c.opener), c.layout.start_y);
                let hw = f64::from(width(&line, s)) / 2.0 + 1.0;
                let (x0, x1, y0, y1) = (
                    180.0 - hw,
                    180.0 + hw,
                    l.start_y - 1.0,
                    l.start_y + 7.0 * f64::from(s) + 1.0,
                );
                for p in &l.spots {
                    let rr = RING_OUT * l.r;
                    let clear = p.0 + rr <= x0 || p.0 - rr >= x1 || p.1 + rr <= y0 || p.1 - rr >= y1;
                    assert!(clear, "match {i}: {line} over a ball at {p:?}");
                }
                assert!(l.coin_y + COIN_R <= y0, "match {i}: {line} under the coin");
                assert!(y1 + 4.0 <= l.bottom, "match {i}: {line} on the card");
            }
        }
    }

    /// The starter's line keeps out of the apps' buttons at any height on the card, with the longest names: every
    /// kit's squad, every two kits as a pair, every kit alone (the re-review's "TUBA + TROMBONE START").
    #[test]
    fn start_line_keeps_out_of_the_buttons() {
        let kits: Vec<&str> = bf_stagedive::kit::KITS.iter().map(|k| k.fighter).collect();
        let mut lines: Vec<String> = Vec::new();
        for a in &kits {
            lines.push(format!("{a}S START"));
            lines.push(format!("{a} STARTS"));
            for b in &kits {
                lines.push(format!("{a} + {b} START"));
            }
        }
        let mut cut = 0;
        for line in &lines {
            for y in (160..=480).step_by(5) {
                let y = f64::from(y);
                let (shown, s) = start_fit(line, y);
                let hw = width(&shown, s) / 2 + 1;
                let b = (180 - hw, y as i32 - 1, 180 + hw, y as i32 + 7 * s as i32 + 1);
                assert_eq!(
                    crate::config::safe_overshoot(b.0, b.1, b.2, b.3),
                    0,
                    "{line} at {y}: {shown} at scale {s}, {b:?}"
                );
                cut += usize::from(&shown != line);
            }
        }
        eprintln!("start lines cut: {cut} of {}", lines.len() * 65);
    }

    /// [`RING_OUT`] is where a token's ring ends as the card draws it: the furthest ring-coloured pixel from the
    /// ball's middle, to a pixel.
    #[test]
    fn ring_out_is_the_drawn_rings_edge() {
        let ring = [0.0, 255.0, 0.0];
        let paint = Paint {
            colors: &[[255.0, 0.0, 0.0]],
            rings: &[ring],
            kit: None,
        };
        for r in [8.0, 12.0, 13.0] {
            let mut img: Rgb8 = crate::img::Img::new(W, H, 3);
            let c = (180.0, 320.0);
            paint.ball(&mut Pen::new(&mut img, screen()), 0, c, r, 1.0);
            let mut far = 0.0f64;
            for y in 0..H {
                for x in 0..W {
                    let p = img.px(x, y);
                    if p[1] > 128 && p[0] < 64 {
                        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                        far = far.max((dx * dx + dy * dy).sqrt());
                    }
                }
            }
            assert!(
                (far - RING_OUT * r).abs() <= 1.0,
                "radius {r}: the ring ends at {far:.1}, RING_OUT puts it at {:.1}",
                RING_OUT * r
            );
        }
    }

    /// The balls on the line-up card keep their rings apart (stills #11).
    #[test]
    fn card_balls_keep_their_rings_apart() {
        for (i, m) in matches().iter().enumerate() {
            for request in [false, true] {
                let l = &cards(m, request).layout;
                for (a, p) in l.spots.iter().enumerate() {
                    for q in &l.spots[a + 1..] {
                        let d = ((p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1)).sqrt();
                        assert!(
                            d >= 2.0 * RING_OUT * l.r + 4.0,
                            "match {i}: balls {d:.1} apart at radius {:.1}",
                            l.r
                        );
                    }
                }
                assert!(l.r >= 8.0, "match {i}: balls of radius {:.1}", l.r);
            }
        }
    }

    /// The cards of `m` with their flights planned, the fighters and the camera, as the picture makes them.
    fn planned(m: &Match, request: bool) -> (Cards, Fighters, Vec<CamKey>) {
        let mut c = cards(m, request);
        let mut fighters = Fighters::new(m, &Geo::new(m.stage));
        let (from, until) = c.on_stage();
        fighters.show_between(from, until);
        let keys = cam_plan(m, &Geo::new(m.stage));
        c.plan_flights(&keys, &fighters, &Places::new(m));
        (c, fighters, keys)
    }

    /// N1: in bar 1 every token flying from the line-up card to its start square keeps its ring clear of the card's
    /// words while the card shows (the side headings, FLUTES and TROMBONES, among them) and of every other token's
    /// ring (flying, or still on the card), and draws nothing on the bar (its pills); all land on their squares as
    /// turn 1 starts. So does every token flying back onto the card over the last bar as it fades back in (the
    /// headings, the STAGE DIVE stamp, VS and the tokens already home; one whose square on the stage lies under a
    /// word as it leaves may fly off it, never back onto it nor onto another; one waiting on its square is the
    /// stage's), and all are home on their spots by the last frame, which meets frame 0's card. Every kind: the
    /// fixtures, the cracking floor and the three still files, with and without a request, at 60 and 30 frames a
    /// second.
    #[test]
    fn line_up_flights_keep_clear_of_the_words_the_tokens_and_the_pills() {
        let stills = crate::dive::tests::still_matches();
        let all: Vec<&Match> = matches()
            .iter()
            .chain([crate::dive::tests::cracking()])
            .chain(stills.iter())
            .collect();
        let paint = Paint {
            colors: &[],
            rings: &[],
            kit: None,
        };
        let (mut seen, mut least) = ([0; 2], f64::INFINITY);
        for (i, m) in all.iter().enumerate() {
            for request in [false, true] {
                let (c, fighters, keys) = planned(m, request);
                let places = Places::new(m);
                let view = |t: f64| Geo::new(m.stage).view(cam_at(&keys, t), (0.0, 0.0));
                for opening in [true, false] {
                    // the card's words as it files them, the side headings among them
                    let mut scratch: Rgb8 = crate::img::Img::new(W, H, 3);
                    let mut log = DrawLog::new();
                    let shown = if opening { c.fade_from() } else { c.last + c.beat };
                    c.card(
                        &mut scratch,
                        &mut log,
                        shown,
                        1.0,
                        opening,
                        &vec![false; c.sides.len()],
                        &paint,
                    );
                    if m.kind != MatchKind::FreeForAll {
                        for name in c.side_names.iter().map(String::as_str).chain(["STAGE DIVE", "VS"]) {
                            assert!(log.boxes.iter().any(|b| b.info == name), "match {i}: no {name}");
                        }
                    }
                    let words: Vec<[f64; 4]> = log
                        .boxes
                        .iter()
                        .map(|b| [f64::from(b.x0), f64::from(b.y0), f64::from(b.x1), f64::from(b.y1)])
                        .collect();
                    let (from, to) = if opening {
                        (0.0, c.bar)
                    } else {
                        (c.last, c.last + c.bar)
                    };
                    for fps in [60u32, 30] {
                        // over the last bar a token whose square lies under a word as the card fades in may fly off
                        // it, never back onto it nor onto another
                        let mut clear: Vec<Option<Vec<bool>>> = vec![None; c.sides.len()];
                        let frames = (0..)
                            .map(|k| f64::from(k) / f64::from(fps))
                            .skip_while(|&t| t < from)
                            .take_while(|&t| t < to);
                        for t in frames {
                            let (a, card_opening) = c.line_up_a(t).unwrap();
                            assert_eq!(card_opening, opening);
                            let (flying, on_card) = c.flyers(t, opening, &view(t), &fighters, &places);
                            let mut tokens = flying.clone();
                            if a > 0.0 {
                                tokens.extend(
                                    (0..on_card.len())
                                        .filter(|&f| on_card[f])
                                        .map(|f| (f, c.layout.spots[f], c.layout.r)),
                                );
                            }
                            // over the last bar a token waits on its square until it leaves: the stage's, so the
                            // card's words and the other waiting tokens are not its to keep clear of
                            let waits = |f: usize| !opening && t < c.returns[f].leave;
                            for &(f, at, r) in &flying {
                                let rr = RING_OUT * r;
                                let say = format!(
                                    "match {i} (request {request}) at {t:.3}: fighter {f} at ({:.1}, {:.1}) r {r:.1}",
                                    at.0, at.1
                                );
                                if !waits(f) {
                                    let clear = clear[f].get_or_insert_with(|| {
                                        words.iter().map(|b| opening || box_gap(at, rr, b) >= 0.0).collect()
                                    });
                                    for (b, clear) in words.iter().zip(clear.iter_mut()) {
                                        let g = box_gap(at, rr, b);
                                        *clear |= g >= 0.0;
                                        if a > 0.0 && *clear {
                                            assert!(g >= 0.0, "{say} on the card's words at {b:?}");
                                            least = least.min(g);
                                        }
                                    }
                                }
                                for &(o, p, q) in tokens.iter().filter(|o| o.0 != f && !(waits(f) && waits(o.0))) {
                                    let g = dmath::hypot(at.0 - p.0, at.1 - p.1) - rr - RING_OUT * q;
                                    assert!(g >= 0.0, "{say} on fighter {o}'s ring at ({:.1}, {:.1})", p.0, p.1);
                                    least = least.min(g);
                                }
                                seen[usize::from(!opening)] += 1;
                            }
                            // the bar, its pills among it, as it was: the line-up draws nothing over it
                            if !flying.is_empty() {
                                let mut img: Rgb8 = crate::img::Img::new(W, H, 3);
                                c.draw_line_up(&mut img, &mut DrawLog::new(), t, &view(t), &fighters, &places, &paint);
                                for y in 0..TOP_BAR as usize {
                                    for x in 0..W {
                                        assert_eq!(
                                            img.px(x, y),
                                            [0, 0, 0],
                                            "match {i} at {t:.3}: a token on the bar at ({x}, {y})"
                                        );
                                    }
                                }
                            }
                        }
                        // the last frame meets frame 0: the card whole, every token home on its spot
                        if !opening {
                            let t = to - 1.0 / f64::from(fps);
                            assert_eq!(c.line_up_a(t), Some((1.0, false)), "match {i}: the card at {t:.3}");
                            assert_eq!(c.line_up_a(0.0), Some((1.0, true)));
                            for (t, opening) in [(t, false), (0.0, true)] {
                                let (flying, on_card) = c.flyers(t, opening, &view(t), &fighters, &places);
                                assert!(
                                    flying.is_empty() && on_card.iter().all(|&h| h),
                                    "match {i} at {t:.3}: {} flying, {on_card:?} home",
                                    flying.len()
                                );
                            }
                        }
                    }
                }
                // all leave once the card fades and land on their squares as turn 1 starts
                let (end, _) = c.flyers(c.bar - 1e-9, true, &view(c.bar), &fighters, &places);
                assert_eq!(end.len(), m.fighters.len(), "match {i}");
                for (f, at, r) in end {
                    let (w, rw) = fighters.ball3(f, c.bar).unwrap();
                    let (q, rq) = on_screen(&view(c.bar), w, rw);
                    assert!(
                        dmath::hypot(at.0 - q.0, at.1 - q.1) < 0.01 && (r - rq).abs() < 0.01,
                        "match {i}: fighter {f} lands at {at:?}, its square at {q:?}"
                    );
                }
                assert!(c.flyers(c.bar, true, &view(c.bar), &fighters, &places).0.is_empty());
                assert!(
                    c.flights
                        .iter()
                        .all(|fl| fl.leave >= c.fade_from() - 1e-9 && fl.leave < c.bar)
                );
            }
        }
        eprintln!("flying tokens checked: {seen:?} (off the card, back onto it), the least gap {least:.2} px");
        assert!(seen[0] > 2000 && seen[1] > 2000, "{seen:?} flying tokens");
    }

    /// The tokens leave bar 1's line-up card with it: at their turns the first as its own fade starts (a Free For
    /// All's half a beat sooner than a pair's), and as planned none waits on its spot more than a tenth of a beat
    /// once the card is gone, so no token hangs as a bare column over the stage.
    #[test]
    fn tokens_leave_with_their_card() {
        let mut ffa = 0;
        for (i, m) in matches().iter().enumerate() {
            for request in [false, true] {
                let (c, _, _) = planned(m, request);
                let (from, gone) = (c.fade_from(), c.fade_from() + FADE * c.beat);
                // at their turns (before the plan moves some later), the first as the fade starts
                let turns = cards(m, request).flights;
                let first = turns.iter().map(|fl| fl.leave).fold(f64::INFINITY, f64::min);
                assert!(
                    (first - from).abs() < 1e-9,
                    "match {i}: the first leaves at {first:.3}, the fade at {from:.3}"
                );
                for (f, fl) in c.flights.iter().enumerate() {
                    assert!(
                        fl.leave <= gone + 0.1 * c.beat + 1e-9,
                        "match {i}: fighter {f} leaves at {:.3}, its card gone at {gone:.3}",
                        fl.leave
                    );
                }
                ffa += usize::from(m.kind == MatchKind::FreeForAll);
            }
        }
        assert!(ffa > 0, "no Free For All");
    }

    /// R4: the line-up card's flying tokens, with their rings, never reach the top bar (its LV2, LV3 and LOW pills),
    /// flying off the card in bar 1 or back onto it over the last bar, at 60 frames a second.
    #[test]
    fn flying_tokens_keep_under_the_bar() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let (c, fighters, keys) = planned(m, i % 2 == 1);
            let places = Places::new(m);
            let mut f = 0;
            while f64::from(f) / 60.0 < 61.0 {
                let t = f64::from(f) / 60.0;
                f += 1;
                let opening = t < c.bar;
                if !opening && t < c.last {
                    continue;
                }
                let v = Geo::new(m.stage).view(cam_at(&keys, t), (0.0, 0.0));
                for (who, (x, y), r) in c.flyers(t, opening, &v, &fighters, &places).0 {
                    assert!(
                        y - RING_OUT * r >= TOP_BAR,
                        "match {i} at {t:.3}: fighter {who} flies at ({x:.1}, {y:.1}) r {r:.1} over the bar"
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 500, "{seen} flying tokens");
    }
}
