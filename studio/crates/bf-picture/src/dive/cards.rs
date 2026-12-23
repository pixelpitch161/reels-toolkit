//! The cards (design 6.2 VS2, VS1, RN2, KO1, KO2, WN2; the kit's `vsCard13`, `card7`, `koWall13`, `photo13`):
//!
//! - the line-up card on bar 1 (the cover frame), a festival's headline: the stage darkened under it, each side's light
//!   washing in from its side, STAGE DIVE over it in glowing LED lettering, the fighters as big glass balls turning
//!   slowly in their sides' rings, VS between them, a coin that lands on beat 3 on the side that starts, and the
//!   requester's comment pinned as boxing's card draws it; a Free For All's fighters stand left and right in turns down
//!   the card, numbered in their drawn turn order. From beat 4 the card fades round its fighters, which leave it one
//!   after another and fly in planned arcs to their start squares, clear of the card's words, of each other and of the
//!   bar's pills, landing as turn 1 starts, each as the stage's own ball stands there. Over the last bar the card comes
//!   back and the fighters still on the stage fly back onto it, so the last frame meets frame 0;
//! - the round card over the dimmed stage for a one on one's round card turn: ROUND 2 or 3, both fighters and the
//!   score;
//! - the K.O. on the LED wall (in the world): gold, flashing K.O. as the last dive lands, then naming the winners
//!   once the camera has closed in on them;
//! - the team photo plate under the winners' close-up, clear of the winners: each winner with the pushes it landed and
//!   the fighters it put out, a star on the one that put out the most; with a request, CALLED IT or NOT TODAY and the
//!   end ask.
//!
//! The words are filed in the draw log while they stand still; none is ever outside the safe zone. The LED wall's
//! words stand in the part of the wall the frame shows below the top bar (Ruling 40), as the specials'
//! names do, and are filed too.

use bf_core::dmath;
use bf_core::fightfile::Opening;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::time::VIDEO;

use super::banner::{TOP_BAR, WALL_SIGN, WallWords, clip, wall_words};
use super::camera::{CamKey, cam_at};
use super::festival;
use super::fighters::{Fighters, seg};
use super::fx::lerp;
use super::geo::{Geo, Stands, on_screen};
use super::hud::{
    Align, GOLD, INK, PIECES_GONE, PLATE, Paint, READS, TOKEN_RING, VS_GOLD, WHITE, bump, cut_to, ease, ease_out, note,
    screen, side_name, write,
};
use super::neon::{Plate, Sign, banded, contrast, halo, legible, mask_glow, star, tube};
use super::pen::{Pen, mix};
use super::places::Places;
use super::runs;
use crate::bold::opening::look::chat_card;
use crate::bold::opening::{OpeningFx, clean, fit, mask, width};
use crate::bold::px::{self, Surface};
use crate::boxlook::View;
use crate::camera::V3;
use crate::config::{H, SAFE, W};
use crate::img::Rgb8;
use crate::scene;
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
const CARD_X0: f64 = 12.0;
const CARD_X1: f64 = 348.0;
/// The middles of the two sides' columns on the card, and of a Free For All's two.
const COL_X: [f64; 2] = [88.0, 272.0];
const FFA_COL: [f64; 2] = [70.0, 284.0];
/// The line-up card's top (the top bar comes once it has gone): its lit edge just over the safe zone's; and the round
/// card's, under the bar.
const CARD_TOP: f64 = SAFE.1 as f64 - 3.0;
const ROUND_TOP: f64 = TOP_BAR + 9.0;
/// The lowest anything on the card stands.
const CARD_FOOT: f64 = SAFE.3 as f64 - 8.0;
/// STAGE DIVE's lettering, and the stamp's force it lands with.
const HEADLINE: Sign = Sign {
    col: [255.0, 52.0, 138.0],
    hot: [255.0, 232.0, 240.0],
    glow: (0.9, 13.0),
};
/// How many times the balls on the cards turn to and fro over the video, and how far, degrees.
const TURNS: f64 = 14.0;
const TURN_BY: f64 = 26.0;
/// The words on the card keep clear of the apps' buttons: below this, no further right than [`BUTTONS_X`].
const BUTTONS_Y: f64 = SAFE_BUTTONS_Y as f64;
const SAFE_BUTTONS_Y: i32 = crate::config::SAFE_BUTTONS.1;
const BUTTONS_X: f64 = crate::config::SAFE_BUTTONS.0 as f64 - 2.0;
/// The team photo's plate: its sides and its lowest foot.
const PHOTO_X0: f64 = 64.0;
const PHOTO_X1: f64 = 296.0;
const PHOTO_FOOT: f64 = SAFE.3 as f64 - 4.0;
/// How wide it is for one winner alone. It has no title: the LED wall over it names the winners.
const PHOTO_ONE_W: f64 = 176.0;
/// The counts beside a winner's ball: how far from the ball's middle they start, and how much higher than under it what
/// follows them stands.
const BESIDE: f64 = 36.0;
const BESIDE_UP: f64 = 39.0;
/// A winner's ball on it, and in a table's narrower columns.
const PHOTO_R: f64 = 17.0;
const TABLE_R: f64 = 15.0;
/// How long its counts take to run up, seconds; when its star lands after that, and from how much bigger; and when a
/// shine passes over it, by how much of its time has gone, and how long that takes.
const COUNT_UP: f64 = 0.9;
const STAR_DROP: (f64, f64) = (0.22, 4.0);
const SHINE: (f64, f64) = (0.55, 1.1);
/// Where a team photo's table of counts starts its winners' columns, from the plate's left: right of PUT OUT.
const TABLE_X: f64 = 98.0;
const GREY: V3 = [184.0, 182.0, 200.0];
const PALE: V3 = [200.0, 194.0, 224.0];

/// Where everything stands on the line-up card.
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    /// The headline's top, and a cell of its lettering.
    sign_y: f64,
    sign_cell: i32,
    /// The pinned comment, its middle up and down, and its words for the log.
    chat: Option<(OpeningFx, f64, String)>,
    /// The names' top (two sides) or the order's first row's middle (a Free For All).
    names_y: f64,
    name_scale: u32,
    /// VS's scale and top, the coin's middle, the starter's line's top.
    vs: u32,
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

