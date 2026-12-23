//! The cards (design 6.2, VS2, MN3, WN2; the Bar Fight look plan, Task V8): the line-up card the video opens on and
//! comes back to, and the winner photo.
//!
//! - The line-up card is a fresh sheet of paper laid over the page, covering all of it as bar 1 shows it, printed as a
//!   title page is ([`printed`]): a double rule, BAR FIGHT stamped in red, and under each side's name a rule in its
//!   colour. On it stand both teams, side A's on the left, with the turn order numbered 1, 2, 3 and on between them
//!   (the side the coin toss picked first takes 1); VS under them; and for a requested fight the requester's comment
//!   pinned at the top as boxing's card pins it ([`chat_card`]). It stands whole from the first frame, the video's
//!   cover, and each ball and VS swells as the music plays its note: at the opening's times as the music plays them
//!   ([`OpeningTimes`], the art's, else the straight ones of [`bf_barfight::time::opening`]). Over bar 1's last beat
//!   the balls fly to their spots on the page; the card's words go, then its sheet, then the match's screen comes. Over
//!   the last bar's last beat it comes back: the balls still on the page fly back to it and the popped ones stand on it
//!   again, then its words come, so the last frame meets the first (the camera shows the whole page at both, and the
//!   sheet hides what the match did to it).
//! - The winner photo from the victory (as the music plays it, [`victory`]; never sooner than half a bar after the
//!   K.O.) until the line-up card comes back: over the K.O.'s close-up through the victory bars and every bar after
//!   them, and over the last bar's glide back, so no stretch after the victory shows the close-up alone. On its panel
//!   the winning side's name and WINS!, and a photo of every ball of the side with the damage each did to the other
//!   side, a gold star on the top scorer; for a requested fight the answer to the requester's pick (CALLED IT or NOT
//!   TODAY) and the end ask, each on a panel of its own. The panels stand clear of the ball the close-up shows
//!   ([`placed`]). The match's screen goes over the eighth before the photo comes, and the photo goes over the eighth
//!   before the line-up card comes back.
//!
//! The line-up card is part of the world: its sheet is laid on the page before the kit draws the balls
//! ([`Cards::sheet`]), lit as the page is, and its balls are the kit's glass balls ([`Cards::glass`]), their shadows
//! close under them. As much as it shows, it covers all the match draws, on the page, over the page's balls
//! ([`super::world`]) and on the finished frame: one blend for all of them ([`cover`]). Its words go on the finished
//! frame ([`Cards::line_up`]), as the winner photo does ([`Cards::winner`]), drawn with the parts of [`super::skin`].
//! Every word and every panel is filed in the draw log inside the safe zone; the sheet itself is the picture's, as
//! boxing's title card is, and is not filed: it runs past the safe zone to cover the page.

use bf_barfight::time::{VICTORY_AFTER, victory_bar};
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Side};
use bf_core::dmath;
use bf_core::rng::Generator;

use super::balls::{self, DOME, PageBall};
use super::camera::{self, CamKey, to_page};
use super::hud::{big_word, layer, note, shaded};
use super::lit::{self, CLOSE, World, lifted, norm3, penumbra, vnoise};
use super::looks::{self, Glyph, Pose};
use super::world::SUPERSAMPLE_BELOW;
use super::{BallSprites, BarArt, BarPicture, Draw, picture_time, skin};
use crate::bold::opening::{self, look::chat_card};
use crate::bold::px;
use crate::boxlook::text::OUTLINE;
use crate::boxlook::{Ball, View};
use crate::camera::V3;
use crate::config::{BAYER, H, SAFE, W, ease, lerp, mixc};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::np;
use crate::ui::{self, DrawLog, INK, Kind};

