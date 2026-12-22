//! The top bar (design 6.2 TB2, TU1, PO1, KO1; the kit's `hud13`, `token13`, `shatter13`, `beats13`, `pills11`,
//! `pips11`): a token for every fighter, the mover's edged white, one standing on an edge square red and shaking; the
//! LV2, LV3 and LOW pills under each side (squads and one on one) or under each fighter (mixed pairs and Free For
//! All); one row with every fighter's token in a Free For All (its turn and beat dots in the names' row, no VS);
//! round dots by the token in a one on one; a fallen fighter's token
//! shattering into an empty socket; the eight beat dots of the turn (the fifth, the one, red); at the K.O. the losing
//! half cracking off and falling (in a Free For All the whole row but the winner's token). The bar has no K.O. of its
//! own: the LED wall carries it (KO1, KO2). The bar is the play's: the line-up card shows everyone by itself, so the bar
//! slides in as the fighters leave the card, and out as the camera closes in on the winners ([`TopBar::shown`]).
//!
//! Every word is filed in the draw log while it stands still, inside the safe zone, at least as big as boxing's
//! smallest HUD words (the font at scale 1 with an ink edge): the tokens are what the bar is read by, so the names and
//! the pills' words stay small round them, each row clear of the next and of the bar's edges. The bar's plate runs from just above the safe zone's top to [`TOP_BAR`].

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::stage::Stage;

use super::banner::TOP_BAR;
use super::festival;
use super::fighters::{Fighters, seg};
use super::neon::{Plate, contrast, cooling, dimmed, halo, legible, pip, tube};
use super::pen::{Pen, Rgba, View, mix};
use super::places::Places;
use crate::bold::opening::{mask, width};
use crate::bold::px::{Surface, disc, ring, rnd};
use crate::boxlook::{BallArt, BallOn, Kit, MAX_BALLS};
use crate::camera::V3;
use crate::config::{SAFE, W};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::look::Look;
use crate::ui::{DrawLog, Kind};

/// The bar's top, the safe zone's: its lit edge is that row.
pub(super) const BAR_TOP: f64 = SAFE.1 as f64;
/// The bar's height.
const BAR_H: f64 = TOP_BAR - BAR_TOP;
/// The bar's middle, up and down.
const BAR_MID: f64 = BAR_TOP + BAR_H / 2.0;
/// The top of the names' row (words at scale 1), and of the turn's big number in it (scale 2).
const NAME_Y: f64 = 99.0;
const TURN_Y: f64 = 99.0;
/// The names' row's middle, where a Free For All's beat dots are.
const NAME_MID: f64 = NAME_Y + 3.5;
/// The widest a side's name is on the bar: room beside the turn in the middle.
const NAME_W: i32 = 119;
/// Where a side's name starts, from its side of the frame.
const NAME_X: f64 = 22.0;
/// The gap between a turn's small TURN and its big number.
const TURN_GAP: i32 = 3;
/// The middle of the tokens' row, where the beat dots are too: the mover's ring round a token clear of the names (to
/// y 107) and the pills (from [`PILL_Y`]).
const TOKEN_Y: f64 = 121.5;
/// A token's radius (where a side has more than three, [`TOKEN_R4`]), and how much bigger the mover's is.
const TOKEN_R: f64 = 9.8;
const TOKEN_R4: f64 = 8.8;
const MOVER_GROWS: f64 = 1.05;
/// The mover's white edge round its token: its radius, in its ball's, and its width.
const MOVER_RING: f64 = 1.2;
const MOVER_W: f64 = 1.8;
/// From one of a side's tokens to the next (where it has more than three, [`TOKEN_STEP4`]), and its first token's middle
/// from its side's end.
const TOKEN_X: f64 = 34.0;
const TOKEN_STEP: f64 = 29.0;
const TOKEN_STEP4: f64 = 25.0;
/// The top of the pills' plates, and a plate's height: scale 1 words (7 pixels) with two pixels above and below, well
/// off the bar's foot.
pub(super) const PILL_Y: f64 = 137.0;
const PILL_H: f64 = 11.0;
/// A worded pill's (LV2, LV3, LOW) width and the step between pills; a one-letter pill's. Both keep their words
/// apart, and a Free For All's or a pair's sets far apart.
const PILL_W: f64 = 25.0;
const PILL_STEP: f64 = 29.0;
const SMALL_W: f64 = 11.0;
const SMALL_STEP: f64 = 14.0;
/// How far the light round a token reaches, the mover's white and the edge's red: short of the names and the pills.
const TOKEN_GLOW: f64 = 3.0;
/// How far a lit pill's pop stands out from its plate's sides at most.
const POP_OUT: f64 = 6.0;
/// How a pill's plate is tinted while locked: its side's colour, faint, under letters just light enough to read
/// ([`LIT_CONTRAST`]).
const LOCKED_TINT: f64 = 0.12;
/// A lit one-letter pill's plate: the bar's dark tinted this far towards its side's colour at most ([`lit_plate`]),
/// under a white letter.
const LIT_TINT: f64 = 0.55;
/// How far a lit one-letter pill's white letter stands out from its plate at least: WCAG's 4.5 to 1 ([`contrast`]).
const LIT_CONTRAST: f64 = 4.5;
/// How far a word in a side's colour stands out from its dark edge at least.
pub(super) const READS: f64 = 5.0;
/// A worded set's first pill's middle from its side's end of the bar.
const PILL_X: f64 = TOKEN_X;
/// Where a Free For All's tokens run: from the first's middle to the last's, at most this far apart (a set of
/// one-letter pills under the ends' tokens stays inside the safe zone).
const FFA_X: (f64, f64) = (42.0, 318.0);
const FFA_STEP: f64 = 70.0;
/// A mixed pair's tokens: the first's middle from its side's end, and the step to the second's.
const PAIR_X: f64 = 42.0;
const PAIR_STEP: f64 = 56.0;

/// The bar's dark (the kit's `#0c0a12`).
pub(super) const BAR_BG: V3 = [12.0, 10.0, 18.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
/// The dark ink of the screen's words.
pub(super) const INK: V3 = [21.0, 15.0, 34.0];
/// The K.O.'s gold.
pub(super) const GOLD: V3 = [255.0, 214.0, 96.0];
/// VS on the bar and the card (the kit's `#ffd63c`).
pub(super) const VS_GOLD: V3 = [255.0, 214.0, 60.0];
/// The red of the one, a token on an edge, the stamp.
pub(super) const RED: V3 = [255.0, 59.0, 59.0];
/// The bar's dark at its top and at its foot, and how much of the LED wall behind it it covers.
pub(super) const PLATE: (V3, V3) = ([26.0, 20.0, 44.0], [9.0, 7.0, 16.0]);
const BAR_COVER: f64 = 0.86;
/// How far in from the frame's sides the bar's plate stands, and its corners' radius.
const BAR_X: f64 = 6.0;
const BAR_R: f64 = 7.0;
/// The edge of what is spent or empty.
const USED_EDGE: V3 = [74.0, 72.0, 88.0];
/// A spent pill: a dark socket with a small unlit word in it.
const USED: V3 = [9.0, 7.0, 14.0];
const USED_TEXT: V3 = [130.0, 126.0, 148.0];
/// An empty socket.
const SOCKET: V3 = [7.0, 6.0, 12.0];

/// Where a piece of text is held: its left end, its middle or its right end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Centre,
    Right,
}

/// A token's ring round its ball of radius `r`: its middle and its width, in the ball's radius.
pub(super) const TOKEN_RING: (f64, f64) = (1.17, 0.2);

/// What a fighter is drawn with on the screen, by fighter.
pub struct Paint<'a> {
    /// Each fighter's colour.
    pub colors: &'a [V3],
    /// Each fighter's ring's colour.
    pub rings: &'a [V3],
    /// The look kit that draws the glass balls, its art in fighter order; `None`: plain discs.
    pub kit: Option<&'a Kit>,
    /// How each fighter's instrument stands in its ball.
    pub stands: &'a [InBall],
}

/// How an instrument stands in its ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InBall {
    /// Its yaw at rest and how far the stage's ball swings it, degrees.
    pub yaw: (f64, f64),
    /// The look kit's art of its ball on a card: its own, or the one drawn from its model ([`InBall::of`]).
    pub big: usize,
}

/// A ball whose instrument is drawn from its model at every size and turn: a look with this glass and this size of
/// the instrument, and no sprite of its own.
struct FromModel {
    glass: V3,
    sprite_k: f64,
}

impl Look for FromModel {
    fn glass(&self) -> V3 {
        self.glass
    }

    fn sprite_k(&self) -> f64 {
        self.sprite_k
    }
}

impl InBall {
    /// How the instrument of each of `balls` stands in its ball, `most` the largest radius one is ever drawn for. A
    /// look that draws its own sprite no larger than some size (TRUMPET's, 19 pixels, always side on) would stand small
    /// in a card's ball, so `balls` gains one more, the same but drawn from the model, if the look kit has room for it
    /// (where eight fight it has none, and their balls on the card are small enough).
    pub fn of(balls: &mut Vec<BallArt>, most: u32) -> Vec<InBall> {
        let mut more: Vec<(usize, BallArt)> = Vec::new();
        let mut stands = Vec::new();
        for (f, art) in balls.iter().enumerate() {
            let (rest, swing, roll) = art.view;
            let own = art.look.sprite(most, rest, roll);
            let still = own.is_some() && own == art.look.sprite(most, rest + 30.0, roll);
            let mut big = f;
            if own.is_some_and(|s| s.w < most as usize) {
                let same = more.iter().find(|(_, o)| o.color == art.color && o.mesh == art.mesh);
                if let Some(&(i, _)) = same {
                    big = i;
                } else if balls.len() + more.len() < MAX_BALLS {
                    big = balls.len() + more.len();
                    let look = Box::new(FromModel {
                        glass: art.look.glass(),
                        sprite_k: art.look.sprite_k(),
                    });
                    let mesh = art.mesh.clone();
                    more.push((big, BallArt { look, mesh, ..*art }));
                }
            }
            stands.push(InBall {
                yaw: (rest, if still { 0.0 } else { swing }),
                big,
            });
        }
        balls.extend(more.into_iter().map(|(_, art)| art));
        stands
    }
}

