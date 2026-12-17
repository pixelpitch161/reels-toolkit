//! The top bar (design 6.2 TB2, TU1, PO1, KO1; the kit's `hud13`, `token13`, `shatter13`, `beats13`, `pills11`,
//! `pips11`): a token for every fighter, the mover's edged white, one standing on an edge square red and shaking; the
//! LV2, LV3 and LOW pills under each side (squads and one on one) or under each fighter (mixed pairs and Free For
//! All); one row with every fighter's token in a Free For All (its turn and beat dots in the names' row, no VS);
//! round dots by the token in a one on one; a fallen fighter's token
//! shattering into an empty socket; the eight beat dots of the turn (the fifth, the one, red); at the K.O. the losing
//! half cracking off and falling (in a Free For All the whole row but the winner's token) while K.O. stays in gold.
//! Over the last bar the bar of the line-up slides back down over it, so the last frame meets frame 0.
//!
//! Every word is filed in the draw log while it stands still, inside the safe zone, at least as big as boxing's
//! smallest HUD words (the font at scale 1 with an ink edge; the names and the turn at scale 2 where they fit). The
//! bar runs from the safe zone's top to [`TOP_BAR`].

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::stage::Stage;

use super::banner::TOP_BAR;
use super::fighters::{BallLook, ball, seg};
use super::pen::{Pen, Rgba, View};
use super::places::Places;
use super::sprites::BallSprites;
use crate::bold::opening::{mask, width};
use crate::bold::px::{Surface, rnd};
use crate::camera::V3;
use crate::config::{SAFE, W};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// The bar's top: the safe zone's.
pub(super) const BAR_TOP: f64 = SAFE.1 as f64;
/// The bar's height.
const BAR_H: f64 = TOP_BAR - BAR_TOP;
/// The bar's middle, up and down.
const BAR_MID: f64 = BAR_TOP + BAR_H / 2.0;
/// The top of the names' row (scale 2 words, with their ink edge from the bar's top).
const NAME_Y: f64 = 97.0;
/// The names' row's middle, where a Free For All's beat dots are.
const NAME_MID: f64 = NAME_Y + 7.0;
/// The widest a side's name is on the bar: room beside the turn in the middle.
const NAME_W: i32 = 110;
/// The middle of the tokens' row, where the beat dots are too.
const TOKEN_Y: f64 = 126.0;
/// A token's radius.
const TOKEN_R: f64 = 8.0;
/// The top of the pills' row, and a pill's height.
const PILL_Y: f64 = 140.0;
const PILL_H: f64 = 11.0;
/// A worded pill's (LV2, LV3, LOW) width and the step between pills; a one-letter pill's.
const PILL_W: f64 = 25.0;
const PILL_STEP: f64 = 27.0;
const SMALL_W: f64 = 9.0;
const SMALL_STEP: f64 = 11.0;
/// Where a Free For All's tokens run: from the first's middle to the last's, at most this far apart.
const FFA_X: (f64, f64) = (38.0, 322.0);
const FFA_STEP: f64 = 70.0;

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
/// A beat dot still to come.
const DOT_OFF: V3 = [52.0, 50.0, 63.0];
/// A used pill.
const USED: V3 = [42.0, 40.0, 52.0];
const USED_EDGE: V3 = [74.0, 72.0, 88.0];
const USED_TEXT: V3 = [106.0, 104.0, 122.0];
/// An empty socket.
const SOCKET: V3 = [22.0, 20.0, 28.0];

/// Where a piece of text is held: its left end, its middle or its right end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Centre,
    Right,
}

/// A ball on the screen (a token) is drawn at this size against the kit's for each pixel of its radius: its ring is
/// as far out and as wide as a stage ball's at `k` = this times the radius.
pub(super) const TOKEN_K: f64 = 0.1;

/// What a fighter is drawn with on the screen, by fighter.
pub struct Paint<'a> {
    /// Each fighter's colour.
    pub colors: &'a [V3],
    /// Each fighter's ring's colour.
    pub rings: &'a [V3],
    /// Each fighter's ball pictures.
    pub sprites: &'a [BallSprites],
}