/// The line-up card's paper before light: a fresh sheet, a little lighter than the page.
const CARD: V3 = [250.0, 246.0, 236.0];
/// The card's top and bottom rows: over the page as the whole page shows it (rows 160 to 480).
pub(crate) const CARD_Y: (i32, i32) = (92, 504);
/// The sheet's fibre: at two scales, how many cells of it a pixel holds, how strong it is and its own dice.
const FIBRE: [(f64, f64, u64); 2] = [(0.7, 0.035, 0xCA2D), (3.4, 0.03, 0xCA2E)];
/// How high the sheet lies over the page (page units), and how far the normals of its first and its last row lean out.
const SHEET_Z: f64 = 3.0;
const SHEET_LEAN: f64 = 0.9;
/// The sheet's soft shadow on what lies under its foot: how many rows it takes to fade, and how dark it is at the edge.
const SHEET_SHADOW: (i32, f64) = (16, 0.55);
/// How much of the light the card's print takes: the rules, whole, and the dotted lines, a share of that.
const PRINT: f64 = 0.86;
const DOTTED: f64 = 0.7;
/// The stamp's red ink, and how strongly it takes.
const STAMP_RED: V3 = [206.0, 36.0, 40.0];
const STAMP_INK: f64 = 0.92;
/// The comment card's top, where boxing pins it: under the top of the safe zone.
const CHAT_TOP: i32 = SAFE.1 + 8;
/// The middles of the teams' columns, side A's and side B's, and of the turn order's between them.
const COLUMN: [f64; 2] = [98.0, 262.0];
const MIDDLE: f64 = 180.0;
/// A team's name on the card: the widest one line may be, and the lines of a longer name, which goes on two; the rows
/// between its lines; and the least room between the two teams' names in a row.
const NAME_W: i32 = 148;
const LINE_W: i32 = 166;
const LINE_GAP: i32 = 3;
const NAMES_APART: i32 = 10;
/// Where the rows of the line-up end; VS's top and height, and how much it swells on its note.
const ROWS_END: f64 = 442.0;
const VS_TOP: f64 = 450.0;
const VS_H: f64 = 35.0;
const VS_SWELL: f64 = 0.15;
/// How much a ball swells on its note.
const SWELL: f64 = 0.3;
/// The winner photo's panel: its left and right (clear of the apps' buttons), and how many rows it takes, at the least
/// and at the most: as many as the close-up ball leaves it ([`placed`]).
const PHOTO_X: (i32, i32) = (60, 300);
pub(super) const PHOTO_H: (i32, i32) = (142, 160);
/// The rows its panels may take, inside the safe zone with their shadows; the rows between two of them; and the rows
/// kept clear on either side of the close-up ball's middle: its dome, if it wears one, and a little air.
const PANELS_Y: (i32, i32) = (98, 498);
const PANELS_GAP: i32 = 6;
const CLEAR: f64 = 58.0;
/// How far a panel comes from the ball's side into its place, at the most.
const COMES: i32 = 10;
/// At how many steps of the camera's way back the panels' places are checked against the ball's.
const WAY_STEPS: u32 = 120;
/// How wide the dark edge is that the kit draws round a ball's glass, in pixels: half that round a ball under
/// [`SUPERSAMPLE_BELOW`], which it draws at twice its size and halves.
const BALL_EDGE: f64 = 1.3;
/// The rows of what stands on the photo's panel, down from its top, on the shortest panel and on the tallest: the
/// side's name, WINS!'s middle, the top of the photo inside its paper edge, the middles of the top scorer's star and of
/// the balls, and the damage each did.
const NAME_AT: (i32, i32) = (9, 12);
const WINS_AT: (i32, i32) = (41, 45);
const PRINT_AT: (i32, i32) = (62, 67);
const STAR_AT: (i32, i32) = (73, 81);
const BALLS_AT: (i32, i32) = (98, 109);
const DAMAGE_AT: (i32, i32) = (118, 133);
/// The widest the side's name may be on the photo: the longest fighters' names in letters as big as the others'.
const NAMED: i32 = 228;
/// The side's band along the panel's top, and how high WINS! is.
const BAND: (i32, i32) = (1, 7);
const WINS_H: f64 = 28.0;
/// The light behind WINS!: its colour, how far it reaches across and down from the word's middle, and how strong it is
/// there.
const WINS_GLOW: (V3, (f64, f64), f64) = ([255.0, 190.0, 80.0], (100.0, 36.0), 0.2);
/// The photo's paper edge: how wide it is, how far in from the panel's sides and up from its foot the photo starts, and
/// its colour.
const EDGE: (i32, (i32, i32), V3) = (2, (11, 7), [236.0, 228.0, 210.0]);
/// Where the photo's floor starts, a share of its height, and how much of the light it takes.
const FLOOR: (f64, f64) = (0.72, 0.85);
/// The balls on the photo: their radius, how far apart they stand at the most and in how much room, how dark their
/// shadows are, and how wide their rims and the ink edges round them are: as thin as the page's balls wear them (the
/// sprites' are Boxing's big ball's, as wide at every size).
const WIN_R: f64 = 18.0;
const APART: (f64, f64) = (54.0, 220.0);
const WIN_SHADOW: f64 = 0.8;
const WIN_RIM: f64 = 2.0;
const WIN_EDGE: f64 = 1.4;
/// The star over the top scorer: its points and its notches (ink, then gold), and the light round it.
const STAR: [(f64, f64); 2] = [(10.0, 4.4), (8.6, 3.6)];
const STAR_GLOW: (V3, f64, f64) = ([255.0, 200.0, 80.0], 18.0, 0.6);
/// The two small panels, the answer's and the end ask's, of two lines each: how far the words stand in from the panel's
/// sides and from its top and its foot, and the rows between the lines.
const LINES: (i32, i32, i32) = (10, 5, 5);
/// The plaque that says CALLED IT is gold; the one that says NOT TODAY, silver.
const SILVER: V3 = [198.0, 202.0, 216.0];
/// The end ask's two lines, each with its scale.
const ASK: [(&str, u32); 2] = [("WANT A FIGHT?", 2), ("COMMENT YOUR MATCH-UP", 1)];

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
    /// The winner photo's time: from the victory (half a bar after the K.O. at the soonest) until the line-up card's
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

    /// How much of the line-up card shows at `t`: all of it from the first frame, going over the first three quarters
    /// of bar 1's last eighth, and coming back over the first eighth of the last bar's last beat.
    pub(crate) fn sheet(&self, t: f64) -> f64 {
        let e = self.eighth();
        if t < self.landed {
            1.0 - ease((t - (self.landed - e)) / (0.75 * e))
        } else {
            ease((t - self.leaves) / e)
        }
    }

    /// How much of what is written on the line-up card shows at `t` (its names, its numbers, VS and the request's
    /// comment): all of it from the first frame, going over the first half of bar 1's last eighth, before the match's
    /// screen comes ([`Times::match_screen`]); and at the end coming on the whole sheet as the balls land on it. So no
    /// two sets of words show at once.
    pub(crate) fn words(&self, t: f64) -> f64 {
        let (e, s16) = (self.eighth(), self.bar / 16.0);
        if t < self.landed {
            1.0 - ease((t - (self.landed - e)) / s16)
        } else {
            ease((t - (self.leaves + e)) / s16)
        }
    }

    /// How much of the match's screen (the top bar, the beat dots, the mini-map) shows at `t`: coming in over the last
    /// three eighths of bar 1's last eighth, as the last twentieth of the line-up card goes, so the top bar never shows
    /// over the card's stamp; gone by the time the winner photo comes (or the last bar, without one) over the eighth
    /// before, so the two never change the screen at once. The mini-map takes that share of what the camera lets it
    /// show (`minimap::Fade`).
    pub(crate) fn match_screen(&self, t: f64) -> f64 {
        let e = self.eighth();
        let until = self.winner.map_or(self.last, |w| w.0);
        ease((t - (self.landed - 0.375 * e)) / (0.375 * e)).min(1.0 - ease((t - (until - e)) / e))
    }

    /// How much of the winner photo shows at `t`: in over its first eighth, out over its last, so it has gone as the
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

/// The line-up card laid out and printed.
pub(crate) struct LineUp {
    /// The balls in turn order.
    pub(crate) rows: Vec<Row>,
    /// Each side's name as the card writes it.
    names: [Name; 2],
    /// The requester's comment card's middle, for a requested fight.
    chat: Option<(i32, i32)>,
    /// When the music plays VS.
    pub(crate) vs: f64,
    /// The BAR FIGHT stamp's box on the screen.
    stamp: [i32; 4],
    /// The sheet as it is printed, its colours before light, a pixel each of the card's rows ([`printed`]).
    sheet: Img<f32>,
}

/// A side's name on the line-up card: its scale, and its lines, each with its top left.
struct Name {
    scale: u32,
    lines: Vec<(String, (i32, i32))>,
}

impl Name {
    /// Writes the name in the colour `col`, and files it in `log` as one label, whole, round all its lines.
    fn write(&self, f: &mut Rgb8, log: &mut DrawLog, col: [u8; 3]) {
        let mut lines = DrawLog::new();
        for (line, (x, y)) in &self.lines {
            ui::label(f, &mut lines, line, *x, *y, col, self.scale, Some(OUTLINE));
        }
        let round = |a: [i32; 4], b: [i32; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
        let on = lines.boxes.iter().map(|b| [b.x0, b.y0, b.x1, b.y1]).reduce(round);
        let name: Vec<&str> = lines.boxes.iter().map(|b| b.info.as_str()).collect();
        if let Some(on) = on {
            note(log, on, Kind::Label, &name.join(" "));
        }
    }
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
        let cleaned = art.names.each_ref().map(|name| opening::clean(name, 40));
        let (names, foot) = named(cleaned.each_ref().map(String::as_str), y);
        y = foot + 4;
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
        let r = r.floor().clamp(f64::from(BallSprites::MIN_R), 20.0) as u32;
        let number_scale = if row_h >= 18.0 { 2 } else { 1 };
        let rows: Vec<Row> = (order.iter().enumerate())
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
        LineUp {
            sheet: printed(&rows, rule_y, art.colors.map(|c| c.map(f64::from)), &stamp),
            rows,
            names,
            chat,
            vs: given.map_or(straight.vs, |o| o.vs),
            stamp: stamp.bounds(),
        }
    }
}

