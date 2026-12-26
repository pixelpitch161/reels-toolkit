//! The cards (design 6, and the first version's 6.2 VS2, VS1, KO1, KO2, WN2; the kit's `vsCard13`, `koWall13`,
//! `photo13`):
//!
//! - the line-up card on bar 1 (the cover frame), a festival's headline: the stage darkened under it, each side's light
//!   washing in from its side, STAGE DIVE over it in glowing LED lettering, the fighters as big glass balls turning
//!   slowly in their sides' rings (one to four a side, a mixed team's names one under the other as its balls stand), VS
//!   between them, a coin that lands on beat 3 on the side that starts, and the requester's comment pinned as boxing's
//!   card draws it, and every fighter's wins and losses on the foot of its ball; a Free For All's fighters stand left
//!   and right in turns down the card, numbered in their drawn turn order, their records under their names. From beat 4 the card fades round its fighters, which leave it one after another and fly in planned arcs to
//!   their start squares, clear of the card's words, of each other and of the bar's pills, landing as bar 2 starts, each as
//!   the stage's own ball stands there. Over the last bar the card comes back and the fighters still on the stage fly back
//!   onto it, so the last frame meets frame 0;
//! - the K.O. on the LED wall (in the world): gold, flashing K.O. as the last knock-out lands in the crowd, then naming the
//!   winners once the camera has closed in on them;
//! - the winners' plate as the wall names them, clear of them: the team photo of those still standing, a star on the one
//!   that did the most damage, and their side's numbers over the whole fight ([`stats`]); with a request, CALLED IT or NOT
//!   TODAY and the end ask. It has their name too where the wall shows too little to read it.
//!
//! The words are filed in the draw log while they stand still; none is ever outside the safe zone. The LED wall's
//! words stand in the part of the wall the frame shows below the top bar (Ruling 40), as the specials'
//! names do, and are filed too.

use bf_core::dmath;
use bf_core::fightfile::Opening;
use bf_dive::clock::VIDEO;
use bf_dive::lineup::Kind as MatchKind;
use bf_dive::record::{Cause, Match, Play, What, move_name};

use super::banner::{TOP_BAR, WALL_SIGN, WallWords, capitals, clip, wall_words};
use super::camera::{CamKey, cam_at};
use super::festival;
use super::fighters::seg;
use super::fx::lerp;
use super::geo::{Geo, Stands, on_screen};
use super::hud::{
    Align, INK, PIECES_GONE, PLATE, Paint, READS, TOKEN_RING, VS_GOLD, WHITE, bump, cut_to, ease, ease_out, note,
    screen, side_name, write,
};
use super::neon::{Plate, Sign, banded, contrast, halo, legible, mask_glow, star, tube};
use super::pen::{Pen, mix};
use super::runs;
use crate::bold::opening::look::chat_card;
use crate::bold::opening::{OpeningFx, clean, fit, mask, width};
use crate::bold::px::{self, Surface};
use crate::boxlook::View;
use crate::camera::V3;
use crate::config::{H, SAFE, SAFE_BUTTONS, W};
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
/// The line-up card's top (the top bar comes once it has gone): its lit edge just over the safe zone's.
const CARD_TOP: f64 = SAFE.1 as f64 - 3.0;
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
const BUTTONS_Y: f64 = SAFE_BUTTONS.1 as f64;
const BUTTONS_X: f64 = SAFE_BUTTONS.0 as f64 - 2.0;
/// The winners' plate: how wide it is, its left side (where it likes to stand first, and to a side), its lowest foot, and
/// its height, without a request and what its two lines add.
const PHOTO_W: f64 = 232.0;
const PHOTO_X: [f64; 3] = [64.0, 24.0, 104.0];
const PHOTO_FOOT: f64 = SAFE.3 as f64 - 4.0;
const PHOTO_H: f64 = 100.0;
const PHOTO_ASK: f64 = 32.0;
/// ...and what the winners' name on it adds, where the wall has no room for that.
const PHOTO_TITLE: f64 = 26.0;
/// Where the balls stand on it, from its left top, and their radius: one winner, two, three or four.
const PHOTO: [(&[(f64, f64)], f64); 4] = [
    (&[(37.0, 34.0)], 20.0),
    (&[(25.0, 23.0), (49.0, 45.0)], 12.0),
    (&[(37.0, 20.0), (20.5, 49.0), (53.5, 49.0)], 12.0),
    (&[(20.5, 19.0), (53.5, 19.0), (20.5, 51.0), (53.5, 51.0)], 12.0),
];
/// The numbers beside them: their labels' left and their own right end, from the plate's left; and the middles of the three
/// under them.
const NUMBERS_X: (f64, f64) = (76.0, 222.0);
const UNDER_X: [f64; 3] = [40.0, 113.0, 189.0];
/// How long its numbers take to run up, seconds; when its star lands after that, and from how much bigger; and when a
/// shine passes over it, by how much of its time has gone, and how long that takes.
const COUNT_UP: f64 = 0.9;
const STAR_DROP: (f64, f64) = (0.22, 4.0);
const SHINE: (f64, f64) = (0.55, 1.1);
const PALE: V3 = [200.0, 194.0, 224.0];
/// The wins and the losses of a record.
const WON: V3 = [122.0, 255.0, 138.0];
const LOST: V3 = [255.0, 116.0, 124.0];

/// Where everything stands on the line-up card.
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    /// The headline's top, and a cell of its lettering.
    sign_y: f64,
    sign_cell: i32,
    /// The pinned comment, its middle up and down, and its words for the log.
    chat: Option<(OpeningFx, f64, String)>,
    /// The sides' names' top, each side's lines with their scales, and from one line to the next.
    names_y: f64,
    heads: [Vec<(String, u32)>; 2],
    name_step: f64,
    /// A Free For All's names' scale.
    name_scale: u32,
    /// VS's scale and top, the coin's middle, the starter's line's top.
    vs: u32,
    vs_y: f64,
    coin_y: f64,
    start_y: f64,
    /// A Free For All's rows: each fighter in turn order and its row's middle.
    rows: Vec<(usize, f64)>,
    /// Each fighter's wins and losses, or none at all, and the scale they are written at.
    records: Vec<[u32; 2]>,
    record_s: u32,
    /// How far under its ball's ring a record hangs.
    record_hang: f64,
    /// Each fighter's ball on the card, and the balls' radius.
    spots: Vec<(f64, f64)>,
    r: f64,
    /// The card's foot.
    bottom: f64,
}

/// What a side did over the whole fight, for the winners' plate.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Stats {
    /// Its fighters still standing at the end, and the one of them that did the most damage.
    pub standing: Vec<usize>,
    pub star: Option<usize>,
    /// The health it took off the others, with everything it set up.
    pub damage: u32,
    /// Its biggest hit: how much it took, and the move's name.
    pub best_hit: Option<(u32, String)>,
    /// How many of the others it knocked out.
    pub knock_outs: u32,
    /// How many LV2, LV3 and LOW it played.
    pub specials: u32,
    /// The health it has left.
    pub health: u32,
}

/// What `side` did over the fight `m`. A hit is what one move does to one fighter within a beat, as its number on the
/// screen counts it ([`super::numbers`]).
pub(super) fn stats(m: &Match, side: u8) -> Stats {
    let ours = |f: usize| m.side(f) == side;
    let mut dealt = vec![0; m.fighters.len()];
    let mut knock_outs = 0;
    // each hit: its turn, whom, from which beat on, and how much
    let mut hits: Vec<(u32, usize, f64, u32)> = Vec::new();
    for e in &m.log {
        match e.what {
            What::Hurt { who, by, dmg, from, .. } if ours(by) && !ours(who) => {
                dealt[by] += u32::from(dmg);
                // (who hits in a turn that somebody took from it plays no move of its own, and none has a name)
                let turn = m.turns.iter().find(|t| t.sn == e.sn);
                if turn.is_none_or(|t| t.who != by || !matches!(t.play, Play::Move(_))) || from != Cause::Hit {
                    continue;
                }
                match hits.iter_mut().rfind(|h| (h.0, h.1) == (e.sn, who)) {
                    Some(h) if e.beat <= h.2 + 1.0 + 1e-6 => h.3 += u32::from(dmg),
                    _ => hits.push((e.sn, who, e.beat, dmg.into())),
                }
            }
            What::Out { who, by } if ours(by) && !ours(who) => knock_outs += 1,
            _ => {}
        }
    }
    let name = |sn: u32| {
        let turn = m.turns.iter().find(|t| t.sn == sn)?;
        match turn.play {
            Play::Move(slot) => Some(capitals(move_name(m, turn.who, slot))),
            _ => None,
        }
    };
    let best = hits
        .iter()
        .fold(None, |best: Option<&(u32, usize, f64, u32)>, h| match best {
            Some(b) if b.3 >= h.3 => best,
            _ => Some(h),
        });
    let standing: Vec<usize> = m.of_side(side).filter(|&f| m.outs.iter().all(|o| o.who != f)).collect();
    Stats {
        star: standing.iter().copied().rev().max_by_key(|&f| dealt[f]),
        damage: dealt.iter().sum(),
        best_hit: best.and_then(|h| Some((h.3, name(h.0)?))),
        knock_outs,
        specials: m.turns.iter().filter(|t| ours(t.who) && t.special().is_some()).count() as u32,
        health: standing.iter().map(|&f| u32::from(m.hp[f])).sum(),
        standing,
    }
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
    /// When the last knock-out is seen, if somebody wins, and when the camera has closed in on the winners.
    ko: Option<f64>,
    t_close: f64,
    /// The fighters' names and sides, by fighter.
    names: Vec<String>,
    sides: Vec<u8>,
    /// The side that opens, and the line that says so.
    opener: u8,
    starts: String,
    layout: Layout,
    /// Who is out by the end: on the card from the start as it comes back.
    out: Vec<bool>,
    /// Each fighter's ball on the stage as it lands there from the card, and as the card takes it back (none of whoever is
    /// out).
    lands: Vec<Option<Stands>>,
    leaves: Vec<Option<Stands>>,
    /// Each fighter's flight off the card in bar 1.
    flights: Vec<Flight>,
    /// Each fighter's way back onto the card over the last bar.
    returns: Vec<Return>,
    /// The largest ball a token waiting to leave the card in bar 1 shrinks to: one of [`LEAVE_R`].
    leave_r: f64,
    /// The largest ball of a token on its way back: one of [`RETURN_R`].
    way_r: f64,
    /// What the winners' side did, and what the wall may call it, most liked first ([`wins`]): once planned only the one
    /// that it does ([`Cards::plan_wall`]).
    stats: Option<Stats>,
    win_names: Vec<String>,
    /// Where the winners' plate stands: its left top; and whether the winners' name stands on it, not on the wall.
    photo: (f64, f64),
    titled: bool,
    /// Where on the LED wall K.O. and the winners' name stand ([`Cards::plan_wall`]).
    lean: [(f64, f64); 2],
    /// How big a cell of each one's letters is at most, and on how many lines each may stand, from and to: the camera
    /// moves, and the letters stay as they are.
    cells: [f64; 2],
    rows: [(usize, usize); 2],
    /// With a request: CALLED IT or NOT TODAY, and whether the pick won.
    answer: Option<(String, bool)>,
}

