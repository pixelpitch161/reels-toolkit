//! The cards (design 6.2, VS2, MN3, WN2): the line-up card the video opens on and comes back to, and the winner card.
//!
//! - The line-up card is a fresh sheet laid over the page, covering all of it as bar 1 shows it: BAR FIGHT stamped in
//!   red; both teams under their names, side A's on the left, with the turn order numbered 1, 2, 3 and on between them
//!   (the side the coin toss picked first takes 1); VS under them; and for a requested fight the requester's comment
//!   pinned at the top as boxing's card pins it ([`chat_card`]). It stands whole from the first frame, the video's
//!   cover, and each ball and VS swells as the music plays its note: at the opening's times as the music plays them
//!   ([`OpeningTimes`], the art's, else the straight ones of [`bf_barfight::time::opening`]). Over bar 1's last beat
//!   the balls fly to their spots on the page and the sheet goes. Over the last bar's last beat it comes back: the
//!   balls still on the page fly back to it and the popped ones stand on it again, so the last frame meets the first
//!   (the camera shows the whole page at both, and the sheet hides what the match did to it).
//! - The winner card from the victory (as the music plays it, [`victory`]; never sooner than half a bar after the
//!   K.O.) until the line-up card comes back: over the K.O.'s close-up through the victory bars and every bar after
//!   them, and over the last bar's glide back, so no stretch after the victory shows the close-up alone. On it the
//!   winning side's name and WINS!, a photo of every ball of the side with the damage each did to the other side, a
//!   gold star on the top scorer; for a requested fight the answer to the requester's pick (CALLED IT or NOT TODAY)
//!   and the end ask. The match's screen goes over the eighth before the card comes, and the card goes over the eighth
//!   before the line-up card comes back.
//!
//! Words are ink on a light plate; every word is filed in the draw log inside the safe zone. Each card comes and goes
//! as one layer. The line-up card's sheet is part of the world ([`Cards::sheet`], laid on the page before the kit draws
//! the balls, so its balls, the kit's glass balls ([`Cards::glass`]), stand on it); what is written on it goes on the
//! finished frame ([`Cards::line_up`]), where the card first covers what was drawn over it after the world (the
//! special's banner and the screen) as much as it shows. The sheet itself is the picture's, as boxing's title card is,
//! and is not filed: it runs past the safe zone to cover the page.

use bf_barfight::page::BALL_R;
use bf_barfight::time::{VICTORY_AFTER, victory_bar};
use bf_barfight::{Match, Side};
use bf_core::dmath;
use bf_core::rng::Generator;

use super::hud::{PLATE, RED, layer, note, plate, rect, words};
use super::lit::HB;
use super::looks::{self, Glyph, INK_COL, Pose};
use super::{BarArt, BarPicture, balls, camera};
use crate::bold::opening::{self, look::chat_card};
use crate::bold::{GOLD, px};
use crate::boxlook::{Ball, View};
use crate::camera::V3;
use crate::config::{H, SAFE, W, ease, lerp};
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// The line-up card's paper: a fresh sheet, a little lighter than the page.
const CARD: V3 = [250.0, 246.0, 236.0];
/// The card's top and bottom rows: over the page as the whole page shows it (rows 160 to 480).
pub(crate) const CARD_Y: (i32, i32) = (92, 504);
/// The stamp's red ink, and how strongly it takes.
const STAMP_RED: V3 = [206.0, 36.0, 40.0];
const STAMP_INK: f64 = 0.92;
/// The comment card's top, where boxing pins it: under the top of the safe zone.
const CHAT_TOP: i32 = SAFE.1 + 8;
/// The middles of the teams' columns, side A's and side B's, and of the turn order's between them.
const COLUMN: [f64; 2] = [98.0, 262.0];
const MIDDLE: f64 = 180.0;
/// The widest a team's name may be on the card.
const NAME_W: i32 = 148;
/// Where the rows of the line-up end; VS's top and size.
const ROWS_END: f64 = 442.0;
const VS_TOP: i32 = 450;
const VS_SCALE: u32 = 5;
/// How much a ball swells on its note.
const SWELL: f64 = 0.3;
/// The winner card's left and right (its ink edge a pixel outside, clear of the apps' buttons), and the middle it
/// stands round; its balls' radius.
const WIN_X: (i32, i32) = (61, 299);
const WIN_MID: f64 = 298.0;
const WIN_R: f64 = 18.0;