/// The sides' `names` written from the row `top` on, each over its team's column, and the row under them. They are in
/// twice the font's size, a long name on two lines ([`in_lines`]) as on boxing's card, so any two fighters' read on
/// the cover; a shorter one beside it stands on the last of them, over its own rule. Where they have no room so (the
/// widest name of all on both sides, or one longer than any there is), both are in the font's own size, cut to their
/// columns.
fn named(names: [&str; 2], top: i32) -> ([Name; 2], i32) {
    let laid = |scale: u32, lines: [&[&str]; 2]| {
        let rows = lines[0].len().max(lines[1].len());
        let row = |j: usize| top + (7 * scale as i32 + LINE_GAP) * j as i32;
        let names = [0, 1].map(|k| {
            let at = |(j, line): (usize, &&str)| {
                let w = opening::width(line, scale);
                let x = (COLUMN[k] - f64::from(w) / 2.0).round() as i32;
                let x = x.clamp(SAFE.0 + 1, SAFE.2 - 1 - w);
                ((*line).to_string(), (x, row(rows - lines[k].len() + j)))
            };
            Name {
                scale,
                lines: lines[k].iter().enumerate().map(at).collect(),
            }
        });
        (names, row(rows) - LINE_GAP)
    };
    // on every row that both are on
    let apart = |[a, b]: &[Name; 2]| {
        a.lines.iter().all(|(line, (x, y))| {
            let end = x + opening::width(line, a.scale) + NAMES_APART;
            b.lines.iter().all(|(_, at)| at.1 != *y || at.0 >= end)
        })
    };
    if let [Some(a), Some(b)] = names.map(in_lines) {
        let (names, foot) = laid(2, [&a, &b]);
        if apart(&names) {
            return (names, foot);
        }
    }
    let [a, b] = names.map(|name| opening::fit(name, NAME_W, &[1]).0);
    laid(1, [&[&a], &[&b]])
}

/// The lines of a name at twice the font's size: one where that fits over its column ([`NAME_W`]); else two, broken at
/// the space that leaves them the shortest; and one for a single word. `None`: a line is wider than [`LINE_W`].
fn in_lines(name: &str) -> Option<Vec<&str>> {
    let widest = |lines: &Vec<&str>| lines.iter().map(|line| opening::width(line, 2)).max();
    let whole = vec![name];
    let broken = (name.match_indices(' '))
        .filter(|_| widest(&whole) > Some(NAME_W))
        .map(|(at, _)| vec![&name[..at], &name[at + 1..]])
        .min_by_key(widest);
    broken.or(Some(whole)).filter(|lines| widest(lines) <= Some(LINE_W))
}

/// The line-up card's sheet as it is printed, its colours before light, a pixel each of its rows: fresh paper with its
/// own fibre; in ink a double rule inside its edges, as a title page has, and a dotted line from each of the `rows`'
/// numbers to its ball; the BAR FIGHT `stamp` in red; and from the row `rule_y` on, under each side's name, a rule in
/// its colour.
fn printed(rows: &[Row], rule_y: i32, colors: [V3; 2], stamp: &Stamp) -> Img<f32> {
    let (y0, y1) = CARD_Y;
    let mut sheet: Img<f32> = Img::new(W, (y1 - y0) as usize, 3);
    for y in 0..sheet.h {
        for x in 0..W {
            let fibre: f64 = (FIBRE.iter())
                .map(|&(cells, k, seed)| k * (vnoise(x as f64 * cells, y as f64 * cells, seed) - 0.5))
                .sum();
            for (o, c) in sheet.px_mut(x, y).iter_mut().zip(CARD) {
                *o = (c * (1.0 + fibre)) as f32;
            }
        }
    }
    // the pixels of a box on the screen, each channel times its own share
    let mut print = |[bx0, by0, bx1, by1]: [i32; 4], k: V3| {
        for y in by0.max(y0)..by1.min(y1) {
            for x in bx0.max(0)..bx1.min(W as i32) {
                for (o, k) in sheet.px_mut(x as usize, (y - y0) as usize).iter_mut().zip(k) {
                    *o = (f64::from(*o) * k) as f32;
                }
            }
        }
    };
    let right = W as i32;
    for (at, w) in [(8, 2), (12, 1)] {
        let (x0, x1, top, foot) = (at + 2, right - at - 2, y0 + at, y1 - at);
        for b in [
            [x0, top, x1, top + w],
            [x0, foot - w, x1, foot],
            [x0, top + w, x0 + w, foot - w],
            [x1 - w, top + w, x1, foot - w],
        ] {
            print(b, [1.0 - PRINT; 3]);
        }
    }
    for row in rows {
        let toward = if row.at.0 < MIDDLE { -1.0 } else { 1.0 };
        let from = MIDDLE + toward * (f64::from(opening::width(&row.number, row.number_scale)) / 2.0 + 6.0);
        let to = row.at.0 - toward * (f64::from(row.r) + 6.0);
        let (mut x, y) = (from, row.at.1.round() as i32);
        while (to - x) * toward > 0.0 {
            let at = x.round() as i32;
            print([at, y, at + 1, y + 1], [1.0 - PRINT * DOTTED; 3]);
            x += 4.0 * toward;
        }
    }
    for y in 0..stamp.mask.h {
        for (x, _) in (stamp.mask.row(y).iter().enumerate()).filter(|&(_, &on)| on != 0) {
            let (x, y) = (stamp.at.0 + x as i32, stamp.at.1 + y as i32);
            print(
                [x, y, x + 1, y + 1],
                STAMP_RED.map(|c| 1.0 - STAMP_INK * (1.0 - c / 255.0)),
            );
        }
    }
    for (cx, col) in COLUMN.into_iter().zip(colors) {
        let cx = cx.round() as i32;
        print([cx - 28, rule_y, cx + 28, rule_y + 2], col.map(|c| c / 255.0));
        // its foot in the colour's deep shade, so a pale side's shows on the paper
        print(
            [cx - 28, rule_y + 2, cx + 28, rule_y + 3],
            skin::deep(col).map(|c| f64::from(c) / 255.0),
        );
    }
    sheet
}

/// What one of the winner photo's panels shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// The side's name, WINS! and the photo of its balls.
    Photo,
    /// The answer to the requester's pick.
    Answer,
    /// The end ask.
    Ask,
}

/// The ways the photo's panels may stand round the close-up ball, the best first: those above it, from the top, and
/// those below it. Wherever the K.O.'s camera has that ball (all of it in the camera's frame), one of them has room.
const WAYS: [(&[Part], &[Part]); 5] = [
    (&[Part::Photo], &[Part::Answer, Part::Ask]),
    (&[Part::Photo, Part::Answer, Part::Ask], &[]),
    (&[Part::Photo, Part::Answer], &[Part::Ask]),
    (&[Part::Answer, Part::Ask], &[Part::Photo]),
    (&[Part::Answer], &[Part::Photo, Part::Ask]),
];

/// One of the winner photo's panels in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Panel {
    part: Part,
    at: [i32; 4],
    /// How many rows off its place, on the ball's side of it, it starts from as it comes in.
    from: i32,
}

/// Some of the winner photo's panels one under the other: each part's width and height, and the rows they take in all.
type Stack = (Vec<(Part, (i32, i32))>, i32);