/// Where the team photo's plate stands and how it is laid out: its sides, its top, whether each winner's counts stand beside its ball, not under it: a flatter
/// plate, for one or two winners.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Photo {
    x0: f64,
    x1: f64,
    y0: f64,
    beside: bool,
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
    /// The largest ball a token waiting to leave the card in bar 1 shrinks to: one of [`LEAVE_R`].
    leave_r: f64,
    /// The largest ball of a token on its way back: one of [`RETURN_R`].
    way_r: f64,
    /// A one on one's round cards: start, end, the round, the score.
    rounds: Vec<(f64, f64, u8, [u8; 2])>,
    /// The winners' side, what the K.O. calls them, and the team photo.
    winner: Option<u8>,
    win_name: String,
    winners: Vec<Winner>,
    /// Where the team photo's plate stands.
    photo: Photo,
    /// Where on the LED wall K.O. and the winners' name stand ([`Cards::plan_wall`]).
    lean: [(f64, f64); 2],
    /// How big a cell of each one's letters is at most: the camera moves, and the letters stay the size they are.
    cells: [f64; 2],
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
        let side_names: Vec<String> = (0..2)
            .map(|s| side_name(&super::stand_in::new_match(m), &names, s))
            .collect();
        let fx = request.map(|r| (opening_fx(r, &names, colors), r.comment.clone()));
        let opener = m.order.first().copied().unwrap_or(0);
        let layout = layout(m, fx, &names, &side_names);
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
        let mut cards = Cards {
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
            leave_r: LEAVE_R[0],
            way_r: RETURN_R[0],
            rounds,
            winner: m.winner,
            win_name,
            winners,
            photo: Photo {
                x0: PHOTO_X0,
                x1: PHOTO_X1,
                y0: 0.0,
                beside: false,
            },
            lean: [(0.0, 0.0); 2],
            cells: [f64::INFINITY; 2],
            answer,
        };
        cards.photo.y0 = PHOTO_FOOT - cards.photo_h(false);
        cards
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
        // (the flash is two frames long at most)
        (a > 0.0).then(|| (a, f64::from(u8::from(t < k + FLASH))))
    }

    /// The LED wall at the K.O. at `t`, on the wall's own page through `pen`, `size` wide and high: a deep gold, a
    /// flash as the last dive lands, turning rays and slow bands of brighter gold, and a wave of light running out on
    /// every beat. Its words stand on it as [`Cards::wall_name`] says.
    pub fn draw_ko_wall(&self, pen: &mut Pen, size: (f64, f64), t: f64) {
        let Some((a, fl)) = self.ko_light(t) else {
            return;
        };
        let (x0, y0, x1, y1) = (0.0, 0.0, size.0, size.1);
        let on_beat = (t / self.beat).rem_euclid(1.0);
        pen.rect(x0, y0, x1 - x0, y1 - y0, WALL_GOLD, a);
        let (mx, my) = ((x0 + x1) / 2.0, y1 - 0.12 * size.0);
        for i in 0..18 {
            let an = f64::from(i) * dmath::TAU / 18.0 + t * 0.5;
            let tri = [
                (mx, my),
                (mx + dmath::cos(an - 0.09) * size.0, my + dmath::sin(an - 0.09) * size.0),
                (mx + dmath::cos(an + 0.09) * size.0, my + dmath::sin(an + 0.09) * size.0),
            ];
            let cut = clip(&tri, (x0, y0, x1, y1));
            if cut.len() >= 3 {
                let (col, k) = if i % 2 == 0 {
                    (WALL_LIT, 0.55)
                } else {
                    (WALL_DEEP, 0.45)
                };
                pen.poly(&cut, col, k * a);
            }
        }
        for i in 0..2 {
            let v = (on_beat + f64::from(i)) / 2.0;
            pen.ring(
                (mx, my),
                0.72 * size.0 * v,
                0.05 * size.0,
                WALL_LIT,
                0.8 * (1.0 - v) * a,
            );
        }
        // it sinks to a deep amber as it names the winners, so that the beams and the light on them tell
        let named = self.t_named();
        let sunk = ease(seg(t, named - 0.5, named + 0.4)) * (1.0 - ease(seg(t, self.last - self.beat, self.last)));
        pen.rect(x0, y0, x1 - x0, y1 - y0, WALL_SUNK, 0.46 * sunk * a);
        pen.rect(x0, y0, x1 - x0, y1 - y0, WHITE, 0.6 * fl * a);
    }

    /// The K.O. wall's words at `t` on the wall the camera `view` shows, where they stand, how they are written and how
    /// much of them shows: K.O. until the camera has closed in on the winners, then their name, in the part of the wall
    /// below the top bar ([`wall_words`]).
    pub(super) fn wall_name(&self, view: &View, t: f64) -> Option<(&str, WallWords, Sign, f64)> {
        let (a, _) = self.ko_light(t)?;
        let named = t >= self.t_named();
        let at = self.wall_at(view, named, self.lean[usize::from(named)])?;
        Some((self.wall_text(t), at, WALL_SIGN, a))
    }

    /// Where K.O. (or the winners' name, when `named`) stands on the wall seen through `view`, leaning to `lean`: on
    /// all of the wall the safe zone has, for the bar breaks and goes.
    fn wall_at(&self, view: &View, named: bool, lean: (f64, f64)) -> Option<WallWords> {
        let text = if named { self.win_name.as_str() } else { "K.O." };
        let most = if named { NAME_MOST } else { 10.0 };
        // (`wall_words` takes it for the whole-stage view)
        let steady = (self.cells[usize::from(named)] + 0.01) * self.geo.whole().2 / view.zoom();
        // (the name has all of the height there is)
        let tall = if named { 1.0 } else { 0.9 };
        wall_words(&self.geo, view, 0.0, text, steady.min(most), tall, lean)
    }

    /// When the winners' name takes K.O.'s place on the wall: as the camera has closed in on them, K.O. read by then.
    pub(super) fn t_named(&self) -> f64 {
        self.t_ko
            .map_or(self.t_close, |k| self.t_close.max(k + PIECES_GONE + KO_READ))
            .min(self.last)
    }

    /// Holds the K.O. until the last dive is in the crowd's hands, as `fighters` fly it ([`Fighters::ko_shown`]); the camera
    /// closes in on the winners by the record.
    pub fn wait_for_dives(&mut self, m: &Match, fighters: &Fighters) {
        self.t_ko = fighters.ko_shown(m);
    }

    /// Finds where on the LED wall K.O. and the winners' name stand so that no fighter before the wall hides their letters:
    /// each in the middle of it, or as far to a side or up as it takes, the same place for as long as it stands. `keys` is
    /// the camera, `fighters` says where the fighters are.
    pub fn plan_wall(&mut self, keys: &[CamKey], fighters: &Fighters) {
        let Some(k) = self.t_ko.filter(|_| self.winner.is_some()) else {
            return;
        };
        for (named, from, to) in [(false, k, self.t_named()), (true, self.t_named(), self.last)] {
            let shots: Vec<_> = (0..)
                .map(|i| from + 0.05 * f64::from(i))
                .take_while(|&t| t < to)
                .map(|t| {
                    let (view, tp) = (self.geo.view(cam_at(keys, t), (0.0, 0.0)), fighters.picture_time(t));
                    let balls: Vec<_> = (0..self.sides.len())
                        .filter_map(|f| fighters.drawn3(f, tp).map(|(at, r)| on_screen(&view, at, r)))
                        .collect();
                    (view, balls)
                })
                .collect();
            // the winners' name keeps the size it has room for all the while
            if named {
                let cells = shots
                    .iter()
                    .filter_map(|(view, _)| Some(self.wall_at(view, named, (0.0, 0.0))?.cell));
                self.cells[1] = cells.fold(f64::INFINITY, f64::min);
            }
            // how much of the letters' box the balls hide, over all the shots
            let hidden = |cards: &Cards, lean: (f64, f64)| -> f64 {
                shots
                    .iter()
                    .filter_map(|(view, balls)| Some((cards.wall_at(view, named, lean)?.bx.map(f64::from), balls)))
                    .flat_map(|(b, balls)| {
                        balls.iter().map(move |&((x, y), r)| {
                            let w = b[2].min(x + r + 1.0) - b[0].max(x - r - 1.0);
                            let h = b[3].min(y + r + 1.0) - b[1].max(y - r - 1.0);
                            w.max(0.0) * h.max(0.0)
                        })
                    })
                    .sum()
            };
            let (mut least, mut kept) = (f64::INFINITY, self.cells);
            loop {
                let mut best: Option<(f64, (f64, f64))> = None;
                for lean in LEANS {
                    let h = hidden(self, lean);
                    if best.is_none_or(|b| h < b.0) {
                        best = Some((h, lean));
                    }
                    if h <= 0.0 {
                        break;
                    }
                }
                let Some((h, lean)) = best else { break };
                if h < least {
                    (least, self.lean[usize::from(named)], kept) = (h, lean, self.cells);
                }
                if h <= 0.0 || !named || self.cells[1] <= 4.0 {
                    break;
                }
                // (a hop still reaches them: a size smaller)
                self.cells[1] -= 1.0;
            }
            self.cells = kept;
        }
    }

    /// Files the K.O. wall's words at `t` in `log` while they stand still.
    pub(super) fn note_wall_name(&self, log: &mut DrawLog, view: &View, t: f64) {
        if let Some((text, w, _, a)) = self.wall_name(view, t)
            && a >= 0.999
        {
            log.note(w.bx[0], w.bx[1], w.bx[2], w.bx[3], Kind::Label, text);
        }
    }

    /// The K.O. wall's words at `t`: K.O. until the camera has closed in on the winners, then their name.
    pub(super) fn wall_text(&self, t: f64) -> &str {
        if t < self.t_named() {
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

    /// The round card, if one stands at `t`: the stage dims under ROUND 2 or 3, each side's fighter with its name in
    /// its colour, and the score between them.
    fn draw_round_card(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(&(t0, t1, round, score)) = self.rounds.iter().find(|r| t >= r.0 && t < r.1) else {
            return;
        };
        let a = ease_out(seg(t, t0, t0 + 0.35)).min(1.0 - seg(t, t1 - 0.3, t1));
        let first = |side: u8| self.sides.iter().position(|&x| x == side);
        let cols = [0, 1].map(|s| first(s).map_or(GREY, |f| paint.ring(f)));
        backdrop(img, cols, t, a);
        // above the apps' buttons
        let (cx, y0) = (W as f64 / 2.0, ROUND_TOP);
        // (a fighter on the stage stands behind the score: the glass is nearly solid)
        plate(img, (24.0, y0, 336.0, y0 + 131.0), 0.95, cols, a);
        let still = a >= 0.999;
        let mut log = still.then_some(log);
        let title = format!("ROUND {round}");
        let b = glowing(
            img,
            &title,
            3,
            (cx, y0 + 9.0),
            Align::Centre,
            WHITE,
            [150.0, 110.0, 255.0],
            a,
        );
        note(log.as_deref_mut(), b, &title);
        // both names at the scale that fits them both
        let room = ROUND_NAME_W as i32;
        let s = if self.side_names.iter().all(|n| width(n, 2) <= room) {
            2
        } else {
            1
        };
        for side in 0..2u8 {
            let x = cx + if side == 0 { -108.0 } else { 108.0 };
            if let Some(f) = first(side) {
                paint.big_ball(img, f, (x, y0 + 70.0), 28.0, self.yaw(f, t, paint), 1.0, a);
            }
            let name = cut_to(&self.side_names[side as usize], room, s);
            let col = cols[usize::from(side)];
            let y = y0 + 110.0 + 3.5 * f64::from(2 - s);
            let b = glowing(img, &name, s, (x, y), Align::Centre, legible(col, INK, READS), col, a);
            note(log.as_deref_mut(), b, &name);
        }
        let line = format!("{} - {}", score[0], score[1]);
        let b = glowing(img, &line, 4, (cx, y0 + 56.0), Align::Centre, VS_GOLD, AMBER, a);
        note(log, b, &line);
    }

    /// The team photo under the winners' close-up, from when the camera has closed in until the last bar.
    fn draw_photo(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(side) = self.winner else {
            return;
        };
        if self.winners.is_empty() || t < self.t_close || t >= self.last + 0.3 {
            return;
        }
        let a = ease_out(seg(t, self.t_close, self.t_close + 0.35)) * (1.0 - ease(seg(t, self.last, self.last + 0.3)));
        if a <= 0.0 {
            return;
        }
        let Photo { x0, x1, y0, beside } = self.photo;
        let h = self.photo_h(beside);
        let y0 = y0 + ((1.0 - a) * 26.0).round();
        let mut log = (a >= 0.999).then_some(log);
        let w = x1 - x0;
        let cx = (x0 + x1) / 2.0;
        let col = self
            .sides
            .iter()
            .position(|&s| s == side)
            .map_or(GOLD, |f| paint.ring(f));
        plate(img, (x0, y0, x1, y0 + h), 0.8, [col; 2], a);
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
        // on the left, each winner's numbers under its ball (stills #13); or beside each ball
        let columns = beside || self.counts_fit_columns();
        let (left, right) = if columns { (x0, x1) } else { (x0 + TABLE_X, x1 - 8.0) };
        let y = y0 + 31.0;
        // the counts' scale, and their two rows
        let (s, rows) = match (beside, self.winners.len()) {
            (false, _) => (2, (y0 + 56.0, y0 + 74.0)),
            (true, 1) => (2, (y - 16.0, y + 2.0)),
            (true, _) => (1, (y - 9.0, y + 2.0)),
        };
        let words = |img: &mut Rgb8, text: &str, x: f64, y: f64, align: Align, ink: V3| {
            write(&mut Pen::new(img, screen()), text, s, (x, y), align, ink, Some(INK), a)
        };
        if !columns {
            for (label, row, ink) in [("PUSHES", rows.0, WHITE), ("PUT OUT", rows.1, VS_GOLD)] {
                let b = words(img, label, x0 + 10.0, row, Align::Left, ink);
                note(log.as_deref_mut(), b, label);
            }
        }
        let colw = (right - left) / self.winners.len() as f64;
        // the counts run up as the plate stands, each winner's a moment after the one before it
        let counted = |i: usize| {
            let from = self.t_close + 0.3 + 0.12 * i as f64;
            ease_out(seg(t, from, from + COUNT_UP))
        };
        let stars = self.t_close + 0.3 + COUNT_UP + 0.12 * (self.winners.len() - 1) as f64;
        let ball_r = if colw >= 50.0 { PHOTO_R } else { TABLE_R };
        for (i, win) in self.winners.iter().enumerate() {
            let (pushes, outs) = stat_lines(win);
            let up = |n: u32| (f64::from(n) * counted(i)).round() as u32;
            let now = Winner {
                pushes: up(win.pushes),
                put_out: up(win.put_out),
                ..win.clone()
            };
            let shown = stat_lines(&now);
            // a ball and the counts beside it stand in the middle of their column
            let long = f64::from(width(&pushes, s).max(width(&outs, s)));
            let x = left + colw * (i as f64 + 0.5) - if beside { (long + BESIDE) / 2.0 } else { 0.0 };
            paint.big_ball(img, win.who, (x, y), ball_r, self.yaw(win.who, t, paint), 1.0, a);
            if Some(i) == best && t >= stars {
                let beat = 1.0 - (t / self.beat).rem_euclid(1.0);
                let at = (x + ball_r + 1.0, y - ball_r + 2.0);
                // it comes down from over the plate, turning, and lands with a glint
                let fell = seg(t, stars, stars + STAR_DROP.0);
                let far = (1.0 - fell) * (1.0 - fell);
                star(
                    img,
                    (at.0 + 14.0 * far, at.1 - 26.0 * far),
                    (9.5 + 1.2 * beat) * (1.0 + (STAR_DROP.1 - 1.0) * far * 0.6),
                    -0.3 + 2.4 * far,
                    VS_GOLD,
                    0.5 + 0.4 * beat,
                    a,
                );
                glint(img, at, seg(t, stars + STAR_DROP.0, stars + STAR_DROP.0 + 0.4), a);
            }
            let (p, o) = if columns {
                shown
            } else {
                (now.pushes.to_string(), now.put_out.to_string())
            };
            let (x, align) = if beside {
                (x + BESIDE, Align::Left)
            } else {
                (x, Align::Centre)
            };
            let b1 = words(img, &p, x, rows.0, align, WHITE);
            let b2 = words(img, &o, x, rows.1, align, VS_GOLD);
            let both = [b1[0].min(b2[0]), b1[1], b1[2].max(b2[2]), b2[3]];
            note(
                log.as_deref_mut(),
                both,
                &format!("{}: {pushes}, {outs}", self.names[win.who]),
            );
        }
        let from = lerp(self.t_close, self.last, SHINE.0);
        shine(img, (x0, y0, x1, y0 + h), seg(t, from, from + SHINE.1), a);
        if let Some((line, won)) = &self.answer {
            // the answer on a lit pill, the end ask under it
            let (y, lead) = if beside {
                (y0 + 101.0 - BESIDE_UP, 17.0)
            } else {
                (y0 + 101.0, 19.0)
            };
            let (line, s) = fit(line, (w - 28.0) as i32, &[1]);
            let lw = f64::from(width(&line, s));
            let lit = if *won { VS_GOLD } else { PALE };
            Plate {
                bx: (cx - lw / 2.0 - 7.0, y - 4.0, cx + lw / 2.0 + 7.0, y + 11.0),
                r: 4.0,
                fill: (mix(lit, WHITE, 0.4), lit),
                cover: 1.0,
                edge: (tube(lit), tube(lit)),
                line: 1.0,
                glow: (0.7, 6.0),
            }
            .draw(img, a);
            let b = write(
                &mut Pen::new(img, screen()),
                &line,
                s,
                (cx, y),
                Align::Centre,
                INK,
                None,
                a,
            );
            note(log.as_deref_mut(), b, &line);
            let b = glowing(img, END_ASK, 1, (cx, y + lead), Align::Centre, WHITE, col, a);
            note(log, b, END_ASK);
        }
    }

    /// The team photo's height: with a request, two lines more; with the counts beside the balls (`beside`), two less.
    fn photo_h(&self, beside: bool) -> f64 {
        let h = if self.answer.is_some() { 134.0 } else { 96.0 };
        match (beside, self.answer.is_some()) {
            (false, _) => h,
            (true, true) => h - 2.0 - BESIDE_UP,
            (true, false) => h - BESIDE_UP,
        }
    }

    /// Whether every winner's counts fit under its ball at scale 2 (PUSHES n, PUT OUT n); else they stand in a
    /// table.
    fn counts_fit_columns(&self) -> bool {
        let colw = (PHOTO_X1 - PHOTO_X0) / self.winners.len().max(1) as f64;
        self.winners.iter().all(|w| {
            let (p, o) = stat_lines(w);
            f64::from(width(&p, 2).max(width(&o, 2))) <= colw - 16.0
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
        for (f, at, r) in flying {
            // on its way to the stage it turns as the stage's own ball stands, and its ring stays behind for the one
            // on the boards
            let there = if opening {
                ease(seg(t, self.flights[f].leave, self.bar))
            } else {
                1.0 - ease(seg(t, self.returns[f].leave, self.returns[f].leave + RETURN * self.bar))
            };
            let yaw = self.yaw(f, t, paint);
            let world = fighters.ball3(f, if opening { self.bar } else { self.last });
            let stage = world.map_or(yaw, |(w, _)| stage_yaw(f, w, paint));
            let ring = 1.0 - seg(there, 0.72, 1.0);
            paint.big_ball(img, f, at, r, yaw + (stage - yaw) * there, ring, 1.0);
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

    /// How fighter `f`'s instrument is turned on a card at `t`: slowly to and fro, a whole number of times over the
    /// video.
    fn yaw(&self, f: usize, t: f64, paint: &Paint) -> f64 {
        paint.yaw(f).0 + TURN_BY * dmath::sin(dmath::TAU * TURNS * t / VIDEO + 1.3 * f as f64)
    }

    /// When bar 1's line-up card starts to fade ([`FADE_FROM`]), in seconds: from then on its fighters are drawn whole
    /// over it, waiting on their spots for their turn to leave.
    fn fade_from(&self) -> f64 {
        fade_beats(self.kind) * self.beat
    }

    /// The radius of a token waiting on its spot at `t` for its flight off the card: the card's, and as that fades it
    /// draws in to `leave_r`.
    fn waiting_r(&self, t: f64) -> f64 {
        let r = self.layout.r;
        let u = ease(seg(t, self.fade_from(), self.fade_from() + GATHER * self.beat));
        r + (r.min(self.leave_r) - r) * u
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
        let (p, rp) = (self.layout.spots[f], self.waiting_r(t));
        let (q, rq) = on_screen(cam, world, r);
        let b = bump(u);
        let at = (p.0 + (q.0 - p.0) * u + fl.side * b, p.1 + (q.1 - p.1) * u - fl.lift * b);
        // a big ball shrinks to the stage's size as it lifts off, as fast as its place among the others asks for
        let off = dmath::hypot(at.0 - p.0, at.1 - p.1);
        let slow = rp + (rq - rp) * u * u;
        let quick = rp - (off - 2.0).max(0.0) / RING_OUT;
        (at, if rp > rq { quick.min(slow).max(rq) } else { slow })
    }

    /// Fighter `f`'s token on its way `ret` back onto the line-up card over the last bar at `t`, through the camera's
    /// view `cam`, from its ball at `world` of radius `r` on the stage: its middle and radius on the screen. It waits
    /// on its square until it leaves, then flies through its way's points to its spot (straight from its square when
    /// the way is not planned), small on its way and growing to the card's size at its end, and is home [`RETURN`]
    /// of a bar after it leaves.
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
        // small on its way, so it finds one between the big balls that are home; it grows to the card's size over the
        // last few pixels, no faster than its place among them has room for
        let small = self.way_r.min(self.layout.r);
        let left = (1.0 - u / RETURN_SHRINK).max(0.0);
        let near = dmath::hypot(at.0 - q.0, at.1 - q.1);
        let come = (self.layout.r - (near - 4.0).max(0.0) / RING_OUT).max(small);
        (at, come + (rp - come) * left * left)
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
        let spots = self.layout.spots.clone();
        let plan = Plan::new(self, keys, fighters);
        let far = |f: usize| {
            plan.lands[f].map_or(0.0, |(w, _)| {
                let q = plan.ticks.last().map_or((0.0, 0.0), |(_, v, _)| on_screen(v, w, 1.0).0);
                dmath::hypot(q.0 - spots[f].0, q.1 - spots[f].1)
            })
        };
        // the tokens wait as big as the card has them, and draw in only where no flight between them is clear
        let mut best: Option<(f64, f64, Vec<Flight>)> = None;
        for leave_r in LEAVE_R {
            self.leave_r = leave_r;
            let floor = best.as_ref().map_or(f64::NEG_INFINITY, |b| b.0);
            let Some((slack, flights)) = self.best_order(&far, floor, |order, floor| plan.in_order(self, order, floor))
            else {
                break;
            };
            if best.as_ref().is_none_or(|b| slack > b.0) {
                best = Some((slack, leave_r, flights));
            }
            if slack >= SIZE_GAP {
                break;
            }
        }
        if let Some((_, leave_r, flights)) = best {
            self.leave_r = leave_r;
            self.flights = flights;
        }
        let back = Back::new(self, keys, fighters, places);
        let far = |f: usize| {
            back.starts[f].map_or(0.0, |(w, _)| {
                let p = back
                    .ticks
                    .first()
                    .map_or((0.0, 0.0), |(_, v, _)| on_screen(v, w, 1.0).0);
                dmath::hypot(p.0 - spots[f].0, p.1 - spots[f].1)
            })
        };
        // as big as they may be on their way; smaller only where no way between the balls at home is clear
        let mut best: Option<(f64, f64, Vec<Return>)> = None;
        for way_r in RETURN_R {
            self.way_r = way_r;
            let floor = best.as_ref().map_or(f64::NEG_INFINITY, |b| b.0);
            let Some((slack, returns)) = self.best_order(&far, floor, |order, floor| back.in_order(self, order, floor))
            else {
                break;
            };
            if best.as_ref().is_none_or(|b| slack > b.0) {
                best = Some((slack, way_r, returns));
            }
            if slack >= SIZE_GAP {
                break;
            }
        }
        if let Some((_, way_r, returns)) = best {
            self.way_r = way_r;
            self.returns = returns;
        }
    }

    /// The least gap and the plan `run` makes in the first order that keeps every flight clear, else in the one that
    /// comes nearest; `far` is how far each fighter flies. A plan whose gap is no more than `floor` is of no use, so
    /// `run`, given that and the best order's so far, may give up on it.
    fn best_order<T>(
        &self,
        far: &dyn Fn(usize) -> f64,
        floor: f64,
        run: impl Fn(&[usize], f64) -> (f64, T),
    ) -> Option<(f64, T)> {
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
            let (slack, plan) = run(order, best.as_ref().map_or(floor, |b| b.0.max(floor)));
            let clear = slack >= PLAN_GAP;
            if best.as_ref().is_none_or(|b| slack > b.0) {
                best = Some((slack, plan));
            }
            if clear {
                break;
            }
        }
        best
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
            stands: &[],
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
        let cx = W as f64 / 2.0;
        let ffa = self.kind == MatchKind::FreeForAll;
        let side_col = |s: u8| self.sides.iter().position(|&x| x == s).map_or(WHITE, |f| paint.ring(f));
        let cols = if ffa {
            [festival::LINE, festival::LINE2]
        } else {
            [side_col(0), side_col(1)]
        };
        backdrop(img, cols, t, a);
        // (dense enough that the requester's sign in the crowd does not show through the names)
        plate(img, (CARD_X0, CARD_TOP, CARD_X1, l.bottom), 0.9, cols, a);
        self.headline(img, log.as_deref_mut(), t, a, opening);
        // the pinned comment, as boxing's card draws it, lit round its edge
        if let Some((fx, cy, words)) = &l.chat {
            let c = ((W / 2) as i32, cy.round() as i32);
            if let Some(r) = chat_card(img, fx, c, a) {
                let col = [150.0, 118.0, 255.0];
                Plate {
                    bx: (
                        f64::from(r[0]) - 1.0,
                        f64::from(r[1]) - 1.0,
                        f64::from(r[2]) + 1.0,
                        f64::from(r[3]) + 1.0,
                    ),
                    r: 3.0,
                    fill: PLATE,
                    cover: 0.0,
                    edge: (col, col),
                    line: 1.0,
                    glow: (0.5, 7.0),
                }
                .draw(img, a);
                note(log.as_deref_mut(), [r[0] - 1, r[1] - 1, r[2] + 3, r[3] + 4], words);
            }
        }
        for f in (0..self.sides.len()).filter(|&f| on_card[f]) {
            let glow = 0.5 + 0.2 * self.pulse(t);
            halo(img, l.spots[f], RING_OUT * l.r, 0.8 * l.r, paint.ring(f), glow * a);
            paint.big_ball(img, f, l.spots[f], l.r, self.yaw(f, t, paint), 1.0, a);
        }
        if ffa {
            self.running_order(img, log, a, paint);
            return;
        }
        for side in 0..2u8 {
            let s = l.name_scale;
            let col = side_col(side);
            let whole = &self.side_names[side as usize];
            let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
            for (k, name) in name_lines(whole).into_iter().enumerate() {
                let name = cut_to(name, NAME_ROOM, s);
                let nw = f64::from(width(&name, s));
                let y = l.names_y + NAME_STEP * f64::from(s) * k as f64;
                // (a long name stands as near over its column as the safe zone lets it)
                let (l, r) = (f64::from(SAFE.0) + 1.0 + nw / 2.0, f64::from(SAFE.2) - 1.0 - nw / 2.0);
                let mut x = COL_X[side as usize].max(l).min(r);
                if side == 1 && y + 7.0 * f64::from(s) + 2.0 > BUTTONS_Y {
                    x = x.min(BUTTONS_X - nw / 2.0);
                }
                let r = glowing(img, &name, s, (x, y), Align::Centre, legible(col, INK, READS), col, a);
                b = [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[2]), b[3].max(r[3])];
            }
            note(log.as_deref_mut(), b, whole);
        }
        let b = glowing(img, "VS", l.vs, (cx, l.vs_y), Align::Centre, VS_GOLD, AMBER, a);
        note(log.as_deref_mut(), b, "VS");
        // the coin: tossed in place under VS (it swells as it flips, never reaching up to VS), it lands on the
        // side that starts as beat 3 starts, so the starter's line stands a beat before the card fades
        let (c, r, sx, showing) = self.coin_at(t, opening);
        let landed = if opening { t - COIN_LANDS * self.beat } else { -1.0 };
        coin(img, c, r, sx, side_col(showing), t, landed, a);
        if landed >= 0.0 {
            let (line, s, cx) = start_fit(&starts(&self.side_names, &self.sides, self.opener), l.start_y);
            let col = side_col(self.opener);
            let k = (landed / 0.12).clamp(0.0, 1.0);
            let hw = f64::from(width(&line, s)) / 2.0;
            let grow = 5.0 * bump(landed / 0.24);
            let flash = 1.0 - seg(landed, 0.0, 0.3);
            let lit = mix(col, WHITE, 0.8 * flash);
            Plate {
                bx: (
                    cx - hw - 9.0 - grow,
                    l.start_y - 5.0,
                    cx + hw + 9.0 + grow,
                    l.start_y + 7.0 * f64::from(s) + 5.0,
                ),
                r: 6.0,
                fill: (mix(lit, WHITE, 0.4), lit),
                cover: 1.0,
                edge: (tube(col), tube(col)),
                line: 1.0,
                glow: (0.9 + 0.5 * flash, 10.0 + 6.0 * flash),
            }
            .draw(img, a * k);
            let text = if contrast(INK, col) >= 4.5 { INK } else { WHITE };
            let mut pen = Pen::new(img, screen());
            let b = write(&mut pen, &line, s, (cx, l.start_y), Align::Centre, text, None, a * k);
            note(log.filter(|_| k >= 1.0), b, &line);
        }
    }

    /// The beat's pulse at `t`: 1 on it, falling away until the next.
    fn pulse(&self, t: f64) -> f64 {
        dmath::exp(-(t / self.beat + 1e-9).rem_euclid(1.0) * 3.0)
    }

    /// STAGE DIVE over the card in lit cells, brighter on the beat; as the card comes back over the last bar it lands
    /// on it with a thump.
    fn headline(&self, img: &mut Rgb8, log: Option<&mut DrawLog>, t: f64, a: f64, opening: bool) {
        const WORDS: &str = "STAGE DIVE";
        let l = &self.layout;
        let lands = self.last + 0.7 * self.beat;
        let fall = if opening { 1.0 } else { seg(t, lands - 0.12, lands) };
        if fall <= 0.0 {
            return;
        }
        let cell = l.sign_cell + (2.0 * (1.0 - fall)).round() as i32;
        let wide = width(WORDS, 1) * cell;
        let at = ((W as i32 - wide) / 2, l.sign_y as i32 - (7 * (cell - l.sign_cell)) / 2);
        let hit = if opening { 0.0 } else { 1.0 - seg(t, lands, lands + 0.3) };
        let sign = Sign {
            glow: (0.55 + 0.45 * self.pulse(t) + 0.8 * hit, HEADLINE.glow.1 + 8.0 * hit),
            ..HEADLINE
        };
        let b = sign.write(img, WORDS, at, cell, a * fall);
        note(log, b, WORDS);
    }

    /// A Free For All's fighters' names beside their balls, and each one's number in the drawn turn order on its
    /// ring.
    fn running_order(&self, img: &mut Rgb8, mut log: Option<&mut DrawLog>, a: f64, paint: &Paint) {
        let l = &self.layout;
        for (i, &(f, y)) in l.rows.iter().enumerate() {
            let left = i % 2 == 0;
            let (bx, out) = (l.spots[f].0, RING_OUT * l.r);
            let col = paint.ring(f);
            // the number, on the ring's upper outer side
            let d = 0.74 * out;
            let c = (if left { bx - d } else { bx + d }, y - d);
            halo(img, c, 11.0, 6.0, AMBER, 0.5 * a);
            runs::disc(img, c, 12.2, INK, a);
            runs::disc(img, c, 10.8, VS_GOLD, a);
            px::ring(img, c, 10.2, 1.2, mix(VS_GOLD, WHITE, 0.6), a);
            let num = format!("{}", i + 1);
            let mut pen = Pen::new(img, screen());
            write(&mut pen, &num, 2, (c.0 + 0.5, c.1 - 7.0), Align::Centre, INK, None, a);
            let (x, align) = if left {
                (bx + out + NAME_GAP, Align::Left)
            } else {
                (bx - out - NAME_GAP, Align::Right)
            };
            let s = l.name_scale;
            let name = cut_to(&self.names[f], (BUTTONS_X - FFA_COL[0] - out - NAME_GAP) as i32, s);
            let y = (y - 3.5 * f64::from(s)).round();
            let b = glowing(img, &name, s, (x, y), align, legible(col, INK, READS), col, a);
            note(log.as_deref_mut(), b, &format!("{} {name}", i + 1));
        }
    }

    /// The team photo's plate's box `(x0, y0, x1, y1)`.
    #[cfg(test)]
    pub(super) fn photo_box(&self) -> (f64, f64, f64, f64) {
        let p = self.photo;
        (p.x0, p.y0, p.x1, p.y0 + self.photo_h(p.beside))
    }

    /// Finds the team photo's place: the first where its plate stands clear of every winner with its ring all through
    /// the close-up, from the lowest up under the LED wall's words, a winner alone also with its plate to a side,
    /// and last (with a request, whose lines make it high) with two winners' counts beside their
    /// balls; or, where there is none, the one that covers the least of them. `keys` is the camera, `fighters` says
    /// where the winners stand.
    pub fn plan_photo(&mut self, keys: &[CamKey], fighters: &Fighters) {
        if self.winners.is_empty() || self.t_close >= self.last {
            return;
        }
        let covers = self.photo_place(keys, fighters);
        if covers <= 0.0 {
            return;
        }
        // no room under the name: the wall's words go up to its top, and get smaller where that is not enough
        let mut best = (covers, self.lean[1], self.cells[1], self.photo);
        self.lean[1].1 = -1.0;
        loop {
            let covers = self.photo_place(keys, fighters);
            if covers < best.0 {
                best = (covers, self.lean[1], self.cells[1], self.photo);
            }
            if covers <= 0.0 || self.cells[1] <= 3.0 || self.cells[1].is_infinite() {
                break;
            }
            self.cells[1] -= 1.0;
        }
        (_, self.lean[1], self.cells[1], self.photo) = best;
    }

    /// Puts the team photo where [`Cards::plan_photo`] says, under the winners' name as it stands: how much of the winners it
    /// covers there.
    fn photo_place(&mut self, keys: &[CamKey], fighters: &Fighters) -> f64 {
        let step = 0.1;
        let shots = ((self.last - self.t_close) / step) as u32;
        let mut top = TOP_BAR;
        // each winner's box with its ring at every moment
        let mut stands: Vec<[f64; 4]> = Vec::new();
        for k in 2..=shots {
            let t = self.t_close + f64::from(k) * step;
            let view = self.geo.view(cam_at(keys, t), (0.0, 0.0));
            if let Some((_, w, _, _)) = self.wall_name(&view, t) {
                top = top.max(f64::from(w.bx[3]));
            }
            for w in &self.winners {
                if let Some((at, r)) = fighters.drawn3(w.who, t) {
                    let ((x, y), r) = on_screen(&view, at, r);
                    stands.push([x - 1.4 * r, y - 1.05 * r, x + 1.4 * r, y + 1.9 * r]);
                }
            }
        }
        let covered = |p: &Photo| -> f64 {
            let foot = p.y0 + self.photo_h(p.beside);
            stands
                .iter()
                .map(|b| {
                    let w = b[2].min(p.x1 + 4.0) - b[0].max(p.x0 - 4.0);
                    let h = b[3].min(foot + 4.0) - b[1].max(p.y0 - 4.0);
                    w.max(0.0) * h.max(0.0)
                })
                .sum()
        };
        let sides = if self.winners.len() == 1 && self.answer.is_none() {
            let mid = (PHOTO_X0 + PHOTO_X1 - PHOTO_ONE_W) / 2.0;
            vec![mid, PHOTO_X0, PHOTO_X1 - PHOTO_ONE_W]
                .into_iter()
                .map(|x| (x, x + PHOTO_ONE_W))
                .collect()
        } else {
            vec![(PHOTO_X0, PHOTO_X1)]
        };
        let mut best: Option<(f64, Photo)> = None;
        // (one winner with a request always has its counts beside it: its plate is wide)
        let forms: &[bool] = match (self.answer.is_some(), self.winners.len()) {
            (true, 1) => &[true],
            (true, 2) => &[false, true],
            _ => &[false],
        };
        for &beside in forms {
            let lowest = PHOTO_FOOT - self.photo_h(beside);
            for &(x0, x1) in &sides {
                let places = (0..)
                    .map(|k| lowest - 2.0 * f64::from(k))
                    .take_while(|&y| y >= top + 4.0);
                for y0 in places {
                    let p = Photo { x0, x1, y0, beside };
                    let c = covered(&p);
                    if best.as_ref().is_none_or(|b| c < b.0) {
                        best = Some((c, p));
                    }
                    if c <= 0.0 {
                        break;
                    }
                }
                if best.as_ref().is_some_and(|b| b.0 <= 0.0) {
                    break;
                }
            }
            if best.as_ref().is_some_and(|b| b.0 <= 0.0) {
                break;
            }
        }
        let Some((covers, p)) = best else { return f64::INFINITY };
        self.photo = p;
        covers
    }
}

/// How long the wall flashes white at the K.O.: at most two frames, at 60 a second as at 30.
const FLASH: f64 = 0.033;
/// K.O. stands on the wall whole, the last piece of the top bar before it gone, at least this long before the winners' name
/// takes its place, however soon the camera closes in.
pub(super) const KO_READ: f64 = 1.0;
/// The biggest cells of the winners' name, pixels of the whole-stage view.
const NAME_MOST: f64 = 7.0;
/// Where on the LED wall its words may stand, most liked first ([`wall_words`]).
const LEANS: [(f64, f64); 10] = [
    (0.0, 0.0),
    (0.0, -1.0),
    (-0.5, 0.0),
    (0.5, 0.0),
    (-0.5, -1.0),
    (0.5, -1.0),
    (-1.0, 0.0),
    (1.0, 0.0),
    (-1.0, -1.0),
    (1.0, -1.0),
];
/// The glow behind gold words.
const AMBER: V3 = [255.0, 132.0, 24.0];
/// The K.O. wall's gold, the brighter gold of its light and the deeper of its shade: a little yellower than the gold it
/// is to be on the finished frame, which the evening's haze warms.
pub(super) const WALL_GOLD: V3 = [246.0, 180.0, 30.0];
const WALL_LIT: V3 = [255.0, 212.0, 84.0];
const WALL_DEEP: V3 = [206.0, 133.0, 8.0];
/// What it sinks toward behind the winners' name.
const WALL_SUNK: V3 = [74.0, 42.0, 6.0];
/// The widest a side's name is on the line-up card, and a Free For All's name's gap to its ball's ring.
const NAME_ROOM: i32 = 148;
const NAME_GAP: f64 = 9.0;
/// From one line of a side's name to the next, in its scale.
const NAME_STEP: f64 = 8.5;

/// A side's name in the lines it stands in on the line-up card: a pair's one fighter over the other.
fn name_lines(name: &str) -> Vec<&str> {
    name.split(" + ").collect()
}

/// `text` with light behind it in `glow`, else as [`write`] writes it over an ink edge.
#[allow(clippy::too_many_arguments)]
fn glowing(
    img: &mut Rgb8,
    text: &str,
    scale: u32,
    (x, y): (f64, f64),
    align: Align,
    col: V3,
    glow: V3,
    a: f64,
) -> [i32; 4] {
    let m = mask(text, scale);
    let w = m.w as f64;
    let x0 = match align {
        Align::Left => x,
        Align::Centre => x - w / 2.0,
        Align::Right => x - w,
    }
    .round();
    let far = 5.0 + 2.0 * f64::from(scale);
    mask_glow(img, &m, (x0 as i32, y.round() as i32), far, glow, 0.5 * a);
    write(
        &mut Pen::new(img, screen()),
        text,
        scale,
        (x0, y),
        Align::Left,
        col,
        Some(INK),
        a,
    )
}

/// A card's plate: deep glass that covers `cover` of the darkened stage, its edge lit in `cols`, left and right.
fn plate(img: &mut Rgb8, bx: (f64, f64, f64, f64), cover: f64, cols: [V3; 2], a: f64) {
    Plate {
        bx,
        r: 11.0,
        fill: PLATE,
        cover,
        edge: (cols[0], cols[1]),
        line: 1.0,
        glow: (0.95, 15.0),
    }
    .draw(img, a);
}

/// The row from which a card darkens the picture, more down to its top.
const DARK_FROM: i32 = 56;

/// A slow band of light passing over the plate `bx` as `u` goes from 0 to 1, slanting, inside its edge.
fn shine(img: &mut Rgb8, bx: (f64, f64, f64, f64), u: f64, a: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let (x0, y0, x1, y1) = (bx.0 + 2.0, bx.1 + 2.0, bx.2 - 2.0, bx.3 - 2.0);
    let (wide, lean) = (26.0, 0.45);
    let mid = lerp(x0 - wide, x1 + wide + lean * (y1 - y0), ease(u));
    for y in y0 as usize..(y1 as usize).min(H) {
        for x in x0 as usize..(x1 as usize).min(W) {
            let off = (x as f64 + lean * (y as f64 - y0) - mid).abs() / wide;
            let k = 0.34 * a * (1.0 - off).max(0.0);
            for (v, c) in img.px_mut(x, y).iter_mut().zip([255.0, 244.0, 214.0]) {
                *v = (f64::from(*v) + (c - f64::from(*v)) * k * (0.35 + 0.65 * f64::from(*v) / 255.0)) as u8;
            }
        }
    }
}

/// The glint as the star lands at `c`: a cross of light and a thin ring, out and gone as `u` goes from 0 to 1.
fn glint(img: &mut Rgb8, c: (f64, f64), u: f64, a: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let (left, long) = ((1.0 - u) * a, 8.0 + 16.0 * ease_out(u));
    let mut pen = Pen::new(img, screen());
    pen.ring(c, 9.0 + 12.0 * ease_out(u), 1.6, VS_GOLD, 0.8 * left);
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
        for (r, k) in [(1.0, 0.5), (0.55, 0.9)] {
            let (p, q) = (
                (c.0 - dx * long * r, c.1 - dy * long * r),
                (c.0 + dx * long * r, c.1 + dy * long * r),
            );
            pen.poly(
                &[p, (c.0 + 1.3 * dy, c.1 + 1.3 * dx), q, (c.0 - 1.3 * dy, c.1 - 1.3 * dx)],
                WHITE,
                k * left,
            );
        }
    }
}

/// The stage under a card at `t`, in `a`: darkened, with shafts of light in `cols` from the left and the right.
fn backdrop(img: &mut Rgb8, cols: [V3; 2], t: f64, a: f64) {
    if a <= 0.0 {
        return;
    }
    let turn = dmath::TAU * t / VIDEO;
    for y in DARK_FROM..H as i32 {
        // (the evening sky over the card keeps its light)
        let a = a * (f64::from(y - DARK_FROM) / (CARD_TOP - f64::from(DARK_FROM))).min(1.0);
        for x in 0..W as i32 {
            img.dim(x, y, 1.0 - 0.60 * a);
            for (side, col) in cols.iter().enumerate() {
                // from a lamp off the frame's side
                let dx = if side == 0 {
                    f64::from(x)
                } else {
                    (W as i32 - 1 - x).into()
                } + 50.0;
                let near = 1.0 - (dx - 50.0) / 250.0;
                if near <= 0.0 {
                    continue;
                }
                let dy = f64::from(y) - 330.0;
                let slope = dy / dmath::hypot(dx, dy);
                let shaft = 0.5 + 0.5 * dmath::sin(slope * 17.0 + (9.0 + 2.0 * side as f64) * turn);
                let v = near * near * (0.35 + 0.65 * shaft * shaft);
                img.add(x, y, *col, 0.42 * a * banded(v, x, y) * v.sqrt());
            }
        }
    }
}

/// How the stage's own ball of fighter `f` standing at `at` turns its instrument: the look kit's wobble from the
/// place ([`crate::boxlook::Ball::yaw`] left out).
fn stage_yaw(f: usize, at: (f64, f64, f64), paint: &Paint) -> f64 {
    let (rest, swing) = paint.yaw(f);
    let Some(kit) = paint.kit else {
        return rest;
    };
    let w = kit.floor().to_world(at.0, at.1, at.2);
    let p = scene::to_ring(w[0], w[2]);
    rest + swing * dmath::sin(1.25 * p.0 + 0.45 * p.1)
}

/// The coin round `c`, `r` high and `sx` of that wide as it turns, struck in metal of the colour `col`: its rim, a
/// raised ring and a star, light sliding over it as it turns and at `t`, and a flash as it lands (`landed` seconds
/// ago, below 0 before).
#[allow(clippy::too_many_arguments)]
fn coin(img: &mut Rgb8, c: (f64, f64), r: f64, sx: f64, col: V3, t: f64, landed: f64, a: f64) {
    let flash = if landed >= 0.0 {
        1.0 - seg(landed, 0.0, 0.3)
    } else {
        0.0
    };
    halo(img, c, r, 8.0 + 16.0 * flash, col, (0.45 + 0.5 * flash) * a);
    let rx = (r * sx).max(1.5);
    let thick = 3.2 * (1.0 - sx * sx).max(0.0).sqrt() + 1.0;
    let mut pen = Pen::new(img, screen());
    pen.ellipse((c.0 + thick, c.1), rx + 1.4, r + 1.4, INK, a);
    pen.ellipse(c, rx + 1.4, r + 1.4, INK, a);
    pen.ellipse((c.0 + thick, c.1), rx, r, mix(col, INK, 0.55), a);
    let inside = px::star_points((0.0, 0.0), 0.60, 0.26, 5, -std::f64::consts::FRAC_PI_2);
    let in_star = |x: f64, y: f64| {
        let mut on = false;
        for i in 0..inside.len() {
            let (p, q) = (inside[i], inside[(i + 1) % inside.len()]);
            if (p.1 > y) != (q.1 > y) && x < p.0 + (y - p.1) / (q.1 - p.1) * (q.0 - p.0) {
                on = !on;
            }
        }
        on
    };
    // where the light's band stands across the face
    let slide = 1.6 * dmath::sin(t * 2.1) + 3.0 * (1.0 - sx);
    for y in (c.1 - r).floor() as i32..=(c.1 + r).ceil() as i32 {
        let v = (f64::from(y) + 0.5 - c.1) / r;
        for x in (c.0 - rx).floor() as i32..=(c.0 + rx).ceil() as i32 {
            let u = (f64::from(x) + 0.5 - c.0) / rx;
            let d = dmath::hypot(u, v);
            if d > 1.0 {
                continue;
            }
            // lit from the upper left
            let lean = -(u + v) / 2.0;
            let base = if d > 0.84 {
                mix(col, WHITE, 0.35 + 0.45 * lean.max(-0.4))
            } else if d > 0.74 {
                mix(col, INK, 0.5 + 0.2 * lean)
            } else if in_star(u, v) {
                mix(col, WHITE, 0.62 + 0.25 * lean)
            } else {
                mix(mix(col, INK, 0.28), WHITE, 0.22 * lean.max(0.0))
            };
            let band = (1.0 - (u + 0.55 * v - slide).abs() / 0.30).max(0.0);
            img.mix(
                x,
                y,
                mix(base, WHITE, (0.75 * banded(band, x, y) + 0.8 * flash).min(1.0)),
                a,
            );
        }
    }
    if flash > 0.0 {
        let k = 1.0 - flash;
        for i in 0..8 {
            let an = f64::from(i) * dmath::TAU / 8.0 + 0.39;
            let (p, q) = (r + 5.0 + 16.0 * k, r + 9.0 + 24.0 * k);
            let at = |d: f64| (c.0 + dmath::cos(an) * d, c.1 + dmath::sin(an) * d);
            px::line(img, at(p), at(q), 0.8 + 1.6 * flash, WHITE, flash * a);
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

/// The starter's line `line` with its top at `y`: what of it shows, at scale 2 where it fits in 274 pixels, else at
/// scale 1 (cut at the last), and its middle, the card's or as far left of that as keeps it out of the apps' buttons.
fn start_fit(line: &str, y: f64) -> (String, u32, f64) {
    let (line, s) = fit(line, 274, &[2, 1]);
    let mid = W as f64 / 2.0;
    let x = if y + 15.0 > BUTTONS_Y {
        mid.min(BUTTONS_X - 1.0 - f64::from(width(&line, s)) / 2.0)
    } else {
        mid
    };
    (line, s, x)
}

/// Where everything stands on the line-up card of `m`, with the pinned comment `fx` if there is a requester; `names`
/// are the fighters' and `sides` the two sides'. The line that says who starts stands under the columns.
fn layout(m: &Match, fx: Option<(OpeningFx, String)>, names: &[String], sides: &[String]) -> Layout {
    let n = m.fighters.len();
    let of = |s: u8| (0..n).filter(move |&f| m.fighters[f].side == s);
    let ffa = m.kind == MatchKind::FreeForAll;
    let tall = (0..2u8).map(|s| of(s).count()).max().unwrap_or(1).max(1);
    // the match's title, as wide as the card
    let sign_cell = 5;
    let sign_y = CARD_TOP + 9.0;
    let mut y = sign_y + 7.0 * f64::from(sign_cell) + 11.0;
    let chat = fx
        .and_then(|(fx, words)| {
            let h = chat_h(&fx)?;
            Some((fx, h, words))
        })
        .map(|(fx, h, words)| {
            // its foot above the apps' buttons
            let cy = (y + h / 2.0).min(BUTTONS_Y - 2.0 - h / 2.0);
            y = cy + h / 2.0 + 10.0;
            (fx, cy, words)
        });
    // the scale at which every one of `words` fits in `room`
    let scale_of = |words: &[&str], room: i32, most: u32| {
        (1..=most)
            .rev()
            .find(|&s| words.iter().all(|w| width(w, s) <= room))
            .unwrap_or(1)
    };
    let mut l = Layout {
        sign_y,
        sign_cell,
        chat,
        names_y: y,
        name_scale: 1,
        vs: 4,
        vs_y: 0.0,
        coin_y: 0.0,
        start_y: 0.0,
        rows: Vec::new(),
        spots: vec![(0.0, 0.0); n],
        r: 0.0,
        bottom: 0.0,
    };
    let most = if l.chat.is_some() { 2 } else { 3 };
    if ffa {
        let order: Vec<usize> = m
            .order
            .iter()
            .filter_map(|&s| m.fighters.iter().position(|f| f.side == s))
            .collect();
        let steps = (order.len().max(2) - 1) as f64;
        // (the balls' flights keep under the top bar, which comes as they leave)
        y = y.max(TOP_BAR + 2.0);
        let room = CARD_FOOT - 8.0 - y;
        // a name's half height with its edge and a gap: it runs past the next ball on the other side
        let half = if order.len() > 4 || most == 2 { 11.0 } else { 14.0 };
        l.r = ((room / steps - half) / (RING_OUT + 2.0 * RING_OUT / steps)).min(38.0);
        let out = RING_OUT * l.r;
        let step = ((room - 2.0 * out) / steps).min(2.1 * out);
        let names: Vec<&str> = order.iter().map(|&f| names[f].as_str()).collect();
        let room = (BUTTONS_X - FFA_COL[0] - out - NAME_GAP) as i32;
        l.name_scale = scale_of(&names, room, if half > 11.0 { 3 } else { 2 });
        for (i, &f) in order.iter().enumerate() {
            let at = (y + out + step * i as f64).round();
            l.rows.push((f, at));
            l.spots[f] = (FFA_COL[i % 2], at);
        }
        l.bottom = y + 2.0 * out + step * steps + 10.0;
        return l;
    }
    // a pair's two names stand one over the other where they do not fit on one line at scale 2
    let lines: Vec<&str> = sides.iter().flat_map(|s| name_lines(s)).collect();
    l.name_scale = scale_of(
        &lines,
        NAME_ROOM,
        most.min(if tall > 1 && lines.len() > 2 { 2 } else { 3 }),
    );
    y += NAME_STEP * f64::from(l.name_scale) * (lines.len().max(2) / 2) as f64 + 7.0;
    // the balls as big as they fit over the starter's line, the biggest in a one on one
    let room = CARD_FOOT - 34.0 - y;
    let most_r = [48.0, 42.0, 35.0][tall.min(3) - 1];
    l.r = apart_r(room / tall as f64).min(most_r);
    let out = RING_OUT * l.r;
    let step = (room / tall as f64).min(2.0 * out + RING_GAP + 4.0);
    for side in 0..2u8 {
        for (k, f) in of(side).enumerate() {
            l.spots[f] = (COL_X[side as usize], (y + step * (k as f64 + 0.5)).round());
        }
    }
    let between = COL_X[1] - COL_X[0] - 2.0 * out;
    // VS and the coin under it, in the middle of the columns
    l.vs = (3..=6)
        .rev()
        .find(|&s| f64::from(width("VS", s)) <= between - 14.0)
        .unwrap_or(3);
    let vs_h = 7.0 * f64::from(l.vs);
    let both = vs_h + COIN_UNDER_VS + COIN_R;
    let columns = step * tall as f64;
    l.vs_y = (y + ((columns - both) / 2.0).max(0.0)).round();
    l.coin_y = l.vs_y + vs_h + COIN_UNDER_VS;
    l.start_y = (y + columns).max(l.coin_y + COIN_R + 4.0) + 9.0;
    l.bottom = l.start_y + 14.0 + 14.0;
    l
}

/// The widest a side's name is on the round card: half the card, less a gap in the middle.
const ROUND_NAME_W: f64 = 100.0;
/// The coin's radius, how far below VS's foot its middle rests, how much it swells and rises at the top of its toss.
const COIN_R: f64 = 20.0;
const COIN_UNDER_VS: f64 = 36.0;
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
/// How small the tokens still on the card draw in, at most, as it fades, and in how much of a beat: the first where
/// every flight is clear.
const LEAVE_R: [f64; 4] = [f64::INFINITY, 18.0, 14.0, 11.0];
const GATHER: f64 = 0.3;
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
/// The least gap at which the tokens keep their size on the way rather than try a smaller one.
const SIZE_GAP: f64 = 0.25;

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
/// How far along its way back a token has shrunk to its size on the way, and that size's radius (or the card's, if
/// that is less): the first where every way is clear.
const RETURN_SHRINK: f64 = 0.12;
const RETURN_R: [f64; 4] = [18.0, 14.0, 11.0, 7.5];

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

    /// Fighter `f`'s token on flight `fl`, landing at `land` on the stage, at tick `k`: its middle and its ring's
    /// radius.
    fn step(&self, c: &Cards, f: usize, fl: Flight, land: Stands, k: usize) -> (Point, f64) {
        let (t, v, _) = &self.ticks[k];
        let (at, r) = c.opening_at(f, fl, *t, v, land.0, land.1);
        (at, RING_OUT * r)
    }

    /// The flights with the fighters leaving in `order`, each the first clear one (or the nearest) given those
    /// before it, and the least gap any of them keeps (negative: some token meets something). Given up as soon as
    /// that is no more than `floor`.
    fn in_order(&self, c: &Cards, order: &[usize], floor: f64) -> (f64, Vec<Flight>) {
        let n = order.len();
        let mut flights = c.flights.clone();
        for (j, &f) in order.iter().enumerate() {
            flights[f].leave = leave_at(fade_beats(c.kind), c.beat, j, n);
        }
        let mut paths: Vec<Path> = Vec::new();
        let mut least = f64::INFINITY;
        for (j, &f) in order.iter().enumerate() {
            let Some(land) = self.lands[f] else {
                continue;
            };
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
            let mut best: Option<(f64, Flight)> = None;
            for fl in tries {
                let most = best.map_or(floor, |b| b.0.max(floor));
                let s = self.slack(c, |k| self.step(c, f, fl, land, k), land, &paths, &waiting, most);
                if best.is_none_or(|b| s > b.0) {
                    best = Some((s, fl));
                }
                if s >= PLAN_GAP {
                    break;
                }
            }
            if let Some((s, fl)) = best {
                least = least.min(s);
                if least <= floor {
                    break;
                }
                flights[f] = fl;
                paths.push((0..self.ticks.len()).map(|k| self.step(c, f, fl, land, k)).collect());
            }
        }
        (least, flights)
    }

    /// How near the token whose `step` this is, landing at `land`, comes to what it must keep clear of: the card's
    /// words while it shows, above both the bar's foot and its landing, the tokens on the `planned` paths, and the
    /// `waiting` ones on their spots until they leave. Negative where it meets one; once it is no more than `floor`,
    /// no longer looked into.
    fn slack(
        &self,
        c: &Cards,
        step: impl Fn(usize) -> (Point, f64),
        (world, r): Stands,
        planned: &[Path],
        waiting: &[(f64, (f64, f64))],
        floor: f64,
    ) -> f64 {
        let mut least = f64::INFINITY;
        for (k, (t, v, a)) in self.ticks.iter().enumerate() {
            if least <= floor {
                break;
            }
            let (at, rr) = step(k);
            if *a > 0.0 {
                least = self.words.iter().fold(least, |m, b| m.min(box_gap(at, rr, b)));
            }
            let (land, land_r) = on_screen(v, world, r);
            let land_top = land.1 - RING_OUT * land_r;
            least = least.min(at.1 - rr - land_top.min(TOP_BAR));
            let land_side = (land.0 - RING_OUT * land_r).min(W as f64 - land.0 - RING_OUT * land_r);
            least = least.min(in_frame(at, rr) - land_side.min(0.0));
            for other in planned {
                let (o, orr) = other[k];
                least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - orr);
            }
            for &(_, o) in waiting.iter().filter(|w| *t < w.0) {
                least = least.min(dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - RING_OUT * c.waiting_r(*t));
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
    way: Vec<Mark>,
    r: f64,
}

/// A point of a way, and how long the way is up to it.
type Mark = (Point, f64);

/// The polyline through `points`, measured.
fn measured(points: &[Point]) -> Vec<Mark> {
    let mut far = 0.0;
    let mut last = points[0];
    points
        .iter()
        .map(|&p| {
            far += dmath::hypot(p.0 - last.0, p.1 - last.1);
            last = p;
            (p, far)
        })
        .collect()
}

/// The point `u` of the way along the polyline `way`, by length.
fn along(way: &[Mark], u: f64) -> Point {
    let (end, long) = way[way.len() - 1];
    let far = u.clamp(0.0, 1.0) * long;
    for s in way.windows(2) {
        let ((a, from), (b, to)) = (s[0], s[1]);
        if far <= to && to > from {
            let k = (far - from) / (to - from);
            return (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        }
    }
    end
}

/// A token at a tick of the last bar: its middle, its ring's radius and where it is.
type Step = Option<(Point, f64, Phase)>;
/// A token over a plan's ticks of the last bar.
type Track = Vec<Step>;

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
        (0..self.ticks.len()).map(|k| self.step(c, f, ret, k)).collect()
    }

    /// Fighter `f`'s token on its way `ret` at tick `k`: its middle, its ring's radius and where it is; `None` for
    /// one that is not on the stage.
    fn step(&self, c: &Cards, f: usize, ret: &Return, k: usize) -> Step {
        let (world, r) = self.starts[f]?;
        let (t, v, _) = &self.ticks[k];
        let stage = if *t < ret.leave {
            Phase::Waiting
        } else if *t < ret.leave + RETURN * c.bar {
            Phase::Flying
        } else {
            return Some((c.layout.spots[f], RING_OUT * c.layout.r, Phase::Home));
        };
        let (at, r) = c.returning_at(f, ret, *t, v, world, r);
        Some((at, RING_OUT * r, stage))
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
        ways.iter()
            .map(|way| Return {
                leave,
                way: measured(way),
                r,
            })
            .collect()
    }

    /// A way from `p` (its ring `rr` there) to the spot `q` on a grid of [`ROUTE_STEP`] pixels that keeps a token
    /// of its size on the way, with [`ROUTE_ROOM`] to spare, clear of the card's words (but those its ring is on at
    /// `p`), of the `homes` and of the bar: the shortest, pulled straight between the turns it must make.
    fn route(&self, c: &Cards, p: Point, rr: f64, q: Point, homes: &[Point]) -> Option<Vec<Point>> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let room = RING_OUT * c.way_r.min(c.layout.r) + ROUTE_ROOM;
        let words: Vec<&[f64; 4]> = self.words.iter().filter(|b| box_gap(p, rr, b) >= 0.0).collect();
        let free = |x: Point| {
            x.1 - room >= TOP_BAR
                && in_frame(x, room) >= 0.0
                && words.iter().all(|b| box_gap(x, room, b) >= 0.0)
                && homes
                    .iter()
                    .all(|h| dmath::hypot(x.0 - h.0, x.1 - h.1) >= room + RING_OUT * c.layout.r)
        };
        let (nx, ny) = ((W as f64 / ROUTE_STEP) as i32 + 1, (H as f64 / ROUTE_STEP) as i32 + 1);
        // a token can start outside the frame, where its fighter stands out of the camera's view: it comes onto the
        // grid at the nearest edge
        let node = |x: Point| {
            let cell = |v: f64, n: i32| ((v / ROUTE_STEP).round() as i32).clamp(0, n - 1);
            (cell(x.0, nx), cell(x.1, ny))
        };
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
    /// it, and the least gap any of them keeps (negative: some token meets something). Given up as soon as that is
    /// no more than `floor`.
    fn in_order(&self, c: &Cards, order: &[usize], floor: f64) -> (f64, Vec<Return>) {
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
            let mut best: Option<(f64, Return)> = None;
            'tries: for leave in leaves {
                for ret in self.ways(c, f, leave, &taken) {
                    let most = best.as_ref().map_or(floor, |b| b.0.max(floor));
                    let s = self.slack(c, |k| self.step(c, f, &ret, k), &tracks, &waiting, &homes, most);
                    if best.as_ref().is_none_or(|b| s > b.0) {
                        best = Some((s, ret));
                    }
                    if s >= PLAN_GAP {
                        break 'tries;
                    }
                }
            }
            if let Some((s, ret)) = best {
                least = least.min(s);
                if least <= floor {
                    break;
                }
                tracks.push(self.track(c, f, &ret));
                rets[f] = ret;
                taken.push(c.layout.spots[f]);
            }
        }
        (least, rets)
    }

    /// How near the token whose `step` this is comes, waiting and flying, to what it must keep clear of: once it
    /// flies, the card's words while the card shows (but one its ring is on as it leaves its square, until it is
    /// first clear of it) and the bar; the tokens on the `planned` tracks (flying or home; two waiting on their
    /// squares are the stage's), those `waiting` to be planned on their squares, and the `homes` on the card from the
    /// start while it shows. Negative where it meets one; once it is no more than `floor`, no longer looked into.
    fn slack(
        &self,
        c: &Cards,
        step: impl Fn(usize) -> Step,
        planned: &[Track],
        waiting: &[Track],
        homes: &[Point],
        floor: f64,
    ) -> f64 {
        let mut least = f64::INFINITY;
        let mut clear: Vec<bool> = Vec::new();
        let mut inside = false;
        let mut off = vec![false; homes.len()];
        for (k, (_, _, a)) in self.ticks.iter().enumerate() {
            let Some((at, rr, phase)) = step(k) else {
                break;
            };
            if phase == Phase::Home || least <= floor {
                break;
            }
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
                // (one that leaves a square the frame cuts comes into the frame first)
                let side = in_frame(at, rr);
                inside |= side >= 0.0;
                if inside {
                    least = least.min(side);
                }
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
                // (one whose square lies under a ball that comes up with the card flies off it first)
                for (o, off) in homes.iter().zip(off.iter_mut()) {
                    let g = dmath::hypot(at.0 - o.0, at.1 - o.1) - rr - RING_OUT * c.layout.r;
                    *off |= g >= 0.0;
                    if *off {
                        least = least.min(g);
                    }
                }
            }
        }
        least
    }
}

/// How far a ring round `c` of radius `rr` keeps from the frame's sides; negative where they cut it.
fn in_frame(c: (f64, f64), rr: f64) -> f64 {
    (c.0 - rr).min(W as f64 - c.0 - rr)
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
                let vs = mask("VS", c.layout.vs);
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

    /// Looking for a way home from outside the frame, on any side of it (a fighter the last bar's camera does not
    /// show), is no crash: there is one from its middle to its spot, or none and the plain ways are left.
    #[test]
    fn a_route_can_start_outside_the_frame() {
        let c = cards(&matches()[0], false);
        let back = Back {
            keys: &[],
            ticks: Vec::new(),
            starts: Vec::new(),
            words: Vec::new(),
        };
        let (w, h) = (W as f64, H as f64);
        let q = (w / 2.0, h / 2.0);
        for p in [
            (-60.0, 300.0),
            (w + 60.0, 300.0),
            (150.0, -80.0),
            (150.0, h + 90.0),
            (w + 40.0, h + 40.0),
        ] {
            if let Some(way) = back.route(&c, p, 30.0, q, &[]) {
                assert_eq!((way.first(), way.last()), (Some(&p), Some(&q)));
            }
        }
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
                let (line, s, x) = start_fit(&starts(&c.side_names, &c.sides, c.opener), c.layout.start_y);
                let hw = f64::from(width(&line, s)) / 2.0 + 1.0;
                let (x0, x1, y0, y1) = (x - hw, x + hw, l.start_y - 1.0, l.start_y + 7.0 * f64::from(s) + 1.0);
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
                let (shown, s, x) = start_fit(line, y);
                let (hw, x) = (width(&shown, s) / 2 + 1, x.round() as i32);
                let b = (x - hw, y as i32 - 1, x + hw, y as i32 + 7 * s as i32 + 1);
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
            stands: &[],
        };
        for r in [8.0, 12.0, 13.0] {
            let mut img: Rgb8 = crate::img::Img::new(W, H, 3);
            let c = (180.0, 320.0);
            paint.ball(&mut Pen::new(&mut img, screen()), 0, c, r, 1.0);
            let mut far = 0.0f64;
            for y in 0..H {
                for x in 0..W {
                    let p = img.px(x, y);
                    if p[1] > 200 && p[0] < 64 {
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
    /// (built once for each fixture and shared by the rules below)
    fn planned(m: &'static Match, request: bool) -> &'static (Cards, Fighters, Vec<CamKey>) {
        type Plans = Vec<((usize, bool), &'static (Cards, Fighters, Vec<CamKey>))>;
        static KEPT: std::sync::Mutex<Plans> = std::sync::Mutex::new(Vec::new());
        let key = (std::ptr::from_ref(m) as usize, request);
        let mut kept = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(k) = kept.iter().find(|k| k.0 == key) {
            return k.1;
        }
        let made: &'static _ = Box::leak(Box::new(plan_of(m, request)));
        kept.push((key, made));
        made
    }

    fn plan_of(m: &Match, request: bool) -> (Cards, Fighters, Vec<CamKey>) {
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
        let all: Vec<&'static Match> = matches()
            .iter()
            .chain([crate::dive::tests::cracking()])
            .chain(stills)
            .collect();
        let paint = Paint {
            colors: &[],
            rings: &[],
            kit: None,
            stands: &[],
        };
        let (mut seen, mut least) = ([0; 2], f64::INFINITY);
        for (i, m) in all.iter().enumerate() {
            for request in [false, true] {
                let (c, fighters, keys) = planned(m, request);
                let places = Places::new(m);
                let view = |t: f64| Geo::new(m.stage).view(cam_at(keys, t), (0.0, 0.0));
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
                        let mut off = vec![vec![false; c.sides.len()]; c.sides.len()];
                        let frames = (0..)
                            .map(|k| f64::from(k) / f64::from(fps))
                            .skip_while(|&t| t < from)
                            // (a 30 a second video's frames are every second one of these; its last is looked at below)
                            .take_while(|&t| t < to && fps == 60);
                        for t in frames {
                            let (a, card_opening) = c.line_up_a(t).unwrap();
                            assert_eq!(card_opening, opening);
                            let (flying, on_card) = c.flyers(t, opening, &view(t), fighters, &places);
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
                                    // so may one whose square lies under a ball that comes up with the card
                                    let up = !opening && places.at(o, c.last).is_none();
                                    off[f][o] |= !up || g >= 0.0;
                                    if !off[f][o] {
                                        continue;
                                    }
                                    assert!(g >= 0.0, "{say} on fighter {o}'s ring at ({:.1}, {:.1})", p.0, p.1);
                                    least = least.min(g);
                                }
                                seen[usize::from(!opening)] += 1;
                            }
                            // the bar, once it has slid in, as it was: the line-up draws nothing over it
                            if opening && t >= c.bar - 0.2 * c.beat && !flying.is_empty() {
                                let mut img: Rgb8 = crate::img::Img::new(W, H, 3);
                                c.draw_line_up(&mut img, &mut DrawLog::new(), t, &view(t), fighters, &places, &paint);
                                for y in super::super::hud::BAR_TOP as usize..TOP_BAR as usize {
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
                                let (flying, on_card) = c.flyers(t, opening, &view(t), fighters, &places);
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
                let (end, _) = c.flyers(c.bar - 1e-9, true, &view(c.bar), fighters, &places);
                assert_eq!(end.len(), m.fighters.len(), "match {i}");
                for (f, at, r) in end {
                    let (w, rw) = fighters.ball3(f, c.bar).unwrap();
                    let (q, rq) = on_screen(&view(c.bar), w, rw);
                    assert!(
                        dmath::hypot(at.0 - q.0, at.1 - q.1) < 0.01 && (r - rq).abs() < 0.01,
                        "match {i}: fighter {f} lands at {at:?}, its square at {q:?}"
                    );
                }
                assert!(c.flyers(c.bar, true, &view(c.bar), fighters, &places).0.is_empty());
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
                let v = Geo::new(m.stage).view(cam_at(keys, t), (0.0, 0.0));
                for (who, (x, y), r) in c.flyers(t, opening, &v, fighters, &places).0 {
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