/// When the music plays the opening bar's notes (design 7, OP1), in seconds from the start of the video: each ball's
/// note in turn order (the opening side's first ball first), then VS. The music plays the opening through the band's
/// swing, so a swinging theme sounds an off-beat note a little late: the picture is given the times as the music
/// plays them ([`BarArt::opening`]), and without them takes the straight ones ([`OpeningTimes::straight`]).
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningTimes {
    /// Each ball's note, in turn order.
    pub notes: Vec<f64>,
    /// VS, played by both sides together.
    pub vs: f64,
}

impl OpeningTimes {
    /// The opening of `balls` a side on straight sixteenths of bars `bar` seconds long
    /// ([`bf_barfight::time::opening`]).
    pub fn straight(balls: u8, bar: f64) -> OpeningTimes {
        let o = bf_barfight::time::opening(balls);
        let s16 = bar / 16.0;
        OpeningTimes {
            notes: o.notes.iter().map(|&s| f64::from(s) * s16).collect(),
            vs: f64::from(o.vs) * s16,
        }
    }
}

/// When the victory starts after the K.O., as the music plays it ([`victory_bar`]: on the first bar line half a bar or
/// more after the K.O., moved earlier where both its bars would not fit in the video). `None` without a K.O.
pub(crate) fn victory(m: &Match) -> Option<f64> {
    let t_ko = m.t_ko?;
    m.winner?;
    Some(victory_bar(t_ko, &m.clock) as f64 * m.clock.bar)
}

/// When the screen's parts come and go, on the video's time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Times {
    bar: f64,
    /// When the balls stand on the page: the end of bar 1, where turn 1 aims.
    pub(crate) landed: f64,
    /// When the last bar starts, and when the balls still on the page leave it for the card: its last beat.
    pub(crate) last: f64,
    pub(crate) leaves: f64,
    /// The winner card's time: from the victory (half a bar after the K.O. at the soonest) until the line-up card's
    /// return starts.
    pub(crate) winner: Option<(f64, f64)>,
}

impl Times {
    /// The times of the match `m`.
    pub(crate) fn new(m: &Match) -> Times {
        let bar = m.clock.bar;
        let last = f64::from(m.clock.bars.saturating_sub(1)) * bar;
        let leaves = last + 0.75 * bar;
        Times {
            bar,
            landed: bar,
            last,
            leaves,
            // from the victory, never before the K.O. has had half a bar (where the victory bars are moved earlier to
            // fit: a K.O. too late for a fight the search keeps), until the line-up card comes back
            winner: (victory(m).zip(m.t_ko))
                .map(|(v, t_ko)| (v.max(t_ko + VICTORY_AFTER * bar), leaves))
                .filter(|(from, until)| from < until),
        }
    }

    fn eighth(&self) -> f64 {
        self.bar / 8.0
    }

    /// How much of the line-up card shows at `t`: all of it from the first frame, going over bar 1's last eighth, and
    /// coming back over the first eighth of the last bar's last beat.
    pub(crate) fn sheet(&self, t: f64) -> f64 {
        let e = self.eighth();
        if t < self.landed {
            1.0 - ease((t - (self.landed - e)) / e)
        } else {
            ease((t - self.leaves) / e)
        }
    }

    /// How much of the match's screen (the top bar, the beat dots, the mini-map) shows at `t`: coming in over bar 1's
    /// last eighth, gone by the time the winner card comes (or the last bar, without one) over the eighth before, so
    /// the two never change the screen at once. The mini-map takes that share of what the camera lets it show
    /// (`minimap::Fade`).
    pub(crate) fn match_screen(&self, t: f64) -> f64 {
        let e = self.eighth();
        let until = self.winner.map_or(self.last, |w| w.0);
        ease((t - (self.landed - e)) / e).min(1.0 - ease((t - (until - e)) / e))
    }

    /// How much of the winner card shows at `t`: in over its first eighth, out over its last, so it has gone as the
    /// line-up card's return starts and the two never change the screen at once.
    pub(crate) fn winner_card(&self, t: f64) -> f64 {
        let Some((from, until)) = self.winner else {
            return 0.0;
        };
        let e = self.eighth();
        ease((t - from) / e).min(1.0 - ease((t - (until - e)) / e))
    }