/// The panels of the sizes `sizes` (each part's width and height, the photo's at its least) round the close-up ball
/// whose middle rests on the row `ball`: [`CLEAR`] rows on either side of it stay free, those above it hang from the
/// top of their rows ([`PANELS_Y`]) and those below it stand on the foot, out of the ball's way as the camera leaves
/// it; in the first of the [`WAYS`] that has room. The photo is then as tall as its side leaves it room for
/// ([`PHOTO_H`]), as long as the ball's way back goes no deeper into the panels than it does into the shortest's
/// (`crossed`: how deep it goes into a box, 0 where it stays clear of it).
fn placed(sizes: &[(Part, (i32, i32))], ball: f64, crossed: impl Fn([i32; 4]) -> f64) -> Vec<Panel> {
    let (top, foot) = PANELS_Y;
    let stack = |parts: &[Part]| -> Stack {
        let parts: Vec<_> = (parts.iter())
            .filter_map(|part| sizes.iter().find(|(p, _)| p == part).copied())
            .collect();
        let tall = parts.iter().map(|&(_, (_, h))| h + PANELS_GAP).sum::<i32>() - PANELS_GAP;
        (parts, tall.max(0))
    };
    // the rows left over above the ball and below it
    let spare = |(above, below): (i32, i32)| {
        (
            (ball - CLEAR).floor() as i32 - top - above,
            foot - (ball + CLEAR).ceil() as i32 - below,
        )
    };
    let ways = WAYS.map(|(above, below)| (stack(above), stack(below)));
    let fits = |((_, a), (_, b)): &&(Stack, Stack)| {
        let (up, down) = spare((*a, *b));
        (*a == 0 || up >= 0) && (*b == 0 || down >= 0)
    };
    let ((above, a), (below, b)) = ways.iter().find(fits).unwrap_or(&ways[0]);
    let (up, down) = spare((*a, *b));
    let photo_above = above.iter().any(|&(part, _)| part == Part::Photo);
    // the panels with the photo `more` rows taller than its least, the photo first, the answer, the ask
    let lay = |more: i32| -> Vec<Panel> {
        let (over, under) = if photo_above { (more, 0) } else { (0, more) };
        let mut panels = Vec::new();
        for (parts, mut y, from) in [
            (above, top, (up - over).clamp(0, COMES)),
            (below, foot - b - under, -(down - under).clamp(0, COMES)),
        ] {
            for &(part, (w, h)) in parts {
                let x = (MIDDLE - f64::from(w) / 2.0).round() as i32;
                let h = if part == Part::Photo { h + more } else { h };
                panels.push(Panel {
                    part,
                    at: [x, y, x + w, y + h],
                    from,
                });
                y += h + PANELS_GAP;
            }
        }
        panels.sort_by_key(|p| p.part as u8);
        panels
    };
    let deep = |panels: &[Panel]| panels.iter().map(|p| crossed(p.at)).sum::<f64>();
    let shortest = lay(0);
    let least = deep(&shortest);
    let room = if photo_above { up } else { down }.clamp(0, PHOTO_H.1 - PHOTO_H.0);
    ((1..=room).rev().map(lay).find(|panels| deep(panels) <= least)).unwrap_or(shortest)
}

/// How wide and how tall a panel of the two `lines` is, each a text and its scale.
fn lined(lines: [(&str, u32); 2]) -> (i32, i32) {
    let (side, end, gap) = LINES;
    let [w0, w1] = lines.map(|(text, scale)| opening::width(text, scale));
    let [h0, h1] = lines.map(|(_, scale)| 7 * scale as i32);
    (w0.max(w1) + 2 * side, end + h0 + gap + h1 + end)
}

/// The top rows of the two `lines` on their panel, whose top is the row `y0`.
fn line_rows(lines: [(&str, u32); 2], y0: i32) -> [i32; 2] {
    let (_, end, gap) = LINES;
    [y0 + end, y0 + end + 7 * lines[0].1 as i32 + gap]
}

/// What the K.O. says to the requester's pick, as the photo writes it.
struct Answer {
    /// All of it, as the log files it.
    line: String,
    /// Its first line, the word with its comma, and its second, the handle, with its scale.
    word: String,
    handle: (String, u32),
    /// Whether the pick won.
    won: bool,
}

impl Answer {
    /// The answer to `art`'s request where side `s` won.
    fn new(art: &BarArt, s: usize) -> Option<Answer> {
        let (line, won) = art.request.as_ref()?.answer(s)?;
        let (word, handle) = line.split_once(", ").unwrap_or((line.as_str(), ""));
        Some(Answer {
            word: format!("{word},"),
            handle: opening::fit(handle, 200, &[2, 1]),
            won,
            line,
        })
    }

    /// Its two lines, each with its scale.
    fn lines(&self) -> [(&str, u32); 2] {
        [(&self.word, 2), (&self.handle.0, self.handle.1)]
    }
}

/// The winner photo's side, its balls and its panels.
pub(crate) struct Winner {
    side: Side,
    /// Every ball of the side in its order, with the damage it did to the other side.
    pub(crate) balls: Vec<(usize, f64)>,
    /// The top scorer's place among them.
    pub(crate) top: usize,
    /// The side's name as the photo writes it, and its scale.
    name: (String, u32),
    answer: Option<Answer>,
    /// Its panels, the photo first.
    panels: Vec<Panel>,
    /// The ball the K.O.'s close-up stands on, and whether it wears a dome there.
    ball: Option<(usize, bool)>,
}

impl Winner {
    /// The winner photo of the match `m` drawn with `art`, which needs a winner: its panels placed clear of the ball the
    /// K.O.'s close-up is on ([`camera::ko_by`]), seen through the camera's plan `keys`.
    fn new(m: &Match, art: &BarArt, keys: &[CamKey]) -> Option<Winner> {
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
        // the close-up's ball, and whether it wears a dome when the last turn has ended
        let ball = camera::ko_by(m).map(|(_, ball)| {
            let domed = (m.turns.iter().flat_map(|turn| &turn.status))
                .filter(|st| st.ball == ball)
                .fold(false, |on, st| match st.what {
                    StatusKind::Shield => true,
                    StatusKind::ShieldBroken => false,
                    _ => on,
                });
            (ball, domed)
        });
        // where it stands on the screen, and how far it reaches, as the camera goes back to the whole page over the
        // last bar, until the photo has gone: from the start of that bar, where every close-up ends; or from the
        // photo's coming, after a K.O. so late that this is later
        let times = Times::new(m);
        let start = times.winner.map_or(times.last, |(from, _)| from.max(times.last));
        let way: Vec<((f64, f64), f64)> = (ball.iter())
            .flat_map(|&ball| (0..=WAY_STEPS).map(move |k| (ball, f64::from(k) / f64::from(WAY_STEPS))))
            .map(|((ball, domed), u)| {
                let view = camera::cam_at(keys, lerp(start, times.leaves, u));
                let at = camera::to_screen(view, m.balls[ball].x, m.balls[ball].y);
                (at, reach(balls::drawn_r(view.2), domed))
            })
            .collect();
        // the panels go round it where it stands as that way starts
        let row = way.first().map_or(H as f64 / 2.0, |&((_, y), _)| y);
        let crossed = |b: [i32; 4]| {
            (way.iter())
                .map(|&(c, r)| r - off_box(c, shaded(b)))
                .fold(0.0, f64::max)
        };
        let answer = Answer::new(art, side.index());
        let mut sizes = vec![(Part::Photo, (PHOTO_X.1 - PHOTO_X.0, PHOTO_H.0))];
        sizes.extend(answer.as_ref().map(|a| (Part::Answer, lined(a.lines()))));
        if art.request.is_some() {
            sizes.push((Part::Ask, lined(ASK)));
        }
        Some(Winner {
            side,
            balls,
            top,
            name: opening::fit(&opening::clean(&art.names[side.index()], 40), NAMED, &[2, 1]),
            answer,
            panels: placed(&sizes, row, crossed),
            ball,
        })
    }

