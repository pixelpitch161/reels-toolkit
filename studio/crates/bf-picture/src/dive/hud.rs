//! The top bar (design section 6): a token for every fighter with its LV2, LV3 and LOW, lit while they are ready and dark
//! while they are not. The fighter whose turn it is has a white edge; one at 300 health or less is red; one that is out is
//! dark and crossed out. Four dots in the middle count the beats of a turn: three to walk on, and the big one. One on one
//! has two big tokens with their health beside them; two to four a side stand in a row on their own end; a Free For All has
//! one row, in the order of its turns.
//!
//! As the last knock-out lands the losing half cracks off and falls, in a Free For All the whole row but the winner's
//! token. The bar has no K.O. of its own: the LED wall carries it. The bar is the play's: the line-up card shows everyone by
//! itself, so the bar slides in as the fighters leave the card, and out as the camera closes in on the winners
//! ([`TopBar::shown`]).
//!
//! Everything it shows comes from the record alone. Every word is filed in the draw log while it stands still, inside the
//! safe zone, at least as big as boxing's smallest HUD words (the font at scale 1 with an ink edge): the tokens are what the
//! bar is read by, so the names and the pills' words stay small round them, each row clear of the next and of the bar's
//! edges. The bar's plate runs from just above the safe zone's top to [`TOP_BAR`].

use bf_core::dmath;
use bf_dive::kit::Slot;
use bf_dive::lineup::Kind as MatchKind;
use bf_dive::record::{Match, Play};

use super::banner::TOP_BAR;
use super::festival;
use super::fighters::seg;
use super::neon::{Plate, contrast, cooling, dimmed, halo, legible, pip, tube};
use super::numbers::{Health, bar_colour, paint_bar};
use super::pen::{Pen, Rgba, View, mix};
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
/// The top of the names' row (words at scale 1).
const NAME_Y: f64 = 99.0;
/// The names' row's middle, where a Free For All's beat dots are.
const NAME_MID: f64 = NAME_Y + 3.5;
/// The widest a side's name is on the bar.
const NAME_W: i32 = 126;
/// Where a side's name starts, from its side of the frame.
const NAME_X: f64 = 22.0;
/// The middle of the tokens' row, where the beat dots are too: the mover's ring round a token clear of the names (to
/// y 107) and the pills (from [`PILL_Y`]).
const TOKEN_Y: f64 = 121.5;
/// A token's radius, and how much bigger the mover's is.
const TOKEN_R: f64 = 9.8;
const MOVER_GROWS: f64 = 1.05;
/// The mover's white edge round its token: its radius, in its ball's, and its width.
const MOVER_RING: f64 = 1.2;
const MOVER_W: f64 = 1.8;
/// Where the tokens of a side of two, three or four stand: the first's middle from its side's end, and from one to the next.
const ROWS: [(f64, f64); 3] = [(44.0, 56.0), (42.0, 44.0), (36.0, 34.0)];
/// The top of the pills' plates, and a plate's height: scale 1 words (7 pixels) with two pixels above and below, well
/// off the bar's foot.
pub(super) const PILL_Y: f64 = 137.0;
const PILL_H: f64 = 11.0;
/// A worded pill's (LV2, LV3, LOW) width and the step between pills; a one-letter pill's; and one's where four stand on a
/// side. Each set keeps further from the next one than its own pills from each other.
const PILL: (f64, f64) = (25.0, 27.0);
const SMALL: (f64, f64) = (11.0, 13.0);
const NARROW: (f64, f64) = (8.0, 9.0);
/// How far the light round a token reaches, the mover's white and the red one's: short of the names and the pills.
const TOKEN_GLOW: f64 = 3.0;
/// How red the ball of a fighter with little health left is.
const RED_TINT: f64 = 0.24;
/// How far a lit pill's pop stands out from its plate's sides at most.
const POP_OUT: f64 = 6.0;
/// How a dark pill's plate is tinted: its side's colour, faint, under letters just light enough to read
/// ([`LIT_CONTRAST`]).
const DARK_TINT: f64 = 0.12;
/// A lit one-letter pill's plate: the bar's dark tinted this far towards its side's colour at most ([`lit_plate`]),
/// under a white letter.
const LIT_TINT: f64 = 0.55;
/// How far a lit one-letter pill's white letter stands out from its plate at least: WCAG's 4.5 to 1 ([`contrast`]).
const LIT_CONTRAST: f64 = 4.5;
/// How far a word in a side's colour stands out from its dark edge at least.
pub(super) const READS: f64 = 5.0;
/// Where a Free For All's tokens run: from the first's middle to the last's, at most this far apart (a set of
/// one-letter pills under the ends' tokens stays inside the safe zone).
const FFA_X: (f64, f64) = (42.0, 318.0);
const FFA_STEP: f64 = 70.0;
/// One on one: the two big tokens' middles from their sides' ends and their radius; from where to where the health and
/// the pills beside them run, and their rows.
const BIG: (f64, f64, f64) = (41.5, 124.0, 16.4);
const BESIDE: (f64, f64) = (69.0, 169.0);
const HEALTH_Y: (f64, f64) = (110.0, 121.0);
const BIG_PILL_Y: f64 = 129.0;
/// Where the dots stand one on one: under and between the two bars of health.
const BIG_DOTS_Y: f64 = BIG_PILL_Y + PILL_H / 2.0;
/// The beats of a turn before its big one.
const WALKS: usize = bf_dive::clock::WALK_BEATS as usize;