impl Paint<'_> {
    /// Fighter `f`'s yaw at rest and its swing, degrees.
    pub(super) fn yaw(&self, f: usize) -> (f64, f64) {
        self.stands.get(f).map_or((0.0, 0.0), |s| s.yaw)
    }

    fn color(&self, f: usize) -> V3 {
        self.colors.get(f).copied().unwrap_or([200.0; 3])
    }

    pub(super) fn ring(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
    }

    /// Fighter `f`'s ball at `c`, radius `r`, in `a`, in its side's glowing ring, on the screen through `pen`.
    pub(super) fn ball(&self, pen: &mut Pen, f: usize, c: (f64, f64), r: f64, a: f64) {
        let (at, rp) = (pen.view().at(c), r * pen.view().z);
        pen.raw(|s| {
            self.glow_ring(s, f, at, rp, a);
            match self.kit {
                Some(kit) => glass(s, kit, f, at, rp, a),
                None => disc(s, at, rp, self.color(f), a),
            }
        });
    }

    /// Fighter `f`'s ball at `at`, radius `r`, on the finished picture `img`, its instrument turned to `yaw` degrees,
    /// its ring in `ring` (1 whole, 0 none) and all of it in `a`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn big_ball(&self, img: &mut Rgb8, f: usize, at: (f64, f64), r: f64, yaw: f64, ring: f64, a: f64) {
        self.glow_ring(img, f, at, r, ring * a);
        match self.kit {
            Some(kit) => {
                let look = BallOn {
                    yaw: Some(yaw),
                    alpha: a,
                    ..BallOn::default()
                };
                kit.ball_on(img, self.stands.get(f).map_or(f, |s| s.big), at, r, &look);
            }
            None => disc(img, at, r, self.color(f), a),
        }
    }

    /// The ring of fighter `f`'s side round a ball of radius `r` at `c`: a lit tube on a dark edge, glowing.
    fn glow_ring(&self, s: &mut dyn Surface, f: usize, c: (f64, f64), r: f64, a: f64) {
        let col = self.ring(f);
        halo(s, c, r * RING_FAR, 0.3 * r + 2.5, col, 0.6 * a);
        disc(s, c, r * 1.32, INK, a);
        ring(s, c, r * TOKEN_RING.0, r * TOKEN_RING.1, col, a);
        if r >= 14.0 {
            ring(s, c, r * 1.17, r * 0.06, tube(col), a);
        }
    }
}

/// Where a ball's ring ends, in its radius.
const RING_FAR: f64 = TOKEN_RING.0 + TOKEN_RING.1 / 2.0;

/// Fighter `f`'s glass ball from the look kit on any picture `s`, in `a`.
fn glass(s: &mut dyn Surface, kit: &Kit, f: usize, at: (f64, f64), r: f64, a: f64) {
    if a <= 0.0 {
        return;
    }
    if let Some((x0, y0, ball)) = cut_out(kit, f, at, r, &BallOn::default()) {
        lay(s, &ball, x0, y0, a);
    }
}

/// Lays the picture `ball` (RGBA) on `s` with its top left at `(x0, y0)`, in `a`.
fn lay(s: &mut dyn Surface, ball: &Img<u8>, x0: i32, y0: i32, a: f64) {
    for y in 0..ball.h {
        for x in 0..ball.w {
            let p = ball.px(x, y);
            if p[3] > 0 {
                let col = [0, 1, 2].map(|c| f64::from(p[c]));
                s.mix(x0 + x as i32, y0 + y as i32, col, f64::from(p[3]) / 255.0 * a);
            }
        }
    }
}

/// Fighter `f`'s glass ball from the look kit on a picture of its own (RGBA), and where that one's top left is: drawn
/// over black and over white, so what of it covers and what shows through are known.
pub(super) fn cut_out(kit: &Kit, f: usize, at: (f64, f64), r: f64, look: &BallOn) -> Option<(i32, i32, Img<u8>)> {
    if !(r > 0.5 && at.0.is_finite() && at.1.is_finite()) {
        return None;
    }
    let half = r.ceil() as i32 + 3;
    let (x0, y0) = (at.0.floor() as i32 - half, at.1.floor() as i32 - half);
    let n = (2 * half + 1) as usize;
    let c = (at.0 - f64::from(x0), at.1 - f64::from(y0));
    let on = [0u8, 255].map(|v| {
        let mut img: Rgb8 = Img::filled(n, n, &[v; 3]);
        kit.ball_on(&mut img, f, c, r, look);
        img
    });
    let mut out: Img<u8> = Img::new(n, n, 4);
    for y in 0..n {
        for x in 0..n {
            let (b, w) = (on[0].px(x, y), on[1].px(x, y));
            let cover = 1.0 - (0..3).map(|k| f64::from(w[k]) - f64::from(b[k])).sum::<f64>() / 765.0;
            if cover > 0.004 {
                let col: V3 = std::array::from_fn(|k| (f64::from(b[k]) / cover).min(255.0));
                out.px_mut(x, y)
                    .copy_from_slice(&[col[0], col[1], col[2], cover * 255.0].map(|v| v.round() as u8));
            }
        }
    }
    Some((x0, y0, out))
}

/// The set pixels of `m` in `col`, its top left at `(x, y)`; `shaded`: lit at their top, darker at their foot.
fn put(s: &mut dyn Surface, m: &Img<u8>, x: i32, y: i32, col: V3, shaded: bool, a: f64) {
    for my in 0..m.h {
        let v = (my as f64 + 0.5) / m.h as f64;
        let col = match shaded {
            true if v < 0.5 => mix(col, WHITE, 0.5 * (1.0 - 2.0 * v)),
            true => mix(col, INK, 0.28 * (2.0 * v - 1.0)),
            false => col,
        };
        for (mx, &on) in m.row(my).iter().enumerate() {
            if on != 0 {
                s.mix(x + mx as i32, y + my as i32, col, a);
            }
        }
    }
}

/// Writes `text` (the pixel font, with `@` and `_`) at `scale`, its top at `y` and held at `x` by `align`, in `col`
/// over a one-pixel `ink` edge (and its shadow) when given, through `pen` (whose view is the screen, or a layer of it).
/// Its box on the screen, the edge in it.
#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    pen: &mut Pen,
    text: &str,
    scale: u32,
    (x, y): (f64, f64),
    align: Align,
    col: V3,
    ink: Option<V3>,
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
    let y0 = y.round();
    let (lx, ly) = pen.view().at((x0, y0));
    let (lx, ly) = (lx.round() as i32, ly.round() as i32);
    pen.raw(|s| {
        if let Some(ink) = ink {
            let edge = font::dilate(&m, 1);
            put(s, &edge, lx - 1, ly, ink, false, 0.7 * a);
            put(s, &edge, lx - 1, ly - 1, ink, false, a);
        }
        put(s, &m, lx, ly, col, ink.is_some() && scale >= 2, a);
    });
    let e = i32::from(ink.is_some());
    let (x0, y0) = (x0 as i32, y0 as i32);
    [x0 - e, y0 - e, x0 + m.w as i32 + e, y0 + m.h as i32 + e]
}

/// Files the box `b` of the words `info` in `log`, when there is a log.
pub(super) fn note(log: Option<&mut DrawLog>, b: [i32; 4], info: &str) {
    if let Some(log) = log {
        log.note(b[0], b[1], b[2], b[3], Kind::Label, info);
    }
}

/// `u` eased out.
pub(super) fn ease_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

/// `u` eased in and out.
pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Up and back down as `u` runs from 0 to 1.
pub(super) fn bump(u: f64) -> f64 {
    dmath::sin(u.clamp(0.0, 1.0) * dmath::PI)
}

/// The screen as a view: the frame's own pixels.
pub(super) fn screen() -> View {
    View::frame(W as f64 / 2.0, crate::config::H as f64 / 2.0, 1.0)
}

/// `name` for many of it: FLUTES, BASSES, SAXES.
fn plural(name: &str) -> String {
    if ["S", "X", "CH", "SH"].iter().any(|e| name.ends_with(e)) {
        format!("{name}ES")
    } else {
        format!("{name}S")
    }
}

/// What the screen calls side `side` of `m`, with the fighters' `names`: a squad's instrument for many, a one on
/// one's or a Free For All's fighter, a mixed pair's two names.
pub(super) fn side_name(m: &Match, names: &[String], side: u8) -> String {
    let of: Vec<&str> = m
        .fighters
        .iter()
        .enumerate()
        .filter(|(_, f)| f.side == side)
        .map(|(i, f)| names.get(i).map_or(f.name.as_str(), String::as_str))
        .collect();
    match (m.kind, of.as_slice()) {
        (_, []) => String::new(),
        (MatchKind::Squads, [one, ..]) => plural(one),
        (_, [one]) => one.to_string(),
        (_, many) => many.join(" + "),
    }
}

/// `text` cut to at most `avail` pixels wide at `scale`.
pub(super) fn cut_to(text: &str, avail: i32, scale: u32) -> String {
    let mut out: String = text.to_string();
    while width(&out, scale) > avail && out.chars().count() > 1 {
        out.pop();
    }
    out.trim_end().to_string()
}

/// One set of specials and where its pills stand.
#[derive(Clone, Debug, PartialEq)]
struct PillSet {
    /// The fighter holding it.
    holder: usize,
    /// Its side.
    side: u8,
    /// The pills' middles, LV2, LV3 and LOW.
    xs: [f64; 3],
    /// A pill's width.
    w: f64,
    /// Whether the pills are small, one letter each (under a fighter), or say LV2, LV3 and LOW (under a side).
    small: bool,
}

/// A pill's state.
const LOCKED: u8 = 0;
const LIT: u8 = 1;
const FIRED: u8 = 2;

/// A turn as the bar shows it.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    t_start: f64,
    t_end: f64,
    n: u32,
    mover: Option<usize>,
    /// The round a round card opens.
    card: Option<u8>,
}

/// The top bar over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct TopBar {
    kind: MatchKind,
    stage: Stage,
    bar: f64,
    beat: f64,
    /// When the bar leaves: as the camera closes in on the winners, or as the last bar starts.
    leaves: f64,
    t_ko: Option<f64>,
    winner: Option<u8>,
    /// Each fighter's side and its token's middle across.
    sides: Vec<u8>,
    xs: Vec<f64>,
    /// Each side's name (two sides).
    names: Vec<String>,
    pills: Vec<PillSet>,
    /// Pill changes in time order: when, which set, which pill, its new state.
    pill_log: Vec<(f64, usize, usize, u8)>,
    /// Each dive's landing: who, when the record has it, and when it is seen ([`Fighters::lands_shown`]).
    outs: Vec<(usize, f64, f64)>,
    turns: Vec<Mark>,
    /// A one on one's rounds won: when, by which side.
    rounds: Vec<(f64, u8)>,
}