    /// The photo on its panel `b`: the side's band and its name, WINS! in Boxing's big gold lettering in its own light,
    /// and under them the photo.
    fn photo(&self, f: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, b: [i32; 4]) {
        let [x0, y0, x1, y1] = b;
        let col = lifted(pic.art.colors[self.side.index()].map(f64::from));
        skin::lit_edge(f, [x0 + 1, y0 + BAND.0, x1 - 1, y0 + BAND.1], col);
        let mid = f64::from(x0 + x1) / 2.0;
        let at = (mid, f64::from(row(b, WINS_AT)));
        let (glow, far, k) = WINS_GLOW;
        skin::pool(f, [x0 + 1, y0 + BAND.1, x1 - 1, y1 - 1], at, far, glow, k);
        let (name, scale) = &self.name;
        let y = row(b, NAME_AT) + (14 - 7 * *scale as i32) / 2;
        centred(f, log, name, (mid, y), *scale, skin::written(col));
        big_word(f, log, "WINS!", at, WINS_H, skin::GOLD, "WINS!");
        self.print(f, log, pic, b);
    }

    /// The photo itself, inside its paper edge on its panel `b`: a stage in the side's colour ([`stage`]) and on it
    /// every ball of the side, the glass and the instrument of Boxing's VS card ([`BallSprites`]) in a rim in the
    /// side's colour, one that popped greyed with a rest on it; a gold star over the top scorer; and under each ball
    /// the damage it did, the top scorer's in gold.
    fn print(&self, f: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, b: [i32; 4]) {
        let (edge, (side, foot), paper) = EDGE;
        let [x0, y0, x1, y1] = [b[0] + side, row(b, PRINT_AT), b[2] - side, b[3] - foot];
        let s = self.side.index();
        let col = lifted(pic.art.colors[s].map(f64::from));
        let mid = f64::from(x0 + x1) / 2.0;
        let n = self.balls.len();
        let step = (APART.1 / n.max(1) as f64).min(APART.0);
        // each ball's middle, on the middle of a pixel as its sprite has it
        let at: Vec<(f64, f64)> = (0..n)
            .map(|k| (mid + (k as f64 - (n as f64 - 1.0) / 2.0) * step).floor() + 0.5)
            .map(|x| (x, f64::from(row(b, BALLS_AT)) + 0.5))
            .collect();
        stage(f, [x0, y0, x1, y1], col, &at);
        let star = (at[self.top].0, f64::from(row(b, STAR_AT)) + 0.5);
        let (glow, far, k) = STAR_GLOW;
        skin::pool(f, [x0, y0, x1, y1], star, (far, far), glow, k);
        skin::band(f, [x0 - edge, y0 - edge, x1 + edge, y1 + edge], edge, paper, 1.0);
        // the sprites whole, a size up so their glass fills the balls' thinner rims
        let mut glass = f.clone();
        for &c in &at {
            balls::stamp(&mut glass, pic.art.sprites[s].at(WIN_R as u32 + 1), c, 1.0);
        }
        // a hair under the whole radius, so no lone pixel stands out at a circle's four poles
        let r = WIN_R - 0.1;
        for (k, (&(ball, damage), &c)) in self.balls.iter().zip(&at).enumerate() {
            in_front(f, &glass, c, r - 1.0);
            px::ring(f, c, r - WIN_RIM / 2.0, WIN_RIM, col, 1.0);
            px::ring(f, c, r + WIN_EDGE / 2.0, WIN_EDGE, INK.map(f64::from), 1.0);
            if pic.scene.lives.popped(ball).is_some() {
                greyed(f, c, WIN_R + WIN_EDGE);
                looks::draw_glyph(f, Glyph::Rest, Pose::at(c, 0.55 * WIN_R), paper, 1.0);
            }
            let best = k == self.top;
            if best {
                let up = -dmath::PI / 2.0;
                for ((out, notch), col) in STAR.into_iter().zip([INK, skin::GOLD]) {
                    px::ink_star(f, star, out, notch, 5, up, col.map(f64::from), 1.0);
                }
                px::disc(f, (star.0 - 1.5, star.1 - 2.0), 1.4, skin::HOT.map(f64::from), 0.9);
            }
            let text = (damage.round() as i64).to_string();
            let col = if best { skin::GOLD } else { skin::CREAM };
            centred(f, log, &text, (c.0, row(b, DAMAGE_AT)), 2, col);
        }
    }
}

/// The photo's stage on the box `b`: dark, in the colour `col` under a spot, its floor a little darker, with the
/// shadows of the balls standing at `balls` on it, as close under them as on the page ([`penumbra`]).
fn stage(f: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4], col: V3, balls: &[(f64, f64)]) {
    let mid = f64::from(x0 + x1) / 2.0;
    for (sy, sx) in (y0..y1).flat_map(|sy| (x0..x1).map(move |sx| (sy, sx))) {
        let (px, py) = (f64::from(sx) + 0.5, f64::from(sy) + 0.5);
        let (u, v) = (
            (px - mid) / f64::from(x1 - x0) * 2.0,
            (py - f64::from(y0)) / f64::from(y1 - y0),
        );
        let spot = (1.0 - (0.9 * u * u + 0.8 * (v - 0.15) * (v - 0.15))).clamp(0.0, 1.0);
        let floor = if v > FLOOR.0 { FLOOR.1 } else { 1.0 };
        // straight down from the spot
        let shade = (balls.iter())
            .map(|c| penumbra(WIN_R, dmath::hypot(px - c.0, py - c.1 - CLOSE * WIN_R)))
            .fold(0.0, f64::max);
        let light = floor * (1.0 - WIN_SHADOW * shade);
        let bayer = BAYER[sy as usize % 4][sx as usize % 4];
        for (o, c) in f.px_mut(sx as usize, sy as usize).iter_mut().zip(col) {
            let lit = (12.0 + 0.1 * c + (40.0 + 0.35 * c) * spot) * light;
            *o = np::clip_u8(np::floor_dither_step(lit, lit::STEP, bayer));
        }
    }
}

/// The row on the photo's panel `b` of what stands `at.0` rows down from its top on the shortest panel and `at.1` on
/// the tallest ([`PHOTO_H`]).
fn row(b: [i32; 4], at: (i32, i32)) -> i32 {
    let u = f64::from(b[3] - b[1] - PHOTO_H.0) / f64::from(PHOTO_H.1 - PHOTO_H.0);
    b[1] + lerp(f64::from(at.0), f64::from(at.1), u).round() as i32
}

/// How far from its middle a ball drawn `r` pixels round reaches: its glass and the dark edge the kit draws round it
/// ([`BALL_EDGE`]), or the dome it wears where it is `domed`, with the dome's rim.
fn reach(r: f64, domed: bool) -> f64 {
    if domed {
        DOME * r + 2.0
    } else if r < SUPERSAMPLE_BELOW {
        r + BALL_EDGE / 2.0
    } else {
        r + BALL_EDGE
    }
}

/// The cards of one match, laid out once.
pub(crate) struct Cards {
    pub(crate) lineup: LineUp,
    pub(crate) winner: Option<Winner>,
}

impl Cards {
    /// The cards of the match `m` drawn with `art`, seen through the camera's plan `keys`.
    pub(crate) fn new(m: &Match, art: &BarArt, keys: &[CamKey]) -> Cards {
        Cards {
            lineup: LineUp::new(m, art),
            winner: Winner::new(m, art, keys),
        }
    }