/// The bar's dark (the kit's `#0c0a12`).
pub(super) const BAR_BG: V3 = [12.0, 10.0, 18.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
/// The dark ink of the screen's words.
pub(super) const INK: V3 = [21.0, 15.0, 34.0];
/// VS on the card (the kit's `#ffd63c`).
pub(super) const VS_GOLD: V3 = [255.0, 214.0, 60.0];
/// The red of the big beat, and of whoever has little health left.
pub(super) const RED: V3 = [255.0, 59.0, 59.0];
/// The bar's dark at its top and at its foot, and how much of the LED wall behind it it covers.
pub(super) const PLATE: (V3, V3) = ([26.0, 20.0, 44.0], [9.0, 7.0, 16.0]);
const BAR_COVER: f64 = 0.86;
/// How far in from the frame's sides the bar's plate stands, and its corners' radius.
const BAR_X: f64 = 6.0;
const BAR_R: f64 = 7.0;
/// The edge of the token of somebody who is out, and the dark in it.
const OUT_EDGE: V3 = [74.0, 72.0, 88.0];
const SOCKET: V3 = [7.0, 6.0, 12.0];
/// The cross over it.
const CROSS: V3 = [214.0, 70.0, 78.0];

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

/// More than one of an instrument, as the stories write it: "FLUTES", "BASS SAXES", "OCTOBASSES"; "BAGPIPES", "DRUMS" and
/// "TIMPANI" stay.
fn plural(name: &str) -> String {
    if name.ends_with("SS") || name.ends_with('X') {
        format!("{name}ES")
    } else if name.ends_with('S') || name.ends_with('I') {
        name.to_string()
    } else {
        format!("{name}S")
    }
}

/// What the screen calls side `side` of `m`, with the fighters' `names`: its fighter; its instrument for many of one; the
/// instruments of a mixed team, one after the other.
pub(super) fn side_name(m: &Match, names: &[String], side: u8) -> String {
    let name = |f: usize| names.get(f).map_or(m.fighters[f].name.as_str(), String::as_str);
    let of: Vec<&str> = m.of_side(side).map(name).collect();
    match of.as_slice() {
        [one, rest @ ..] if !rest.is_empty() && rest.iter().all(|n| n == one) => plural(one),
        all => all.join(" + "),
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

/// Where a fighter's token and its three pills stand on the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    /// Its side.
    side: u8,
    /// Its token's middle, and its radius.
    at: (f64, f64),
    r: f64,
    /// The pills' middles, LV2, LV3 and LOW, their top and how wide one is.
    pills: [f64; 3],
    pill_y: f64,
    w: f64,
    /// Whether the pills are small, one letter each, or say LV2, LV3 and LOW.
    small: bool,
}

/// A pill's state.
const DARK: u8 = 0;
const LIT: u8 = 1;
/// Dark because it was just played: it flashes.
const FIRED: u8 = 2;

/// The words of a set of pills.
const WORDS: [&str; 3] = [Slot::Lv2.word(), Slot::Lv3.word(), Slot::Low.word()];
const LETTERS: [&str; 3] = ["2", "3", "L"];

/// The top bar over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct TopBar {
    kind: MatchKind,
    bar: f64,
    beat: f64,
    /// When the bar leaves: as the camera closes in on the winners, or as the last bar starts.
    leaves: f64,
    /// When the last knock-out is seen, if somebody won.
    ko: Option<f64>,
    winner: Option<u8>,
    /// Each fighter's place.
    spots: Vec<Spot>,
    /// Each side's name (two sides).
    names: Vec<String>,
    /// The pills' changes in time order: when, whose, which, its new state.
    pill_log: Vec<(f64, usize, usize, u8)>,
    health: Health,
    /// When each fighter is knocked out.
    outs: Vec<Option<f64>>,
    /// When each turn starts, and whose it is. Nobody waits for a fighter that misses its turn, so it has none here.
    turns: Vec<(f64, usize)>,
}

/// Where the tokens of `m` stand: one on one two big ones, a side's from its own end, both sides' in line-up order from left
/// to right; a Free For All's in one row in the order of its turns, evenly across.
fn spots(m: &Match) -> Vec<Spot> {
    let wide = W as f64;
    let small = |side: u8, x: f64, (w, step): (f64, f64)| Spot {
        side,
        at: (x, TOKEN_Y),
        r: TOKEN_R,
        pills: [x - step, x, x + step],
        pill_y: PILL_Y,
        w,
        small: true,
    };
    let place = |f: usize| {
        let side = m.side(f);
        match m.kind {
            MatchKind::Duel => {
                let (w, step) = PILL;
                let x = |x: f64| if side == 0 { x } else { wide - x };
                // LV2, LV3, LOW from left to right on both sides
                let first = if side == 0 {
                    BESIDE.0
                } else {
                    wide - BESIDE.0 - w - 2.0 * step
                };
                Spot {
                    side,
                    at: (x(BIG.0), BIG.1),
                    r: BIG.2,
                    pills: [0.0, 1.0, 2.0].map(|i| first + w / 2.0 + step * i),
                    pill_y: BIG_PILL_Y,
                    w,
                    small: false,
                }
            }
            MatchKind::Teams => {
                let own: Vec<usize> = m.of_side(side).collect();
                let (k, i) = (own.len(), own.iter().position(|&o| o == f).unwrap_or(0));
                let (first, step) = ROWS[k.clamp(2, 4) - 2];
                let x = if side == 0 {
                    first + step * i as f64
                } else {
                    wide - first - step * (k - 1 - i) as f64
                };
                small(side, x, if k > 3 { NARROW } else { SMALL })
            }
            MatchKind::FreeForAll => {
                let k = m.order.len().max(1) as f64;
                let step = ((FFA_X.1 - FFA_X.0) / (k - 1.0).max(1.0)).min(FFA_STEP);
                let i = m.order.iter().position(|&s| s == side).unwrap_or(0);
                small(side, wide / 2.0 + (i as f64 - (k - 1.0) / 2.0) * step, SMALL)
            }
        }
    };
    (0..m.fighters.len()).map(place).collect()
}

/// The pill of a special.
fn pill_of(slot: Slot) -> Option<usize> {
    match slot {
        Slot::Ability => None,
        Slot::Lv2 => Some(0),
        Slot::Lv3 => Some(1),
        Slot::Low => Some(2),
    }
}

/// When the bar leaves in `m`, whose K.O. is seen at `ko`: as its losing half breaks, so the K.O. has the wall behind it to
/// itself; at the latest as the last bar starts.
fn leaves_at(m: &Match, ko: Option<f64>) -> f64 {
    let last = (f64::from(m.clock.bars) - 1.0) * m.clock.bar;
    ko.map_or(last, |seen| (seen + STANDS_ON).min(last))
}

impl TopBar {
    /// The top bar of the recorded match `m`, with the fighters' `names` as the video writes them; `ko` is when the last
    /// knock-out is seen to land in the crowd, if somebody won.
    pub fn new(m: &Match, names: &[String], ko: Option<f64>) -> TopBar {
        let played = |l: &bf_dive::record::Light| {
            let its = |t: &&bf_dive::record::Turn| t.who == l.who && t.play == Play::Move(l.slot);
            m.turns.iter().filter(its).any(|t| (t.hit() - l.beat).abs() < 1.0)
        };
        let pill_log = m.lights.iter().filter_map(|l| {
            let state = if l.on {
                LIT
            } else if played(l) {
                FIRED
            } else {
                DARK
            };
            Some((m.clock.at(l.beat), l.who, pill_of(l.slot)?, state))
        });
        let mut outs = vec![None; m.fighters.len()];
        for o in &m.outs {
            outs[o.who] = Some(m.clock.at(o.beat));
        }
        let mut turns: Vec<(f64, usize)> = Vec::new();
        for turn in &m.turns {
            let start = m.clock.at(turn.start());
            // (one that missed it, or went out as it began, had the same time)
            turns.retain(|t| t.0 < start - 1e-9);
            turns.push((start, turn.who));
        }
        TopBar {
            kind: m.kind,
            bar: m.clock.bar,
            beat: m.clock.beat(),
            leaves: leaves_at(m, ko.filter(|_| m.winner.is_some())),
            ko: ko.filter(|_| m.winner.is_some()),
            winner: m.winner,
            spots: spots(m),
            names: (0..2).map(|s| side_name(m, names, s)).collect(),
            pill_log: pill_log.collect(),
            health: Health::new(m),
            outs,
            turns,
        }
    }

    /// Fighter `f`'s token: its middle and its radius.
    #[cfg(test)]
    pub(super) fn token(&self, f: usize) -> ((f64, f64), f64) {
        (self.spots[f].at, self.spots[f].r)
    }

    /// How far the bar has slid in at `t`, 0 out of the frame, 1 in its place: in over the last beat before turn 1 starts,
    /// out from when it leaves.
    pub(super) fn shown(&self, t: f64) -> f64 {
        let come = ease_out(seg(t, self.bar - 0.9 * self.beat, self.bar - 0.2 * self.beat));
        come * (1.0 - ease(seg(t, self.leaves, self.leaves + SLIDE_OUT)))
    }

    /// The bar at `t` on the frame `img`, its words filed in `log` while it stands still.
    pub fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let u = self.shown(t);
        if u >= 1.0 {
            self.draw_at(img, Some(log), t, paint);
        } else if u > 0.0 {
            // it slides as turn 1 begins with it, or as the winners stand on it
            let mut layer: Img<u8> = Img::new(W, BAR_H as usize + 2, 4);
            let view = bar_layer(W as f64 / 2.0, W);
            let mut on = Rgba(&mut layer);
            let mut pen = Pen::new(&mut on, view);
            self.paint_standing(&mut pen, None, t.max(self.bar), paint);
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
            self.draw_broken(img, t, paint);
        }
    }

    /// Whether the K.O. has been seen at `t`.
    fn over(&self, t: f64) -> bool {
        self.ko.is_some_and(|k| t >= k)
    }

    /// What stands of the bar at `t` through `pen`: all of it, from the K.O. on the winners' half, or in a Free For All
    /// the winner's token on a plate of its own.
    fn paint_standing(&self, pen: &mut Pen, mut log: Option<&mut DrawLog>, t: f64, paint: &Paint) {
        let (over, ffa) = (self.over(t), self.kind == MatchKind::FreeForAll);
        for half in 0..2u8 {
            if !over || (!ffa && Some(half) == self.winner) {
                self.paint_half(pen, log.as_deref_mut(), t, paint, half, None);
            }
        }
        if let Some(f) = self.winner_token(t) {
            let x = self.spots[f].at.0;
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
            self.paint_token(pen, f, t, paint);
            self.paint_pills(pen, log, t, f, paint);
        }
        if !over {
            self.paint_dots(pen, t, paint);
        }
    }

    /// The fighter whose token stays as the rest of a Free For All's row breaks off at the K.O., from then on.
    fn winner_token(&self, t: f64) -> Option<usize> {
        if self.kind != MatchKind::FreeForAll || !self.over(t) {
            return None;
        }
        self.winner.and_then(|w| self.spots.iter().position(|s| s.side == w))
    }

    /// The bar as it stands at `t`, with the K.O.'s break.
    fn draw_at(&self, img: &mut Rgb8, log: Option<&mut DrawLog>, t: f64, paint: &Paint) {
        let (over, ffa) = (self.over(t), self.kind == MatchKind::FreeForAll);
        if over && ffa {
            // (a Free For All's winner's token stands before the row that breaks)
            self.draw_broken(img, t, paint);
        }
        self.paint_standing(&mut Pen::new(img, screen()), log, t, paint);
        if over && !ffa {
            self.draw_broken(img, t, paint);
        }
    }

    /// What breaks off the bar at the K.O. as at `t`, falling: the losers' half, or in a Free For All both.
    fn draw_broken(&self, img: &mut Rgb8, t: f64, paint: &Paint) {
        let Some(age) = self.ko.map(|k| t - k).filter(|a| (0.0..PIECES_GONE).contains(a)) else {
            return;
        };
        let ffa = self.kind == MatchKind::FreeForAll;
        let winner_token = self.winner_token(t);
        let mut broken = Vec::new();
        for half in (0..2u8).filter(|&half| ffa || Some(half) != self.winner) {
            let mut layer: Img<u8> = Img::new(W / 2, BAR_H as usize + 2, 4);
            let mut surface = Rgba(&mut layer);
            let cx = W as f64 * if half == 0 { 0.25 } else { 0.75 };
            let mut pen = Pen::new(&mut surface, bar_layer(cx, W / 2));
            self.paint_half(&mut pen, None, t, paint, half, winner_token);
            broken.push((half, layer));
        }
        for (half, layer) in &broken {
            fall_apart(img, *half, age, layer);
        }
        crack(img, age);
    }

    /// One half of the bar as at `t` (0 the left), but `skip`'s token: its dark, its name, its tokens and pills.
    fn paint_half(
        &self,
        pen: &mut Pen,
        mut log: Option<&mut DrawLog>,
        t: f64,
        paint: &Paint,
        half: u8,
        skip: Option<usize>,
    ) {
        let (left, mid) = (half == 0, W as f64 / 2.0);
        let ffa = self.kind == MatchKind::FreeForAll;
        let first = |side: u8| self.spots.iter().position(|s| s.side == side);
        let of = |side: u8, other: V3| first(side).filter(|_| !ffa).map_or(other, |f| paint.ring(f));
        // the half that stands at the K.O. ends in a jagged edge where the other broke off
        let broke = self.over(t) && !ffa;
        let stands = if broke { (mid - 12.0, mid + 12.0) } else { (mid, mid) };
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
        if broke && self.winner == Some(half) {
            broken_edge(pen, left, of(half, WHITE));
        }
        let here = |f: &usize| Some(*f) != skip && (self.spots[*f].at.0 < mid) == left;
        let own: Vec<usize> = (0..self.spots.len()).filter(here).collect();
        if let Some(f) = self.mover(t).filter(|f| own.contains(f)) {
            self.paint_place(pen, f, paint.ring(f));
        }
        for &f in &own {
            self.paint_token(pen, f, t, paint);
        }
        let duel = self.kind == MatchKind::Duel;
        let (text, col) = if ffa {
            let standing = (0..self.spots.len()).filter(|&f| !self.out(f, t)).count();
            let text = if left {
                "FREE FOR ALL".to_string()
            } else {
                format!("{standing} LEFT")
            };
            (text, WHITE)
        } else {
            let col = first(half).map_or(WHITE, |f| legible(paint.ring(f), INK, READS));
            let standing = own.iter().filter(|&&f| !self.out(f, t)).count();
            // (a mixed team's many names have no room: how many of them still stand has)
            let name = self.names[usize::from(half)].as_str();
            let fits = self.kind == MatchKind::Duel || width(name, 1) <= NAME_W;
            (
                if fits {
                    cut_to(name, NAME_W, 1)
                } else {
                    format!("{standing} LEFT")
                },
                col,
            )
        };
        // (beside the big token; a very long one starts over its shoulder)
        let x = if duel {
            BESIDE.0.min(BESIDE.1 + 5.0 - f64::from(width(&text, 1)))
        } else {
            NAME_X
        };
        let (x, align) = if left {
            (x, Align::Left)
        } else {
            (W as f64 - x, Align::Right)
        };
        let b = write(pen, &text, 1, (x, NAME_Y), align, col, Some(INK), 1.0);
        note(log.as_deref_mut(), b, &text);
        for &f in &own {
            if duel {
                let (a, b) = BESIDE;
                let (x0, x1) = if left { (a, b) } else { (W as f64 - b, W as f64 - a) };
                let bx = (x0, HEALTH_Y.0, x1, HEALTH_Y.1);
                let col = bar_colour(paint.ring(f), self.low(f, t), t, self.beat);
                paint_bar(pen, bx, self.health.shown(f, t), col, !left, 1.0);
            }
            self.paint_pills(pen, log.as_deref_mut(), t, f, paint);
        }
    }

    /// The turn at `t`: when it started and whose it is, before the K.O.
    fn turn_at(&self, t: f64) -> Option<(f64, usize)> {
        let past = self.turns.iter().rfind(|turn| turn.0 <= t).copied();
        // (after the last one's big beat nobody has a turn any more)
        past.filter(|turn| !self.over(t) && t < turn.0 + (WALKS + 1) as f64 * self.beat)
    }

    /// Whose turn it is at `t`: nobody's once it is out.
    fn mover(&self, t: f64) -> Option<usize> {
        self.turn_at(t).map(|turn| turn.1).filter(|&f| !self.out(f, t))
    }

    /// Whether fighter `f` is out at `t`.
    fn out(&self, f: usize, t: f64) -> bool {
        self.outs[f].is_some_and(|out| t >= out)
    }

    /// Whether fighter `f` has so little health left at `t` that its token is red.
    fn low(&self, f: usize, t: f64) -> bool {
        self.health.low_since(f, t).is_some()
    }

    /// The lit place on the bar of fighter `f`, whose turn it is, in its ring's colour `ring`: round its token and its
    /// pills, one on one its half of the bar.
    fn paint_place(&self, pen: &mut Pen, f: usize, ring: V3) {
        let Spot {
            at: (x, _), pills, w, ..
        } = self.spots[f];
        let half = (pills[2] - pills[0] + w) / 2.0 + 3.0;
        let (bx, k) = match self.kind {
            MatchKind::Duel => {
                let (a, b) = (BAR_X + 4.0, W as f64 / 2.0 - 1.0);
                let (x0, x1) = if x < b { (a, b) } else { (W as f64 - b, W as f64 - a) };
                ((x0, BAR_TOP + 4.0, x1, TOP_BAR - 4.0), 0.26)
            }
            _ => ((x - half, TOKEN_Y - 15.0, x + half, TOP_BAR - 3.0), 0.42),
        };
        plate(
            pen,
            &Plate {
                bx,
                r: 5.0,
                fill: (mix(PLATE.0, ring, k), mix(PLATE.1, ring, 0.5 * k)),
                cover: 0.9,
                edge: (ring, ring),
                line: 0.0,
                glow: (0.35, 4.0),
            },
            1.0,
            (0.0, W as f64),
        );
    }

    /// Fighter `f`'s token at `t`: its ball in its ring, edged white while it is its turn, red and blinking at 300 health
    /// and less; one that is out breaks, and is dark and crossed out from then on.
    fn paint_token(&self, pen: &mut Pen, f: usize, t: f64, paint: &Paint) {
        let Spot { at: c, r: own, .. } = self.spots[f];
        if let Some(out) = self.outs[f].filter(|&out| t >= out) {
            crossed_out(pen, c, own, t - out, paint, f);
            return;
        }
        let low = self.health.low_since(f, t);
        // (it shakes for a moment as it turns red)
        let fright = low.map_or(0.0, |since| 1.0 - seg(t, since, since + 0.5));
        let at = (c.0 + 1.6 * fright * dmath::sin(t * 60.0), c.1);
        let mover = self.mover(t) == Some(f);
        let r = if mover { own * MOVER_GROWS } else { own };
        if low.is_some() {
            let red = Paint {
                rings: &vec![bar_colour(RED, true, t, self.beat); self.spots.len()],
                ..*paint
            };
            pen_raw(pen, at, |s, c| halo(s, c, 1.27 * r, TOKEN_GLOW, RED, 0.9));
            red.ball(pen, f, at, r, 1.0);
            pen.disc(at, r, RED, RED_TINT);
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

    /// The beats of the turn at `t`, in the colour of whose it is: three to walk on and the big one, red. The beat that
    /// sounds is the brightest.
    fn paint_dots(&self, pen: &mut Pen, t: f64, paint: &Paint) {
        let Some((start, who)) = self.turn_at(t) else { return };
        let (y, step, small, big) = match self.kind {
            MatchKind::Duel => (BIG_DOTS_Y, 12.0, 3.4, 4.8),
            MatchKind::Teams if self.spots[who].w < SMALL.0 => (TOKEN_Y, 11.0, 3.2, 4.6),
            MatchKind::Teams => (TOKEN_Y, 13.0, 3.8, 5.6),
            MatchKind::FreeForAll => (NAME_MID, 13.0, 3.2, 4.4),
        };
        let now = ((t - start) / self.beat + 1e-6) as usize;
        for i in 0..=WALKS {
            let one = i == WALKS;
            let x = W as f64 / 2.0 - 1.0 + (i as f64 - WALKS as f64 / 2.0) * step + if one { 1.0 } else { -1.0 };
            let lit = match i.cmp(&now) {
                std::cmp::Ordering::Less => 0.72,
                std::cmp::Ordering::Equal => 1.0,
                std::cmp::Ordering::Greater => 0.0,
            };
            let r = if one { big } else { small } + if i == now { 0.7 } else { 0.0 };
            let col = if one { RED } else { paint.ring(who) };
            pen_raw(pen, (x, y), |s, c| {
                if one {
                    // the big one is marked before it sounds
                    disc(s, c, r + 2.2, INK, 1.0);
                    ring(s, c, r + 1.2, 1.4, RED, 0.9);
                }
                pip(s, c, r, col, lit);
            });
        }
    }

    /// Fighter `f`'s pill `slot` at `t`: its state and since when it has it.
    fn pill_at(&self, f: usize, slot: usize, t: f64) -> (u8, f64) {
        let its = |c: &&(f64, usize, usize, u8)| c.1 == f && c.2 == slot && c.0 <= t;
        let last = self.pill_log.iter().rfind(its);
        last.map_or((DARK, f64::NEG_INFINITY), |c| (c.3, c.0))
    }

    /// Fighter `f`'s three pills at `t`: dim in the side's colour while they are not ready, glowing in it once lit (popping
    /// as they light; a one-letter pill white on a dark plate tinted in it, [`lit_plate`]); as one is played it flashes
    /// white-hot and cools through the side's colour. Whoever is out has none any more.
    fn paint_pills(&self, pen: &mut Pen, mut log: Option<&mut DrawLog>, t: f64, f: usize, paint: &Paint) {
        if self.out(f, t) {
            return;
        }
        let p = &self.spots[f];
        let ring = paint.ring(f);
        let state = |slot: usize| self.pill_at(f, slot, t);
        for (slot, mid) in p.pills.into_iter().enumerate() {
            let (st, at) = state(slot);
            let (x, w, y) = (mid - p.w / 2.0, p.w, p.pill_y);
            let look = PillLook::of(st, ring, p.small);
            let pop = seg(t, at, at + 0.5);
            // a pill that has just lit glows further, and so does one that fires
            let extra = if st == LIT { 1.0 - pop } else { 0.0 };
            let fire = firing(st, at, t);
            let out = fire.round();
            let shot = cooling(ring, look.fill.0, fire);
            plate(
                pen,
                &Plate {
                    bx: (x - out, y - out, x + w + out, y + PILL_H + out),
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
                pop_bracket(pen, (x, y), w, POP_OUT * pop, 1.0 - pop);
            }
        }
        // the words over all three plates, clear of the next one's glow
        for (slot, word) in (if p.small { LETTERS } else { WORDS }).into_iter().enumerate() {
            let (st, at) = state(slot);
            let look = PillLook::of(st, ring, p.small);
            // dark on the flash until it has cooled
            let fire = firing(st, at, t);
            let hot = fire > 0.25;
            let col = if hot { INK } else { look.text };
            let y = p.pill_y + (PILL_H - 7.0) / 2.0;
            let b = write(pen, word, 1, (p.pills[slot], y), Align::Centre, col, None, 1.0);
            note(log.as_deref_mut(), b, word);
        }
    }
}

/// How hot the flash of a pill in state `st` since `at` is at `t`: 1 as it is played, 0 when it was not or has cooled.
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
            _ => {
                let plate = mix(PLATE.1, ring, DARK_TINT).map(f64::round);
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

/// A lit pill's pop: white brackets at the sides of its plate (its top left at `(x, y)`, `w` wide) standing `g` out from
/// it, no higher or lower than the plate, so it keeps off the tokens' row and on the bar ([`TOP_BAR`]).
fn pop_bracket(pen: &mut Pen, (x, y): (f64, f64), w: f64, g: f64, a: f64) {
    const LW: f64 = 2.0;
    const TICK: f64 = 3.0;
    // the lines' round ends reach half their width past their ends, and a pixel of their soft edge
    let (top, foot) = (y + LW / 2.0, y + PILL_H - LW / 2.0 - 1.0);
    for (side, inward) in [(x - g, TICK), (x + w + g, -TICK)] {
        pen.line((side + inward, top), (side, top), LW, WHITE, a);
        pen.line((side, top), (side, foot), LW, WHITE, a);
        pen.line((side, foot), (side + inward, foot), LW, WHITE, a);
    }
}

/// The token of a fighter that was knocked out `age` seconds ago, round `c` (its ball's radius `r`): it shows white for a
/// moment, its light breaks off in shards that fall away, and it is dark and crossed out from then on.
fn crossed_out(pen: &mut Pen, c: (f64, f64), r: f64, age: f64, paint: &Paint, f: usize) {
    if age < 0.06 {
        paint.ball(pen, f, c, r, 1.0);
        pen.ring(c, r + 3.0, 3.0, WHITE, 1.0);
        return;
    }
    // a dead lamp: its ball just to be made out, its rim without light
    pen.disc(c, r * 1.32, INK, 1.0);
    pen.disc(c, r * RING_FAR, OUT_EDGE, 1.0);
    pen.disc(c, r * 1.08, SOCKET, 1.0);
    let (at, rp) = (pen.view().at(c), r * pen.view().z);
    pen.raw(|s| match paint.kit {
        Some(kit) => glass(s, kit, f, at, rp, 0.3),
        None => disc(s, at, rp, paint.color(f), 0.2),
    });
    // the cross, one stroke after the other
    let (k, wide) = (0.72 * r, (0.24 * r).max(2.2));
    let strokes = [((-k, -k), (k, k), 0.12), ((k, -k), (-k, k), 0.24)];
    for (ink, w) in [(true, wide + 2.4), (false, wide)] {
        for (a, b, from) in strokes {
            let u = ease_out(seg(age, from, from + 0.12));
            if u > 0.0 {
                let to = (c.0 + a.0 + (b.0 - a.0) * u, c.1 + a.1 + (b.1 - a.1) * u);
                pen.line((c.0 + a.0, c.1 + a.1), to, w, if ink { SOCKET } else { CROSS }, 1.0);
            }
        }
    }
    if age >= 0.75 {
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
    use super::super::fixtures::{self, RINGS, many, names, recorded, rings, seen};
    use super::*;
    use bf_dive::record::What;

    /// The bar of `m` drawn alone at `t` over a frame of the colour `under`, its fighters plain discs in blue: the frame and
    /// its log.
    fn bar_over(bar: &TopBar, m: &Match, t: f64, under: V3) -> (Rgb8, DrawLog) {
        let (colors, rings) = (vec![BLUE; m.fighters.len()], rings(m));
        let paint = Paint {
            colors: &colors,
            rings: &rings,
            kit: None,
            stands: &[],
        };
        let mut img: Rgb8 = Img::filled(W, crate::config::H, &under.map(|c| c as u8));
        let mut log = DrawLog::new();
        bar.draw(&mut img, &mut log, t, &paint);
        (img, log)
    }

    const BLUE: V3 = [40.0, 60.0, 160.0];
    /// The LED wall behind the bar at the K.O.
    const GOLD: V3 = [255.0, 214.0, 96.0];

    fn bar_of(m: &Match) -> TopBar {
        TopBar::new(m, &names(m), seen(m))
    }

    fn at(img: &Rgb8, (x, y): (f64, f64)) -> V3 {
        let p = img.px(x as usize, y as usize);
        std::array::from_fn(|c| f64::from(p[c]))
    }

    /// The moments a fight's bar is looked at: every 0.4 s, and 0.8 s after everything that changes it, once its flashes have
    /// gone.
    fn moments(m: &Match) -> Vec<f64> {
        let until = seen(m).unwrap_or(f64::from(m.clock.bars - 1) * m.clock.bar);
        let after = |beat: f64| m.clock.at(beat) + 0.8;
        let changes = m
            .lights
            .iter()
            .map(|l| after(l.beat))
            .chain(m.outs.iter().map(|o| after(o.beat)));
        let steady = (0..152).map(|i| 0.4 * f64::from(i));
        changes
            .chain(steady)
            .filter(|&t| t >= m.clock.bar && t < until)
            .collect()
    }

    /// What the bar shows at a list of moments of the six recorded fights is what the record says: whose specials are ready,
    /// who is red, who is out, whose turn it is and which beat of it. Read off the drawn picture.
    #[test]
    fn the_bar_shows_what_the_record_says() {
        let (mut lit, mut dark, mut red, mut out, mut turns) = (0, 0, 0, 0, 0);
        for m in recorded() {
            let bar = bar_of(m);
            for t in moments(m) {
                let beat = m.clock.beat_of(t);
                let (img, log) = bar_over(&bar, m, t, [0.0; 3]);
                let mut hp = vec![1000i32; m.fighters.len()];
                for e in m.log.iter().filter(|e| e.beat <= beat) {
                    match e.what {
                        What::Hurt { who, dmg, .. } => hp[who] -= i32::from(dmg),
                        What::Heal { who, amount, .. } => hp[who] += i32::from(amount),
                        _ => {}
                    }
                }
                let gone = |f: usize| m.outs.iter().any(|o| o.who == f && o.beat <= beat);
                // whose turn it is: of those that start by now the last, unless it is out
                let turn = m.turns.iter().rfind(|t| t.start() <= beat && beat < t.hit() + 1.0);
                for f in 0..m.fighters.len() {
                    let (c, r) = bar.token(f);
                    let ball = at(&img, c);
                    let what = format!("{} at {t:.2}: fighter {f}", m.seed);
                    if gone(f) {
                        // (the cross is drawn after a third of a second)
                        let since = m
                            .outs
                            .iter()
                            .find(|o| o.who == f)
                            .map_or(0.0, |o| t - m.clock.at(o.beat));
                        if since > 0.4 {
                            assert_eq!(ball, CROSS, "{what} is crossed out");
                            out += 1;
                        }
                    } else {
                        let low = hp[f] > 0 && hp[f] <= 300;
                        assert_eq!(ball[0] > BLUE[0] + 20.0, low, "{what} has {} left: {ball:?}", hp[f]);
                        red += usize::from(low);
                    }
                    // the mover's edge is white all round, to the left of the token too
                    let its = turn.is_some_and(|t| t.who == f) && !gone(f);
                    let edge =
                        (-3..=3).map(|k| at(&img, (c.0 - MOVER_RING * MOVER_GROWS * r + 0.5 * f64::from(k), c.1)));
                    let white = edge.into_iter().any(|p| p.iter().all(|&v| v > 235.0));
                    // (not while the shards of a token that has just broken fall, some of them white)
                    let falls = m
                        .outs
                        .iter()
                        .any(|o| o.who == f && (0.0..0.8).contains(&(t - m.clock.at(o.beat))));
                    if RINGS[usize::from(m.side(f)) % 6] != RINGS[5] && !falls {
                        assert_eq!(white, its, "{what} has its turn: {its}");
                        turns += usize::from(its);
                    }
                    for slot in [Slot::Lv2, Slot::Lv3, Slot::Low] {
                        let i = pill_of(slot).expect("a special");
                        let last = m
                            .lights
                            .iter()
                            .rfind(|l| (l.who, l.slot) == (f, slot) && l.beat <= beat);
                        let ready = last.is_some_and(|l| l.on) && !gone(f);
                        let word = if bar.spots[f].small { LETTERS[i] } else { WORDS[i] };
                        let x = bar.spots[f].pills[i];
                        let near =
                            |b: &&crate::ui::Noted| b.info == word && (f64::from(b.x0 + b.x1) / 2.0 - x).abs() <= 1.0;
                        let label = log.boxes.iter().find(near);
                        assert_eq!(label.is_some(), !gone(f), "{what}: {word}");
                        let Some(b) = label else { continue };
                        // (the plate beside the word; not in its first half second, when it flashes)
                        if last.is_some_and(|l| t < m.clock.at(l.beat) + 0.55) {
                            continue;
                        }
                        let plate = at(&img, (f64::from(b.x0), f64::from(b.y0 - 1)));
                        let bright = plate.iter().copied().fold(0.0, f64::max) > 88.0;
                        assert_eq!(bright, ready, "{what}: {word} on {plate:?}");
                        if ready { lit += 1 } else { dark += 1 }
                    }
                }
            }
        }
        assert!(
            lit > 500 && dark > 500 && red > 60 && out > 60 && turns > 300,
            "{lit} {dark} {red} {out} {turns}"
        );
    }

    /// The four dots light up one after the other on the beats of every turn, the big one on its hit, at every tempo; and a
    /// fighter that misses its turn, or goes out as it begins, never has the bar's white edge: the next one has it at once.
    #[test]
    fn dots_and_edge_follow_the_turns() {
        let (mut missed, mut burnt) = (0, 0);
        for m in many() {
            let bar = bar_of(m);
            for (i, turn) in m.turns.iter().enumerate() {
                if bar.ko.is_some_and(|k| m.clock.t_hit(turn.n) >= k) {
                    continue;
                }
                // who plays in the end, if it isn't this one
                let next = m.turns[i + 1..].iter().take_while(|next| next.n == turn.n).last();
                let t = |beat: f64| m.clock.at(turn.start() + beat + 0.05);
                if let Some(next) = next {
                    // (all the others miss theirs too: it is on again at once)
                    if next.who == turn.who {
                        continue;
                    }
                    missed += 1;
                    burnt += usize::from(m.outs.iter().any(|o| o.who == turn.who && o.sn == turn.sn));
                    assert_ne!(bar.mover(t(0.0)), Some(turn.who), "{} turn {}", m.seed, turn.sn);
                    continue;
                }
                for beat in 0..=WALKS {
                    let at = t(beat as f64);
                    let (start, who) = bar.turn_at(at).expect("a turn");
                    assert_eq!((who, ((at - start) / bar.beat) as usize), (turn.who, beat));
                    let out = bar.outs[who].is_some_and(|out| out <= at);
                    assert_eq!(bar.mover(at), (!out).then_some(who));
                }
            }
        }
        assert!(missed > 60 && burnt > 3, "{missed} missed, {burnt} out as it began");
    }

    /// Everything on the bar has its own room, for every kind of fight and number of fighters: the tokens with the mover's
    /// edge, each set of pills further from the next one than its own pills from each other, the dots and the names, and all
    /// words inside the safe zone.
    #[test]
    fn everything_has_its_room() {
        for m in recorded().iter().chain(&many()[..fixtures::COUNTS.len()]) {
            let bar = bar_of(m);
            let ring = |s: &Spot| s.r * MOVER_GROWS * MOVER_RING + MOVER_W / 2.0;
            for (f, a) in bar.spots.iter().enumerate() {
                for b in &bar.spots[f + 1..] {
                    assert!(
                        (a.at.0 - b.at.0).abs() >= ring(a) + ring(b) + 2.0,
                        "{:?}: two tokens",
                        m.kind
                    );
                    let inside = a.pills[1] - a.pills[0] - a.w;
                    let gap = (a.pills[0] - b.pills[2]).max(b.pills[0] - a.pills[2]) - a.w;
                    assert!(gap >= 3.0 * inside, "{:?}: sets {gap} apart, pills {inside}", m.kind);
                }
                assert!(
                    a.at.1 + ring(a) <= if a.small { a.pill_y } else { TOP_BAR },
                    "{:?}",
                    m.kind
                );
                assert!(
                    a.at.1 - ring(a) >= if a.small { NAME_Y + 8.0 } else { BAR_TOP },
                    "{:?}",
                    m.kind
                );
                assert!(a.pill_y + PILL_H <= TOP_BAR - 3.0);
            }
            for t in moments(m).into_iter().step_by(9) {
                let (_, log) = bar_over(&bar, m, t, [0.0; 3]);
                for (i, b) in log.boxes.iter().enumerate() {
                    assert_eq!(crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0, "{b:?}");
                    let meets = |o: &&crate::ui::Noted| b.x0 < o.x1 && o.x0 < b.x1 && b.y0 < o.y1 && o.y0 < b.y1;
                    assert_eq!(
                        log.boxes[i + 1..].iter().find(meets),
                        None,
                        "{:?} at {t:.2}: {b:?}",
                        m.kind
                    );
                }
                // the beat dots stand in the middle, clear of all of it
                let (dots, y) = match m.kind {
                    MatchKind::Duel => (24.0, BIG_DOTS_Y),
                    MatchKind::Teams if m.fighters.len() == 8 => (23.0, TOKEN_Y),
                    MatchKind::Teams => (27.0, TOKEN_Y),
                    MatchKind::FreeForAll => (26.0, NAME_MID),
                };
                let clear = |x0: f64, x1: f64| x1 <= 180.0 - dots || x0 >= 180.0 + dots;
                for b in log.boxes.iter().filter(|b| f64::from(b.y0) < y && f64::from(b.y1) > y) {
                    assert!(
                        clear(f64::from(b.x0), f64::from(b.x1)),
                        "{:?}: {b:?} on the dots",
                        m.kind
                    );
                }
                for s in bar.spots.iter().filter(|_| y == TOKEN_Y) {
                    assert!(
                        clear(s.at.0 - ring(s), s.at.0 + ring(s)),
                        "{:?}: a token on the dots",
                        m.kind
                    );
                }
            }
        }
    }

    /// A Free For All's bar is one row in the order of its turns, evenly spaced; a team stands in line-up order from left to
    /// right on both sides. Under the line-up card there is no bar: the card names everyone.
    #[test]
    fn rows_stand_in_order() {
        for m in many() {
            let bar = bar_of(m);
            let x = |f: usize| bar.token(f).0.0;
            let row: Vec<f64> = match m.kind {
                MatchKind::FreeForAll => m.order.iter().flat_map(|&s| m.of_side(s)).map(x).collect(),
                _ => (0..m.fighters.len()).map(x).collect(),
            };
            let steps: Vec<f64> = row.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(steps.iter().all(|&d| d >= 34.0), "{:?}: {row:?}", m.kind);
            if m.kind == MatchKind::FreeForAll {
                assert!(steps.iter().all(|d| (d - steps[0]).abs() < 1e-9), "even: {row:?}");
            }
            assert_eq!(
                row[0] + row[row.len() - 1],
                W as f64,
                "{:?}: in the middle of the frame",
                m.kind
            );
            assert_eq!((bar.shown(0.0), bar.shown(60.97)), (0.0, 0.0));
        }
    }

    /// Every fighter's name fits beside its big token one on one, whole, and off the token.
    #[test]
    fn every_name_fits_one_on_one() {
        let m = &recorded()[0];
        for key in bf_dive::kit::KITS.iter().map(|k| crate::names::drawn(k.key)) {
            let bar = TopBar::new(m, &[key.to_string(), key.to_string()], seen(m));
            let (_, log) = bar_over(&bar, m, 10.0, [0.0; 3]);
            let its: Vec<_> = log.boxes.iter().filter(|b| b.info == key).collect();
            assert_eq!(its.len(), 2, "{key}");
            assert!(its[0].x1 <= 178 && its[1].x0 >= 182, "{key}: {its:?}");
            // (how far the token with its edge reaches at the foot of the name)
            let ((x, y), r) = bar.token(0);
            let (ring, down) = (r * MOVER_GROWS * MOVER_RING + MOVER_W / 2.0, y - f64::from(its[0].y1));
            assert!(
                f64::from(its[0].x0) >= x + (ring * ring - down * down).sqrt(),
                "{key}: {its:?}"
            );
        }
    }

    /// A side's name is its fighter, its instrument for many of one, or how many of a mixed team still stand where all their
    /// names have no room.
    #[test]
    fn sides_are_named() {
        let all = |m: &Match, t: f64| -> Vec<String> {
            let (_, log) = bar_over(&bar_of(m), m, t, [0.0; 3]);
            let words = log.boxes.into_iter().filter(|b| b.y1 < 110).map(|b| b.info);
            words.collect()
        };
        let [duel, teams, squads, _, free, _] = recorded() else {
            panic!("six fights")
        };
        assert_eq!(all(duel, 10.0), ["FLUTE", "TUBA"]);
        assert_eq!(all(squads, 10.0), ["FLUTES", "EUPHONIUMS"]);
        assert_eq!(all(teams, 10.0), ["3 LEFT", "3 LEFT"]);
        assert_eq!(all(teams, teams.clock.at(93.0)), ["1 LEFT", "2 LEFT"]);
        assert_eq!(all(free, 10.0), ["FREE FOR ALL", "4 LEFT"]);
        assert_eq!(plural("BASS SAX"), "BASS SAXES");
        assert_eq!(plural("TIMPANI"), "TIMPANI");
    }

    /// Several out at once break and are crossed out together, and the K.O. waits for the last one's flight.
    #[test]
    fn two_out_at_once() {
        let mut pairs = 0;
        for m in recorded().iter().chain(many()) {
            let bar = bar_of(m);
            for w in m.outs.windows(2).filter(|w| w[0].beat == w[1].beat) {
                let t = m.clock.at(w[0].beat);
                assert!(w.iter().all(|o| !bar.out(o.who, t - 0.01) && bar.out(o.who, t)));
                assert!(bar.ko.is_none_or(|k| k > t));
                pairs += 1;
            }
        }
        assert!(pairs > 20, "{pairs}");
    }

    /// The bar has no K.O. of its own, stands whole until the K.O. is seen, and is gone well before its letters are read; if
    /// nobody wins it stays until the last bar.
    #[test]
    fn the_bar_clears_the_wall_for_the_ko() {
        let (mut won, mut nobody) = (0, 0);
        for m in recorded().iter().chain(&many()[..48]) {
            let bar = bar_of(m);
            let last = f64::from(m.clock.bars - 1) * m.clock.bar;
            // (a fight that is won too late for the video ends with its last bar too)
            let Some(k) = seen(m).filter(|&k| k + STANDS_ON < last) else {
                assert_eq!((bar.shown(last), bar.shown(last + 0.5)), (1.0, 0.0));
                nobody += usize::from(m.winner.is_none());
                continue;
            };
            assert_eq!(bar.shown(k), 1.0);
            for t in [k - 0.5, k + 0.1, k + 0.25] {
                let (_, log) = bar_over(&bar, m, t, [0.0; 3]);
                assert!(!log.boxes.is_empty() && log.boxes.iter().all(|b| b.info != "K.O."));
            }
            let (img, _) = bar_over(&bar, m, k + PIECES_GONE.max(STANDS_ON + SLIDE_OUT) + 0.02, [0.0; 3]);
            assert!(
                img.data.iter().all(|&c| c == 0),
                "{:?}: something of the bar is left",
                m.kind
            );
            won += 1;
        }
        assert!(won > 20 && nobody > 0, "{won} won, {nobody} not");
    }

    /// A lit pill's pop and a played one's flash keep on the bar, nothing of them under its foot ([`TOP_BAR`]), where the
    /// side banner is.
    #[test]
    fn pills_pop_and_flash_on_the_bar() {
        let mut seen_changes = 0;
        for m in recorded() {
            let bar = bar_of(m);
            for &(at, f, slot, _) in &bar.pill_log {
                let p = &bar.spots[f];
                let reach = p.w / 2.0 + POP_OUT + 3.0;
                let xs = (p.pills[slot] - reach) as usize..(p.pills[slot] + reach) as usize;
                for t in [0.0, 0.05, 0.15, 0.3, 0.45].map(|dt| at + dt) {
                    // (a broken token's shards fall past the bar's foot for a moment)
                    let shards = bar.outs.iter().flatten().any(|&o| t >= o && t < o + 0.8);
                    if shards || bar.over(t) {
                        continue;
                    }
                    let (img, _) = bar_over(&bar, m, t, [0.0; 3]);
                    let under = (TOP_BAR as usize..img.h).flat_map(|y| xs.clone().map(move |x| (x, y)));
                    for (x, y) in under {
                        assert!(
                            img.px(x, y).iter().all(|&c| c == 0),
                            "{:?} at {t:.2}: ({x}, {y})",
                            m.kind
                        );
                    }
                    seen_changes += 1;
                }
            }
        }
        assert!(seen_changes > 300, "{seen_changes}");
    }

    /// Every one-letter pill reads as its letter at phone size, ready or not: a light letter on a darker plate, over whatever
    /// is under the bar (black, the K.O.'s gold, white): inside its box every pixel of the letter has its colour, and every
    /// other is much darker, so the plate's light never draws another letter round it ("3" as "B").
    #[test]
    fn one_letter_pills_read_as_light_letters() {
        const LETTER_GAP: f64 = 60.0;
        let luma = |c: V3| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        let mut looked = [0; 2];
        for m in &recorded()[1..] {
            let bar = bar_of(m);
            for t in moments(m).into_iter().step_by(7) {
                // (not while one flashes or a broken token's shards fall)
                let change = |at: f64| t >= at && t < at + 0.8;
                if bar.pill_log.iter().any(|c| change(c.0)) || bar.outs.iter().flatten().any(|&o| change(o)) {
                    continue;
                }
                for under in [[0.0; 3], GOLD, WHITE] {
                    let (img, log) = bar_over(&bar, m, t, under);
                    for b in log.boxes.iter().filter(|b| LETTERS.contains(&b.info.as_str())) {
                        let mid = f64::from(b.x0 + b.x1) / 2.0;
                        let on = |x: f64| (x - mid).abs() <= 1.0;
                        let (f, slot) = (0..bar.spots.len())
                            .find_map(|f| Some((f, bar.spots[f].pills.iter().position(|&x| on(x))?)))
                            .expect("its pill");
                        let st = bar.pill_at(f, slot, t).0;
                        let col = PillLook::of(st, RINGS[usize::from(m.side(f)) % 6], true).text;
                        let glyph = mask(&b.info, 1);
                        for (y, x) in (b.y0..b.y1).flat_map(|y| (b.x0..b.x1).map(move |x| (y, x))) {
                            let v = at(&img, (f64::from(x), f64::from(y)));
                            if glyph.row((y - b.y0) as usize)[(x - b.x0) as usize] != 0 {
                                assert!((0..3).all(|c| (v[c] - col[c]).abs() <= 2.0), "{b:?} at {t:.2}: {v:?}");
                            } else {
                                assert!(luma(v) + LETTER_GAP <= luma(col), "{b:?} at {t:.2} ({x}, {y}): {v:?}");
                            }
                        }
                        looked[usize::from(st == LIT)] += 1;
                    }
                }
            }
        }
        assert!(looked.iter().all(|&n| n > 100), "{looked:?} letters dark and lit");
    }

    /// Every pill's word stands out from its plate at least 4.5 to 1, ready or not, for every ring colour the sides wear and
    /// some darker and paler ones.
    #[test]
    fn pills_read_in_every_state() {
        let more = [
            [40.0, 40.0, 200.0],
            [90.0, 20.0, 20.0],
            [250.0, 250.0, 200.0],
            [255.0, 140.0, 200.0],
        ];
        for ring in RINGS.iter().chain(&more) {
            for (st, small) in [(DARK, true), (DARK, false), (LIT, true), (LIT, false)] {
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

    /// A token's ring stands out from the bar beside it at least 3 to 1, in every side's colour and red, over the dark, the
    /// K.O.'s gold and white.
    #[test]
    fn token_rings_read_on_the_bar() {
        let m = &recorded()[2];
        let bar = bar_of(m);
        let t = m.clock.at(m.turns[0].start()) + 0.1;
        let ((x, y), _) = bar.token((m.turns[0].who + 1) % 3);
        for ring in RINGS.iter().copied().chain([RED]) {
            for under in [INK, GOLD, WHITE] {
                let rings = vec![ring; m.fighters.len()];
                let paint = Paint {
                    colors: &rings,
                    rings: &rings,
                    kit: None,
                    stands: &[],
                };
                let mut img: Rgb8 = Img::filled(W, crate::config::H, &under.map(|c| c as u8));
                bar.draw(&mut img, &mut DrawLog::new(), t, &paint);
                let ring_px = (0..=16).map(|i| at(&img, (x - 6.0 - 0.5 * f64::from(i), y)));
                let beside = at(&img, (x - 18.0, y));
                let most = ring_px.fold(0.0, |k: f64, p| k.max(contrast(p, beside)));
                assert!(most >= 3.0, "{ring:?} over {under:?}: {most:.2} to 1");
            }
        }
    }
}