/// The pill that `level` is.
fn slot_of(level: Level) -> usize {
    match level {
        Level::Lv2 => 0,
        Level::Lv3 => 1,
        Level::Low => 2,
    }
}

/// Whether a side has so many fighters (more than three) that their tokens stand closer.
fn crowded(sides: &[u8]) -> bool {
    (0..2u8).any(|s| sides.iter().filter(|&&x| x == s).count() > 3)
}

/// When the bar leaves in `m`, whose K.O. is seen at `ko`: as its losing half breaks, so the K.O. has the wall behind it to
/// itself; at the latest as the last bar starts.
fn leaves_at(m: &Match, ko: Option<f64>) -> f64 {
    let bar = m.clock.bar;
    let last = (f64::from(m.clock.bars) - 1.0) * bar;
    let (Some(seen), Some(_)) = (ko, m.winner) else {
        return last;
    };
    (seen + STANDS_ON).min(last)
}

impl TopBar {
    /// The top bar of the recorded match `m`, with the fighters' `names` as the video writes them; `fighters`
    /// says when each dive is seen to land.
    pub fn new(m: &Match, names: &[String], fighters: &Fighters) -> TopBar {
        let ffa = m.kind == MatchKind::FreeForAll;
        let nf = m.fighters.len();
        let sides: Vec<u8> = m.fighters.iter().map(|f| f.side).collect();
        // the tokens: each side's from its own end; a Free For All's in one row, in its turn order, evenly across
        let mut xs = vec![0.0; nf];
        if ffa {
            let row: Vec<usize> = m
                .order
                .iter()
                .filter_map(|&s| sides.iter().position(|&x| x == s))
                .collect();
            let k = row.len().max(1) as f64;
            let step = ((FFA_X.1 - FFA_X.0) / (k - 1.0).max(1.0)).min(FFA_STEP);
            for (i, &f) in row.iter().enumerate() {
                xs[f] = W as f64 / 2.0 + (i as f64 - (k - 1.0) / 2.0) * step;
            }
        } else {
            for side in 0..2u8 {
                let (first, step) = match m.kind {
                    MatchKind::Pairs => (PAIR_X, PAIR_STEP),
                    _ if crowded(&sides) => (TOKEN_X, TOKEN_STEP4),
                    _ => (TOKEN_X, TOKEN_STEP),
                };
                let own: Vec<usize> = (0..nf).filter(|&f| sides[f] == side).collect();
                for (i, &f) in own.iter().enumerate() {
                    // (a right-hand pair stands as its name over it reads)
                    let i = if m.kind == MatchKind::Pairs && side == 1 {
                        own.len() - 1 - i
                    } else {
                        i
                    };
                    let x = first + step * i as f64;
                    xs[f] = if side == 0 { x } else { W as f64 - x };
                }
            }
        }
        // the sets of specials: a squad's with its first fighter, every other fighter its own
        let holders: Vec<usize> = (0..nf)
            .filter(|&f| m.kind != MatchKind::Squads || f == 0 || sides[f - 1] != sides[f])
            .collect();
        let under_fighter = matches!(m.kind, MatchKind::Pairs | MatchKind::FreeForAll);
        let pills: Vec<PillSet> = holders
            .iter()
            .map(|&h| {
                if under_fighter {
                    let x = xs[h];
                    PillSet {
                        holder: h,
                        side: sides[h],
                        xs: [x - SMALL_STEP, x, x + SMALL_STEP],
                        w: SMALL_W,
                        small: true,
                    }
                } else {
                    // LV2, LV3, LOW from left to right on both sides
                    let at = |i: f64| {
                        if sides[h] == 0 {
                            PILL_X + PILL_STEP * i
                        } else {
                            W as f64 - PILL_X - PILL_STEP * (2.0 - i)
                        }
                    };
                    PillSet {
                        holder: h,
                        side: sides[h],
                        xs: [at(0.0), at(1.0), at(2.0)],
                        w: PILL_W,
                        small: false,
                    }
                }
            })
            .collect();
        let pill_log = pill_log(m, &pills);
        let outs = m
            .turns
            .iter()
            .flat_map(|t| t.outs.iter().map(|o| (o.who, o.t, fighters.lands_shown(o.who, o.t))))
            .collect();
        let turns = m
            .turns
            .iter()
            .map(|t| Mark {
                t_start: t.t_start,
                t_end: t.t_end,
                n: t.n,
                mover: t.mover,
                card: match t.play {
                    TurnPlay::RoundCard { round, .. } => Some(round),
                    _ => None,
                },
            })
            .collect();
        // a one on one's rounds: each ends with the last dive before its round card, the last with the K.O.
        let mut ends: Vec<f64> = m
            .turns
            .iter()
            .filter(|t| matches!(t.play, TurnPlay::RoundCard { .. }))
            .map(|card| {
                m.turns
                    .iter()
                    .flat_map(|t| &t.outs)
                    .filter(|o| o.t <= card.t_start)
                    .map(|o| fighters.lands_shown(o.who, o.t))
                    .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t))))
                    .unwrap_or(card.t_start)
            })
            .collect();
        let t_ko = fighters.ko_shown(m);
        ends.extend(t_ko);
        let rounds = ends.into_iter().zip(m.rounds.iter().copied()).collect();
        let bar = m.clock.bar;
        TopBar {
            kind: m.kind,
            stage: Stage { n: m.stage },
            bar,
            beat: bar / 4.0,
            leaves: leaves_at(m, t_ko),
            t_ko,
            winner: m.winner,
            sides,
            xs,
            names: (0..2).map(|s| side_name(m, names, s)).collect(),
            pills,
            pill_log,
            outs,
            turns,
            rounds,
        }
    }

    /// Fighter `f`'s token's middle across.
    #[cfg(test)]
    pub(super) fn token_x(&self, f: usize) -> f64 {
        self.xs[f]
    }

    /// How far the bar has slid in at `t`, 0 out of the frame, 1 in its place: in over the last beat before turn 1 starts,
    /// out from when it leaves.
    pub(super) fn shown(&self, t: f64) -> f64 {
        let come = ease_out(seg(t, self.bar - 0.9 * self.beat, self.bar - 0.2 * self.beat));
        come * (1.0 - ease(seg(t, self.leaves, self.leaves + SLIDE_OUT)))
    }

    /// The bar at `t` on the frame `img`, its words filed in `log` while it stands still; `places` says where each fighter
    /// stands.
    pub fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, places: &Places, paint: &Paint) {
        let u = self.shown(t);
        if u >= 1.0 {
            self.draw_at(img, Some(log), t, places, paint);
        } else if u > 0.0 {
            // it slides as turn 1 begins with it, or as the winners stand on it
            let mut layer: Img<u8> = Img::new(W, BAR_H as usize + 2, 4);
            let view = bar_layer(W as f64 / 2.0, W);
            let mut on = Rgba(&mut layer);
            let mut pen = Pen::new(&mut on, view);
            self.paint_standing(&mut pen, None, t.max(self.bar), places, paint);
            let dy = -(1.0 - u) * (TOP_BAR + 10.0);
            Pen::new(img, screen()).sprite(
                (W as f64 / 2.0, BAR_MID + dy),
                W as f64 / 2.0,
                &layer,
                0.0,
                1.0,
                1.0,
                1.0,
            );
            self.draw_broken(img, t, places, paint);
        }
    }

    /// What stands of the bar at `t` through `pen`: all of it, from the K.O. on the winners' half, or in a Free For All
    /// the winner's token on a plate of its own.
    fn paint_standing(&self, pen: &mut Pen, mut log: Option<&mut DrawLog>, t: f64, places: &Places, paint: &Paint) {
        let over = self.t_ko.is_some_and(|k| t >= k) && self.winner.is_some();
        let ffa = self.kind == MatchKind::FreeForAll;
        for half in 0..2u8 {
            if !over || (!ffa && Some(half) == self.winner) {
                self.paint_half(pen, log.as_deref_mut(), t, places, paint, half, None);
            }
        }
        if let Some(f) = self.winner_token(t) {
            let x = self.xs[f];
            let col = paint.ring(f);
            plate(
                pen,
                &Plate {
                    bx: (x - 27.0, TOKEN_Y - 18.0, x + 27.0, TOP_BAR),
                    r: BAR_R,
                    fill: PLATE,
                    cover: BAR_COVER,
                    edge: (col, col),
                    line: 1.0,
                    glow: (0.9, 9.0),
                },
                1.0,
                (0.0, W as f64),
            );
            self.paint_token(pen, f, t, places, paint);
            if let Some(i) = self.pills.iter().position(|p| p.holder == f) {
                self.paint_pills(pen, log.as_deref_mut(), t, i, paint);
            }
        }
        self.paint_centre(pen, log, t, paint);
    }

    /// The fighter whose token stays as the rest of a Free For All's row breaks off at the K.O., from then on.
    fn winner_token(&self, t: f64) -> Option<usize> {
        if self.kind != MatchKind::FreeForAll || self.t_ko.is_none_or(|k| t < k) {
            return None;
        }
        self.winner.and_then(|w| self.sides.iter().position(|&s| s == w))
    }

    /// The bar as it stands at `t`, with the K.O.'s break.
    fn draw_at(&self, img: &mut Rgb8, log: Option<&mut DrawLog>, t: f64, places: &Places, paint: &Paint) {
        let over = self.t_ko.is_some_and(|k| t >= k) && self.winner.is_some();
        if over && self.kind == MatchKind::FreeForAll {
            // (a Free For All's winner's token stands before the row that breaks)
            self.draw_broken(img, t, places, paint);
        }
        self.paint_standing(&mut Pen::new(img, screen()), log, t, places, paint);
        if over && self.kind != MatchKind::FreeForAll {
            self.draw_broken(img, t, places, paint);
        }
    }

    /// What breaks off the bar at the K.O. as at `t`, falling: the losers' half, or in a Free For All both.
    fn draw_broken(&self, img: &mut Rgb8, t: f64, places: &Places, paint: &Paint) {
        let ko_age = self
            .t_ko
            .filter(|_| self.winner.is_some())
            .map(|k| t - k)
            .filter(|&a| a >= 0.0);
        let ffa = self.kind == MatchKind::FreeForAll;
        let winner_token = self.winner_token(t);
        let mut broken = Vec::new();
        for half in 0..2u8 {
            // does this half break off?
            let Some(age) = ko_age.filter(|_| ffa || Some(half) != self.winner) else {
                continue;
            };
            if age >= PIECES_GONE {
                continue;
            }
            let mut layer: Img<u8> = Img::new(W / 2, BAR_H as usize + 2, 4);
            let mut surface = Rgba(&mut layer);
            let cx = W as f64 * if half == 0 { 0.25 } else { 0.75 };
            let mut pen = Pen::new(&mut surface, bar_layer(cx, W / 2));
            self.paint_half(&mut pen, None, t, places, paint, half, winner_token);
            broken.push((half, age, layer));
        }
        for (half, age, layer) in &broken {
            fall_apart(img, *half, *age, layer);
        }
        if let Some(age) = ko_age.filter(|_| !broken.is_empty()) {
            crack(img, age);
        }
    }

    /// One half of the bar as at `t` (0 the left), but `skip`'s token: its dark, its name, its tokens and pills.
    #[allow(clippy::too_many_arguments)]
    fn paint_half(
        &self,
        pen: &mut Pen,
        mut log: Option<&mut DrawLog>,
        t: f64,
        places: &Places,
        paint: &Paint,
        half: u8,
        skip: Option<usize>,
    ) {
        let left = half == 0;
        let of = |side: u8, other: V3| match self.kind {
            MatchKind::FreeForAll => other,
            _ => self
                .sides
                .iter()
                .position(|&s| s == side)
                .map_or(other, |f| paint.ring(f)),
        };
        let mid = W as f64 / 2.0;
        // the half that stands at the K.O. ends in a jagged edge where the other broke off
        let stands = if self.t_ko.is_some_and(|k| t >= k) && self.kind != MatchKind::FreeForAll {
            (mid - 12.0, mid + 12.0)
        } else {
            (mid, mid)
        };
        plate(
            pen,
            &Plate {
                bx: (BAR_X, BAR_TOP, W as f64 - BAR_X, TOP_BAR),
                r: BAR_R,
                fill: PLATE,
                cover: BAR_COVER,
                edge: (of(0, festival::LINE), of(1, festival::LINE2)),
                line: 1.0,
                glow: (0.9, 9.0),
            },
            1.0,
            if left { (0.0, stands.0) } else { (stands.1, W as f64) },
        );
        if self.t_ko.is_some_and(|k| t >= k) && self.kind != MatchKind::FreeForAll && self.winner == Some(half) {
            broken_edge(pen, left, of(half, WHITE));
        }
        for f in 0..self.sides.len() {
            if Some(f) == skip || (self.xs[f] < W as f64 / 2.0) != left {
                continue;
            }
            self.paint_token(pen, f, t, places, paint);
        }
        let (nx, align) = if left {
            (NAME_X, Align::Left)
        } else {
            (W as f64 - NAME_X, Align::Right)
        };
        if self.kind == MatchKind::FreeForAll {
            // the turn on the left while one is played (its beat dots in the middle), else the kind
            let text = if left {
                self.turn_at(t)
                    .filter(|m| m.card.is_none())
                    .map_or("FREE FOR ALL".to_string(), |m| format!("TURN {}", m.n))
            } else {
                let left = (0..self.sides.len()).filter(|&f| self.fell(f, t, places).is_none());
                format!("{} LEFT", left.count())
            };
            let b = write(pen, &text, 1, (nx, NAME_Y), align, WHITE, Some(INK), 1.0);
            note(log.as_deref_mut(), b, &text);
        } else {
            let side = half;
            let col = self
                .sides
                .iter()
                .position(|&s| s == side)
                .map_or(WHITE, |f| legible(paint.ring(f), INK, READS));
            let name = cut_to(&self.names[side as usize], NAME_W, 1);
            let b = write(pen, &name, 1, (nx, NAME_Y), align, col, Some(INK), 1.0);
            note(log.as_deref_mut(), b, &name);
            if self.kind == MatchKind::Duel {
                self.paint_round_dots(pen, t, side, col);
            }
        }
        for i in 0..self.pills.len() {
            let p = &self.pills[i];
            if Some(p.holder) == skip || (p.xs[1] < W as f64 / 2.0) != left {
                continue;
            }
            self.paint_pills(pen, log.as_deref_mut(), t, i, paint);
        }
    }

    /// A one on one's two round dots beside its side's token (the kit's `pips11`), lit for each round its side has
    /// won by `t`.
    fn paint_round_dots(&self, pen: &mut Pen, t: f64, side: u8, col: V3) {
        let won: Vec<f64> = self
            .rounds
            .iter()
            .filter(|&&(at, s)| s == side && at <= t)
            .map(|&(at, _)| at)
            .collect();
        let Some(token) = self.sides.iter().position(|&s| s == side).map(|f| self.xs[f]) else {
            return;
        };
        let y = TOKEN_Y;
        for i in 0..2 {
            let dx = 24.0 + 12.0 * i as f64;
            let x = if side == 0 { token + dx } else { token - dx };
            let on = i < won.len();
            let pop = if on && i == won.len() - 1 {
                bump(seg(t, won[i], won[i] + 0.5))
            } else {
                0.0
            };
            let lit = f64::from(u8::from(on));
            pen_raw(pen, (x, y), |s, c| {
                pip(s, c, 3.6 + 1.4 * pop, mix(col, WHITE, 0.8 * pop), lit);
            });
        }
    }

    /// The fighter at `t`: whose turn it is (with the mover's turn), before the K.O.
    fn turn_at(&self, t: f64) -> Option<&Mark> {
        if t < self.bar || self.t_ko.is_some_and(|k| t >= k) {
            return None;
        }
        self.turns.iter().find(|m| t >= m.t_start && t < m.t_end)
    }

    /// When fighter `f` was seen to land in the crowd, if it is out at `t`: one still flying is not.
    fn fell(&self, f: usize, t: f64, places: &Places) -> Option<f64> {
        if places.at(f, t).is_some() {
            return None;
        }
        let last = self.outs.iter().rfind(|o| o.0 == f && o.1 <= t);
        last.map(|o| o.2).filter(|&seen| seen <= t)
    }

    /// Fighter `f`'s token at `t`: its ball in its ring, edged white while it moves, red and shaking on an edge
    /// square; a fallen one's shattering into an empty socket.
    fn paint_token(&self, pen: &mut Pen, f: usize, t: f64, places: &Places, paint: &Paint) {
        let c = (self.xs[f], TOKEN_Y);
        let own = if crowded(&self.sides) && self.kind != MatchKind::FreeForAll {
            TOKEN_R4
        } else {
            TOKEN_R
        };
        if let Some(fell) = self.fell(f, t, places) {
            shatter(pen, c, own, t - fell, paint, f);
            return;
        }
        // (one on its way down is still in danger)
        let out = places.at(f, t).is_none_or(|sq| self.stage.is_edge(sq));
        let edge = t >= self.bar && self.t_ko.is_none_or(|k| t < k) && out;
        let dx = if edge { dmath::sin(t * 46.0) * 1.3 } else { 0.0 };
        let mover = self.turn_at(t).and_then(|m| m.mover) == Some(f);
        let r = if mover { own * MOVER_GROWS } else { own };
        let at = (c.0 + dx, c.1);
        if edge {
            let red = Paint {
                rings: &vec![RED; self.sides.len()],
                ..*paint
            };
            let beat = 0.55 + 0.45 * dmath::sin(t * 6.0).abs();
            pen_raw(pen, at, |s, c| halo(s, c, 1.27 * r, TOKEN_GLOW, RED, beat));
            red.ball(pen, f, at, r, 1.0);
        } else {
            paint.ball(pen, f, at, r, 1.0);
        }
        if mover {
            pen_raw(pen, at, |s, c| {
                halo(s, c, MOVER_RING * r + MOVER_W / 2.0, TOKEN_GLOW, WHITE, 0.55);
                ring(s, c, MOVER_RING * r, MOVER_W, WHITE, 1.0);
            });
        }
    }

    /// The bar's middle at `t`: TURN and its eight beat dots during a turn (the one
    /// red), nothing during a round card nor from the K.O. on.
    fn paint_centre(&self, pen: &mut Pen, log: Option<&mut DrawLog>, t: f64, paint: &Paint) {
        let cx = W as f64 / 2.0;
        // from the K.O. the LED wall carries the K.O. (KO1, KO2): the bar's middle stays empty
        if self.t_ko.is_some_and(|k| t >= k) {
            return;
        }
        let ffa = self.kind == MatchKind::FreeForAll;
        let Some(turn) = self.turns.iter().find(|m| t >= m.t_start && t < m.t_end) else {
            return;
        };
        // (the round card under the bar names the round)
        if turn.card.is_some() {
            return;
        }
        // a Free For All's turn stands on the left of the names' row, its beat dots in the middle of it
        let dots_y = if ffa {
            NAME_MID
        } else {
            // TURN small and its number big, so the sides' names keep clear of it (N6)
            let n = turn.n.to_string();
            let wide = f64::from(width("TURN", 1) + TURN_GAP + width(&n, 2));
            let x0 = (cx - wide / 2.0).round();
            let a = write(pen, "TURN", 1, (x0, TURN_Y + 7.0), Align::Left, WHITE, Some(INK), 1.0);
            let x1 = x0 + f64::from(width("TURN", 1) + TURN_GAP);
            let b = write(pen, &n, 2, (x1, TURN_Y), Align::Left, WHITE, Some(INK), 1.0);
            note(log, [a[0], b[1], b[2], b[3]], &format!("TURN {n}"));
            TOKEN_Y
        };
        let col = turn.mover.map_or(USED_EDGE, |f| paint.ring(f));
        let now = ((t - turn.t_start) / self.beat).floor() as i64;
        for i in 0..8 {
            let x = cx - 45.0 + 12.0 * i as f64 + if i >= 4 { 6.0 } else { 0.0 } - 3.0;
            let (on, one) = (i64::from(i) <= now, i == 4);
            // the beat that sounds is the brightest
            let lit = match (on, i64::from(i) == now) {
                (false, _) => 0.0,
                (true, false) => 0.72,
                (true, true) => 1.0,
            };
            let r = if one { 4.4 } else { 3.2 } + if lit == 1.0 { 0.7 } else { 0.0 };
            let col = if one { RED } else { col };
            pen_raw(pen, (x, dots_y), |s, c| {
                if one {
                    // the one is marked before it sounds
                    disc(s, c, r + 2.2, INK, 1.0);
                    ring(s, c, r + 1.2, 1.4, RED, 0.9);
                }
                pip(s, c, r, col, lit);
            });
        }
    }

    /// Pill `slot` of set `set` at `t`: its state and when it came to it.
    fn pill_at(&self, set: usize, slot: usize, t: f64) -> (u8, f64) {
        self.pill_log
            .iter()
            .rfind(|&&(at, s, k, _)| s == set && k == slot && at <= t)
            .map_or((LOCKED, f64::NEG_INFINITY), |&(at, _, _, st)| (st, at))
    }

    /// Pill `slot` of set `set` as it shows at `t`: one a fighter holds alone goes dark with it as it goes out.
    fn pill_shown(&self, set: usize, slot: usize, t: f64) -> (u8, f64) {
        let p = &self.pills[set];
        let gone = p.small && self.outs.iter().any(|&(who, _, at)| who == p.holder && at <= t);
        if gone {
            (FIRED, f64::NEG_INFINITY)
        } else {
            self.pill_at(set, slot, t)
        }
    }

    /// Set `set`'s three pills at `t`: dim in the side's colour while locked, glowing in it once lit (popping as they
    /// light; a one-letter pill white on a dark plate tinted in it, [`lit_plate`]), a dark socket with a word
    /// left once fired (as they fire they flash white-hot and cool through the side's colour).
    fn paint_pills(&self, pen: &mut Pen, mut log: Option<&mut DrawLog>, t: f64, set: usize, paint: &Paint) {
        let p = &self.pills[set];
        let words: [&str; 3] = if p.small {
            ["2", "3", "L"]
        } else {
            ["LV2", "LV3", "LOW"]
        };
        let ring = paint.ring(p.holder);
        for slot in 0..3 {
            let (st, at) = self.pill_shown(set, slot, t);
            let (x, w) = (p.xs[slot] - p.w / 2.0, p.w);
            let look = PillLook::of(st, ring, p.small);
            let pop = seg(t, at, at + 0.5);
            // a pill that has just lit glows further, and so does one that fires
            let extra = if st == LIT && at > 0.05 { 1.0 - pop } else { 0.0 };
            let fire = firing(st, at, t);
            let out = fire.round();
            let shot = cooling(ring, USED, fire);
            plate(
                pen,
                &Plate {
                    bx: (x - out, PILL_Y - out, x + w + out, PILL_Y + PILL_H + out),
                    r: 3.0,
                    fill: if fire > 0.0 { (shot, shot) } else { look.fill },
                    cover: 1.0,
                    edge: (ring, ring),
                    line: 0.0,
                    glow: (look.glow + 0.8 * extra + 1.6 * fire, 5.0 + 4.0 * extra.max(fire)),
                },
                1.0,
                (0.0, W as f64),
            );
            if extra > 0.0 {
                pop_bracket(pen, x, w, POP_OUT * pop, 1.0 - pop);
            }
        }
        // the words over all three plates, clear of the next one's glow
        for (slot, word) in words.iter().enumerate() {
            let (st, at) = self.pill_shown(set, slot, t);
            let look = PillLook::of(st, ring, p.small);
            // dark on the flash, gone once it has cooled
            let fire = firing(st, at, t);
            if st == FIRED && fire <= 0.0 {
                continue;
            }
            let (col, a) = if fire > 0.0 {
                (INK, (2.0 * fire).min(1.0))
            } else {
                (look.text, 1.0)
            };
            let y = PILL_Y + (PILL_H - 7.0) / 2.0;
            let b = write(pen, word, 1, (p.xs[slot], y), Align::Centre, col, None, a);
            note(log.as_deref_mut().filter(|_| fire <= 0.0), b, word);
        }
    }
}