    /// When the balls fly from the card to the page: over bar 1's last beat.
    fn fly_out(&self) -> (f64, f64) {
        (self.landed - self.bar / 4.0, self.landed)
    }

    /// When the balls still on the page fly back to the card: three sixteenths from the last beat.
    fn fly_back(&self) -> (f64, f64) {
        (self.leaves, self.leaves + 3.0 * self.bar / 16.0)
    }
}

/// Whether the ball `i` stands on the page at the picture's time `p`: from the end of bar 1, where it lands from the
/// line-up card; one that never popped only until the last beat, where it flies back to the card (a popped one's rest
/// stays).
pub(crate) fn on_page(pic: &BarPicture, i: usize, p: f64) -> bool {
    let times = &pic.screen.times;
    p >= times.landed && (p < times.leaves || pic.scene.lives.popped(i).is_some())
}

/// How strongly a note's accent shows at `t` on a bar `bar` long, the note played `at`: none before the note, all of
/// it from the note on (a frame at the note's time shows it), gone over an eighth. None on the first frame, the cover,
/// which the loop also meets (the music starts its first note a moment after it).
pub(crate) fn accent(at: f64, t: f64, bar: f64) -> f64 {
    let (dt, d) = (t - at, bar / 8.0);
    if t <= 0.0 || dt < 0.0 || dt >= d {
        return 0.0;
    }
    let k = 1.0 - dt / d;
    k * k
}

/// A ball's row on the line-up card.
pub(crate) struct Row {
    /// The ball.
    pub(crate) ball: usize,
    /// Its spot on the card, and its radius there.
    pub(crate) at: (f64, f64),
    pub(crate) r: u32,
    /// Its number in the turn order, at what size, and its top left.
    pub(crate) number: String,
    number_scale: u32,
    number_at: (i32, i32),
    /// When the music plays its note.
    pub(crate) note: f64,
}

/// The line-up card laid out.
pub(crate) struct LineUp {
    /// The balls in turn order.
    pub(crate) rows: Vec<Row>,
    /// Each side's name as the card writes it, its scale and its top left; the row of the colour rule under them.
    names: [(String, u32, (i32, i32)); 2],
    rule_y: i32,
    stamp: Stamp,
    /// The requester's comment card's middle, for a requested fight.
    chat: Option<(i32, i32)>,
    /// VS's top left, and when the music plays it.
    vs_at: (i32, i32),
    pub(crate) vs: f64,
}

/// The BAR FIGHT stamp: its ink, a little turned and worn, and its top left on the screen.
struct Stamp {
    mask: Img<u8>,
    at: (i32, i32),
}

/// A surface that keeps nothing: to measure what a drawing covers.
struct Nowhere;

impl px::Surface for Nowhere {
    fn size(&self) -> (usize, usize) {
        (W, H)
    }
    fn mix(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn dim(&mut self, _: i32, _: i32, _: f64) {}
    fn grey(&mut self, _: i32, _: i32, _: f64) {}
}

impl Stamp {
    /// BAR FIGHT in a rule, turned a little, its ink worn in places from `seed`, with its middle at (180, `cy`).
    fn new(seed: u64, cy: i32) -> Stamp {
        let text = opening::mask("BAR FIGHT", 3);
        let (pad, rule) = (4usize, 2usize);
        let (w, h) = (text.w + 2 * (pad + rule), text.h + 2 * (pad + rule));
        let flat = |x: f64, y: f64| -> bool {
            if x < 0.0 || y < 0.0 {
                return false;
            }
            let (x, y) = (x as usize, y as usize);
            if x >= w || y >= h {
                return false;
            }
            let on_rule = x < rule || y < rule || x >= w - rule || y >= h - rule;
            let (tx, ty) = (x.wrapping_sub(pad + rule), y.wrapping_sub(pad + rule));
            on_rule || (tx < text.w && ty < text.h && text.row(ty)[tx] != 0)
        };
        let turn = -0.05;
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let (wf, hf) = (w as f64, h as f64);
        let bw = (wf * c.abs() + hf * s.abs()).ceil() as usize + 2;
        let bh = (wf * s.abs() + hf * c.abs()).ceil() as usize + 2;
        let mut mask: Img<u8> = Img::new(bw, bh, 1);
        let mut rng = Generator::from_seq(&[seed, 0xBA2F]);
        for y in 0..bh {
            for x in 0..bw {
                // the flat stamp's point under this pixel's middle
                let (dx, dy) = (x as f64 + 0.5 - bw as f64 / 2.0, y as f64 + 0.5 - bh as f64 / 2.0);
                let (fx, fy) = (dx * c + dy * s + wf / 2.0, -dx * s + dy * c + hf / 2.0);
                let worn = rng.random() < 0.1;
                if flat(fx, fy) && !worn {
                    mask.row_mut(y)[x] = 1;
                }
            }
        }
        let at = (180 - bw as i32 / 2, cy - bh as i32 / 2);
        Stamp { mask, at }
    }