impl Paint<'_> {
    fn color(&self, f: usize) -> V3 {
        self.colors.get(f).copied().unwrap_or([200.0; 3])
    }

    pub(super) fn ring(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
    }

    /// Fighter `f`'s ball at `c`, radius `r`, in `a`, on the screen through `pen`.
    pub(super) fn ball(&self, pen: &mut Pen, f: usize, c: (f64, f64), r: f64, a: f64) {
        let look = BallLook {
            col: self.color(f),
            ring: self.ring(f),
            angle: 0.0,
            squash: 1.0,
            alpha: a,
            white: 0.0,
        };
        ball(pen, self.sprites.get(f), c, r, r * TOKEN_K, &look);
    }
}

/// The set pixels of `m` in `col`, its top left at `(x, y)`.
fn put(s: &mut dyn Surface, m: &Img<u8>, x: i32, y: i32, col: V3, a: f64) {
    for my in 0..m.h {
        for (mx, &on) in m.row(my).iter().enumerate() {
            if on != 0 {
                s.mix(x + mx as i32, y + my as i32, col, a);
            }
        }
    }
}

/// Writes `text` (the pixel font, with `@` and `_`) at `scale`, its top at `y` and held at `x` by `align`, in `col`
/// over a one-pixel `ink` edge when given, through `pen` (whose view is the screen, or a layer of it). Its box on the
/// screen, the edge in it.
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
            put(s, &font::dilate(&m, 1), lx - 1, ly - 1, ink, a);
        }
        put(s, &m, lx, ly, col, a);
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
    /// When the last bar starts.
    last: f64,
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
    /// Each dive's landing: who, when.
    outs: Vec<(usize, f64)>,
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