/// How hot the flash of a pill in state `st` since `at` is at `t`: 1 as it fires, 0 when it has not or has cooled.
fn firing(st: u8, at: f64, t: f64) -> f64 {
    if st == FIRED { 1.0 - seg(t, at, at + 0.5) } else { 0.0 }
}

/// How a pill looks in one of its states: its plate, its glow (it has no edge line: the letters fill it), its word's
/// colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PillLook {
    fill: (V3, V3),
    glow: f64,
    text: V3,
}

impl PillLook {
    /// A pill in state `st` for the side colour `ring`; `small`: one letter.
    fn of(st: u8, ring: V3, small: bool) -> PillLook {
        match st {
            // a one-letter pill (and any in a side's colour too dark for dark ink) is a light letter on a darker plate
            // in every state: dark ink on its bright 12 px plate left the plate's light round the letter reading as
            // another ("3" as "B"); its plate is solid and dark enough for the white letter over anything under the bar
            // (Ruling 59)
            LIT if small || contrast(INK, ring) < LIT_CONTRAST => PillLook {
                fill: (lit_plate(ring), lit_plate(ring)),
                glow: 1.0,
                text: WHITE,
            },
            LIT => PillLook {
                fill: (mix(ring, WHITE, 0.4), ring),
                glow: 1.0,
                text: INK,
            },
            FIRED => PillLook {
                fill: (USED, USED),
                glow: 0.0,
                text: USED_TEXT,
            },
            _ => {
                let plate = mix(PLATE.1, ring, LOCKED_TINT).map(f64::round);
                PillLook {
                    fill: (plate, plate),
                    glow: 0.0,
                    text: dimmed(ring, plate, LIT_CONTRAST + 0.2),
                }
            }
        }
    }
}