    /// Its box on the screen.
    fn bounds(&self) -> [i32; 4] {
        let (x, y) = self.at;
        [x, y, x + self.mask.w as i32, y + self.mask.h as i32]
    }
}

impl LineUp {
    /// The line-up card of the match `m` drawn with `art`.
    fn new(m: &Match, art: &BarArt) -> LineUp {
        let teams = [Side::A, Side::B].map(|side| {
            let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
            balls.sort_by_key(|&i| m.balls[i].idx);
            balls
        });
        let per_side = teams[0].len().max(teams[1].len());
        // the turn order: the opening side's first ball, the other side's first, and so on
        let order: Vec<usize> = (0..2 * per_side)
            .filter_map(|k| {
                let side = if k % 2 == 0 { m.opener } else { m.opener.other() };
                teams[side.index()].get(k / 2).copied()
            })
            .collect();
        let straight = OpeningTimes::straight(u8::try_from(per_side).unwrap_or(u8::MAX), m.clock.bar);
        let given = art.opening.as_ref();
        let note =
            |k: usize| (given.and_then(|o| o.notes.get(k)).or(straight.notes.get(k)).copied()).unwrap_or(straight.vs);
        // from the top: the comment, the stamp, the names, the rows, VS
        let chat_h = (art.request.as_ref())
            .and_then(|fx| chat_card(&mut Nowhere, fx, (180, 0), 1.0))
            .map(|b| b[3] - b[1]);
        let chat = chat_h.map(|h| (180, CHAT_TOP + h / 2));
        let mut y = chat_h.map_or(SAFE.1 + 12, |h| CHAT_TOP + h + 10);
        let stamp = Stamp::new(m.seed, y + 19);
        y += stamp.mask.h as i32 + 8;
        let fits = |k: usize| opening::fit(&opening::clean(&art.names[k], 40), NAME_W, &[2, 1]).1;
        let scale = fits(0).min(fits(1));
        let names = [0, 1].map(|k| {
            let (name, _) = opening::fit(&opening::clean(&art.names[k], 40), NAME_W, &[scale]);
            let x = (COLUMN[k] - f64::from(opening::width(&name, scale)) / 2.0).round() as i32;
            (name, scale, (x, y))
        });
        y += 7 * scale as i32 + 4;
        let rule_y = y;
        y += 3 + 8;
        let n = order.len().max(1) as f64;
        let row_h = ((ROWS_END - f64::from(y)) / n).min(56.0);
        let slack = ROWS_END - f64::from(y) - row_h * n;
        // the sides take turns, so a ball's nearest in its column is most often two rows away: as big as that leaves
        // room for, standing at most 6 pixels past the rows' ends (clear of the names' rule and of VS)
        let side_of = |k: usize| m.balls[order[k]].side;
        let apart = (0..order.len())
            .filter_map(|k| (k + 1..order.len()).find(|&j| side_of(j) == side_of(k)).map(|j| j - k))
            .min()
            .unwrap_or(2) as f64;
        let r = ((apart * row_h - 6.0) / 2.0).min(row_h / 2.0 + 6.0);
        let r = r.floor().clamp(f64::from(super::BallSprites::MIN_R), 20.0) as u32;
        let number_scale = if row_h >= 18.0 { 2 } else { 1 };
        let rows = (order.iter().enumerate())
            .map(|(k, &ball)| {
                let cy = f64::from(y) + slack / 2.0 + row_h * (k as f64 + 0.5);
                let number = (k + 1).to_string();
                let nw = opening::width(&number, number_scale);
                Row {
                    ball,
                    at: (COLUMN[m.balls[ball].side.index()], cy),
                    r,
                    number_at: (
                        (MIDDLE - f64::from(nw) / 2.0).round() as i32,
                        (cy - f64::from(7 * number_scale as i32) / 2.0).round() as i32,
                    ),
                    number,
                    number_scale,
                    note: note(k),
                }
            })
            .collect();
        let vs_w = opening::width("VS", VS_SCALE);
        LineUp {
            rows,
            names,
            rule_y,
            stamp,
            chat,
            vs_at: (180 - vs_w / 2, VS_TOP),
            vs: given.map_or(straight.vs, |o| o.vs),
        }
    }
}

/// The winner card's side and its balls.
pub(crate) struct Winner {
    side: Side,
    /// Every ball of the side in its order, with the damage it did to the other side.
    pub(crate) balls: Vec<(usize, f64)>,
    /// The top scorer's place among them.
    pub(crate) top: usize,
}

impl Winner {
    /// The winner card of the match `m`, which needs a winner.
    fn new(m: &Match) -> Option<Winner> {
        let side = m.winner?;
        let mut balls: Vec<(usize, f64)> = (0..m.balls.len())
            .filter(|&i| m.balls[i].side == side)
            .map(|i| {
                let hits = m.turns.iter().flat_map(|turn| &turn.hits);
                (i, hits.filter(|h| h.by == i && !h.friendly).map(|h| h.damage).sum())
            })
            .collect();
        balls.sort_by_key(|&(i, _)| m.balls[i].idx);
        let top = (0..balls.len()).fold(0, |best, k| if balls[k].1 > balls[best].1 { k } else { best });
        Some(Winner { side, balls, top })
    }
}

/// The cards of one match, laid out once.
pub(crate) struct Cards {
    pub(crate) lineup: LineUp,
    pub(crate) winner: Option<Winner>,
}

impl Cards {
    /// The cards of the match `m` drawn with `art`.
    pub(crate) fn new(m: &Match, art: &BarArt) -> Cards {
        Cards {
            lineup: LineUp::new(m, art),
            winner: Winner::new(m),
        }
    }