/// Where fighter `f`'s ball is on the stage at second `t` of the video, as it is drawn.
pub(super) type BallAt<'a> = dyn Fn(usize, f64) -> Option<Stands> + 'a;

/// The end ask on the team photo with a request.
pub(super) const END_ASK: &str = "COMMENT THE NEXT STAGE DIVE";

impl Cards {
    /// The cards of the recorded match `m` on the stage `geo`, with the fighters' `names` and colours, the
    /// request if it was asked for, and each fighter's wins and losses if they are to show (`records`, else empty); `ko`:
    /// when the last knock-out is seen to land in the crowd, if there is one. Then [`Cards::plan`] finds everything its
    /// place.
    pub fn new(
        m: &Match,
        geo: &Geo,
        names: &[String],
        colors: &[V3],
        request: Option<&RequestArt>,
        records: &[[u32; 2]],
        ko: Option<f64>,
    ) -> Cards {
        let (bar, beat) = (m.clock.bar, m.clock.beat());
        let n = m.fighters.len();
        let names: Vec<String> = (0..n)
            .map(|f| names.get(f).cloned().unwrap_or_else(|| m.fighters[f].name.clone()))
            .collect();
        let sides: Vec<u8> = m.fighters.iter().map(|f| f.side).collect();
        let fx = request.map(|r| (opening_fx(r, &names, colors), r.comment.clone()));
        let layout = layout(m, fx, &names, records);
        // they lift off the card one after another from beat 4, and all land as bar 2 starts; until the flights are
        // planned ([`Cards::plan`]) on a straight line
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
        let stats = m.winner.map(|w| stats(m, w));
        let win_names = stats.as_ref().map_or(Vec::new(), |s| wins(m, &names, s));
        let answer = request.and_then(|r| {
            let pick = r.pick?;
            let handle = clean(r.handles.first()?, 31);
            let won = m.winner.is_some_and(|w| sides.get(pick) == Some(&w));
            Some((
                format!("{} {handle}", if won { "CALLED IT," } else { "NOT TODAY," }),
                won,
            ))
        });
        // (the camera has closed in as the victory starts)
        let t_close = m.t_ko().map_or(f64::INFINITY, |k| f64::from(m.clock.victory(k)) * bar);
        let mut cards = Cards {
            kind: m.kind,
            geo: *geo,
            bar,
            beat,
            last,
            ko: ko.filter(|_| m.winner.is_some()),
            t_close,
            opener: m.order.first().copied().unwrap_or(0),
            starts: starts(m, &names),
            names,
            sides,
            layout,
            out: (0..n).map(|f| m.outs.iter().any(|o| o.who == f)).collect(),
            lands: vec![None; n],
            leaves: vec![None; n],
            flights,
            returns,
            leave_r: LEAVE_R[0],
            way_r: RETURN_R[0],
            stats,
            win_names,
            photo: (PHOTO_X[0], 0.0),
            titled: false,
            lean: [(0.0, 0.0); 2],
            cells: [f64::INFINITY; 2],
            rows: [(1, 1), (1, 4)],
            answer,
        };
        cards.photo.1 = PHOTO_FOOT - cards.photo_h();
        cards
    }

    /// Finds everything its place, with the camera's `keys` and `ball` saying where the fighters are: the ways off the
    /// line-up card and back onto it, K.O. and the winners' name on the wall, and the winners' plate.
    pub(super) fn plan(&mut self, keys: &[CamKey], ball: &BallAt) {
        let n = self.sides.len();
        self.lands = (0..n).map(|f| ball(f, self.bar)).collect();
        self.leaves = (0..n).map(|f| ball(f, self.last).filter(|_| !self.out[f])).collect();
        self.plan_flights(keys);
        self.plan_wall(keys, ball);
        self.plan_photo(keys, ball);
    }

    /// When the fighters stand on the stage: from bar 2's start (landing from the card) until the last bar, when
    /// the card takes them back.
    pub fn on_stage(&self) -> (f64, f64) {
        (self.bar, self.last)
    }

    /// The K.O. wall's light at `t`: whether it stands, its strength (it fades under the line-up card over the last
    /// bar) and its flash as the last dive lands.
    fn ko_light(&self, t: f64) -> Option<(f64, f64)> {
        let k = self.ko?;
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
        if named && self.titled {
            return None;
        }
        let at = self.wall_at(view, named, self.lean[usize::from(named)])?;
        Some((self.wall_text(t), at, WALL_SIGN, a))
    }

    /// Where K.O. (or the winners' name, when `named`) stands on the wall seen through `view`, leaning to `lean`: on
    /// all of the wall the safe zone has, for the bar breaks and goes.
    fn wall_at(&self, view: &View, named: bool, lean: (f64, f64)) -> Option<WallWords> {
        let text = if named { self.win_name() } else { "K.O." };
        let most = if named { NAME_MOST } else { 10.0 };
        // (`wall_words` takes it for the whole-stage view)
        let steady = (self.cells[usize::from(named)] + 0.01) * self.geo.whole().2 / view.zoom();
        // (the name has all of the height there is)
        let tall = if named { 1.0 } else { 0.9 };
        let (from, to) = self.rows[usize::from(named)];
        wall_words(&self.geo, view, 0.0, text, steady.min(most), tall, from..=to, lean)
    }

    /// What the winners are called.
    fn win_name(&self) -> &str {
        self.win_names.first().map_or("", String::as_str)
    }

    /// When the winners' name takes K.O.'s place on the wall: as the camera has closed in on them, K.O. read by then.
    pub(super) fn t_named(&self) -> f64 {
        self.ko
            .map_or(self.t_close, |k| self.t_close.max(k + PIECES_GONE + KO_READ))
            .min(self.last)
    }