/// A layer the size of the bar and `w` wide, the bar's column `cx` at its middle.
fn bar_layer(cx: f64, w: usize) -> View {
    View {
        cx,
        cy: BAR_MID,
        z: 1.0,
        w: w as f64,
        h: BAR_H + 2.0,
    }
}

/// `draw` on the picture under `pen`, given where the screen point `c` is on it.
fn pen_raw(pen: &mut Pen, c: (f64, f64), draw: impl FnOnce(&mut dyn Surface, (f64, f64))) {
    let c = pen.view().at(c);
    pen.raw(|s| draw(s, c));
}

/// The plate `p` (a box on the screen) through `pen` in `a`, its columns `xs` only and nothing under the bar's foot.
fn plate(pen: &mut Pen, p: &Plate, a: f64, xs: (f64, f64)) {
    let v = pen.view();
    let ((x0, y0), (x1, y1)) = (v.at((p.bx.0, p.bx.1)), v.at((p.bx.2, p.bx.3)));
    let (from, foot) = v.at((xs.0, TOP_BAR));
    let to = v.at((xs.1, 0.0)).0;
    pen.raw(|s| {
        let mut on = Within {
            s,
            xs: (from.round() as i32, to.round() as i32),
            foot: foot.round() as i32,
        };
        Plate {
            bx: (x0, y0, x1, y1),
            ..*p
        }
        .draw(&mut on, a);
    });
}

/// The jagged edge of the half of the bar that stands at the K.O. (`left`: the left one) in its side's colour `col`:
/// its glass out to where it broke, and a hot line along the break.
fn broken_edge(pen: &mut Pen, left: bool, col: V3) {
    let mid = W as f64 / 2.0;
    for i in 0..BAR_H as i32 {
        let y = BAR_TOP + f64::from(i);
        let out = (12.0 - 9.0 + jag(40, f64::from(i))).clamp(0.0, 12.0).round();
        let v = f64::from(i) / BAR_H;
        let sign = if left { 1.0 } else { -1.0 };
        let from = mid - 12.0 * sign;
        let to = from + out * sign;
        let glass = if i == 0 || i == BAR_H as i32 - 1 {
            tube(col)
        } else {
            mix(PLATE.0, PLATE.1, v)
        };
        pen.rect(from.min(to), y, out, 1.0, glass, BAR_COVER);
        let at = if left { to } else { to - 2.0 };
        pen.rect(at, y, 2.0, 1.0, mix(col, WHITE, 0.55), 1.0);
        pen_raw(pen, (to, y), |s, c| {
            for k in 1..7 {
                let g = 1.0 - f64::from(k) / 7.0;
                let x = c.0 as i32 + if left { 1 + k } else { -2 - k };
                s.add(x, c.1 as i32, col, 0.35 * g * g);
            }
        });
    }
}

/// The part of a surface in the columns `xs` above row `foot`: what is drawn elsewhere is left out.
struct Within<'a> {
    s: &'a mut dyn Surface,
    xs: (i32, i32),
    foot: i32,
}

impl Within<'_> {
    fn has(&self, x: i32, y: i32) -> bool {
        x >= self.xs.0 && x < self.xs.1 && y < self.foot
    }
}