    /// Where the card draws row `row`'s ball at `t` through the camera `view`: its middle, its radius and how much of
    /// it shows; `None` while it stands on the page. On the card through bar 1, swelling on its note; then flying to
    /// its spot on the page; and at the end standing on the card again (a popped ball coming back with the card, one
    /// still on the page flying back to it).
    fn ball_at(&self, pic: &BarPicture, row: &Row, t: f64, view: (f64, f64, f64)) -> Option<((f64, f64), f64, f64)> {
        let times = &pic.screen.times;
        let b = &pic.m.balls[row.ball];
        let page = camera::to_screen(view, b.x, b.y);
        let (card_r, page_r) = (f64::from(row.r), balls::drawn_r(view.2));
        // from `p` to `q`, exactly at either end
        let along = |p: (f64, f64), q: (f64, f64), u: f64| match u {
            u if u <= 0.0 => p,
            u if u >= 1.0 => q,
            u => (lerp(p.0, q.0, u), lerp(p.1, q.1, u)),
        };
        let (o0, o1) = times.fly_out();
        if t < o0 {
            return Some((row.at, card_r * (1.0 + SWELL * accent(row.note, t, times.bar)), 1.0));
        }
        if t < o1 {
            let u = ease((t - o0) / (o1 - o0));
            return Some((along(row.at, page, u), lerp(card_r, page_r, u), 1.0));
        }
        if t < times.leaves {
            return None;
        }
        if pic.scene.lives.popped(row.ball).is_some() {
            return Some((row.at, card_r, times.sheet(t)));
        }
        let (b0, b1) = times.fly_back();
        let u = ease((t - b0) / (b1 - b0));
        Some((along(page, row.at, u), lerp(page_r, card_r, u), 1.0))
    }

    /// The line-up card's sheet at `t`, laid on the page as much as the card shows ([`Times::sheet`]): fresh paper over
    /// the card's rows with an ink edge top and bottom, and a double rule inside its edges, as a title page has. Its
    /// balls stand on it ([`Cards::glass`]) and its words go on the finished frame ([`Cards::line_up`]).
    pub(crate) fn sheet(&self, img: &mut Rgb8, pic: &BarPicture, t: f64) {
        let a = pic.screen.times.sheet(t);
        if a <= 0.0 {
            return;
        }
        layer(img, a, [0, CARD_Y.0, W as i32, CARD_Y.1], |f| {
            rect(f, [0, CARD_Y.0, W as i32, CARD_Y.1], CARD, 1.0);
            rect(f, [0, CARD_Y.0, W as i32, CARD_Y.0 + 1], INK_COL, 1.0);
            rect(f, [0, CARD_Y.1 - 1, W as i32, CARD_Y.1], INK_COL, 1.0);
            let (l, r) = (10, W as i32 - 10);
            frame(f, [l, CARD_Y.0 + 8, r, CARD_Y.1 - 8], 2);
            frame(f, [l + 4, CARD_Y.0 + 12, r - 4, CARD_Y.1 - 12], 1);
        });
    }