impl TopBar {
    /// The top bar of the recorded match `m`, with the fighters' `names` as the video writes them.
    pub fn new(m: &Match, names: &[String]) -> TopBar {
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
            let step = if m.kind == MatchKind::Pairs { 44.0 } else { 26.0 };
            let first = if m.kind == MatchKind::Pairs { 40.0 } else { 32.0 };
            for side in 0..2u8 {
                for (i, f) in (0..nf).filter(|&f| sides[f] == side).enumerate() {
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
                            24.0 + PILL_W / 2.0 + PILL_STEP * i
                        } else {
                            W as f64 - 24.0 - PILL_W / 2.0 - PILL_STEP * (2.0 - i)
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
            .flat_map(|t| t.outs.iter().map(|o| (o.who, o.t)))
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
                    .map(|o| o.t)
                    .filter(|&t| t <= card.t_start)
                    .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t))))
                    .unwrap_or(card.t_start)
            })
            .collect();
        ends.extend(m.t_ko);
        let rounds = ends.into_iter().zip(m.rounds.iter().copied()).collect();
        let bar = m.clock.bar;
        TopBar {
            kind: m.kind,
            stage: Stage { n: m.stage },
            bar,
            beat: bar / 4.0,
            last: (f64::from(m.clock.bars) - 1.0) * bar,
            t_ko: m.t_ko,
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

    /// The bar at `t` on the frame `img`, its words filed in `log`; `places` says where each fighter stands.
    pub fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, places: &Places, paint: &Paint) {
        if t >= self.last {
            // the line-up's bar slides back down over the K.O.'s
            let u = ease_out(seg(t, self.last, self.last + 0.3));
            if u >= 1.0 {
                self.draw_at(img, Some(log), 0.0, places, paint);
                return;
            }
            self.draw_at(img, None, t, places, paint);
            let mut layer: Img<u8> = Img::new(W, BAR_H as usize + 2, 4);
            let view = View {
                cx: W as f64 / 2.0,
                cy: BAR_MID,
                z: 1.0,
                w: W as f64,
                h: layer.h as f64,
            };
            self.paint_halves(
                &mut Pen::new(&mut Rgba(&mut layer), view),
                None,
                0.0,
                places,
                paint,
                None,
            );
            self.paint_centre(&mut Pen::new(&mut Rgba(&mut layer), view), None, 0.0, paint);
            let dy = -(1.0 - u) * (BAR_H + 4.0);
            Pen::new(img, screen()).sprite(
                (W as f64 / 2.0, BAR_MID + dy),
                W as f64 / 2.0,
                &layer,
                0.0,
                1.0,
                1.0,
                1.0,
            );
            return;
        }
        self.draw_at(img, Some(log), t, places, paint);
    }

    /// The bar as it stands at `t`, with the K.O.'s break.
    fn draw_at(&self, img: &mut Rgb8, mut log: Option<&mut DrawLog>, t: f64, places: &Places, paint: &Paint) {
        let ko_age = self
            .t_ko
            .filter(|_| self.winner.is_some())
            .map(|k| t - k)
            .filter(|&a| a >= 0.0);
        let ffa = self.kind == MatchKind::FreeForAll;
        // a Free For All's winner's token stays as the rest of the row breaks off at the K.O.
        let winner_token = if ffa && ko_age.is_some() {
            self.winner.and_then(|w| self.sides.iter().position(|&s| s == w))
        } else {
            None
        };
        for half in 0..2u8 {
            // does this half break off?
            let breaks = ko_age.filter(|_| ffa || Some(half) != self.winner);
            match breaks {
                None => {
                    let mut pen = Pen::new(img, screen());
                    self.paint_half(&mut pen, log.as_deref_mut(), t, places, paint, half, winner_token);
                }
                Some(age) if age > 0.95 => {}
                Some(age) => {
                    let cx = if half == 0 { W as f64 / 4.0 } else { W as f64 * 0.75 };
                    let mut layer: Img<u8> = Img::new(W / 2, BAR_H as usize + 2, 4);
                    let view = View {
                        cx,
                        cy: BAR_MID,
                        z: 1.0,
                        w: (W / 2) as f64,
                        h: layer.h as f64,
                    };
                    let mut surface = Rgba(&mut layer);
                    let mut pen = Pen::new(&mut surface, view);
                    self.paint_half(&mut pen, None, t, places, paint, half, winner_token);
                    let u = (age - 0.14).max(0.0);
                    let sign = if half == 0 { -1.0 } else { 1.0 };
                    let a = 1.0 - ((age - 0.55) / 0.4).clamp(0.0, 1.0);
                    Pen::new(img, screen()).sprite(
                        (cx + sign * 40.0 * u, BAR_MID + 330.0 * u * u),
                        W as f64 / 4.0,
                        &layer,
                        sign * 1.1 * u * u,
                        1.0,
                        1.0,
                        a,
                    );
                }
            }
        }
        let mut pen = Pen::new(img, screen());
        if let (Some(f), Some(age)) = (winner_token, ko_age) {
            // the winner's token glides to the row's left end, clear of the K.O. in the middle
            let dx = (FFA_X.0 - self.xs[f]) * ease(seg(age, 0.2, 0.6));
            self.paint_token(&mut pen, f, t, places, paint, dx);
            if let Some(i) = self.pills.iter().position(|p| p.holder == f) {
                self.paint_pills(&mut pen, log.as_deref_mut(), t, i, paint, dx);
            }
        }
        if let Some(age) = ko_age.filter(|&a| a < 0.35) {
            // the crack down the middle
            let a = 1.0 - age / 0.35;
            let x0 = W as f64 / 2.0;
            let pts = [
                (x0, BAR_TOP),
                (x0 + 5.0, BAR_TOP + 12.0),
                (x0 - 4.0, BAR_TOP + 24.0),
                (x0 + 4.0, BAR_TOP + 38.0),
                (x0 - 2.0, TOP_BAR),
            ];
            for w in pts.windows(2) {
                pen.line(w[0], w[1], 3.0, WHITE, a);
            }
        }
        self.paint_centre(&mut pen, log, t, paint);
    }

    /// Both halves, as at `t`, through `pen`, but `skip`'s token.
    fn paint_halves(
        &self,
        pen: &mut Pen,
        mut log: Option<&mut DrawLog>,
        t: f64,
        places: &Places,
        paint: &Paint,
        skip: Option<usize>,
    ) {
        for half in 0..2u8 {
            self.paint_half(pen, log.as_deref_mut(), t, places, paint, half, skip);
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
        let x0 = if left { 0.0 } else { W as f64 / 2.0 };
        pen.rect(x0, BAR_TOP, W as f64 / 2.0, BAR_H, BAR_BG, 0.86);
        pen.rect(x0, TOP_BAR - 1.5, W as f64 / 2.0, 1.5, WHITE, 0.18);
        let (nx, align) = if left {
            (24.0, Align::Left)
        } else {
            (W as f64 - 24.0, Align::Right)
        };
        if self.kind == MatchKind::FreeForAll {
            // the turn on the left while one is played (its beat dots in the middle), else the kind
            let text = if left {
                self.turn_at(t)
                    .filter(|m| m.card.is_none())
                    .map_or("FREE FOR ALL".to_string(), |m| format!("TURN {}", m.n))
            } else {
                let left_in = if t < self.bar {
                    self.sides.len()
                } else {
                    places.on_stage(t).len()
                };
                format!("{left_in} LEFT")
            };
            let b = write(pen, &text, 2, (nx, NAME_Y), align, WHITE, Some(INK), 1.0);
            note(log.as_deref_mut(), b, &text);
        } else {
            let side = half;
            let col = self
                .sides
                .iter()
                .position(|&s| s == side)
                .map_or(WHITE, |f| paint.ring(f));
            let s = self.name_scale();
            let name = cut_to(&self.names[side as usize], NAME_W, s);
            let y = NAME_Y + if s == 1 { 3.5 } else { 0.0 };
            let b = write(pen, &name, s, (nx, y), align, col, Some(INK), 1.0);
            note(log.as_deref_mut(), b, &name);
            if self.kind == MatchKind::Duel {
                self.paint_round_dots(pen, t, side, col);
            }
        }
        for f in 0..self.sides.len() {
            if Some(f) == skip || (self.xs[f] < W as f64 / 2.0) != left {
                continue;
            }
            self.paint_token(pen, f, t, places, paint, 0.0);
        }
        for i in 0..self.pills.len() {
            let p = &self.pills[i];
            if Some(p.holder) == skip || (p.xs[1] < W as f64 / 2.0) != left {
                continue;
            }
            self.paint_pills(pen, log.as_deref_mut(), t, i, paint, 0.0);
        }
    }

    /// The scale of both sides' names: 2 when both fit [`NAME_W`] at it, else 1.
    fn name_scale(&self) -> u32 {
        if self.names.iter().all(|n| width(n, 2) <= NAME_W) {
            2
        } else {
            1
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
            let dx = 21.0 + 12.0 * i as f64;
            let x = if side == 0 { token + dx } else { token - dx };
            let on = i < won.len();
            let pop = if on && i == won.len() - 1 {
                bump(seg(t, won[i], won[i] + 0.5))
            } else {
                0.0
            };
            let r = 3.2 + 1.6 * pop;
            pen.disc((x, y), r, if on { col } else { USED }, 1.0);
            pen.ring((x, y), r, 1.2, if on { WHITE } else { USED_EDGE }, 0.9);
        }
    }

    /// The fighter at `t`: whose turn it is (with the mover's turn), before the K.O.
    fn turn_at(&self, t: f64) -> Option<&Mark> {
        if t < self.bar || self.t_ko.is_some_and(|k| t >= k) {
            return None;
        }
        self.turns.iter().find(|m| t >= m.t_start && t < m.t_end)
    }

    /// Fighter `f`'s token at `t`: its ball in its ring, edged white while it moves, red and shaking on an edge
    /// square; a fallen one's shattering into an empty socket.
    fn paint_token(&self, pen: &mut Pen, f: usize, t: f64, places: &Places, paint: &Paint, shift: f64) {
        let c = (self.xs[f] + shift, TOKEN_Y);
        let sq = if t < self.bar {
            places.at(f, 0.0)
        } else {
            places.at(f, t)
        };
        let Some(sq) = sq else {
            let fell = self
                .outs
                .iter()
                .filter(|&&(who, at)| who == f && at <= t)
                .map(|&(_, at)| at)
                .fold(f64::NEG_INFINITY, f64::max);
            shatter(pen, c, t - fell, paint, f);
            return;
        };
        let edge = t >= self.bar && self.t_ko.is_none_or(|k| t < k) && self.stage.is_edge(sq);
        let dx = if edge { dmath::sin(t * 46.0) * 1.3 } else { 0.0 };
        if self.turn_at(t).and_then(|m| m.mover) == Some(f) {
            pen.ring(c, TOKEN_R + 5.0, 2.2, WHITE, 0.95);
        }
        let at = (c.0 + dx, c.1);
        paint.ball(pen, f, at, TOKEN_R, 1.0);
        if edge {
            let a = 0.55 + 0.45 * dmath::sin(t * 6.0).abs();
            pen.ring(at, TOKEN_R + 3.6, 2.6, RED, a);
        }
    }

    /// The bar's middle at `t`: VS before the first turn, TURN and its eight beat dots during a turn (the one
    /// red), ROUND during a round card, K.O. in gold from the K.O.
    fn paint_centre(&self, pen: &mut Pen, log: Option<&mut DrawLog>, t: f64, paint: &Paint) {
        let cx = W as f64 / 2.0;
        // a Free For All's K.O. comes once its row has broken away from the middle
        let ko_word = if self.kind == MatchKind::FreeForAll { 0.35 } else { 0.0 };
        if let Some(k) = self.t_ko.filter(|&k| t >= k) {
            let k = k + ko_word;
            if t < k {
                return;
            }
            let pop = bump(seg(t, k, k + 0.35));
            let scale = if pop > 0.5 { 4 } else { 3 };
            let b = write(
                pen,
                "K.O.",
                scale,
                (cx, TOKEN_Y - 3.5 * f64::from(scale)),
                Align::Centre,
                GOLD,
                Some(INK),
                1.0,
            );
            note(log, b, "K.O.");
            return;
        }
        let ffa = self.kind == MatchKind::FreeForAll;
        if t < self.bar {
            if ffa {
                // a Free For All's one row has no sides to set against each other
                return;
            }
            let b = write(
                pen,
                "VS",
                3,
                (cx, TOKEN_Y - 10.5),
                Align::Centre,
                VS_GOLD,
                Some(INK),
                1.0,
            );
            note(log, b, "VS");
            return;
        }
        let Some(turn) = self.turns.iter().find(|m| t >= m.t_start && t < m.t_end) else {
            return;
        };
        if let Some(round) = turn.card {
            let text = format!("ROUND {round}");
            let b = write(pen, &text, 2, (cx, TOKEN_Y - 7.0), Align::Centre, WHITE, Some(INK), 1.0);
            note(log, b, &text);
            return;
        }
        // a Free For All's turn stands on the left of the names' row, its beat dots in the middle of it
        let dots_y = if ffa {
            NAME_MID
        } else {
            let text = format!("TURN {}", turn.n);
            let b = write(pen, &text, 2, (cx, NAME_Y), Align::Centre, WHITE, Some(INK), 1.0);
            note(log, b, &text);
            TOKEN_Y
        };
        let col = turn.mover.map_or(USED_EDGE, |f| paint.ring(f));
        let now = ((t - turn.t_start) / self.beat).floor() as i64;
        for i in 0..8 {
            let x = cx - 45.0 + 12.0 * i as f64 + if i >= 4 { 6.0 } else { 0.0 } - 3.0;
            let (on, one) = (i64::from(i) <= now, i == 4);
            let r = if on { 4.3 } else { 3.3 };
            let fill = match (on, one) {
                (true, true) => RED,
                (true, false) => col,
                _ => DOT_OFF,
            };
            pen.disc((x, dots_y), r, fill, 1.0);
            if one {
                pen.ring((x, dots_y), 4.6, 1.5, RED, if on { 0.95 } else { 0.8 });
            } else if on {
                pen.ring((x, dots_y), r, 1.2, [0.0; 3], 0.9);
            }
        }
    }

    /// Pill `slot` of set `set` at `t`: its state and when it came to it.
    fn pill_at(&self, set: usize, slot: usize, t: f64) -> (u8, f64) {
        self.pill_log
            .iter()
            .rfind(|&&(at, s, k, _)| s == set && k == slot && at <= t)
            .map_or((LOCKED, f64::NEG_INFINITY), |&(at, _, _, st)| (st, at))
    }

    /// Set `set`'s three pills at `t`: dark while locked, lit in the side's colour (popping as they light), grey and
    /// struck through once fired (with a white flash as they fire).
    fn paint_pills(&self, pen: &mut Pen, mut log: Option<&mut DrawLog>, t: f64, set: usize, paint: &Paint, shift: f64) {
        let p = &self.pills[set];
        let words: [&str; 3] = if p.small {
            ["2", "3", "L"]
        } else {
            ["LV2", "LV3", "LOW"]
        };
        for (slot, word) in words.iter().enumerate() {
            let (st, at) = self.pill_at(set, slot, t);
            let mid = p.xs[slot] + shift;
            let (x, w) = (mid - p.w / 2.0, p.w);
            let ring = paint.ring(p.holder);
            let ink_text;
            let a_text;
            match st {
                LIT => {
                    pen.rrect(x - 1.0, PILL_Y - 1.0, w + 2.0, PILL_H + 2.0, 4.0, INK, 1.0);
                    pen.rrect(x, PILL_Y, w, PILL_H, 3.0, ring, 1.0);
                    (ink_text, a_text) = (INK, 1.0);
                    let pop = seg(t, at, at + 0.5);
                    if at > 0.05 && pop < 1.0 {
                        let c = (mid, PILL_Y + PILL_H / 2.0);
                        pen.ring(c, 8.0 + 10.0 * pop, 2.0, WHITE, 1.0 - pop);
                    }
                }
                FIRED => {
                    pen.rrect(x - 1.0, PILL_Y - 1.0, w + 2.0, PILL_H + 2.0, 4.0, USED_EDGE, 1.0);
                    pen.rrect(x, PILL_Y, w, PILL_H, 3.0, USED, 1.0);
                    (ink_text, a_text) = (USED_TEXT, 1.0);
                }
                _ => {
                    pen.rrect(x - 1.0, PILL_Y - 1.0, w + 2.0, PILL_H + 2.0, 4.0, ring, 0.6);
                    pen.rrect(x, PILL_Y, w, PILL_H, 3.0, BAR_BG, 1.0);
                    (ink_text, a_text) = (ring, 0.75);
                }
            }
            let b = write(
                pen,
                word,
                1,
                (mid + 0.5, PILL_Y + 2.0),
                Align::Centre,
                ink_text,
                None,
                a_text,
            );
            note(log.as_deref_mut(), b, word);
            if st == FIRED {
                pen.line(
                    (x + 2.0, PILL_Y + PILL_H - 2.0),
                    (x + w - 2.0, PILL_Y + 2.0),
                    1.4,
                    [138.0, 136.0, 154.0],
                    0.9,
                );
                let fire = 1.0 - seg(t, at, at + 0.45);
                if fire > 0.0 {
                    pen.rrect(x - 2.0, PILL_Y - 2.0, w + 4.0, PILL_H + 4.0, 4.0, WHITE, fire);
                }
            }
        }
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
/// cracks into shards that fall away and leaves an empty socket.
fn shatter(pen: &mut Pen, c: (f64, f64), age: f64, paint: &Paint, f: usize) {
    pen.disc(c, TOKEN_R + 0.5, SOCKET, 0.9);
    pen.ring(c, TOKEN_R + 2.5, 1.6, USED_EDGE, 0.9);
    if !(0.0..0.75).contains(&age) {
        return;
    }
    if age < 0.06 {
        paint.ball(pen, f, c, TOKEN_R, 1.0);
        pen.ring(c, TOKEN_R + 3.0, 3.0, WHITE, 1.0);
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
    pen.ring(c, TOKEN_R + 2.0 + 16.0 * age, 2.0, WHITE, a * 0.8);
}