    /// Where the card draws row `row`'s ball at `t` through the camera `view`: its middle, its radius and how much of
    /// it shows; `None` while it stands on the page. On the card through bar 1, swelling on its note; then flying to
    /// its spot on the page; and at the end standing on the card again (a popped ball coming back with the card, one
    /// still on the page flying back to it).
    pub(crate) fn ball_at(
        &self,
        pic: &BarPicture,
        row: &Row,
        t: f64,
        view: (f64, f64, f64),
    ) -> Option<((f64, f64), f64, f64)> {
        let times = &pic.screen.times;
        let b = &pic.m.balls[row.ball];
        let page = camera::to_screen(view, b.x, b.y);
        let card_r = f64::from(row.r) * (1.0 + SWELL * accent(row.note, t, times.bar));
        let page_r = balls::drawn_r(view.2);
        // from `p` to `q`, exactly at either end
        let along = |p: (f64, f64), q: (f64, f64), u: f64| match u {
            u if u <= 0.0 => p,
            u if u >= 1.0 => q,
            u => (lerp(p.0, q.0, u), lerp(p.1, q.1, u)),
        };
        let (o0, o1) = times.fly_out();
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

    /// The line-up card's balls at `t` through the camera `view` ([`Cards::ball_at`]), those standing on the card
    /// first, then those flying over all: each at the page point under its screen point, as big as the card draws it (a
    /// popped ball coming back with the card grows in with it).
    pub(crate) fn balls(&self, pic: &BarPicture, t: f64, view: (f64, f64, f64)) -> Vec<PageBall> {
        let mut shown: Vec<(bool, PageBall)> = (self.lineup.rows.iter())
            .filter_map(|row| {
                let (c, r, shows) = self.ball_at(pic, row, t, view)?;
                let ball = PageBall {
                    ball: row.ball,
                    side: pic.m.balls[row.ball].side,
                    at: to_page(view, c.0, c.1),
                    r: r * shows,
                    lift: 0.0,
                };
                Some((c != row.at, ball))
            })
            .filter(|(_, ball)| ball.r >= 1.0)
            .collect();
        // a stable sort: the turn order holds among the standing and among the flying
        shown.sort_by_key(|&(flying, _)| flying);
        shown.into_iter().map(|(_, ball)| ball).collect()
    }

    /// The kit's glass balls for the line-up card's in the world `w` ([`World::card`], in its order), through the kit's
    /// view `view`: as the page's are ([`balls::glass`]), each lit up as its note sounds ([`accent`]). What the match
    /// left on a ball flying back (its frost, its sink) goes as the card's sheet comes.
    pub(crate) fn glass(&self, w: &World, view: &View) -> Vec<Ball> {
        let Some(t) = w.card_t else {
            return Vec::new();
        };
        let left = 1.0 - w.sheet;
        let mut glass = balls::glass(w, &w.card, view);
        for (ball, on) in glass.iter_mut().zip(&w.card) {
            let note = (self.lineup.rows.iter())
                .find(|row| row.ball == on.ball)
                .map(|row| row.note);
            ball.glow = note.map_or(0.0, |note| balls::GLOW * accent(note, t, w.d.bar()));
            ball.sink *= left;
            ball.tint = (ball.tint.filter(|_| left > 0.0)).map(|tint| tint.map(|c| lerp(1.0, c, left)));
        }
        glass
    }

    /// The line-up card's sheet in the world `w`, laid on the lit page `arr` as much as the card shows
    /// ([`World::sheet`]): its print ([`printed`]) lit as the page is, by the room alone, its first and its last row
    /// catching the light as a sheet's edges do; the shadows of its balls close under them ([`World::ball_shade`]); its
    /// own shadow on what lies under its foot; and a ring of light round each ball as its note sounds. Its balls are
    /// the kit's ([`Cards::glass`]) and its words go on the finished frame ([`Cards::line_up`]).
    pub(crate) fn sheet(&self, w: &World, arr: &mut Img<f32>) {
        let Some(t) = w.card_t.filter(|_| w.sheet > 0.0) else {
            return;
        };
        let (view, (y0, y1)) = (w.d.view, CARD_Y);
        let mut on = arr.clone();
        let (fade, dark) = SHEET_SHADOW;
        for y in y1..(y1 + fade).min(H as i32) {
            let k = 1.0 - f64::from(y - y1) / f64::from(fade);
            for o in on.row_mut(y as usize) {
                *o *= (1.0 - dark * k * k) as f32;
            }
        }
        for y in y0..y1 {
            let lean = match y {
                _ if y == y0 => -SHEET_LEAN,
                _ if y == y1 - 1 => SHEET_LEAN,
                _ => 0.0,
            };
            let n = norm3([0.0, lean, 1.0]);
            for x in 0..W {
                let (px, py) = to_page(view, x as f64 + 0.5, f64::from(y) + 0.5);
                let (shadow, ao) = w.ball_shade(px, py, SHEET_Z);
                let (light, _, _) = w.room([px, py, SHEET_Z], n, shadow, ao, 1.0);
                let paper = self.lineup.sheet.px(x, (y - y0) as usize);
                let bayer = BAYER[y as usize % 4][x % 4];
                for ((o, &c), l) in on.px_mut(x, y as usize).iter_mut().zip(paper).zip(light) {
                    *o = np::floor_dither_step(f64::from(c) * l, lit::STEP, bayer) as f32;
                }
            }
        }
        for row in &self.lineup.rows {
            let e = accent(row.note, t, w.d.bar());
            let col = w.d.color(w.d.m().balls[row.ball].side);
            let rad = f64::from(row.r) * (1.0 + SWELL * e) * 1.25 + 6.0 * (1.0 - e);
            looks::light_ring(&mut on, row.at, rad, 1.6, col.map(|c| c * 0.6 + 50.0), 0.9 * e);
        }
        cover(arr, &on, w.sheet);
    }

    /// The line-up card over the finished frame at `t`, through the camera `view` (its balls fly to and from the page
    /// as the camera shows it): first the card covers what went over it since the kit drew the frame with it (`under`),
    /// as much as it shows ([`cover`]), the stamp printed on its sheet filed as long as any of it does; then what is
    /// written on it, as much as that shows ([`Times::words`]): the names in their sides' colours, the turn order's
    /// numbers and VS, cream, each turning gold as the music plays its note, and the request's comment. The balls
    /// flying off it pass over its words.
    pub(crate) fn line_up(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        pic: &BarPicture,
        t: f64,
        view: (f64, f64, f64),
        under: Option<&Rgb8>,
    ) {
        let (times, lu) = (&pic.screen.times, &self.lineup);
        if let Some(under) = under {
            cover(img, under, times.sheet(t));
        }
        if times.sheet(t) > 0.0 {
            note(log, lu.stamp, Kind::Label, "BAR FIGHT");
        }
        let a = times.words(t);
        if a <= 0.0 {
            return;
        }
        let flying: Vec<((f64, f64), f64)> = (lu.rows.iter())
            .filter_map(|row| self.ball_at(pic, row, t, view).map(|(c, r, _)| (row.at, c, r)))
            .filter(|&(at, c, _)| c != at)
            .map(|(_, c, r)| (c, r))
            .collect();
        let bare = (!flying.is_empty()).then(|| img.clone());
        let lit = |note: f64| {
            let e = accent(note, t, times.bar);
            let col = mixc(skin::CREAM.map(f64::from), skin::GOLD.map(f64::from), e);
            (e, col.map(np::clip_u8))
        };
        layer(img, a, [0, CARD_Y.0, W as i32, CARD_Y.1], |f| {
            for (name, col) in lu.names.iter().zip(pic.art.colors) {
                name.write(f, log, skin::written(col.map(f64::from)));
            }
            for row in &lu.rows {
                let ((x, y), (_, col)) = (row.number_at, lit(row.note));
                ui::label(f, log, &row.number, x, y, col, row.number_scale, Some(OUTLINE));
            }
            let (e, col) = lit(lu.vs);
            let c = (MIDDLE, VS_TOP + VS_H / 2.0);
            big_word(f, log, "VS", c, VS_H * (1.0 + VS_SWELL * e), col, "VS");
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
        for (c, r) in flying {
            if let Some(bare) = &bare {
                in_front(img, bare, c, reach(r, false));
            }
        }
    }

    /// The winner photo at `t`, over the K.O.'s close-up seen through the camera `view`: in over its first eighth, each
    /// panel coming the last few rows into its place, and out over its last, as the line-up card is about to come back.
    /// Its panels are opaque ink, so nothing of the match shows through them, and they stand clear of the close-up ball
    /// ([`placed`]); while the camera is still coming to that ball, or leaves it, the ball is in front of any panel its
    /// way crosses.
    pub(crate) fn winner(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        let times = &pic.screen.times;
        let a = times.winner_card(t);
        let (Some(w), Some((from, _))) = (&self.winner, times.winner) else {
            return;
        };
        if a <= 0.0 {
            return;
        }
        let off = 1.0 - ease((t - from) / times.eighth());
        let panels: Vec<(Part, [i32; 4])> = (w.panels.iter())
            .map(|p| {
                let [x0, y0, x1, y1] = p.at;
                let dy = (f64::from(p.from) * off).round() as i32;
                (p.part, [x0, y0 + dy, x1, y1 + dy])
            })
            .collect();
        // the close-up's ball as it stands on the page, where its glass, or its dome, reaches a panel
        let d = Draw {
            pic,
            p: picture_time(&pic.m, t),
            view,
        };
        let ball = w.ball.and_then(|(ball, domed)| {
            let ball = balls::on_page(&d).into_iter().find(|b| b.ball == ball)?;
            let r = balls::glass_r(&d, &ball);
            Some((d.at(ball.at.0, ball.at.1), reach(r, domed)))
        });
        let reached = ball.filter(|&(c, r)| panels.iter().any(|&(_, b)| off_box(c, shaded(b)) < r + 1.0));
        let bare = reached.map(|ball| (img.clone(), ball));
        layer(img, a, [0, 0, W as i32, H as i32], |f| {
            for &(part, b) in &panels {
                skin::ink_panel(f, b, 0.0);
                match (part, &w.answer) {
                    (Part::Photo, _) => w.photo(f, log, pic, b),
                    (Part::Answer, Some(answer)) => plaque(f, log, answer, b),
                    (Part::Answer, None) => {}
                    (Part::Ask, _) => ask(f, log, b),
                }
                note(log, b, Kind::Panel, "winner card");
            }
            if let Some((bare, (c, r))) = &bare {
                in_front(f, bare, *c, *r);
            }
        });
    }
}

/// The answer to the requester's pick on its panel `b`: a plaque, gold where the pick won and silver where it did not,
/// lit along its top as the panels' bands are, the word and the handle cut into it in ink.
fn plaque(f: &mut Rgb8, log: &mut DrawLog, answer: &Answer, [x0, y0, x1, y1]: [i32; 4]) {
    let metal = if answer.won { skin::GOLD.map(f64::from) } else { SILVER };
    let b = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
    skin::lit_edge(f, b, metal);
    // the light on the lower edge of each cut
    let glint = metal.map(|c| np::clip_u8(c + (255.0 - c) * 0.6));
    for ((text, scale), y) in answer.lines().into_iter().zip(line_rows(answer.lines(), y0)) {
        let mask = opening::mask(text, scale);
        let x = (x0 + x1 - mask.w as i32) / 2;
        font::stamp(f, &mask, x, y + 1, glint, None, false, 1.0);
        font::stamp(f, &mask, x, y, INK, None, false, 1.0);
    }
    note(log, b, Kind::Label, &answer.line);
}

/// The end ask on its panel `b`.
fn ask(f: &mut Rgb8, log: &mut DrawLog, [x0, y0, x1, _]: [i32; 4]) {
    let mid = f64::from(x0 + x1) / 2.0;
    for (((text, scale), y), col) in (ASK.into_iter().zip(line_rows(ASK, y0))).zip([skin::CREAM, skin::GOLD]) {
        centred(f, log, text, (mid, y), scale, col);
    }
}

/// `text` in the outlined font at `scale` in `col`, its middle on the column `x` and its top on the row `y`, filed in
/// `log` as itself.
fn centred(f: &mut Rgb8, log: &mut DrawLog, text: &str, (x, y): (f64, i32), scale: u32, col: [u8; 3]) {
    let x = (x - f64::from(opening::width(text, scale)) / 2.0).round() as i32;
    ui::label(f, log, text, x, y, col, scale, Some(OUTLINE));
}

/// The disc `r` pixels round at `c` greyed and darkened, as a popped ball's glass on the photo.
fn greyed(f: &mut Rgb8, c: (f64, f64), r: f64) {
    within(c, r, |x, y, k| {
        let p = f.px_mut(x, y);
        let grey = p.iter().map(|&v| f64::from(v)).sum::<f64>() / 3.0;
        for o in p {
            let v = f64::from(*o);
            *o = np::clip_u8(lerp(v, 0.5 * lerp(v, grey, 0.75), k));
        }
    });
}

/// The line-up card laid over the picture `img` as much as it shows, `a` of it (0 to 1): each channel moved toward the
/// picture that has the whole card on it, `card`, by `a`. The one blend the card comes and goes by: its sheet on the
/// page, its sheet over what the match draws over the page's balls ([`super::world`]), and the card over what went on
/// the finished frame ([`Cards::line_up`]).
pub(crate) fn cover<T: Channel>(img: &mut Img<T>, card: &Img<T>, a: f64) {
    if a >= 1.0 {
        img.data.copy_from_slice(&card.data);
    } else if a > 0.0 {
        for (o, &c) in img.data.iter_mut().zip(&card.data) {
            *o = o.toward(c, a);
        }
    }
}

/// A picture's channel, in light (`f32`) or in bytes, for [`cover`].
pub(crate) trait Channel: Copy {
    /// This value moved toward `to` by `a` (0 to 1).
    fn toward(self, to: Self, a: f64) -> Self;
}

impl Channel for f32 {
    fn toward(self, to: f32, a: f64) -> f32 {
        lerp(f64::from(self), f64::from(to), a) as f32
    }
}

impl Channel for u8 {
    fn toward(self, to: u8, a: f64) -> u8 {
        lerp(f64::from(self), f64::from(to), a).round() as u8
    }
}

/// Puts back what `under` shows within `r` pixels of `c`: the ball there stands in front of what was drawn over it
/// since. Each pixel whole, by its middle, as the kit paints a ball's edge, so none of the page round the ball comes
/// with it.
fn in_front(img: &mut Rgb8, under: &Rgb8, c: (f64, f64), r: f64) {
    within(c, r, |x, y, k| {
        if k >= 0.5 {
            img.px_mut(x, y).copy_from_slice(under.px(x, y));
        }
    });
}

/// Calls `f` with each pixel of the frame the disc `r` pixels round at `c` covers, and how much of the pixel it covers.
fn within(c: (f64, f64), r: f64, mut f: impl FnMut(usize, usize, f64)) {
    let span = |c: f64, n: usize| {
        let lo = (c - r - 1.0).floor().max(0.0);
        let hi = (c + r + 1.0).ceil().min(n as f64);
        lo as usize..hi.max(lo) as usize
    };
    for y in span(c.1, H) {
        for x in span(c.0, W) {
            let k = (r + 0.5 - dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1)).clamp(0.0, 1.0);
            if k > 0.0 {
                f(x, y, k);
            }
        }
    }
}

/// How far the point `c` lies from the box `b`: 0 inside it.
fn off_box(c: (f64, f64), b: [i32; 4]) -> f64 {
    let [x0, y0, x1, y1] = b.map(f64::from);
    dmath::hypot((x0 - c.0).max(c.0 - x1).max(0.0), (y0 - c.1).max(c.1 - y1).max(0.0))
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::KITS;
    use bf_barfight::page::PAGE_H;

    use super::*;
    use crate::names;

    /// Any two fighters' names stand on the cover whole and in twice the font's size, on two lines at the most, inside
    /// the safe zone with their outlines, each ending on the row over its rule, and 10 pixels or more from the other
    /// wherever they share rows. Only the widest of all has no room beside itself.
    #[test]
    fn any_two_fighters_names_are_big_on_the_cover() {
        let fighters = || KITS.iter().map(|k| names::drawn(k.fighter));
        let mut small = Vec::new();
        for given in fighters().flat_map(|a| fighters().map(move |b| [a, b])) {
            let (sides, foot) = named(given, 150);
            if sides.iter().any(|name| name.scale != 2) {
                small.push(given);
                continue;
            }
            let boxes = sides.each_ref().map(|name| {
                let on = |(line, (x, y)): &(String, (i32, i32))| [*x, *y, x + opening::width(line, 2), y + 14];
                name.lines.iter().map(on).collect::<Vec<_>>()
            });
            for (k, on) in boxes.iter().enumerate() {
                let lines: Vec<&str> = sides[k].lines.iter().map(|(line, _)| line.as_str()).collect();
                assert_eq!(lines.join(" "), given[k], "{given:?}");
                assert!(on.len() <= 2 && on[0][1] >= 150, "{given:?}: {on:?}");
                assert_eq!(on.last().map(|b| b[3]), Some(foot), "{given:?}: {on:?}");
                assert!(on.iter().all(|b| b[0] > SAFE.0 && b[2] < SAFE.2), "{given:?}: {on:?}");
            }
            for [_, y0, x1, y1] in &boxes[0] {
                let clear = |b: &[i32; 4]| b[0] - x1 >= 10 || b[1] >= *y1 || b[3] <= *y0;
                assert!(boxes[1].iter().all(clear), "{given:?}: {boxes:?}");
            }
        }
        assert_eq!(small, [["SUB-CONTRABASS SAX"; 2]]);
    }

    /// Wherever on the page the winner's ball stands, the K.O.'s close-up leaves the photo's panels room, with a
    /// request's answer and end ask, with the end ask alone and with neither: each keeps to the rows they may take,
    /// clear of the ball and of the next panel, and the photo is as tall as [`PHOTO_H`] has it.
    #[test]
    fn the_panels_have_room_wherever_the_ball_stands() {
        let photo = (Part::Photo, (PHOTO_X.1 - PHOTO_X.0, PHOTO_H.0));
        let answer = (Part::Answer, lined([("NOT TODAY,", 2), ("@REQUESTER", 2)]));
        let ask = (Part::Ask, lined(ASK));
        let mut ways = Vec::new();
        for y in 0..=PAGE_H as i32 {
            let (_, ball) = camera::to_screen(camera::view([360.0, f64::from(y)], camera::Z_KO), 360.0, f64::from(y));
            for sizes in [&[photo][..], &[photo, ask], &[photo, answer, ask]] {
                let mut panels = placed(sizes, ball, |_| 0.0);
                let what = format!("the ball on row {ball:.1}: {panels:?}");
                assert!(panels.iter().map(|p| p.part).eq(sizes.iter().map(|s| s.0)), "{what}");
                let tall = panels[0].at[3] - panels[0].at[1];
                assert!((PHOTO_H.0..=PHOTO_H.1).contains(&tall), "{what}");
                panels.sort_by_key(|p| p.at[1]);
                for p in &panels {
                    let [_, y0, _, y1] = p.at;
                    assert!(y0 >= PANELS_Y.0 && y1 <= PANELS_Y.1, "{what}");
                    assert!(f64::from(y1) <= ball - CLEAR || f64::from(y0) >= ball + CLEAR, "{what}");
                }
                for next in panels.windows(2) {
                    assert!(next[1].at[1] - next[0].at[3] >= PANELS_GAP, "{what}");
                }
                let above: Vec<Part> = (panels.iter())
                    .filter(|p| f64::from(p.at[1]) < ball)
                    .map(|p| p.part)
                    .collect();
                if sizes.len() == 3 && !ways.contains(&above) {
                    ways.push(above);
                }
            }
        }
        assert_eq!(
            ways.len(),
            WAYS.len(),
            "the three panels stand only {ways:?} above the ball"
        );
    }

    /// The photo's balls keep their shadows as close under them as the page's do (the owner's 17:36Z note): the dark each
    /// of 1 to 4 balls puts on the stage has its centre within 0.3 of the ball's drawn radius of its middle, straight
    /// under it, and none of it reaches two radii out.
    #[test]
    fn the_photos_balls_keep_their_shadows_close() {
        let r = WIN_R - 0.1;
        let (w, h) = (240, 90);
        // the light on the stage, white, with balls standing at `at`
        let stage = |at: &[(f64, f64)]| {
            let mut f = Img::filled(W, H, &[0, 0, 0]);
            stage(&mut f, [0, 0, w, h], [255.0; 3], at);
            f
        };
        let bare = stage(&[]);
        for n in 1..=4 {
            let at: Vec<(f64, f64)> = (0..n)
                .map(|k| 120.5 + (f64::from(k) - (f64::from(n) - 1.0) / 2.0) * APART.0)
                .map(|x| (x, 36.5))
                .collect();
            let shaded = stage(&at);
            for c in at {
                let (mut sum, mut off, mut far) = (0.0, (0.0, 0.0), 0.0_f64);
                for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x as usize, y as usize))) {
                    let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                    let dark = 1.0 - f64::from(shaded.px(x, y)[0]) / f64::from(bare.px(x, y)[0]);
                    if dark > 0.0 && dx.abs() <= APART.0 / 2.0 {
                        (sum, off) = (sum + dark, (off.0 + dark * dx, off.1 + dark * dy));
                        far = far.max(dmath::hypot(dx, dy));
                    }
                }
                let (x, y) = (off.0 / sum / r, off.1 / sum / r);
                assert!(
                    sum > r * r && x.abs() < 0.01 && y > 0.0 && dmath::hypot(x, y) <= 0.305 && far < 2.0 * r,
                    "{n} balls, the one at {c:?}: its shadow lies ({x:.3}, {y:.3}) radii off and reaches {:.2}",
                    far / r
                );
            }
        }
    }
}