    /// The line-up card's balls at `t` as the kit's glass balls, through the camera `view` and the kit's view of it
    /// `kit` ([`Cards::ball_at`]): each with its ball, those on the card first, then those flying over all; each at the
    /// page point under its screen point, [`HB`] over the paper, as big as the card draws it (a popped ball coming back
    /// with the card grows in with it), glowing nothing and casting no shadow of the kit's.
    pub(crate) fn glass(&self, pic: &BarPicture, t: f64, view: (f64, f64, f64), kit: &View) -> Vec<(usize, Ball)> {
        let mut resting = Vec::new();
        let mut flying = Vec::new();
        for row in &self.lineup.rows {
            let Some((c, r, k)) = self.ball_at(pic, row, t, view) else {
                continue;
            };
            let Some((x, y)) = kit.to_plane(c.0, c.1, HB) else {
                continue;
            };
            let ball = Ball {
                scale: r * k / (BALL_R * kit.px_per_unit(x, y, HB)),
                shadow: false,
                contact: false,
                ..Ball::new(pic.m.balls[row.ball].side.index(), (x, y, HB))
            };
            if c == row.at {
                resting.push((row.ball, ball));
            } else {
                flying.push((row.ball, ball));
            }
        }
        resting.extend(flying);
        resting
    }

    /// What is written on the line-up card at `t`, on the finished frame, through the camera `view` (its balls fly to
    /// and from the page as the camera shows it): first, where the card shows, the frame as the kit drew it with the
    /// card's sheet (`under`) covers what went over it since, as much as the card shows; then the names with their
    /// sides' colours under them, the turn order's numbers with their dotted lines, VS, the stamp, the request's
    /// comment and a ring round each ball as its note sounds, coming and going with the card.
    pub(crate) fn line_up(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        pic: &BarPicture,
        t: f64,
        view: (f64, f64, f64),
        under: Option<&Rgb8>,
    ) {
        let times = &pic.screen.times;
        let lu = &self.lineup;
        let a = times.sheet(t);
        if let Some(under) = under.filter(|_| a > 0.0) {
            cover(img, under, a);
        }
        let opening_bar = t < times.landed;
        // what is written on the sheet, coming and going with it
        layer(img, a, [0, CARD_Y.0, W as i32, CARD_Y.1], |f| {
            for (k, (name, scale, at)) in lu.names.iter().enumerate() {
                let b = words(f, name, *scale, *at, INK_COL, 1.0);
                note(log, b, Kind::Label, name);
                let col = pic.art.colors[k].map(f64::from);
                let cx = COLUMN[k].round() as i32;
                rect(f, [cx - 28, lu.rule_y, cx + 28, lu.rule_y + 3], col, 1.0);
            }
            for row in &lu.rows {
                let e = if opening_bar {
                    accent(row.note, t, times.bar)
                } else {
                    0.0
                };
                let col = mix(INK_COL, RED, e);
                let b = words(f, &row.number, row.number_scale, row.number_at, col, 1.0);
                note(log, b, Kind::Label, &row.number);
                // a dotted line from the number to its ball
                let toward = if row.at.0 < MIDDLE { -1.0 } else { 1.0 };
                let from = MIDDLE + toward * (f64::from(b[2] - b[0]) / 2.0 + 6.0);
                let to = row.at.0 - toward * (f64::from(row.r) + 6.0);
                let mut x = from;
                while (to - x) * toward > 0.0 {
                    px::disc(f, (x, row.at.1), 1.0, INK_COL, 0.55);
                    x += 4.0 * toward;
                }
            }
            let e = if opening_bar { accent(lu.vs, t, times.bar) } else { 0.0 };
            let s = VS_SCALE + u32::from(e > 0.5);
            let w = opening::width("VS", s);
            let (x, y) = (180 - w / 2, lu.vs_at.1 + (7 * VS_SCALE as i32 - 7 * s as i32) / 2);
            let b = words(f, "VS", s, (x, y), mix(INK_COL, RED, e), 1.0);
            note(log, b, Kind::Label, "VS");
            for (y, line) in (0..lu.stamp.mask.h).map(|y| (y, lu.stamp.mask.row(y))) {
                for (x, &on) in line.iter().enumerate() {
                    if on != 0 {
                        px::Surface::mix(
                            f,
                            lu.stamp.at.0 + x as i32,
                            lu.stamp.at.1 + y as i32,
                            STAMP_RED,
                            STAMP_INK,
                        );
                    }
                }
            }
            note(log, lu.stamp.bounds(), Kind::Label, "BAR FIGHT");
            if let (Some(fx), Some(c)) = (&pic.art.request, lu.chat)
                && let Some(b) = chat_card(f, fx, c, 1.0)
            {
                let said = if fx.comment().is_empty() {
                    fx.handle().unwrap_or("")
                } else {
                    fx.comment()
                };
                note(log, [b[0] - 1, b[1] - 1, b[2] + 3, b[3] + 4], Kind::Label, said);
            }
        });
        // a ring round each ball on the card as its note sounds (the kit draws the ball swelling)
        if !opening_bar {
            return;
        }
        for row in &lu.rows {
            let e = accent(row.note, t, times.bar);
            let on_card = self.ball_at(pic, row, t, view).is_some_and(|(c, ..)| c == row.at);
            if e > 0.0 && on_card {
                let col = pic.art.colors[pic.m.balls[row.ball].side.index()].map(f64::from);
                looks::ink_ring(
                    img,
                    row.at,
                    f64::from(row.r) * (1.3 + SWELL) + 6.0 * (1.0 - e),
                    2.0,
                    col,
                    e,
                );
            }
        }
    }