    /// Finds where on the LED wall K.O. and the winners' name stand so that no fighter before the wall hides their letters:
    /// each in the middle of it, or as far to a side or up as it takes, the same place for as long as it stands. A mixed
    /// team whose names would be too small to read goes by its first fighter's; and where the wall shows too little for
    /// that too, the winners' plate names them ([`Cards::titled`]).
    fn plan_wall(&mut self, keys: &[CamKey], ball: &BallAt) {
        let Some(k) = self.ko else {
            return;
        };
        for (named, from, to) in [(false, k, self.t_named()), (true, self.t_named(), self.last)] {
            let shots: Vec<_> = (0..)
                .map(|i| from + 0.05 * f64::from(i))
                .take_while(|&t| t < to)
                .map(|t| {
                    let view = self.geo.view(cam_at(keys, t), (0.0, 0.0));
                    let on = |f| ball(f, t).map(|(at, r)| on_screen(&view, at, r));
                    let balls: Vec<_> = (0..self.sides.len()).filter_map(on).collect();
                    (view, balls)
                })
                .collect();
            // the winners' name keeps the size and the lines it has room for all the while: the first of their names that
            // is big enough, or the biggest
            if named {
                let room = |cards: &Cards| {
                    let cell = |view: &View| cards.wall_at(view, named, (0.0, 0.0)).map_or(0.0, |w| w.cell);
                    shots.iter().map(|(view, _)| cell(view)).fold(f64::INFINITY, f64::min)
                };
                let calls = std::mem::take(&mut self.win_names);
                let mut best = (0.0, &calls[0], 1);
                for name in &calls {
                    self.win_names = vec![name.clone()];
                    for rows in 1..=4 {
                        (self.cells[1], self.rows[1]) = (f64::INFINITY, (rows, rows));
                        let cell = room(self);
                        if cell > best.0 {
                            best = (cell, name, rows);
                        }
                    }
                    if best.0 >= NAME_LEAST {
                        break;
                    }
                }
                let (cell, name, rows) = best;
                (self.cells[1], self.rows[1], self.win_names) = (cell, (rows, rows), vec![name.clone()]);
                // (or it stands on the plate, where that writes it bigger)
                let on_plate = calls.iter().rev().max_by_key(|name| title(name).1);
                if let Some(name) = on_plate.filter(|name| cell < NAME_LEAST && f64::from(title(name).1) > cell) {
                    (self.win_names, self.titled) = (vec![name.clone()], true);
                    return;
                }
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
        if t < self.t_named() { "K.O." } else { self.win_name() }
    }

    /// The cards' screen at `t` on `img`, their words in `log`: the winners' plate and the line-up card with the fighters
    /// flying off it and back. `cam` is the camera's view.
    pub fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, cam: &View, paint: &Paint) {
        self.draw_photo(img, log, t, paint);
        self.draw_line_up(img, log, t, cam, paint);
    }

    /// The winners' plate under their close-up, from when the wall names them until the last bar: the photo of those still
    /// standing, and what their side did.
    fn draw_photo(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(stats) = &self.stats else {
            return;
        };
        let comes = self.t_named();
        if stats.standing.is_empty() || t < comes || t >= self.last + 0.3 {
            return;
        }
        let a = ease_out(seg(t, comes, comes + 0.35)) * (1.0 - ease(seg(t, self.last, self.last + 0.3)));
        if a <= 0.0 {
            return;
        }
        let (x0, y0) = (self.photo.0, self.photo.1 + ((1.0 - a) * 26.0).round());
        let bx = (x0, y0, x0 + PHOTO_W, y0 + self.photo_h());
        let cx = x0 + PHOTO_W / 2.0;
        let mut log = (a >= 0.999).then_some(log);
        let col = paint.ring(stats.standing[0]);
        plate(img, bx, 0.86, [col; 2], a);
        let mut y0 = y0;
        if self.titled {
            let (line, s) = title(self.win_name());
            let y = y0 + 10.0 + 3.5 * f64::from(3 - s);
            let b = glowing(img, &line, s, (cx, y), Align::Centre, VS_GOLD, AMBER, a);
            note(log.as_deref_mut(), b, &line);
            y0 += PHOTO_TITLE;
        }
        // the photo: whoever still stands, a star on the one that did the most
        let (spots, r) = PHOTO[stats.standing.len().min(4) - 1];
        let stars = comes + 0.3 + COUNT_UP;
        for (&f, spot) in stats.standing.iter().zip(spots) {
            let (x, y) = (x0 + spot.0, y0 + spot.1);
            paint.big_ball(img, f, (x, y), r, self.yaw(f, t, paint), 1.0, a);
        }
        for (&f, spot) in stats.standing.iter().zip(spots) {
            if Some(f) != stats.star || t < stars {
                continue;
            }
            let beat = 1.0 - (t / self.beat).rem_euclid(1.0);
            let at = (x0 + spot.0 + 0.9 * r, y0 + spot.1 - 0.85 * r);
            // it comes down from over the plate, turning, and lands with a glint
            let fell = seg(t, stars, stars + STAR_DROP.0);
            let far = (1.0 - fell) * (1.0 - fell);
            star(
                img,
                (at.0 + 14.0 * far, at.1 - 26.0 * far),
                (0.35 * r + 2.6 + beat) * (1.0 + (STAR_DROP.1 - 1.0) * far * 0.6),
                -0.3 + 2.4 * far,
                VS_GOLD,
                0.5 + 0.4 * beat,
                a,
            );
            glint(img, at, seg(t, stars + STAR_DROP.0, stars + STAR_DROP.0 + 0.4), a);
        }
        // the numbers run up as the plate stands, each a moment after the one before it
        let up = |i: u32, n: u32| {
            let from = comes + 0.25 + 0.08 * f64::from(i);
            (f64::from(n) * ease_out(seg(t, from, from + COUNT_UP))).round() as u32
        };
        let words = |img: &mut Rgb8, text: &str, s: u32, at: (f64, f64), align: Align, ink: V3| {
            write(&mut Pen::new(img, screen()), text, s, at, align, ink, Some(INK), a)
        };
        let (left, right) = (x0 + NUMBERS_X.0, x0 + NUMBERS_X.1);
        let (hit, name) = stats.best_hit.as_ref().map_or((0, ""), |h| (h.0, h.1.as_str()));
        for (i, (label, n, ink)) in [("DAMAGE", stats.damage, WHITE), ("BEST HIT", hit, VS_GOLD)]
            .into_iter()
            .enumerate()
        {
            let y = y0 + 10.0 + 19.0 * i as f64;
            let b1 = words(img, label, 2, (left, y), Align::Left, ink);
            let b2 = words(img, &up(i as u32, n).to_string(), 2, (right, y), Align::Right, ink);
            let whole = [b1[0], b1[1].min(b2[1]), b2[2], b1[3].max(b2[3])];
            note(log.as_deref_mut(), whole, &format!("{label} {n}"));
        }
        if !name.is_empty() {
            let s = if f64::from(width(name, 2)) <= right - left {
                2
            } else {
                1
            };
            let y = y0 + 48.0 + 3.0 * f64::from(2 - s);
            let b = words(img, name, s, (right, y), Align::Right, VS_GOLD);
            note(log.as_deref_mut(), b, name);
        }
        for (i, (label, n)) in [
            ("KNOCK-OUTS", stats.knock_outs),
            ("SPECIALS", stats.specials),
            ("HEALTH LEFT", stats.health),
        ]
        .into_iter()
        .enumerate()
        {
            let x = x0 + UNDER_X[i];
            let b1 = words(
                img,
                &up(2 + i as u32, n).to_string(),
                2,
                (x, y0 + 68.0),
                Align::Centre,
                WHITE,
            );
            let b2 = words(img, label, 1, (x, y0 + 85.0), Align::Centre, PALE);
            let whole = [b1[0].min(b2[0]), b1[1], b1[2].max(b2[2]), b2[3]];
            note(log.as_deref_mut(), whole, &format!("{label} {n}"));
        }
        let from = lerp(comes, self.last, SHINE.0);
        shine(img, bx, seg(t, from, from + SHINE.1), a);
        if let Some((line, won)) = &self.answer {
            // the answer on a lit pill, the end ask under it
            let y = y0 + PHOTO_H + 1.0;
            let (line, s) = fit(line, PHOTO_W as i32 - 28, &[1]);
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
            let b = glowing(img, END_ASK, 1, (cx, y + 17.0), Align::Centre, WHITE, col, a);
            note(log, b, END_ASK);
        }
    }

    /// The winners' plate's height.
    fn photo_h(&self) -> f64 {
        let title = if self.titled { PHOTO_TITLE } else { 0.0 };
        PHOTO_H + title + if self.answer.is_some() { PHOTO_ASK } else { 0.0 }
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
    fn draw_line_up(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, cam: &View, paint: &Paint) {
        let Some((a, opening)) = self.line_up_a(t) else {
            return;
        };
        let (flying, on_card) = self.flyers(t, opening, cam);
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
            let world = if opening { self.lands[f] } else { self.leaves[f] };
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
    /// R4). `keys` is the camera.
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
    fn plan_flights(&mut self, keys: &[CamKey]) {
        let spots = self.layout.spots.clone();
        let plan = Plan::new(self, keys);
        let far = |f: usize| {
            self.lands[f].map_or(0.0, |(w, _)| {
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
        let back = Back::new(self, keys);
        let far = |f: usize| {
            self.leaves[f].map_or(0.0, |(w, _)| {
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
    /// radius on the screen, and which stand on the card. `cam` is the camera's view.
    fn flyers(&self, t: f64, opening: bool, cam: &View) -> (Vec<Flyer>, Vec<bool>) {
        let n = self.sides.len();
        // which fighters are on the card, and which are flying
        let mut flying: Vec<Flyer> = Vec::new();
        let mut on_card = vec![true; n];
        for (f, card) in on_card.iter_mut().enumerate() {
            let Some((world, r)) = (if opening { self.lands[f] } else { self.leaves[f] }) else {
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
        for (f, &rec) in l.records.iter().enumerate().filter(|&(f, _)| on_card[f]) {
            // on its ball's foot, and as near to its middle as the apps' buttons let it
            let (x, y) = l.spots[f];
            let half = record_w(rec, l.record_s) / 2.0;
            let foot = y + RING_OUT * l.r + l.record_hang;
            let x = if foot > BUTTONS_Y { x.min(BUTTONS_X - half) } else { x };
            let at = (x, foot - record_h(l.record_s) / 2.0);
            let ra = a * self.record_a(f, t, opening);
            let b = record(img, rec, l.record_s, at, paint.ring(f), ra);
            note(log.as_deref_mut().filter(|_| ra >= 0.999), b, &record_words(rec));
        }
        let lines = l.heads[0].len().max(l.heads[1].len());
        for (side, mut x) in COL_X.into_iter().enumerate() {
            let col = side_col(side as u8);
            // (a smaller line stands in the middle of its height)
            let from = l.names_y + l.name_step * (lines - l.heads[side].len()) as f64 / 2.0;
            let top = |k: usize, s: u32| {
                from + l.name_step * k as f64 + ((l.name_step / NAME_STEP - f64::from(s)) * 3.5).round()
            };
            // the names stand as near over their column as the safe zone and the apps' buttons let the longest of them
            for (k, (name, s)) in l.heads[side].iter().enumerate() {
                let half = f64::from(width(name, *s)) / 2.0;
                let low = top(k, *s) + 7.0 * f64::from(*s) + 2.0 > BUTTONS_Y;
                let right = if low { BUTTONS_X } else { f64::from(SAFE.2) - 1.0 };
                x = if side == 0 {
                    x.max(f64::from(SAFE.0) + 1.0 + half)
                } else {
                    x.min(right - half)
                };
            }
            for (k, (name, s)) in l.heads[side].iter().enumerate() {
                let at = (x, top(k, *s));
                let b = glowing(img, name, *s, at, Align::Centre, legible(col, INK, READS), col, a);
                note(log.as_deref_mut(), b, name);
            }
        }
        let b = glowing(img, "VS", l.vs, (cx, l.vs_y), Align::Centre, VS_GOLD, AMBER, a);
        note(log.as_deref_mut(), b, "VS");
        // the coin: tossed in place under VS (it swells as it flips, never reaching up to VS), it lands on the
        // side that starts as beat 3 starts, so the starter's line stands a beat before the card fades
        let (c, r, sx, showing) = self.coin_at(t, opening);
        let landed = if opening { t - COIN_LANDS * self.beat } else { -1.0 };
        coin(img, c, r, sx, side_col(showing), t, landed, a);
        if landed >= 0.0 {
            let (line, s, cx) = start_fit(&self.starts, l.start_y);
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

    /// How much of fighter `f`'s record shows on its ball at `t`: it has gone when the ball lifts off the card, and comes
    /// once that is home again.
    fn record_a(&self, f: usize, t: f64, opening: bool) -> f64 {
        const FADES: f64 = 0.12;
        if opening {
            1.0 - seg(t, self.fade_from() - FADES, self.fade_from())
        } else if self.leaves[f].is_some() {
            let home = self.returns[f].leave + RETURN * self.bar;
            seg(t, home, home + FADES)
        } else {
            1.0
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
            // (one that is too long is small)
            let room = beside(l.r);
            let s = if width(&self.names[f], l.name_scale) <= room {
                l.name_scale
            } else {
                1
            };
            let name = cut_to(&self.names[f], room, s);
            let y = (y - 3.5 * f64::from(s)).round();
            let b = glowing(img, &name, s, (x, y), align, legible(col, INK, READS), col, a);
            note(log.as_deref_mut(), b, &format!("{} {name}", i + 1));
            if let Some(&rec) = l.records.get(f) {
                // under its name, short enough to end before the next ball on the other side
                let half = record_w(rec, l.record_s) / 2.0;
                let at = (
                    if left { x + half - 3.0 } else { x - half + 3.0 },
                    y + 7.0 * f64::from(s) + 5.0 + record_h(l.record_s) / 2.0,
                );
                let b = record(img, rec, l.record_s, at, col, a);
                note(log.as_deref_mut(), b, &record_words(rec));
            }
        }
    }

    /// Finds the winners' plate its place: the first where it stands clear of every winner with its ring all through the
    /// close-up, from the lowest up under the LED wall's words, and to a side where that lets it; or, where there is
    /// none, the one that covers the least of them.
    fn plan_photo(&mut self, keys: &[CamKey], ball: &BallAt) {
        if self.stats.is_none() || self.t_named() >= self.last {
            return;
        }
        self.photo.1 = PHOTO_FOOT - self.photo_h();
        let covers = self.photo_place(keys, ball);
        if covers <= 0.0 || self.titled || self.cells[1].is_infinite() {
            return;
        }
        // no room under the name: the wall's words go up to its top, and get smaller, or stand on fewer lines, where that is
        // not enough
        let mut best = (covers, self.lean[1], self.cells[1], self.rows[1], self.photo);
        self.lean[1].1 = -1.0;
        let (most, rows) = (self.cells[1], self.rows[1].1);
        let sizes = (0..)
            .map(|k| most - f64::from(k))
            .take_while(|&c| c >= NAME_LEAST.min(most));
        for (cell, rows) in sizes.flat_map(|c| (1..=rows).rev().map(move |r| (c, r))) {
            (self.cells[1], self.rows[1]) = (cell, (rows, rows));
            // (fewer lines hold no more than smaller letters)
            if !self.name_fits(keys) {
                continue;
            }
            let covers = self.photo_place(keys, ball);
            if covers < best.0 {
                best = (covers, self.lean[1], cell, self.rows[1], self.photo);
            }
            if covers <= 0.0 {
                break;
            }
        }
        (_, self.lean[1], self.cells[1], self.rows[1], self.photo) = best;
    }

    /// Whether the winners' name stands on the wall as big and on as many lines as it is told to as long as it stands.
    fn name_fits(&self, keys: &[CamKey]) -> bool {
        (0..)
            .map(|i| self.t_named() + 0.1 * f64::from(i))
            .take_while(|&t| t < self.last)
            .all(|t| {
                let view = self.geo.view(cam_at(keys, t), (0.0, 0.0));
                self.wall_at(&view, true, self.lean[1])
                    .is_some_and(|w| w.cell >= self.cells[1])
            })
    }

    /// Puts the plate where [`Cards::plan_photo`] says, under the winners' name as it stands: how much of the winners it
    /// covers there.
    fn photo_place(&mut self, keys: &[CamKey], ball: &BallAt) -> f64 {
        let Some(stats) = &self.stats else {
            return 0.0;
        };
        let step = 0.1;
        let shots = ((self.last - self.t_named()) / step) as u32;
        let mut top = TOP_BAR;
        // each winner's box with its ring at every moment
        let mut stands: Vec<[f64; 4]> = Vec::new();
        for k in 2..=shots {
            let t = self.t_named() + f64::from(k) * step;
            let view = self.geo.view(cam_at(keys, t), (0.0, 0.0));
            if let Some((_, w, _, _)) = self.wall_name(&view, t) {
                top = top.max(f64::from(w.bx[3]));
            }
            for &f in &stats.standing {
                if let Some((at, r)) = ball(f, t) {
                    let ((x, y), r) = on_screen(&view, at, r);
                    stands.push([x - 1.4 * r, y - 1.05 * r, x + 1.4 * r, y + 1.9 * r]);
                }
            }
        }
        let h = self.photo_h();
        let covered = |(x0, y0): (f64, f64)| -> f64 {
            stands
                .iter()
                .map(|b| {
                    let w = b[2].min(x0 + PHOTO_W + 4.0) - b[0].max(x0 - 4.0);
                    let h = b[3].min(y0 + h + 4.0) - b[1].max(y0 - 4.0);
                    w.max(0.0) * h.max(0.0)
                })
                .sum()
        };
        let lowest = PHOTO_FOOT - h;
        let mut best: Option<(f64, (f64, f64))> = None;
        'places: for x0 in PHOTO_X {
            let rows = (0..)
                .map(|k| lowest - 2.0 * f64::from(k))
                .take_while(|&y| y >= top + 4.0)
                // (beside the apps' buttons it keeps to their left)
                .filter(|&y| x0 + PHOTO_W <= BUTTONS_X || y + h <= BUTTONS_Y);
            for y0 in rows {
                let c = covered((x0, y0));
                if best.is_none_or(|b| c < b.0) {
                    best = Some((c, (x0, y0)));
                }
                if c <= 0.0 {
                    break 'places;
                }
            }
        }
        let Some((covers, at)) = best else { return f64::INFINITY };
        self.photo = at;
        covers
    }
}

/// How long the wall flashes white at the K.O.: at most two frames, at 60 a second as at 30.
const FLASH: f64 = 0.033;
/// K.O. stands on the wall whole, the last piece of the top bar before it gone, at least this long before the winners' name
/// takes its place, however soon the camera closes in.
pub(super) const KO_READ: f64 = 1.0;
/// The biggest cells of the winners' name, pixels of the whole-stage view, and the smallest a mixed team's has on the
/// screen: smaller, it goes by its first fighter's.
const NAME_MOST: f64 = 7.0;
const NAME_LEAST: f64 = 3.0;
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
/// How wide a side's name on the line-up card may be: half of what both have and at most [`NAME_WIDEST`]; together they have
/// [`NAMES_ROOM`], or beside the apps' buttons [`NAMES_ROOM_LOW`]. And a Free For All's name's gap to its ball's ring.
const NAMES_ROOM: i32 = 312;
const NAMES_ROOM_LOW: i32 = 270;
const NAME_WIDEST: i32 = 170;
const NAME_GAP: f64 = 9.0;
/// From one line of a side's name to the next, in its scale.
const NAME_STEP: f64 = 8.5;

/// The lines a side's `name` stands in on the line-up card: a mixed team's fighters one under the other; one that is too
/// long for its room at scale 2 with its last word under the rest.
fn name_lines(name: &str) -> Vec<&str> {
    if name.contains(" + ") {
        return name.split(" + ").collect();
    }
    match name.rsplit_once(' ') {
        Some((over, under)) if width(name, 2) > NAMES_ROOM / 2 - 2 => vec![over, under],
        _ => vec![name],
    }
}

/// Both sides' `names` as they stand on the line-up card from `y` down, each line with its scale, `most` at the largest: all
/// as big as the longest that is no longer than its room allows; a longer one small.
fn headings(names: [&str; 2], most: u32, y: f64) -> [Vec<(String, u32)>; 2] {
    let lines = names.map(name_lines);
    let foot = y + 2.0 * NAME_STEP * lines[0].len().max(lines[1].len()) as f64;
    let both = if foot > BUTTONS_Y { NAMES_ROOM_LOW } else { NAMES_ROOM };
    let half = both / 2 - 2;
    let widest = |side: &[&str]| side.iter().map(|w| width(w, 2)).filter(|&w| w <= half).max();
    let wide = [widest(&lines[1]), widest(&lines[0])];
    let room = wide.map(|other| (both - other.unwrap_or(half)).clamp(half, NAME_WIDEST));
    let single = lines.iter().all(|l| l.len() == 1);
    let big = |s: u32| lines.iter().flatten().all(|w| width(w, s) <= half);
    let scale = if most > 2 && single && big(3) { 3 } else { 2 };
    let sized = |side: usize| {
        let fits = |w: &str| if width(w, scale) <= room[side] { scale } else { 1 };
        lines[side].iter().map(|w| (w.to_string(), fits(w))).collect()
    };
    [sized(0), sized(1)]
}

/// The winners' name `text` as it stands on their plate, and its scale.
fn title(text: &str) -> (String, u32) {
    fit(text, PHOTO_W as i32 - 20, &[3, 2, 1])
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

/// A fighter's wins and losses in words: "7-2", or NEW before its first fight.
fn record_words([wins, losses]: [u32; 2]) -> String {
    if wins + losses == 0 {
        "NEW".to_string()
    } else {
        format!("{wins}-{losses}")
    }
}

/// How wide and how high the little screen with a record is, its letters at `scale`.
fn record_w(rec: [u32; 2], scale: u32) -> f64 {
    f64::from(width(&record_words(rec), scale)) + 5.0 + 3.0 * f64::from(scale)
}

fn record_h(scale: u32) -> f64 {
    7.0 * f64::from(scale) + 6.0
}

/// A fighter's wins and losses round `at` as a small LED screen of the festival shows them, lit in its ring's colour
/// `col`: the wins in green, the losses in red, NEW in gold. Gives the box it takes.
fn record(img: &mut Rgb8, rec: [u32; 2], scale: u32, (x, y): (f64, f64), col: V3, a: f64) -> [i32; 4] {
    let (w, h) = (record_w(rec, scale), record_h(scale));
    let (x0, y0) = ((x - w / 2.0).round(), (y - h / 2.0).round());
    Plate {
        bx: (x0, y0, x0 + w, y0 + h),
        r: 4.0,
        fill: PLATE,
        cover: 0.97,
        edge: (tube(col), tube(col)),
        line: 1.0,
        glow: (0.6, 5.0),
    }
    .draw(img, a);
    let words = record_words(rec);
    let mut at = x0 + (w - f64::from(width(&words, scale))) / 2.0;
    let (won, lost) = words.split_once('-').unwrap_or((&words, ""));
    let parts = [
        (won, if lost.is_empty() { VS_GOLD } else { WON }),
        ("-", PALE),
        (lost, LOST),
    ];
    let mut pen = Pen::new(img, screen());
    for (part, ink) in parts.into_iter().take(if lost.is_empty() { 1 } else { 3 }) {
        write(&mut pen, part, scale, (at, y0 + 3.0), Align::Left, ink, None, a);
        at += f64::from(width(part, scale)) + f64::from(scale);
    }
    [x0 as i32, y0 as i32, (x0 + w) as i32, (y0 + h) as i32]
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

/// The line that says who starts: the side ("FLUTES START", "TUBA STARTS"), or of a mixed team the fighter whose turn is the
/// first.
fn starts(m: &Match, names: &[String]) -> String {
    let side = m.order.first().copied().unwrap_or(0);
    let name = side_name(m, names, side);
    let of: Vec<usize> = m.of_side(side).collect();
    match (of.as_slice(), name.contains(" + ")) {
        ([_, _, ..], false) => format!("{name} START"),
        ([_, _, ..], true) => {
            let first = m.turns.first().map(|t| t.who).filter(|f| of.contains(f));
            format!("{} STARTS", names[first.unwrap_or(of[0])])
        }
        _ => format!("{name} STARTS"),
    }
}

/// What the wall may call the winners, most liked first: "TRUMPET WINS", "FLUTES WIN"; a mixed team by all of its fighters,
/// "TUBA + HORN + OBOE WIN", or where those are too long to read by who still stands, or by the one that did the most, "TEAM
/// TUBA WINS".
fn wins(m: &Match, names: &[String], stats: &Stats) -> Vec<String> {
    let Some(side) = m.winner else {
        return Vec::new();
    };
    let all = side_name(m, names, side);
    let win = |heads: usize| if heads == 1 { "WINS" } else { "WIN" };
    let mut calls = vec![format!("{all} {}", win(m.of_side(side).count()))];
    if all.contains(" + ") {
        let left: Vec<&str> = stats.standing.iter().map(|&f| names[f].as_str()).collect();
        calls.push(format!("{} {}", left.join(" + "), win(left.len())));
        calls.extend(stats.star.map(|f| format!("TEAM {} WINS", names[f])));
    }
    calls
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
/// are the fighters'. The line that says who starts stands under the columns.
fn layout(m: &Match, fx: Option<(OpeningFx, String)>, names: &[String], records: &[[u32; 2]]) -> Layout {
    let n = m.fighters.len();
    let ffa = m.kind == MatchKind::FreeForAll;
    let tall = (0..2u8).map(|s| m.of_side(s).count()).max().unwrap_or(1).clamp(1, 4);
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
    let mut l = Layout {
        sign_y,
        sign_cell,
        chat,
        names_y: y,
        heads: [Vec::new(), Vec::new()],
        name_step: 0.0,
        name_scale: 2,
        vs: 4,
        vs_y: 0.0,
        coin_y: 0.0,
        start_y: 0.0,
        rows: Vec::new(),
        records: if records.len() == n {
            records.to_vec()
        } else {
            Vec::new()
        },
        record_s: 2,
        record_hang: 3.0,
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
        if half > 11.0 && order.iter().all(|&f| width(&names[f], 3) <= beside(l.r)) {
            l.name_scale = 3;
        }
        for (i, &f) in order.iter().enumerate() {
            let at = (y + out + step * i as f64).round();
            l.rows.push((f, at));
            l.spots[f] = (FFA_COL[i % 2], at);
        }
        l.bottom = y + 2.0 * out + step * steps + 10.0;
        // the records are small where one would reach the next row's name, which comes from the other side
        let tall = 7.0 * f64::from(l.name_scale) + 5.0 + record_h(2) + 3.0;
        let between = FFA_COL[1] - FFA_COL[0] - 2.0 * (out + NAME_GAP) - 6.0;
        let reaches = |w: &[usize]| {
            let rec = l.records.get(w[0]).map_or(0.0, |&r| record_w(r, 2));
            rec + f64::from(width(&names[w[1]], l.name_scale)) > between
        };
        if step < tall && order.windows(2).any(reaches) {
            l.record_s = 1;
        }
        return l;
    }
    l.heads = headings(
        [0, 1].map(|s| side_name(m, names, s)).each_ref().map(String::as_str),
        most,
        y,
    );
    let lines = l.heads.each_ref().map(Vec::len);
    let scale = l.heads.iter().flatten().map(|h| h.1).max().unwrap_or(1);
    l.name_step = NAME_STEP * f64::from(scale);
    y += l.name_step * lines[0].max(lines[1]) as f64 + 7.0;
    // the balls as big as they fit over the starter's line, the biggest in a one on one; four a side stand two and two
    // where one under the other would make them tiny (under a long comment)
    // (the records of four hang lower: they would hide such small instruments)
    if tall == 4 && !l.records.is_empty() {
        l.record_hang = 9.0;
    }
    let lower = l.record_hang - 3.0;
    let room = CARD_FOOT - 34.0 - lower - y;
    let column = apart_r(room / tall as f64).min([48.0, 42.0, 35.0, 28.0][tall - 1]);
    let square = tall == 4 && column < TINY;
    let (across, down) = if square { (2, 2) } else { (1, tall) };
    l.r = if square {
        apart_r((room / 2.0).min(SQUARE))
    } else {
        column
    };
    let out = RING_OUT * l.r;
    let step = (room / down as f64).min(2.0 * out + RING_GAP + if square { 0.0 } else { 4.0 });
    for side in 0..2u8 {
        for (k, f) in m.of_side(side).enumerate() {
            let x = COL_X[side as usize] + SQUARE * ((k % across) as f64 - (across - 1) as f64 / 2.0);
            l.spots[f] = (x, (y + step * ((k / across) as f64 + 0.5)).round());
        }
    }
    // (where balls stand side by side, so must their records)
    if square && l.records.iter().any(|&r| record_w(r, 2) + 4.0 > SQUARE) {
        l.record_s = 1;
    }
    let between = COL_X[1] - COL_X[0] - 2.0 * out - SQUARE * (across - 1) as f64;
    // VS and the coin under it, in the middle of the columns
    l.vs = (3..=6)
        .rev()
        .find(|&s| f64::from(width("VS", s)) <= between - 14.0)
        .unwrap_or(3);
    let vs_h = 7.0 * f64::from(l.vs);
    let both = vs_h + COIN_UNDER_VS + COIN_R;
    let columns = step * down as f64;
    l.vs_y = (y + ((columns - both) / 2.0).max(0.0)).round();
    l.coin_y = l.vs_y + vs_h + COIN_UNDER_VS;
    l.start_y = (y + columns + lower).max(l.coin_y + COIN_R + 4.0) + 9.0;
    l.bottom = l.start_y + 14.0 + 14.0;
    l
}

/// How far the middles of balls standing two and two on the card are apart, and under which radius in a column they do.
const SQUARE: f64 = 62.0;
const TINY: f64 = 18.0;
/// How wide a name beside a ball of radius `r` on a Free For All's card may be.
fn beside(r: f64) -> i32 {
    (BUTTONS_X - FFA_COL[0] - RING_OUT * r - NAME_GAP) as i32
}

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
    /// The card's words.
    words: Vec<[f64; 4]>,
}

impl Plan {
    fn new(c: &Cards, keys: &[CamKey]) -> Plan {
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
            let Some(land) = c.lands[f] else {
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
        // (two whose squares lie side by side land as near to each other as the stage has them)
        let last = self.ticks.len().saturating_sub(1);
        let stand: Vec<f64> = planned.iter().map(|p| ring_gap(step(last), p[last]).min(0.0)).collect();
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
            for (other, stand) in planned.iter().zip(&stand) {
                least = least.min(ring_gap((at, rr), other[k]) - stand);
            }
            for &(_, o) in waiting.iter().filter(|w| *t < w.0) {
                least = least.min(ring_gap((at, rr), (o, RING_OUT * c.waiting_r(*t))));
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
    /// The card's words.
    words: Vec<[f64; 4]>,
}

impl<'a> Back<'a> {
    fn new(c: &Cards, keys: &'a [CamKey]) -> Back<'a> {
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
        let (world, r) = c.leaves[f]?;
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
        let Some((world, r)) = c.leaves[f] else {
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
        let last_leave = c.last + RETURN_LAST_LEAVE * c.bar;
        for (j, &f) in order.iter().filter(|&&f| c.leaves[f].is_some()).enumerate() {
            rets[f].leave = return_at(c.last, j).min(last_leave);
            rets[f].way.clear();
        }
        // those not on the stage are home on the card from the start; a way is routed round those and the spots of
        // the tokens before it
        let homes: Vec<Point> = (0..c.sides.len())
            .filter(|&f| c.leaves[f].is_none())
            .map(|f| c.layout.spots[f])
            .collect();
        let mut taken = homes.clone();
        let mut tracks: Vec<Track> = Vec::new();
        let mut least = f64::INFINITY;
        for (j, &f) in order.iter().enumerate() {
            if c.leaves[f].is_none() {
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
        // (two whose squares lie side by side leave from as near to each other as the stage has them)
        let there = |s: Step| s.filter(|s| s.2 != Phase::Home).map(|s| (s.0, s.1));
        let from = if self.ticks.is_empty() { None } else { there(step(0)) };
        let stand = |other: &Track| {
            let its = there(other.first().copied().flatten());
            from.zip(its).map_or(0.0, |(a, b)| ring_gap(a, b).min(0.0))
        };
        let others: Vec<(&Track, f64)> = planned.iter().chain(waiting).map(|o| (o, stand(o))).collect();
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
            for (other, stand) in &others {
                if let Some((o, orr, os)) = other.get(k).copied().flatten()
                    && !(phase == Phase::Waiting && os == Phase::Waiting)
                    && (os != Phase::Home || *a > 0.0)
                {
                    least = least.min(ring_gap((at, rr), (o, orr)) - stand);
                }
            }
            if *a > 0.0 {
                // (one whose square lies under a ball that comes up with the card flies off it first)
                for (o, off) in homes.iter().zip(off.iter_mut()) {
                    let g = ring_gap((at, rr), (*o, RING_OUT * c.layout.r));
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

/// How far two rings keep apart, each its middle and radius; negative where they meet.
fn ring_gap((a, ar): (Point, f64), (b, br): (Point, f64)) -> f64 {
    dmath::hypot(a.0 - b.0, a.1 - b.1) - ar - br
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::safe_overshoot;
    use crate::dive::camera::picture_time;
    use crate::dive::fixtures::{COUNTS, many, names, pictures, recorded, seen};
    use crate::dive::{COVER, DivePicture, banner, neon};
    use crate::ui::Noted;
    use bf_dive::kit::{KITS, Slot};
    use std::sync::OnceLock;

    /// Plain discs in grey rings.
    const DISCS: Paint<'static> = Paint {
        colors: &[],
        rings: &[],
        kit: None,
        stands: &[],
    };

    /// The cards of `m` before they are planned, with a long comment if `asked` for.
    fn cards(m: &Match, asked: bool) -> Cards {
        let r = RequestArt {
            handles: vec!["@stagediver_99".to_string()],
            comment: "my money is on the first one, push all of them off the stage please".to_string(),
            pick: Some(0),
        };
        let colors = vec![[120.0, 140.0, 200.0]; m.fighters.len()];
        Cards::new(
            m,
            &Geo::new(5),
            &names(m),
            &colors,
            asked.then_some(&r),
            &crate::dive::fixtures::art(m).records,
            seen(m),
        )
    }

    /// The cards of the twelve whole pictures, each with a request and without one.
    fn planned() -> &'static [(&'static Match, &'static DivePicture, Cards)] {
        static ALL: OnceLock<Vec<(&'static Match, &'static DivePicture, Cards)>> = OnceLock::new();
        ALL.get_or_init(|| {
            let both = |(m, pic): &'static (&'static Match, DivePicture)| {
                let mut plain = Cards::new(m, &pic.geo, &pic.art.names, &pic.colors, None, &[], pic.cards.ko);
                plain.plan(&pic.cam, &|f, t| pic.fighters.drawn3(f, picture_time(&pic.cues, t)));
                [(*m, pic, pic.cards.clone()), (*m, pic, plain)]
            };
            pictures().iter().flat_map(both).collect()
        })
    }

    fn view_at(pic: &DivePicture, t: f64) -> View {
        pic.geo.view(cam_at(&pic.cam, t), (0.0, 0.0))
    }

    /// What the cards' screen says at `t`.
    fn said(c: &Cards, pic: &DivePicture, t: f64) -> Vec<Noted> {
        let mut log = DrawLog::new();
        c.draw(
            &mut crate::img::Img::new(W, H, 3),
            &mut log,
            t,
            &view_at(pic, t),
            &DISCS,
        );
        log.boxes
    }

    /// The line-up card's words on bar 1, or over the last bar.
    fn card_says(c: &Cards, back: bool) -> Vec<Noted> {
        let mut log = DrawLog::new();
        // (on bar 1 just before the records go ahead of the card)
        let t = if back { c.last + c.beat } else { c.fade_from() - 0.13 };
        let on_card = vec![!back; c.sides.len()];
        c.card(
            &mut crate::img::Img::new(W, H, 3),
            &mut log,
            t,
            1.0,
            !back,
            &on_card,
            &DISCS,
        );
        log.boxes
    }

    /// Boxes `a` and `b` lie on each other.
    fn meet(a: &Noted, b: &Noted) -> bool {
        a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
    }

    /// The line-up card of every kind of fight says who is in it, and who starts, in words big enough to read: inside the safe
    /// zone, none on another or on a ball, on bar 1 and over the last bar, with a request and without.
    #[test]
    fn the_line_up_card_says_who_fights() {
        for m in recorded().iter().chain(&many()[..COUNTS.len() * 5]) {
            for (asked, back) in [(false, false), (false, true), (true, false), (true, true)] {
                let c = cards(m, asked);
                let words = card_says(&c, back);
                let say = format!("{:?} of {:?} (asked {asked}, back {back})", m.kind, names(m));
                let has = |w: &str| words.iter().any(|b| b.info == w);
                assert!(has("STAGE DIVE"), "{say}");
                assert_eq!(asked, words.iter().any(|b| b.info.starts_with("my money")), "{say}");
                if m.kind == MatchKind::FreeForAll {
                    // every fighter in the drawn order, from the top down
                    let rows = words
                        .iter()
                        .filter(|b| b.info.starts_with(|c: char| c.is_ascii_digit()) && b.info.contains(' '));
                    let rows: Vec<&Noted> = rows.collect();
                    let of = |s: u8| m.fighters.iter().position(|f| f.side == s).expect("its fighter");
                    let want = m.order.iter().zip(1..).map(|(&s, i)| format!("{i} {}", c.names[of(s)]));
                    assert!(rows.iter().map(|b| b.info.clone()).eq(want), "{say}: {rows:?}");
                    assert!(rows.windows(2).all(|w| w[0].y0 < w[1].y0), "{say}");
                    assert!(!has("VS"), "{say}");
                } else {
                    assert!(has("VS"), "{say}");
                    for side in 0..2 {
                        let name = side_name(m, &c.names, side);
                        assert!(name_lines(&name).into_iter().all(has), "{say}: {name} in {words:?}");
                    }
                    let first = m.fighters[m.turns[0].who].side;
                    assert_eq!(first, c.opener);
                    assert_eq!(!back, words.iter().any(|b| b.info.contains(" START")), "{say}");
                }
                // everybody's record, on its ball's foot but in a Free For All
                let records: Vec<String> = c.layout.records.iter().map(|&r| record_words(r)).collect();
                assert_eq!(records.len(), m.fighters.len());
                let is_record = |b: &&Noted| records.contains(&b.info);
                let mut shown: Vec<&String> = words.iter().filter(is_record).map(|b| &b.info).collect();
                let mut all: Vec<&String> = records.iter().collect();
                if back && m.kind != MatchKind::FreeForAll {
                    all.clear();
                }
                shown.sort();
                all.sort();
                assert_eq!(shown, all, "{say}");
                for (i, b) in words.iter().enumerate() {
                    assert_eq!(safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0, "{say}: {b:?}");
                    let least = if b.info.contains(" START") { 7 } else { 9 };
                    assert!(b.y1 - b.y0 >= least, "{say}: {b:?} is too small");
                    for o in &words[i + 1..] {
                        assert!(!meet(b, o), "{say}: {b:?} on {o:?}");
                    }
                    if m.kind != MatchKind::FreeForAll && is_record(&b) {
                        continue;
                    }
                    let bx = [b.x0, b.y0, b.x1, b.y1].map(f64::from);
                    for &at in &c.layout.spots {
                        assert!(box_gap(at, RING_OUT * c.layout.r, &bx) >= 0.0, "{say}: {b:?} on a ball");
                    }
                }
            }
        }
    }

    /// The coin flips clear of VS all through its toss, at 60 frames a second (stills #14).
    #[test]
    fn coin_flips_clear_of_vs() {
        let mut seen = 0;
        for m in many()[..48].iter().filter(|m| m.kind != MatchKind::FreeForAll) {
            for asked in [false, true] {
                let c = cards(m, asked);
                let vs = mask("VS", c.layout.vs);
                // VS's box with its ink edge
                let vs_foot = c.layout.vs_y + vs.h as f64 + 1.0;
                let half = vs.w as f64 / 2.0 + 1.0;
                for f in 0..=(c.bar * 60.0) as usize {
                    let ((x, y), r, sx, _) = c.coin_at(f as f64 / 60.0, true);
                    let clear = y - r >= vs_foot + 2.0 || (x - W as f64 / 2.0).abs() - r * sx > half;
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
        let c = cards(&recorded()[0], false);
        let back = Back {
            keys: &[],
            ticks: Vec::new(),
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

    /// The starter's line keeps out of the apps' buttons at any height on the card, with every name there is.
    #[test]
    fn start_line_keeps_out_of_the_buttons() {
        for line in KITS
            .iter()
            .flat_map(|k| [format!("{} STARTS", k.key), format!("{}ES START", k.key)])
        {
            for y in (160..=480).step_by(5) {
                let (shown, s, x) = start_fit(&line, f64::from(y));
                let (hw, x) = (width(&shown, s) / 2 + 1, x.round() as i32);
                let b = (x - hw, y - 1, x + hw, y + 7 * s as i32 + 1);
                assert_eq!(safe_overshoot(b.0, b.1, b.2, b.3), 0, "{line} at {y}: {b:?}");
                assert_eq!(shown, line, "it is whole");
            }
        }
    }

    /// [`RING_OUT`] is where a token's ring ends as the card draws it: the furthest ring-coloured pixel from the
    /// ball's middle, to a pixel.
    #[test]
    fn ring_out_is_the_drawn_rings_edge() {
        let paint = Paint {
            colors: &[[255.0, 0.0, 0.0]],
            rings: &[[0.0, 255.0, 0.0]],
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
                        far = far.max(dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1));
                    }
                }
            }
            let want = RING_OUT * r;
            assert!(
                (far - want).abs() <= 1.0,
                "radius {r}: the ring ends at {far:.1}, not {want:.1}"
            );
        }
    }

    /// The balls on the line-up card keep their rings apart (stills #11), and are big enough to see who it is.
    #[test]
    fn card_balls_keep_their_rings_apart() {
        for m in &many()[..COUNTS.len() * 6] {
            for asked in [false, true] {
                let l = &cards(m, asked).layout;
                for (a, p) in l.spots.iter().enumerate() {
                    for q in &l.spots[a + 1..] {
                        let d = dmath::hypot(p.0 - q.0, p.1 - q.1);
                        assert!(
                            d >= 2.0 * RING_OUT * l.r + 4.0,
                            "{:?}: balls {d:.1} apart, r {:.1}",
                            m.kind,
                            l.r
                        );
                    }
                }
                assert!(l.r >= 18.0, "{:?} asked {asked}: balls of radius {:.1}", names(m), l.r);
            }
        }
    }

    /// N1 and R4: in bar 1 every token flying from the line-up card to its start square keeps its ring clear of the card's
    /// words while the card shows and of every other token's ring (flying, or still on the card), and off the top bar; all
    /// land on their squares as turn 1 starts. So does every token flying back onto the card over the last bar as it fades
    /// back in (one whose square on the stage lies under a word as it leaves may fly off it, never back onto it nor onto
    /// another; one waiting on its square is the stage's), and all are home on their spots by the last frame. Every kind of
    /// fight, with and without a request, at 60 frames a second. (A winner in the middle of the picture, shut in between
    /// long names, the coin and the balls that are home, has no clear way: the odd one grazes something on its way home.)
    #[test]
    fn line_up_flights_keep_clear_of_the_words_the_tokens_and_the_bar() {
        const GRAZE: f64 = 5.0;
        // (less than this nobody sees)
        const SEEN: f64 = 0.25;
        let (mut checked, mut least) = ([0; 2], f64::INFINITY);
        let (mut home, mut grazed) = (0, 0);
        for (m, pic, c) in planned() {
            for opening in [true, false] {
                let words = c.card_words(!opening);
                let (from, to) = if opening {
                    (0.0, c.bar)
                } else {
                    (c.last, c.last + c.bar)
                };
                // (two whose squares lie side by side are there as near to each other as the stage has them)
                let (stage, v) = if opening {
                    (&c.lands, view_at(pic, to))
                } else {
                    (&c.leaves, view_at(pic, from))
                };
                let ball = |f: usize| stage[f].map(|(w, r)| on_screen(&v, w, r));
                let stand = |f: usize, o: usize| {
                    let ring = |(at, r): (Point, f64)| (at, RING_OUT * r);
                    ball(f)
                        .zip(ball(o))
                        .map_or(0.0, |(a, b)| ring_gap(ring(a), ring(b)).min(0.0))
                };
                let mut clear: Vec<Option<Vec<bool>>> = vec![None; c.sides.len()];
                let mut off = vec![vec![false; c.sides.len()]; c.sides.len()];
                let most = if opening { 0.0 } else { GRAZE };
                let mut grazes = vec![false; c.sides.len()];
                let frames = (0..).map(|k| f64::from(k) / 60.0).skip_while(|&t| t < from);
                for t in frames.take_while(|&t| t < to) {
                    let (a, card_opening) = c.line_up_a(t).expect("the card");
                    assert_eq!(card_opening, opening);
                    let (flying, on_card) = c.flyers(t, opening, &view_at(pic, t));
                    let mut tokens = flying.clone();
                    if a > 0.0 {
                        let home = (0..on_card.len()).filter(|&f| on_card[f]);
                        tokens.extend(home.map(|f| (f, c.layout.spots[f], c.layout.r)));
                    }
                    let waits = |f: usize| !opening && t < c.returns[f].leave;
                    for &(f, at, r) in &flying {
                        let rr = RING_OUT * r;
                        let say = format!("{:?} {} at {t:.3}: {f} at {at:.1?} r {r:.1}", m.kind, m.seed);
                        if !waits(f) {
                            let clear = clear[f].get_or_insert_with(|| {
                                words.iter().map(|b| opening || box_gap(at, rr, b) >= 0.0).collect()
                            });
                            for (b, clear) in words.iter().zip(clear.iter_mut()) {
                                let g = box_gap(at, rr, b);
                                *clear |= g >= 0.0;
                                if a > 0.0 && *clear {
                                    assert!(g >= -most, "{say} on the card's words at {b:?}");
                                    grazes[f] |= g < -SEEN;
                                    least = least.min(g);
                                }
                            }
                            assert!(at.1 - rr >= TOP_BAR, "{say} over the bar");
                        }
                        for &(o, p, q) in tokens.iter().filter(|o| o.0 != f && !(waits(f) && waits(o.0))) {
                            let g = ring_gap((at, rr), (p, RING_OUT * q)) - stand(f, o);
                            // so may one whose square lies under a ball that comes up with the card
                            let up = !opening && c.leaves[o].is_none();
                            off[f][o] |= !up || g >= 0.0;
                            if off[f][o] {
                                assert!(g >= -most - 1e-6, "{say} on {o}'s ring at {p:.1?}");
                                grazes[f] |= g < -SEEN;
                                least = least.min(g);
                            }
                        }
                        checked[usize::from(!opening)] += 1;
                    }
                }
                if !opening {
                    home += c.leaves.iter().flatten().count();
                    grazed += grazes.iter().filter(|&&g| g).count();
                }
            }
            // the last frame meets frame 0: the card whole, every token home on its spot
            for (t, opening) in [(c.last + c.bar - 1.0 / 30.0, false), (0.0, true)] {
                assert_eq!(c.line_up_a(t), Some((1.0, opening)));
                let (flying, on_card) = c.flyers(t, opening, &view_at(pic, t));
                assert!(
                    flying.is_empty() && on_card.iter().all(|&home| home),
                    "{:?} at {t:.3}",
                    m.kind
                );
            }
            // all leave with the card, none waiting on its spot more than a tenth of a beat once it is gone, and land on
            // their squares as turn 1 starts
            let gone = c.fade_from() + FADE * c.beat;
            assert!(c.flights.iter().all(|fl| fl.leave >= c.fade_from() - 1e-9));
            assert!(
                c.flights.iter().all(|fl| fl.leave <= gone + 0.1 * c.beat + 1e-9),
                "{:?}",
                m.kind
            );
            let (end, _) = c.flyers(c.bar - 1e-9, true, &view_at(pic, c.bar));
            assert_eq!(end.len(), m.fighters.len());
            for (f, at, r) in end {
                let (w, rw) = pic.fighters.ball3(f, c.bar).expect("on its square");
                let (q, rq) = on_screen(&view_at(pic, c.bar), w, rw);
                let far = dmath::hypot(at.0 - q.0, at.1 - q.1);
                assert!(
                    far < 0.01 && (r - rq).abs() < 0.01,
                    "{:?}: {f} lands at {at:?}, not {q:?}",
                    m.kind
                );
            }
            assert!(c.flyers(c.bar, true, &view_at(pic, c.bar)).0.is_empty());
        }
        eprintln!("flying tokens checked: {checked:?} (off the card, back onto it), the least gap {least:.2} px");
        eprintln!("{grazed} of {home} ways home graze something");
        assert!(checked[0] > 2000 && checked[1] > 2000, "{checked:?} flying tokens");
        assert!(grazed * 20 <= home, "{grazed} of {home} ways home graze something");
    }

    /// The winners' numbers are the record's: health taken off the others (never off their own side), knock-outs, specials
    /// played and health left; the biggest hit is a move of theirs and no smaller than any single hit; and only who still
    /// stands is on the photo, the one that did the most with the star.
    #[test]
    fn the_numbers_are_the_records() {
        let mut won = 0;
        for m in recorded().iter().chain(many()) {
            let c = cards(m, false);
            let Some(w) = m.winner else {
                assert!(c.stats.is_none() && c.ko.is_none() && c.win_names.is_empty());
                continue;
            };
            won += 1;
            let s = c.stats.as_ref().expect("the winners' numbers");
            let ours = |f: usize| m.fighters[f].side == w;
            let hurt = |f: usize| -> u32 {
                let by_it = m.log.iter().filter_map(|e| match e.what {
                    What::Hurt { who, by, dmg, .. } if by == f && !ours(who) => Some(u32::from(dmg)),
                    _ => None,
                });
                by_it.sum()
            };
            let all: Vec<usize> = (0..m.fighters.len()).filter(|&f| ours(f)).collect();
            assert_eq!(s.damage, all.iter().map(|&f| hurt(f)).sum::<u32>());
            let out = |o: &&bf_dive::record::Out| !ours(o.who) && ours(o.by);
            assert_eq!(s.knock_outs as usize, m.outs.iter().filter(out).count());
            let stands = |f: usize| m.outs.iter().all(|o| o.who != f);
            assert_eq!(
                s.standing,
                all.iter().copied().filter(|&f| stands(f)).collect::<Vec<_>>()
            );
            assert!(!s.standing.is_empty() && s.standing.len() <= 4);
            let star = s.star.expect("a star");
            assert!(s.standing.iter().all(|&f| hurt(f) <= hurt(star)));
            assert_eq!(s.health, s.standing.iter().map(|&f| u32::from(m.hp[f])).sum::<u32>());
            let played = m.turns.iter().filter(|t| ours(t.who) && t.special().is_some());
            assert_eq!(s.specials as usize, played.count());
            let single = m.log.iter().filter_map(|e| match e.what {
                What::Hurt {
                    who,
                    by,
                    dmg,
                    from: Cause::Hit,
                    ..
                } if ours(by) && !ours(who) => {
                    let turn = m.turns.iter().find(|t| t.sn == e.sn)?;
                    (turn.who == by && matches!(turn.play, Play::Move(_))).then_some(u32::from(dmg))
                }
                _ => None,
            });
            let (best, name) = s.best_hit.clone().unwrap_or_default();
            assert!(best >= single.max().unwrap_or(0) && best <= s.damage);
            let theirs = |f: usize| Slot::ALL.map(|slot| capitals(move_name(m, f, slot)));
            assert!(all.iter().any(|&f| theirs(f).contains(&name)), "{name:?}");
        }
        assert!(won > 200, "{won} fights won");
    }

    /// A fight nobody wins, because time runs out or because the last two go at once, has no K.O., no winners' name and no
    /// plate: the line-up card comes back, with whoever still stands flying onto it.
    #[test]
    fn a_fight_nobody_wins_ends_with_the_line_up() {
        let time_is_up = many()
            .iter()
            .find(|m| m.winner.is_none() && m.kind == MatchKind::FreeForAll);
        let mut both_out = recorded()[0].clone();
        let (last, w) = (both_out.outs[0].clone(), both_out.winner.take().expect("a winner"));
        both_out.outs.push(bf_dive::record::Out {
            who: usize::from(w),
            ..last
        });
        for m in [time_is_up.expect("one"), &both_out] {
            let mut c = cards(m, true);
            let (x, y, z) = c.geo.whole();
            let flows = false;
            let whole = [CamKey { t: 0.0, x, y, z, flows }];
            c.plan(&whole, &|f, _| Some(((80.0 * f as f64 + 50.0, 250.0, 0.0), 35.0)));
            let view = c.geo.view((x, y, z), (0.0, 0.0));
            for t in (0..610).map(|k| 0.1 * f64::from(k)) {
                assert!(c.wall_name(&view, t).is_none());
                let mut log = DrawLog::new();
                if t >= c.bar {
                    c.draw(&mut crate::img::Img::new(W, H, 3), &mut log, t, &view, &DISCS);
                }
                assert!(
                    log.boxes.is_empty() || t >= c.last,
                    "{:?} at {t:.1}: {:?}",
                    m.kind,
                    log.boxes
                );
            }
            assert_eq!(c.line_up_a(60.95), Some((1.0, false)));
        }
    }

    /// One on one the wall names the winner, a team of one instrument by its plural, a mixed one by its fighters, those who
    /// still stand or the one that did the most.
    #[test]
    fn the_wall_names_who_won() {
        let of = |names: &[&str], standing: &[usize]| {
            let mut m = recorded()[0].clone();
            m.kind = if names.len() > 1 {
                MatchKind::Teams
            } else {
                MatchKind::Duel
            };
            let one = m.fighters[0].clone();
            let ours = names.iter().map(|n| (0, n));
            m.fighters = ours
                .chain([(1, &"HARP")])
                .map(|(side, n)| bf_dive::record::FighterInfo {
                    side,
                    name: n.to_string(),
                    ..one.clone()
                })
                .collect();
            m.winner = Some(0);
            let names: Vec<String> = m.fighters.iter().map(|f| f.name.clone()).collect();
            let stats = Stats {
                star: standing.first().copied(),
                standing: standing.to_vec(),
                ..Stats::default()
            };
            wins(&m, &names, &stats)
        };
        assert_eq!(of(&["TUBA"], &[0]), ["TUBA WINS"]);
        assert_eq!(of(&["FLUTE"; 3], &[1]), ["FLUTES WIN"]);
        assert_eq!(of(&["BASS SAX"; 2], &[0, 1]), ["BASS SAXES WIN"]);
        let mixed = of(&["TUBA", "BASS SAX", "OBOE"], &[1, 2]);
        assert_eq!(
            mixed,
            [
                "TUBA + BASS SAX + OBOE WIN",
                "BASS SAX + OBOE WIN",
                "TEAM BASS SAX WINS"
            ]
        );
    }

    /// After the last knock-out the wall says K.O., big, whole for a second at least with nothing of the bar before it and
    /// hardly ever a ball; then the winners' name, on the wall or on their plate. Both stand in the part of the wall that shows,
    /// inside the safe zone.
    #[test]
    fn the_wall_says_ko_and_then_who_won() {
        let (mut kos, mut over, mut on_wall, mut on_plate) = (0, 0, 0, 0);
        for (m, pic, c) in planned() {
            let (Some(k), Some(_)) = (c.ko, m.winner) else {
                continue;
            };
            let named = c.t_named();
            assert!(
                named >= (k + PIECES_GONE + 1.0).min(c.last) - 1e-6,
                "{named:.2} after {k:.2}"
            );
            assert!(pic.top_bar.shown(k + PIECES_GONE) <= 0.0);
            let frames = ((k * 30.0).ceil() as usize..).step_by(3).map(|f| f as f64 / 30.0);
            for t in frames.take_while(|&t| t < c.last) {
                let v = view_at(pic, t);
                let mut log = DrawLog::new();
                c.note_wall_name(&mut log, &v, t);
                let say = format!("{:?} {} at {t:.2}", m.kind, m.seed);
                if t >= named && c.titled {
                    assert!(log.boxes.is_empty());
                    let plate = said(c, pic, t);
                    on_plate += usize::from(plate.iter().any(|b| b.info == c.win_name()));
                    continue;
                }
                // (from winners far from the wall the camera sees nothing of it: it is on its way to them)
                if c.titled && t > k + 0.6 {
                    continue;
                }
                let [b] = &log.boxes[..] else {
                    panic!("{say}: {:?}", log.boxes)
                };
                let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, 0.0);
                let bx = [b.x0, b.y0, b.x1, b.y1].map(f64::from);
                assert!(bx[0] >= x0 && bx[2] <= x1 && bx[1] >= y0 && bx[3] <= y1, "{say}: {b:?}");
                assert_eq!(safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0, "{say}: {b:?}");
                if t >= named {
                    assert_eq!(b.info, c.win_name(), "{say}");
                    on_wall += 1;
                    continue;
                }
                assert_eq!(b.info, "K.O.", "{say}");
                assert!(b.y1 - b.y0 >= 28, "{say}: K.O. {} px high", b.y1 - b.y0);
                kos += 1;
                let balls = (0..m.fighters.len()).filter_map(|f| pic.fighters.ball3(f, picture_time(&pic.cues, t)));
                over += usize::from(
                    balls
                        .map(|(at, r)| on_screen(&v, at, r))
                        .any(|(at, r)| box_gap(at, r, &bx) < 0.0),
                );
            }
        }
        eprintln!(
            "{kos} frames say K.O., {over} with a ball before it; {on_wall} name the winners, {on_plate} on the plate"
        );
        assert!(kos > 200 && over * 20 <= kos && on_wall + on_plate > 200);
    }

    /// The winners' plate says their numbers once they have run up, and with a request whether its writer called it: inside
    /// the safe zone, nothing on anything else, in words big enough to read, and clear of the winners themselves wherever the
    /// frame has room for it.
    #[test]
    fn the_plate_says_what_they_did_and_keeps_off_them() {
        let (mut clear, mut all) = (0, 0);
        for (m, pic, c) in planned() {
            let Some(s) = c.stats.as_ref().filter(|_| c.t_named() + 1.6 < c.last) else {
                continue;
            };
            let words = said(c, pic, c.t_named() + 1.6);
            let (hit, name) = s.best_hit.clone().expect("a hit");
            let mut want = vec![
                format!("DAMAGE {}", s.damage),
                format!("BEST HIT {hit}"),
                name,
                format!("KNOCK-OUTS {}", s.knock_outs),
                format!("SPECIALS {}", s.specials),
                format!("HEALTH LEFT {}", s.health),
            ];
            if let Some((answer, won)) = &c.answer {
                assert_eq!(*won, m.winner == Some(0));
                assert_eq!(
                    answer,
                    if *won {
                        "CALLED IT, @STAGEDIVER_99"
                    } else {
                        "NOT TODAY, @STAGEDIVER_99"
                    }
                );
                want.extend([answer.clone(), END_ASK.to_string()]);
            }
            let got = words.iter().map(|b| b.info.clone()).filter(|w| w != c.win_name());
            assert_eq!(got.collect::<Vec<_>>(), want);
            let (x0, y0) = c.photo;
            let bx = [x0, y0, x0 + PHOTO_W, y0 + c.photo_h()];
            for (i, b) in words.iter().enumerate() {
                assert_eq!(safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0, "{b:?}");
                assert!(
                    f64::from(b.x0) >= x0 && f64::from(b.x1) <= bx[2] && f64::from(b.y1) <= bx[3],
                    "{b:?}"
                );
                assert!(
                    b.y1 - b.y0 >= if b.info.contains("@STAGEDIVER") { 7 } else { 9 },
                    "{b:?}"
                );
                assert!(words[i + 1..].iter().all(|o| !meet(b, o)), "{b:?} in {words:?}");
            }
            let mut off = true;
            let from = (c.t_named() * 30.0) as usize + 12;
            for t in (from..).step_by(6).map(|f| f as f64 / 30.0).take_while(|&t| t < c.last) {
                let v = view_at(pic, t);
                let balls = s
                    .standing
                    .iter()
                    .filter_map(|&f| pic.fighters.ball3(f, picture_time(&pic.cues, t)));
                off &= balls
                    .map(|(at, r)| on_screen(&v, at, r))
                    .all(|(at, r)| box_gap(at, r, &bx) >= 0.0);
            }
            all += 1;
            clear += usize::from(off);
        }
        eprintln!("winners' plates clear of the winners: {clear} of {all}");
        assert!(all >= 14 && clear * 10 >= all * 9, "{clear} of {all} clear");
    }

    /// The K.O.'s wall is a deep gold, on the wall's own page and on the finished frame, after the lights, the haze and the
    /// grade.
    #[test]
    fn ko_wall_is_gold() {
        let mut hues = (f64::INFINITY, 0.0f64);
        for (_, pic) in pictures().iter().step_by(2) {
            let Some(k) = pic.cards.ko.filter(|&k| k + 1.0 < pic.cards.last) else {
                continue;
            };
            let mut led = super::super::led::Led::dark(&pic.geo);
            let size = led.size();
            pic.cards.draw_ko_wall(&mut led.pen(), size, k + 0.4);
            let gold = |p: &&V3| {
                let (h, s, v) = banner::hsv(**p);
                (32.0..=50.0).contains(&h) && s >= 0.5 && v >= 0.76
            };
            let lamps = led.lamps();
            assert!(
                lamps.iter().filter(gold).count() * 10 >= lamps.len() * 9,
                "its lamps are gold"
            );
            for dt in [0.7, 0.95] {
                let t = ((k + dt) * 30.0).round() / 30.0;
                let img = pic.frame((t * 30.0).round() as usize);
                let v = view_at(pic, t);
                let mut words = DrawLog::new();
                pic.cards.note_wall_name(&mut words, &v, t);
                let on_words = |x: i32, y: i32| {
                    let b = &words.boxes[0];
                    (b.x0..=b.x1).contains(&x) && (b.y0..=b.y1).contains(&y)
                };
                let (x0, y0, x1, y1) = banner::wall_window(&pic.geo, &v, 0.0);
                // (the camera leaves it for winners who stand far from it)
                if y1 - y0 < super::super::camera::WALL_SHOWN {
                    continue;
                }
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                for y in y0 as usize + 4..y1 as usize - 3 {
                    for x in (x0 as usize + 4..x1 as usize - 4).filter(|&x| !on_words(x as i32, y as i32)) {
                        for (s, &v) in sum.iter_mut().zip(img.px(x, y)) {
                            *s += f64::from(v);
                        }
                        n += 1.0;
                    }
                }
                let (h, s, _) = banner::hsv(sum.map(|s| s / n));
                assert!(
                    (35.0..=50.0).contains(&h) && s > 0.5,
                    "{dt} s after the K.O.: hue {h:.0}, {s:.2}"
                );
                hues = (hues.0.min(h), hues.1.max(h));
            }
        }
        eprintln!("the finished K.O. wall's hue: {:.1} to {:.1}", hues.0, hues.1);
        assert!(hues.1 > 0.0);
    }

    /// Ruling 59: on the cards, and on the finished frames where the LED wall is at its brightest (the K.O., the winners, a
    /// special's name), every word on the screen stands out from what is round it at least 4.5 to 1: the lightest twentieth of
    /// its box against the darkest quarter, whichever of them the letters are.
    #[test]
    fn every_word_reads_on_the_brightest_wall() {
        let mut seen = 0;
        for (m, pic) in pictures().iter().step_by(2) {
            let mut ts = vec![0.6 * m.clock.bar, 1.4 * m.clock.bar, pic.cards.last + 0.6 * m.clock.bar];
            ts.extend(
                pic.cards
                    .ko
                    .iter()
                    .flat_map(|&k| [k + 1.3, pic.cards.t_named() + 0.6, pic.cards.t_named() + 1.6]),
            );
            let specials = m.turns.iter().filter(|t| t.special().is_some()).take(2);
            ts.extend(specials.map(|t| m.clock.at(t.hit())));
            for t in ts {
                let (img, log) = pic.frame_logged((t * 30.0).round() as usize);
                // (the comment's card holds several colours)
                for b in log
                    .boxes
                    .iter()
                    .filter(|b| !b.info.is_empty() && b.info != "push them all off")
                {
                    let at = |(x, y): (i32, i32)| {
                        let p = img.px(x as usize, y as usize);
                        std::array::from_fn(|i| f64::from(p[i]))
                    };
                    let all = (b.y0..b.y1).flat_map(|y| (b.x0..b.x1).map(move |x| (x, y)));
                    let mut px: Vec<V3> = all.map(at).collect();
                    px.sort_by(|a, b| neon::contrast(*a, [0.0; 3]).total_cmp(&neon::contrast(*b, [0.0; 3])));
                    let (dark, light) = (px[px.len() / 4], px[px.len() * 19 / 20]);
                    let ratio = neon::contrast(light, dark);
                    assert!(
                        ratio >= 4.5,
                        "{:?} at {t:.2}: {b:?} {light:?} on {dark:?}, {ratio:.2} to 1",
                        m.kind
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 150, "{seen} words");
    }

    /// The cover is the line-up card with its words, and the last frame meets the first.
    #[test]
    fn the_card_is_the_cover_and_closes_the_loop() {
        for (i, (m, pic)) in pictures().iter().enumerate().step_by(3) {
            let (img, log) = pic.frame_logged((m.clock.bar * COVER * 30.0).round() as usize);
            assert!(pic.cover_frame() == img, "{i}: the cover");
            for word in ["STAGE DIVE", "push them all off"] {
                assert!(log.boxes.iter().any(|b| b.info == word), "{i}: {word}");
            }
            // the card's dark glass between its words and balls, whole: not half faded in or out
            let card = (110..430).flat_map(|y| (40..320).map(move |x| (x, y)));
            let dark = card.filter(|&(x, y)| img.px(x, y).iter().all(|&v| v < 70)).count();
            assert!(dark * 5 > 320 * 280, "{i}: {dark} pixels of dark glass");
            let (a, b) = (pic.frame(0), pic.frame(pic.nf() - 1));
            let off: f64 = a.data.iter().zip(&b.data).map(|(x, y)| f64::from(x.abs_diff(*y))).sum();
            let mean = off / a.data.len() as f64;
            assert!(mean < 6.0, "{i}: mean difference {mean:.2}");
        }
    }
}