impl Surface for Within<'_> {
    fn size(&self) -> (usize, usize) {
        self.s.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.has(x, y) {
            self.s.mix(x, y, col, a);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.has(x, y) {
            self.s.add(x, y, col, a);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.has(x, y) {
            self.s.dim(x, y, k);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.has(x, y) {
            self.s.grey(x, y, k);
        }
    }
}

/// How long the bar takes to slide out over the winners.
const SLIDE_OUT: f64 = 0.35;
/// How long the winners' half of the bar stands on after the K.O. before it goes.
const STANDS_ON: f64 = 0.3;
/// How many pieces a half of the bar breaks into at the K.O., and how long after it the last is gone.
const PIECES: usize = 5;
pub(super) const PIECES_GONE: f64 = 0.66;

/// How far the crack between two pieces stands out from its column at row `y` of the bar: a jagged line.
fn jag(k: usize, y: f64) -> f64 {
    let u = y / 11.0 + rnd(71, k as u64);
    let (i, v) = (u.floor(), u - u.floor());
    let at = |i: f64| 12.0 * (rnd(72 + k as u64, i as u64) - 0.5);
    at(i) + (at(i + 1.0) - at(i)) * v
}

/// Half `half` of the bar (0 the left; `layer` as it stood) `age` seconds after the K.O.: it jolts, breaks along
/// jagged lines, and its pieces fall one after another from the middle out, turning, each catching the light as it
/// goes, their broken edges white-hot at first.
fn fall_apart(img: &mut Rgb8, half: u8, age: f64, layer: &Img<u8>) {
    if age >= PIECES_GONE {
        return;
    }
    let (w, h) = (layer.w, layer.h);
    let step = w as f64 / PIECES as f64;
    // which piece a pixel is of, counted from the frame's middle outwards
    let piece = |x: usize, y: usize| {
        let from_mid = if half == 0 { w - 1 - x } else { x } as f64;
        (1..PIECES)
            .take_while(|&k| from_mid >= step * k as f64 + jag(k + 7 * usize::from(half), y as f64))
            .count()
    };
    let sign = if half == 0 { -1.0 } else { 1.0 };
    let x0 = if half == 0 { 0.0 } else { W as f64 / 2.0 };
    for k in (0..PIECES).rev() {
        let r = |n: u64| rnd(80 + n, k as u64 + 10 * u64::from(half));
        let go = 0.04 + 0.04 * k as f64 + 0.02 * r(0);
        let u = (age - go).max(0.0);
        let a = 1.0 - ((u - 0.27) / 0.17).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        // its own picture, its middle at the picture's middle
        let mid = step * (k as f64 + 0.5);
        let mid = if half == 0 { w as f64 - mid } else { mid };
        let pw = (step + 28.0).ceil() as usize;
        let left = (mid - pw as f64 / 2.0).round() as i32;
        let mut own: Img<u8> = Img::new(pw, h, 4);
        let hot = (1.0 - age / 0.5).max(0.0);
        // a turning plate flashes as its face meets the light
        let shine = 0.75 * bump((u - 0.05 - 0.05 * r(4)) / 0.2);
        for y in 0..h {
            for x in 0..pw {
                let lx = left + x as i32;
                if lx < 0 || lx >= w as i32 || piece(lx as usize, y) != k {
                    continue;
                }
                let lx = lx as usize;
                let p = layer.px(lx, y);
                if p[3] == 0 {
                    continue;
                }
                let broken = (lx > 0 && piece(lx - 1, y) != k) || (lx + 1 < w && piece(lx + 1, y) != k);
                let mut col = [0, 1, 2].map(|c| f64::from(p[c]));
                let band = 1.0 - ((x as f64 + 0.5 * y as f64) / pw as f64 - 0.6).abs() * 2.2;
                col = mix(col, WHITE, shine * band.max(0.0));
                let mut cover = p[3];
                if broken {
                    col = mix(mix(col, WHITE, 0.45), [255.0, 246.0, 214.0], hot);
                    cover = 255;
                }
                own.px_mut(x, y)
                    .copy_from_slice(&[col[0] as u8, col[1] as u8, col[2] as u8, cover]);
            }
        }
        // the jolt before it goes, then its fall under its weight
        let jolt = if age < go {
            1.6 * dmath::sin(age * 90.0 + k as f64 * 2.0) * (1.0 - age / go)
        } else {
            0.0
        };
        let at = (
            x0 + f64::from(left) + pw as f64 / 2.0 + sign * (10.0 + 46.0 * r(1)) * u,
            BAR_MID + jolt - 30.0 * u + 1100.0 * u * u,
        );
        let turn = sign * (0.9 + 1.8 * r(2)) * (u + 1.4 * u * u) * if r(3) < 0.3 { -1.0 } else { 1.0 };
        Pen::new(img, screen()).sprite(at, pw as f64 / 2.0, &own, turn, 1.0, 1.0, a);
    }
}

/// The crack that runs down the bar's middle at the K.O., `age` seconds after it: white-hot, throwing sparks that
/// fall.
fn crack(img: &mut Rgb8, age: f64) {
    let x0 = W as f64 / 2.0;
    let a = 1.0 - age / 0.4;
    if a > 0.0 {
        halo(img, (x0, BAR_MID), 1.0, 46.0, [255.0, 190.0, 80.0], 0.8 * a);
        let pts: Vec<(f64, f64)> = [(0.0, 0.0), (5.0, 12.0), (-4.0, 24.0), (4.0, 38.0), (-2.0, BAR_H)]
            .iter()
            .map(|&(x, y)| (x0 + x, BAR_TOP + y))
            .collect();
        let mut pen = Pen::new(img, screen());
        for w in pts.windows(2) {
            pen.line(w[0], w[1], 5.0 * a + 1.0, [255.0, 176.0, 64.0], a);
        }
        for w in pts.windows(2) {
            pen.line(w[0], w[1], 2.6 * a + 0.4, WHITE, a);
        }
    }
    for i in 0..34u64 {
        let life = 0.45 + 0.5 * rnd(90, i);
        if age >= life {
            continue;
        }
        let an = dmath::TAU * rnd(91, i);
        let v = 50.0 + 150.0 * rnd(92, i);
        let from = BAR_TOP + BAR_H * rnd(93, i);
        let at = |t: f64| {
            let t = t.max(0.0);
            (
                x0 + dmath::cos(an) * v * t,
                from + (dmath::sin(an) * v * 0.7 - 40.0) * t + 330.0 * t * t,
            )
        };
        let k = 1.0 - age / life;
        let col = if i % 3 == 0 { WHITE } else { [255.0, 196.0, 90.0] };
        let mut pen = Pen::new(img, screen());
        pen.line(at(age - 0.035), at(age), 1.0 + 0.9 * k, col, k.sqrt());
    }
}

/// A lit pill's pop: white brackets at the sides of its plate (`x` its left, `w` wide) standing `g` out from it,
/// no higher or lower than the plate, so it keeps off the tokens' row and on the bar ([`TOP_BAR`]).
fn pop_bracket(pen: &mut Pen, x: f64, w: f64, g: f64, a: f64) {
    const LW: f64 = 2.0;
    const TICK: f64 = 3.0;
    // the lines' round ends reach half their width past their ends, and a pixel of their soft edge
    let (top, foot) = (PILL_Y + LW / 2.0, PILL_Y + PILL_H - LW / 2.0 - 1.0);
    for (side, inward) in [(x - g, TICK), (x + w + g, -TICK)] {
        pen.line((side + inward, top), (side, top), LW, WHITE, a);
        pen.line((side, top), (side, foot), LW, WHITE, a);
        pen.line((side, foot), (side + inward, foot), LW, WHITE, a);
    }
}

/// The pills' changes over `m`: each lights when the record says it lit, and is fired on the one of the special
/// that used it (the mover's own set when it holds that level lit, else its side's set that does).
fn pill_log(m: &Match, sets: &[PillSet]) -> Vec<(f64, usize, usize, u8)> {
    // unlocks first at a time, then fires
    let mut happen: Vec<(f64, u8, usize, Level)> = m
        .unlocks
        .iter()
        .map(|u| (u.t, 0, u.holder, u.level))
        .chain(m.turns.iter().filter_map(|t| match (&t.play, t.mover) {
            (TurnPlay::Special { level, .. }, Some(f)) => Some((t.t_one, 1, f, *level)),
            _ => None,
        }))
        .collect();
    happen.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut lit = vec![[false; 3]; sets.len()];
    let mut out = Vec::new();
    for (t, what, f, level) in happen {
        let k = slot_of(level);
        if what == 0 {
            if let Some(i) = sets.iter().position(|s| s.holder == f) {
                lit[i][k] = true;
                out.push((t, i, k, LIT));
            }
            continue;
        }
        let side = m.fighters[f].side;
        let set = sets
            .iter()
            .position(|s| s.holder == f && lit_at(&lit, sets, s.holder, k))
            .or_else(|| (0..sets.len()).find(|&i| sets[i].side == side && lit[i][k]))
            .or_else(|| sets.iter().position(|s| s.holder == f))
            .or_else(|| sets.iter().position(|s| s.side == side));
        if let Some(i) = set {
            lit[i][k] = false;
            out.push((t, i, k, FIRED));
        }
    }
    out
}

/// Whether `holder`'s pill `k` is lit.
fn lit_at(lit: &[[bool; 3]], sets: &[PillSet], holder: usize, k: usize) -> bool {
    sets.iter().position(|s| s.holder == holder).is_some_and(|i| lit[i][k])
}

/// A fallen fighter's token `age` seconds after its dive landed, round `c`: it shows white for a moment, then
/// cracks into shards that fall away and leaves an empty socket (its ball's radius `r`).
fn shatter(pen: &mut Pen, c: (f64, f64), r: f64, age: f64, paint: &Paint, f: usize) {
    // an empty socket: dark, its rim lit from below, bits of glass left in it
    pen.disc(c, r + 1.8, mix(USED_EDGE, paint.ring(f), 0.35), 1.0);
    pen.disc((c.0, c.1 - 0.5), r + 0.6, SOCKET, 1.0);
    if age > 0.3 {
        let col = mix(paint.ring(f), SOCKET, 0.35);
        for (i, &(x, y, s)) in [(-4.5, 4.6, 2.6), (0.5, 6.2, 2.0), (4.6, 3.8, 2.8)].iter().enumerate() {
            let tri = [(x - s, y + 0.8), (x + 0.6 * s, y + 1.0), (x - 0.2 * s, y - s)];
            let tri = tri.map(|p| (c.0 + p.0, c.1 + p.1));
            pen.poly(&tri, if i == 1 { mix(col, WHITE, 0.5) } else { col }, 0.85);
        }
    }
    if !(0.0..0.75).contains(&age) {
        return;
    }
    if age < 0.06 {
        paint.ball(pen, f, c, r, 1.0);
        pen.ring(c, r + 3.0, 3.0, WHITE, 1.0);
        return;
    }
    let a = 1.0 - age / 0.75;
    let col = paint.ring(f);
    for i in 0..9u64 {
        let an = i as f64 * dmath::TAU / 9.0 + 0.4;
        let v = 30.0 + 22.0 * rnd(57, i);
        let at = (
            c.0 + dmath::cos(an) * v * age,
            c.1 + dmath::sin(an) * v * age + 160.0 * age * age,
        );
        let s = 3.0 + 1.6 * rnd(58, i);
        let turn = age * (6.0 + i as f64);
        let (sn, cs) = (dmath::sin(turn), dmath::cos(turn));
        let tri = |k: f64| {
            [(-k, -k * 0.6), (k, -k * 0.2), (-k * 0.2, k)]
                .map(|(x, y)| (at.0 + x * cs - y * sn, at.1 + x * sn + y * cs))
        };
        pen.poly(&tri(s), INK, a);
        pen.poly(&tri(s * 0.7), if i % 3 == 0 { WHITE } else { col }, a);
    }
    pen.ring(c, r + 2.0 + 16.0 * age, 2.0, cooling(col, col, a), a);
}

/// A lit one-letter pill's plate for the side colour `ring` (Ruling 59): the bar's dark tinted [`LIT_TINT`] of the
/// way to the side's colour, less where the colour is light, so the white letter stands at least [`LIT_CONTRAST`]
/// to 1 against it (to the 8-bit pixel). Painted solid, so whatever lies under the bar (the win screen's gold) never
/// lightens it.
fn lit_plate(ring: V3) -> V3 {
    let mut tint = LIT_TINT;
    loop {
        let plate: V3 = std::array::from_fn(|i| BAR_BG[i] + (ring[i] - BAR_BG[i]) * tint);
        if tint <= 0.0 || contrast(WHITE, plate.map(f64::round)) >= LIT_CONTRAST {
            return plate.map(f64::round);
        }
        tint = (tint - 0.01).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::geo::Geo;
    use crate::dive::tests::matches;

    const RINGS: [V3; 6] = [
        [255.0, 214.0, 60.0],
        [176.0, 98.0, 255.0],
        [80.0, 220.0, 120.0],
        [255.0, 90.0, 90.0],
        [90.0, 200.0, 255.0],
        [240.0, 240.0, 240.0],
    ];

    fn bar_of(m: &Match, names: &[String]) -> TopBar {
        TopBar::new(m, names, &Fighters::new(m, &Geo::new(m.stage)))
    }

    /// The bar of `m` (with `names`) drawn alone at `t`: the frame and its log.
    fn bar_at(m: &Match, names: &[String], t: f64) -> (Rgb8, DrawLog) {
        bar_over(m, names, t, [0.0; 3])
    }

    /// The bar of `m` (with `names`) drawn at `t` over a frame of the colour `under`: the frame and its log.
    fn bar_over(m: &Match, names: &[String], t: f64, under: V3) -> (Rgb8, DrawLog) {
        let bar = bar_of(m, names);
        let rings: Vec<V3> = m.fighters.iter().map(|f| RINGS[usize::from(f.side) % 6]).collect();
        let paint = Paint {
            colors: &rings,
            rings: &rings,
            kit: None,
            stands: &[],
        };
        let mut img: Rgb8 = Img::new(W, crate::config::H, 3);
        let fill = under.map(|c| c as u8);
        for px in img.data.chunks_mut(3) {
            px.copy_from_slice(&fill);
        }
        let mut log = DrawLog::new();
        bar.draw(&mut img, &mut log, t, &Places::new(m), &paint);
        (img, log)
    }

    fn names(m: &Match) -> Vec<String> {
        m.fighters.iter().map(|f| f.name.clone()).collect()
    }

    /// The re-review's minor: the mover's white edge keeps off the pills' plates, in the drawn frame, for every
    /// kind.
    #[test]
    fn mover_ring_keeps_clear_of_the_pills() {
        const { assert!(TOKEN_Y + MOVER_RING * TOKEN_R * MOVER_GROWS + MOVER_W / 2.0 <= PILL_Y) };
        const { assert!(TOKEN_Y - MOVER_RING * TOKEN_R * MOVER_GROWS - MOVER_W / 2.0 >= NAME_Y + 8.0) };
        let mut seen = 0;
        for m in matches() {
            for turn in m.turns.iter().filter(|t| t.mover.is_some()).take(6) {
                let t = turn.t_start + 0.1;
                if m.t_ko.is_some_and(|k| t >= k) {
                    continue;
                }
                let (img, _) = bar_at(m, &names(m), t);
                let x = bar_of(m, &names(m)).xs[turn.mover.unwrap()];
                // the lowest white pixel round the mover's token (within 12 of its middle) above the pills' edge
                let near = |px: i32, py: i32| {
                    let (dx, dy) = (f64::from(px) + 0.5 - x, f64::from(py) + 0.5 - TOKEN_Y);
                    dx * dx + dy * dy <= 144.0 && f64::from(py) < PILL_Y + 1.0
                };
                let low = (x as i32 - 12..=x as i32 + 12)
                    .flat_map(|px| (100..PILL_Y as i32 + 1).map(move |py| (px, py)))
                    .filter(|&(px, py)| near(px, py) && img.px(px as usize, py as usize).iter().all(|&c| c > 200))
                    .map(|(_, py)| py)
                    .max();
                let low = low.expect("the mover's white edge");
                assert!(low < PILL_Y as i32, "the edge reaches row {low}");
                seen += 1;
            }
        }
        assert!(seen > 20);
    }

    /// N4 and N5: the bar shows no K.O. of its own; the wall carries it (design 6.2 KO1, KO2).
    #[test]
    fn the_bar_has_no_ko() {
        let mut seen = 0;
        for m in matches() {
            let Some(k) = m.t_ko else { continue };
            for t in [k, k + 0.2, k + 0.5, k + 1.0, k + 3.0] {
                let (_, log) = bar_at(m, &names(m), t);
                assert!(
                    log.boxes.iter().all(|b| b.info != "K.O."),
                    "a K.O. on the bar at {t:.2}"
                );
                seen += 1;
            }
        }
        assert!(seen > 10);
    }

    /// N6: the sides' names keep clear of the turn in the middle (at least [`NAME_GAP`]) at the longest names,
    /// every kit against every kit in a one on one.
    #[test]
    fn names_keep_clear_of_the_turn() {
        const NAME_GAP: i32 = 12;
        let m = matches().iter().find(|m| m.kind == MatchKind::Duel).unwrap();
        let turn = m
            .turns
            .iter()
            .filter(|t| t.mover.is_some() && m.t_ko.is_none_or(|k| t.t_end < k))
            .nth(3)
            .unwrap();
        let kits: Vec<&str> = bf_stagedive::kit::KITS.iter().map(|k| k.fighter).collect();
        let longest = kits.iter().max_by_key(|k| k.len()).expect("a kit");
        let mut least = i32::MAX;
        for a in &kits {
            // (each fighter on both sides, by itself and by the longest name)
            for (a, b) in [(a, a), (a, longest), (longest, a)] {
                let names = vec![a.to_string(), b.to_string()];
                let (_, log) = bar_at(m, &names, turn.t_start + 0.1);
                let mid = log.boxes.iter().find(|n| n.info.starts_with("TURN")).unwrap();
                for n in log
                    .boxes
                    .iter()
                    .filter(|n| n.y1 <= mid.y1 + 4 && n.y0 < 112 && !n.info.starts_with("TURN"))
                {
                    let gap = (mid.x0 - n.x1).max(n.x0 - mid.x1);
                    least = least.min(gap);
                    assert!(gap >= NAME_GAP, "{a} v {b}: {} {gap} from {}", n.info, mid.info);
                }
            }
        }
        eprintln!("names to the turn: at least {least} px");
    }

    /// Review R4: the pills' words are small (scale 1) with air round them on their plates, those off the bar's foot, and
    /// a Free For All's or a pair's sets keep further apart than the pills in a set.
    #[test]
    fn pills_read_and_their_sets_keep_apart() {
        for m in matches() {
            let bar = bar_of(m, &names(m));
            for (a, p) in bar.pills.iter().enumerate() {
                let word = f64::from(width(if p.small { "L" } else { "LOW" }, 1));
                for x in p.xs {
                    assert!(x - word / 2.0 >= f64::from(SAFE.0) && x + word / 2.0 <= f64::from(SAFE.2));
                }
                let inside = p.xs[1] - p.xs[0] - p.w;
                for q in &bar.pills[a + 1..] {
                    let gap =
                        (q.xs[0] - q.w / 2.0 - p.xs[2] - p.w / 2.0).max(p.xs[0] - p.w / 2.0 - q.xs[2] - q.w / 2.0);
                    assert!(gap >= 3.0 * inside, "{:?}: sets {gap} apart, pills {inside}", m.kind);
                }
            }
            const { assert!(PILL_Y + PILL_H <= TOP_BAR - 3.0) };
            let (_, log) = bar_at(m, &names(m), m.turns[0].t_start.max(m.clock.bar) + 0.1);
            for b in log
                .boxes
                .iter()
                .filter(|b| ["LV2", "LV3", "LOW", "2", "3", "L"].contains(&b.info.as_str()))
            {
                assert_eq!(b.y1 - b.y0, 7, "{b:?}");
                assert!(
                    f64::from(b.y0) > PILL_Y && f64::from(b.y1) < PILL_Y + PILL_H,
                    "{b:?} on its plate"
                );
            }
        }
    }

    /// The stills' minor: a lit pill's pop and a fired one's flash keep on the bar, nothing of them under its foot
    /// ([`TOP_BAR`]) over the ribbon's band, at every pill's change until the K.O. (Under the pill and as far out
    /// as its pop, away from a fallen token's shards, which fall past the bar's foot for a moment.)
    #[test]
    fn pills_pop_and_flash_on_the_bar() {
        let mut seen = 0;
        for m in matches() {
            let bar = bar_of(m, &names(m));
            for &(at, set, slot, _) in &bar.pill_log {
                let p = &bar.pills[set];
                let reach = p.w / 2.0 + POP_OUT + 3.0;
                let xs = (p.xs[slot] - reach).max(0.0) as usize..((p.xs[slot] + reach) as usize).min(W);
                for dt in [0.0, 0.03, 0.08, 0.15, 0.25, 0.35, 0.45] {
                    let t = at + dt;
                    // a fallen token's shards fall past the bar's foot for a moment
                    let shards = bar.outs.iter().any(|&(_, _, o)| t >= o && t < o + 1.0);
                    if at < 0.05 || shards || m.t_ko.is_some_and(|k| t >= k) {
                        continue;
                    }
                    let (img, _) = bar_at(m, &names(m), t);
                    for y in TOP_BAR as usize..img.h {
                        for x in xs.clone() {
                            assert!(
                                img.px(x, y).iter().all(|&c| c == 0),
                                "{:?} at {t:.2} ({at:.2}+{dt}): the bar at ({x}, {y}) {:?}",
                                m.kind,
                                img.px(x, y)
                            );
                        }
                    }
                    seen += 1;
                }
            }
        }
        assert!(seen > 50, "{seen} pill changes");
    }

    /// Every one-letter pill (a Free For All's "2", "3" and "L") reads as its letter at phone size in every state: a
    /// light letter on a darker plate (the "2" of round 3 is the model); a fired one has none. Inside the letter's box every pixel where the
    /// font is set is the letter's colour (the side's, dimmed, while locked, white when lit), and every other is at least [`LETTER_GAP`] darker (luma): so the plate's light never draws another
    /// letter round it ("3" as "B"). A lit one (Ruling 59) is a white letter on a plate it stands at least 4.5 to 1
    /// against (WCAG contrast), over any background (drawn over black and over the win screen's gold and over white
    /// too), and the plate is still its side's colour, for every side colour the kits have. Over the fixtures, at the
    /// start and 0.6 s after every change (past its pop and flash), before the K.O. and away from a fallen token's
    /// shards.
    #[test]
    fn one_letter_pills_read_as_light_letters() {
        const LETTER_GAP: f64 = 60.0;
        let luma = |c: [f64; 3]| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        for ring in RINGS {
            let plate = lit_plate(ring).map(f64::round);
            let ratio = contrast(WHITE, plate);
            assert!(ratio >= 4.5, "{ring:?}: a white letter on {plate:?} is {ratio:.2} to 1");
            // still the side's colour: tinted towards it from the bar's own dark
            let toward = (0..3)
                .map(|i| (plate[i] - BAR_BG[i]) * (ring[i] - BAR_BG[i]))
                .sum::<f64>();
            let away = (0..3)
                .map(|i| (plate[i] - BAR_BG[i]) * (plate[i] - BAR_BG[i]))
                .sum::<f64>();
            assert!(
                toward > 0.0 && away >= 30.0 * 30.0,
                "{ring:?}: the plate {plate:?} has lost its colour"
            );
        }
        let mut seen = [0; 3];
        let mut lit_over = 0;
        for m in matches() {
            let bar = bar_of(m, &names(m));
            let times = std::iter::once(m.clock.bar + 0.5).chain(bar.pill_log.iter().map(|e| e.0 + 0.6));
            // (a fallen token's shards cross the pills for a second after its landing: left out, as before)
            let calm = |t: f64| bar.outs.iter().all(|&(_, _, at)| t < at || t > at + 1.2);
            for t in times.filter(|&t| t >= m.clock.bar && m.t_ko.is_none_or(|k| t < k) && calm(t)) {
                let (img, log) = bar_at(m, &names(m), t);
                for (set, p) in bar.pills.iter().enumerate().filter(|(_, p)| p.small) {
                    for (slot, word) in ["2", "3", "L"].into_iter().enumerate() {
                        let (st, _) = bar.pill_shown(set, slot, t);
                        seen[usize::from(st)] += 1;
                        if st == FIRED {
                            continue;
                        }
                        let look = PillLook::of(st, RINGS[usize::from(p.side) % 6], true);
                        let col = look.text;
                        let b = log
                            .boxes
                            .iter()
                            .find(|b| b.info == word && (f64::from(b.x0 + b.x1) / 2.0 - p.xs[slot]).abs() <= 1.0)
                            .expect("the pill's letter");
                        let glyph = mask(word, 1);
                        for y in b.y0..b.y1 {
                            for x in b.x0..b.x1 {
                                let px = img.px(x as usize, y as usize);
                                let v = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                                if glyph.row((y - b.y0) as usize)[(x - b.x0) as usize] != 0 {
                                    let near = v.iter().zip(col).all(|(a, b)| (a - b).abs() <= 2.0);
                                    assert!(near, "{word} (state {st}) at {t:.2} ({x}, {y}): {px:?} in the letter");
                                } else {
                                    assert!(
                                        luma(v) + LETTER_GAP <= luma(col),
                                        "{word} (state {st}) at {t:.2} ({x}, {y}): {px:?} beside the letter, not darker"
                                    );
                                }
                            }
                        }
                    }
                }
                // a lit letter over the win screen's gold and over white: the plate stays dark enough
                for under in [GOLD, WHITE] {
                    let (img, log) = bar_over(m, &names(m), t, under);
                    for (set, p) in bar.pills.iter().enumerate().filter(|(_, p)| p.small) {
                        for (slot, word) in ["2", "3", "L"].into_iter().enumerate() {
                            if bar.pill_shown(set, slot, t).0 != LIT {
                                continue;
                            }
                            let b = log
                                .boxes
                                .iter()
                                .find(|b| b.info == word && (f64::from(b.x0 + b.x1) / 2.0 - p.xs[slot]).abs() <= 1.0)
                                .expect("the pill's letter");
                            let glyph = mask(word, 1);
                            for y in b.y0..b.y1 {
                                for x in b.x0..b.x1 {
                                    if glyph.row((y - b.y0) as usize)[(x - b.x0) as usize] != 0 {
                                        continue;
                                    }
                                    let px = img.px(x as usize, y as usize);
                                    let v = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                                    let ratio = contrast(WHITE, v);
                                    assert!(
                                        ratio >= 4.5,
                                        "{word} lit at {t:.2} over {under:?} ({x}, {y}): {px:?}, {ratio:.2} to 1"
                                    );
                                }
                            }
                            lit_over += 1;
                        }
                    }
                }
            }
        }
        assert!(seen.iter().all(|&n| n > 3), "{seen:?} letters locked, lit and fired");
        assert!(lit_over > 6, "{lit_over} lit letters over gold and white");
    }

    /// Every pill's word stands out from its plate at least 4.5 to 1, in every state, for every ring colour the sides
    /// wear and some darker and paler ones.
    #[test]
    fn pills_read_in_every_state() {
        let more = [
            [40.0, 40.0, 200.0],
            [90.0, 20.0, 20.0],
            [250.0, 250.0, 200.0],
            [255.0, 140.0, 200.0],
        ];
        for ring in RINGS.iter().chain(&more) {
            for st in [LOCKED, LIT, FIRED] {
                for small in [true, false] {
                    let look = PillLook::of(st, *ring, small);
                    for under in [look.fill.0, look.fill.1] {
                        let ratio = contrast(look.text, under);
                        assert!(
                            ratio >= LIT_CONTRAST - 0.05,
                            "{ring:?} state {st} small {small}: {ratio:.2}"
                        );
                    }
                }
            }
        }
    }

    /// A fired pill is an empty dark socket: no word is left in it to be read as one still to come.
    #[test]
    fn a_fired_pill_is_an_empty_socket() {
        let mut seen = 0;
        for m in matches() {
            let bar = bar_of(m, &names(m));
            for &(at, set, slot, st) in &bar.pill_log {
                let p = &bar.pills[set];
                let t = at + 0.6;
                if st != FIRED || m.t_ko.is_some_and(|k| t >= k) || bar.pill_at(set, slot, t).0 != FIRED {
                    continue;
                }
                let (img, _) = bar_at(m, &names(m), t);
                for y in PILL_Y as usize + 2..(PILL_Y + PILL_H) as usize - 2 {
                    for x in (p.xs[slot] - p.w / 2.0) as usize + 3..(p.xs[slot] + p.w / 2.0) as usize - 3 {
                        let px = img.px(x, y);
                        assert!(px.iter().all(|&c| c < 60), "{:?} at {t:.2} ({x}, {y}): {px:?}", m.kind);
                    }
                }
                seen += 1;
            }
        }
        assert!(seen > 3, "{seen} fired pills");
    }

    /// Review R4: a token's ring stands out from the bar beside it at least 3 to 1, in every side's colour, over the dark, the
    /// K.O.'s gold and white.
    #[test]
    fn token_rings_read_on_the_bar() {
        let m = matches().iter().find(|m| m.kind == MatchKind::Duel).unwrap();
        let bar = bar_of(m, &names(m));
        let t = m.turns[0].t_start.max(m.clock.bar) + 0.1;
        let who = m.turns[0].mover.map_or(0, |f| 1 - f);
        let x = bar.xs[who];
        for ring in RINGS {
            for under in [INK, GOLD, WHITE] {
                let rings = vec![ring; m.fighters.len()];
                let paint = Paint {
                    colors: &rings,
                    rings: &rings,
                    kit: None,
                    stands: &[],
                };
                let mut img: Rgb8 = Img::filled(W, crate::config::H, &under.map(|c| c as u8));
                bar.draw(&mut img, &mut DrawLog::new(), t, &Places::new(m), &paint);
                let at = |d: f64| -> V3 {
                    let p = img.px((x + d) as usize, TOKEN_Y as usize);
                    std::array::from_fn(|c| f64::from(p[c]))
                };
                let ring_px = (0..=16).map(|i| at(-6.0 - 0.5 * f64::from(i)));
                let most = ring_px.fold(0.0, |k: f64, p| k.max(contrast(p, at(-17.0))));
                assert!(most >= 3.0, "{ring:?} over {under:?}: {most:.2} to 1");
            }
        }
    }

    /// Review R2: no token breaks while its fighter still flies: the bar waits for the hands that catch it, as the K.O. does.
    #[test]
    fn no_token_breaks_before_its_dive_lands() {
        let mut seen = 0;
        for m in matches() {
            let fighters = Fighters::new(m, &Geo::new(m.stage));
            let bar = TopBar::new(m, &names(m), &fighters);
            let places = Places::new(m);
            for o in m.turns.iter().flat_map(|t| &t.outs) {
                let lands = fighters.lands_shown(o.who, o.t);
                assert!(lands >= o.t - 1e-6);
                assert_eq!(bar.fell(o.who, lands - 1e-3, &places), None, "{:?}", m.kind);
                if m.t_ko.is_some_and(|k| o.t >= k - 1e-6) {
                    assert!(bar.t_ko.is_none_or(|k| k >= lands - 1e-6), "the K.O. waits for it");
                }
                seen += 1;
            }
        }
        assert!(seen > 10);
    }

    /// Review R6: a right-hand pair's tokens stand in the order its name over them has.
    #[test]
    fn a_pair_stands_as_its_name_reads() {
        let mut seen = 0;
        for m in matches().iter().filter(|m| m.kind == MatchKind::Pairs) {
            let bar = bar_of(m, &names(m));
            for side in 0..2 {
                let own: Vec<usize> = (0..m.fighters.len()).filter(|&f| bar.sides[f] == side).collect();
                assert!(
                    own.windows(2).all(|w| bar.xs[w[0]] < bar.xs[w[1]]),
                    "side {side}: {:?}",
                    bar.xs
                );
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    /// The bar is gone from before the K.O.'s letters well before they are read, and stands whole until then.
    #[test]
    fn the_bar_clears_the_wall_for_the_ko() {
        for m in matches().iter().filter(|m| m.winner.is_some()) {
            let bar = bar_of(m, &names(m));
            let Some(k) = bar.t_ko else { continue };
            assert_eq!(bar.shown(k), 1.0);
            let (img, _) = bar_at(m, &names(m), k + PIECES_GONE.max(STANDS_ON + SLIDE_OUT) + 0.02);
            assert!(
                img.data.iter().all(|&c| c == 0),
                "{:?}: something of the bar is left",
                m.kind
            );
        }
    }
}