    /// The winner card at `t`: in over its first eighth, rising a little, and out over its last, as the line-up card
    /// is about to come back.
    pub(crate) fn winner(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let times = &pic.screen.times;
        let a = times.winner_card(t);
        let (Some(w), Some((v0, _))) = (&self.winner, times.winner) else {
            return;
        };
        if a <= 0.0 {
            return;
        }
        let s = w.side.index();
        let col = pic.art.colors[s].map(f64::from);
        let (name, sn) = opening::fit(&opening::clean(&pic.art.names[s], 40), 220, &[2, 1]);
        let answer = (pic.art.request.as_ref()).and_then(|fx| fx.answer(s));
        let asks = pic.art.request.is_some();
        let (handle, sh) = match &answer {
            Some((line, _)) => opening::fit(line.split_once(", ").map_or("", |(_, h)| h), 200, &[2, 1]),
            None => (String::new(), 1),
        };
        // the card's height, top to bottom: band, name, WINS!, the photo with its star, the damages; the answer and
        // the ask
        let mut h = 6 + 8 + 7 * sn as i32 + 6 + 28 + 12 + 14 + 2 * WIN_R as i32 + 6 + 14 + 12;
        if answer.is_some() {
            h += 4 + 4 + 14 + 5 + 7 * sh as i32 + 4 + 8;
        }
        if asks {
            h += 14 + 5 + 7 + 12;
        }
        let rise = (10.0 * (1.0 - ease((t - v0) / times.eighth()))).round() as i32;
        let y0 = (WIN_MID - f64::from(h) / 2.0).round() as i32 + rise;
        let (x0, x1) = WIN_X;
        layer(img, a, [x0 - 1, y0 - 1, x1 + 1, y0 + h + 1], |f| {
            rect(f, [x0 - 1, y0 - 1, x1 + 1, y0 + h + 1], INK_COL, 1.0);
            plate(f, [x0, y0, x1, y0 + h], PLATE);
            rect(f, [x0 + 1, y0 + 1, x1 - 1, y0 + 6], col, 1.0);
            let mut y = y0 + 6 + 8;
            let centred = |text: &str, scale: u32| 180 - opening::width(text, scale) / 2;
            let b = words(f, &name, sn, (centred(&name, sn), y), INK_COL, 1.0);
            note(log, b, Kind::Label, &name);
            y += 7 * sn as i32 + 6;
            let b = words(f, "WINS!", 4, (centred("WINS!", 4), y), INK_COL, 1.0);
            note(log, b, Kind::Label, "WINS!");
            y += 28 + 12 + 14;
            // the team photo: every ball, each one's damage under it, a star over the top scorer
            let cy = f64::from(y) + WIN_R;
            let n = w.balls.len().max(1) as f64;
            let step = (220.0 / n).min(54.0);
            for (k, &(ball, dmg)) in w.balls.iter().enumerate() {
                let c = (180.0 + (k as f64 - (n - 1.0) / 2.0) * step, cy);
                balls::stamp(f, pic.art.sprites[s].at(WIN_R as u32), c, 1.0);
                if pic.scene.lives.popped(ball).is_some() {
                    px::disc(f, c, WIN_R + 1.0, PLATE, 0.55);
                    looks::draw_glyph(f, Glyph::Rest, Pose::at(c, 0.55 * WIN_R), INK_COL, 0.8);
                }
                if k == w.top {
                    px::ink_star(f, (c.0, c.1 - WIN_R - 9.0), 9.0, 4.0, 5, -dmath::PI / 2.0, GOLD, 1.0);
                }
                let text = (dmg.round() as i64).to_string();
                let tw = opening::width(&text, 2);
                let b = words(
                    f,
                    &text,
                    2,
                    ((c.0 - f64::from(tw) / 2.0).round() as i32, y + 2 * WIN_R as i32 + 6),
                    INK_COL,
                    1.0,
                );
                note(log, b, Kind::Label, &text);
            }
            y += 2 * WIN_R as i32 + 6 + 14 + 12;
            if let Some((line, won)) = &answer {
                // the answer to the requester's pick, the word then the handle
                let word = line.split_once(", ").map_or(line.as_str(), |(word, _)| word);
                let word = format!("{word},");
                let pw = opening::width(&word, 2).max(opening::width(&handle, sh)) + 16;
                let ph = 4 + 14 + 5 + 7 * sh as i32 + 4;
                let px0 = 180 - pw / 2;
                y += 4;
                plate(
                    f,
                    [px0, y, px0 + pw, y + ph],
                    if *won { GOLD } else { [214.0, 210.0, 222.0] },
                );
                words(f, &word, 2, (centred(&word, 2), y + 4), INK_COL, 1.0);
                words(f, &handle, sh, (centred(&handle, sh), y + 4 + 14 + 5), INK_COL, 1.0);
                note(log, [px0, y, px0 + pw, y + ph], Kind::Label, line);
                y += ph + 8;
            }
            if asks {
                let ask = "WANT A FIGHT?";
                let b = words(f, ask, 2, (centred(ask, 2), y), INK_COL, 1.0);
                note(log, b, Kind::Label, ask);
                y += 14 + 5;
                let call = "COMMENT YOUR MATCH-UP";
                let b = words(f, call, 1, (centred(call, 1), y), RED, 1.0);
                note(log, b, Kind::Label, call);
            }
        });
        note(log, [x0 - 1, y0 - 1, x1 + 1, y0 + h + 1], Kind::Panel, "winner card");
    }
}

/// The line-up card covering what was drawn over it on the finished frame `img`, as much as it shows (`a`): over the
/// card's rows, each byte moved toward the frame as the kit drew it with the sheet (`under`) by `a`, rounded.
fn cover(img: &mut Rgb8, under: &Rgb8, a: f64) {
    let rows = CARD_Y.0.max(0) as usize..(CARD_Y.1.max(0) as usize).min(H);
    let span = rows.start * W * 3..rows.end * W * 3;
    for (o, &u) in img.data[span.clone()].iter_mut().zip(&under.data[span]) {
        *o = lerp(f64::from(*o), f64::from(u), a).round() as u8;
    }
}

/// A rule `w` pixels wide round the box `x0..x1`, `y0..y1`, in ink.
fn frame(f: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4], w: i32) {
    rect(f, [x0, y0, x1, y0 + w], INK_COL, 1.0);
    rect(f, [x0, y1 - w, x1, y1], INK_COL, 1.0);
    rect(f, [x0, y0 + w, x0 + w, y1 - w], INK_COL, 1.0);
    rect(f, [x1 - w, y0 + w, x1, y1 - w], INK_COL, 1.0);
}

/// Two colours mixed, `a` toward `b` by `u`.
fn mix(a: V3, b: V3, u: f64) -> V3 {
    [0, 1, 2].map(|k| lerp(a[k], b[k], u))
}
