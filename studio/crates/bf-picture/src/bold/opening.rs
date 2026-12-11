//! The opening's hooks (2026-12-09): who asked for the fight, a question to answer and each fighter's team and
//! record, on the bold card and in the ring. The design is `docs/studio/2026-12-09-intro-card-hooks-design.md`.
//!
//! Everything here is drawn only for a fight file with `picture.opening` ([`bf_core::fightfile::Opening`]) and
//! the bold effects; without it nothing runs and every frame is the one it was.
//!
//! - On the card ([`card_extras`], inside the glass, so it breaks with it): with `together` both names slam on
//!   beat 1, each fighter's block (team, record) slides in on beat 2 and VS lands on beat 3. A requester's comment
//!   is a speech bubble in the middle of the card from beat 1; VS lands on top of it and it stays.
//! - In the countdown ([`PictureCtx::opening_ui`]): WHO WINS?, the two answers, and a credit line that changes on
//!   each count.
//! - From FIGHT! the first requester's handle is on a sign in the crowd; at the K.O. the requester's pick is
//!   answered.
//!
//! The pixel font has no `@` and no `_`, which handles need. The font is the kit's and stays as it is: this
//! module draws its text through [`mask`], which knows the two.

use bf_core::dmath;
use bf_core::fightfile::Opening;
use bf_core::grid::Grid;
use bf_core::py::py_min;

use super::px::{self, Surface};
use super::{deep, ease_out};
use crate::camera::V3;
use crate::config::SAFE;
use crate::font;
use crate::img::{Img, Rgb8, RgbF};
use crate::ring::PictureCtx;
use crate::ui::{DrawLog, Kind};

/// The card's dark ink.
pub(crate) const INK: V3 = [16.0, 10.0, 26.0];
/// The card's gold: VS, the record, WHO WINS?.
pub(crate) const GOLD: V3 = [255.0, 226.0, 120.0];
/// The bubble's and the sign's paper.
pub(crate) const CREAM: V3 = [248.0, 244.0, 236.0];
/// Small grey lettering on a dark plate.
pub(crate) const PALE: V3 = [200.0, 194.0, 224.0];
/// Plain lettering on a dark plate.
pub(crate) const WHITE: V3 = [255.0, 250.0, 240.0];

/// A font pixel's advance (the font's own).
const ADV: i32 = font::ADV;
/// The most letters of a handle that are drawn.
const HANDLE_MAX: usize = 31;
/// The most letters of a comment that are drawn.
const COMMENT_MAX: usize = 120;
/// The widest a line above the ring may be.
pub(crate) const LINE_W: i32 = 304;

const AT: [&str; 7] = [".###.", "#...#", "#.###", "#.#.#", "#.###", "#....", ".###."];
const UNDERSCORE: [&str; 7] = [".....", ".....", ".....", ".....", ".....", ".....", "#####"];

/// The 7 rows of 5 pixels a character is drawn with: the font's, `@` and `_`; `None` for one nobody can draw.
fn rows(ch: char) -> Option<[[bool; 5]; 7]> {
    let own = |r: &[&str; 7]| {
        let mut out = [[false; 5]; 7];
        for (y, row) in r.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                out[y][x] = b == b'#';
            }
        }
        out
    };
    match ch {
        '@' => Some(own(&AT)),
        '_' => Some(own(&UNDERSCORE)),
        _ => font::glyph(ch),
    }
}

/// `text` as it can be drawn: upper case, only the characters [`mask`] has (an emoji or an accented letter is
/// dropped), runs of spaces made one, and at most `max` characters: a longer text ends in two dots.
pub fn clean(text: &str, max: usize) -> String {
    let mut out = String::new();
    for ch in text.chars().flat_map(char::to_uppercase) {
        if ch.is_whitespace() {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
        } else if rows(ch).is_some() {
            out.push(ch);
        }
    }
    let out = out.trim_end().to_string();
    cut(&out, max)
}

/// `text` cut to `max` characters, the last two of them dots when something was cut.
pub(crate) fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let kept: String = text.chars().take(max.saturating_sub(2)).collect();
    format!("{}..", kept.trim_end())
}

/// How wide `text` is at `scale`, in pixels.
pub fn width(text: &str, scale: u32) -> i32 {
    let n = text.chars().count() as i32;
    (n * ADV - 1).max(1) * scale as i32
}

/// `text` (already [`clean`]) as a mask at `scale`, 7 font pixels high.
pub fn mask(text: &str, scale: u32) -> Img<u8> {
    let k = scale.max(1) as usize;
    let n = text.chars().count();
    let w = (n * ADV as usize).saturating_sub(1).max(1);
    let mut m: Img<u8> = Img::new(w * k, 7 * k, 1);
    for (i, ch) in text.chars().enumerate() {
        let Some(g) = rows(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                if on {
                    let (x0, y0) = ((i * ADV as usize + gx) * k, gy * k);
                    for y in y0..y0 + k {
                        m.row_mut(y)[x0..x0 + k].fill(1);
                    }
                }
            }
        }
    }
    m
}

/// `text` at the first of `scales` at which it is at most `avail` pixels wide; at the last one it is cut to fit.
pub fn fit(text: &str, avail: i32, scales: &[u32]) -> (String, u32) {
    for &s in scales {
        if width(text, s) <= avail {
            return (text.to_string(), s);
        }
    }
    let s = scales.last().copied().unwrap_or(1);
    let max = ((avail / s as i32 + 1) / ADV).max(3) as usize;
    (cut(text, max), s)
}

// ---------------------------------------------------------------- drawing
/// The pixels `x0..x1`, `y0..y1` mixed toward `col`.
pub(crate) fn rect<S: Surface + ?Sized>(s: &mut S, x0: i32, y0: i32, x1: i32, y1: i32, col: V3, a: f64) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.mix(x, y, col, a);
        }
    }
}

/// A mask's set pixels in `col`, its top left at `(x, y)`.
pub(crate) fn put<S: Surface + ?Sized>(s: &mut S, m: &Img<u8>, x: i32, y: i32, col: V3, a: f64) {
    for my in 0..m.h {
        for (mx, &on) in m.row(my).iter().enumerate() {
            if on != 0 {
                s.mix(x + mx as i32, y + my as i32, col, a);
            }
        }
    }
}

/// Text with its top left at `(x, y)`.
pub(crate) fn text<S: Surface + ?Sized>(s: &mut S, t: &str, scale: u32, x: i32, y: i32, col: V3, a: f64) {
    put(s, &mask(t, scale), x, y, col, a);
}

/// Text over a dark outline and a drop shadow, as the captions have them.
pub(crate) fn outlined<S: Surface + ?Sized>(s: &mut S, t: &str, scale: u32, x: i32, y: i32, col: V3, a: f64) {
    let m = mask(t, scale);
    let o = font::dilate(&m, 1);
    put(s, &o, x - 1, y + 1, INK, a);
    put(s, &o, x - 1, y - 1, INK, a);
    put(s, &m, x, y, col, a);
}

/// A plate: a soft shadow, a dark outline, the fill.
pub(crate) fn plate<S: Surface + ?Sized>(s: &mut S, x0: i32, y0: i32, x1: i32, y1: i32, fill: V3, a: f64) {
    rect(s, x0 + 1, y0 + 2, x1 + 2, y1 + 3, INK, 0.45 * a);
    rect(s, x0 - 1, y0 - 1, x1 + 1, y1 + 1, INK, a);
    rect(s, x0, y0, x1, y1, fill, a);
}

/// A fighter's colour lightened so it reads on a dark plate.
pub(crate) fn tint(c: V3) -> V3 {
    c.map(|v| (v * 0.8 + 60.0).clamp(0.0, 255.0))
}

// ---------------------------------------------------------------- what a fight's opening shows
/// The opening's hooks of one fight, ready to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningFx {
    pub(crate) o: Opening,
    /// The fighters' names as the video writes them.
    pub(crate) names: [String; 2],
    pub(crate) col: [V3; 2],
    /// The requesters' handles, cleaned; the first one first.
    pub(crate) handles: Vec<String>,
    pub(crate) comment: String,
    /// The fighter the first requester backs.
    pub(crate) pick: Option<usize>,
    pub(crate) teams: Option<[String; 2]>,
}

impl OpeningFx {
    /// The hooks of the fight file's opening `o` for the fighters `names` (roster names) in the colours `col`.
    pub fn new(o: &Opening, names: &[String; 2], col: [V3; 2]) -> OpeningFx {
        let handles: Vec<String> = o
            .requested_by
            .iter()
            .map(|h| clean(h, HANDLE_MAX))
            .filter(|h| !h.is_empty())
            .collect();
        let teams = o.teams.as_ref().map(|t| [clean(&t[0], 12), clean(&t[1], 12)]);
        OpeningFx {
            pick: o.pick_side(names).filter(|_| !handles.is_empty()),
            comment: if handles.is_empty() {
                String::new()
            } else {
                clean(&o.comment, COMMENT_MAX)
            },
            handles,
            teams: teams.filter(|t| t.iter().all(|x| !x.is_empty())),
            names: [0, 1].map(|k| crate::names::drawn(&names[k]).to_string()),
            col,
            o: o.clone(),
        }
    }

    /// Whether both names slam on beat 1 (and VS on beat 3).
    pub fn together(&self) -> bool {
        self.o.together
    }

    /// Every requester's handle, in the order they were typed.
    pub fn handles(&self) -> &[String] {
        &self.handles
    }

    /// The first requester's handle.
    pub fn handle(&self) -> Option<&str> {
        self.handles.first().map(String::as_str)
    }

    /// The two answers of the question: the teams, or the fighters' names when the teams are not given or are
    /// the same.
    pub fn answers(&self) -> [&str; 2] {
        match &self.teams {
            Some([a, b]) if a != b => [a, b],
            _ => [&self.names[0], &self.names[1]],
        }
    }

    /// The credit line during count `step` (0 on "3", 1 on "2", 2 on "1") and the fighter whose colour its edge
    /// takes, if any: requested by, then the pick or a second handle, then how many more asked. A step with
    /// nothing new keeps the line before it. Without a requester it is the call to comment, if the question is on.
    pub fn credit(&self, step: usize) -> Option<(String, Option<usize>)> {
        let Some(first) = self.handle() else {
            return self.o.question.then(|| ("COMMENT BEFORE FIGHT!".to_string(), None));
        };
        let and = self.handles.get(1).map(|h| (format!("AND {h}"), None));
        let mut named = 1u32;
        let second = match self.pick {
            Some(p) => Some((format!("THEIR PICK: {}", self.names[p]), Some(p))),
            None => {
                named += u32::from(and.is_some());
                and.clone()
            }
        };
        let more = self.o.count.saturating_sub(named);
        let third = if more > 0 {
            Some((format!("+ {more} MORE ASKED FOR THIS"), None))
        } else if self.pick.is_some() {
            and
        } else {
            None
        };
        let lines = [Some((format!("REQUESTED BY {first}"), None)), second, third];
        lines.into_iter().take(step.min(2) + 1).flatten().last()
    }

    /// What the K.O. says to the requester's pick, and whether the pick won.
    pub fn answer(&self, winner: usize) -> Option<(String, bool)> {
        let (pick, handle) = (self.pick?, self.handle()?);
        let won = pick == winner;
        let word = if won { "CALLED IT" } else { "NOT TODAY" };
        Some((format!("{word}, {handle}"), won))
    }

    /// A requester's handle `name` on a sign one of the crowd holds over their head, drawn with the crowd (so the
    /// lens, the light and everything in front treat it as part of the arena): both arms up to the board's lower
    /// corners, the board in the arena's light. `(x, y)` is the holder's head on the picture and `rh` its radius,
    /// `body` their colour as drawn, `light` the crowd's light on them a channel. The original arena's card.
    pub(crate) fn held_sign(pic: &mut Rgb8, name: &str, at: (f64, f64), rh: f64, body: V3, light: V3) {
        Self::held_sign_as(pic, name, at, rh, body, light, &SignLook::CARD);
    }

    /// [`OpeningFx::held_sign`] with the board an arena's own `look` ([`SignLook`]). The board is as wide and as
    /// high as the original's, so the seats [`PictureCtx::opening_signs`] picked fit it too.
    pub(crate) fn held_sign_as(
        pic: &mut Rgb8,
        name: &str,
        (x, y): (f64, f64),
        rh: f64,
        body: V3,
        light: V3,
        look: &SignLook,
    ) {
        let (w, h) = (sign_w(name), SIGN_H);
        let (cx, top) = (x.round() as i32, (y - rh).round() as i32);
        // the board's lower edge a little above the head, centred on the holder
        let y1 = top - 2;
        let x0 = cx - w / 2;
        let y0 = y1 - h;
        let x1 = x0 + w;
        let lit = |(c, k): (V3, f64)| -> V3 {
            if look.glows {
                c
            } else {
                std::array::from_fn(|i| (c[i] * light[i] * k).clamp(0.0, 255.0))
            }
        };
        let (arm, edge) = (
            body.map(|v| (v * 1.15).min(255.0)),
            look.edge.map_or(body.map(|v| v * 0.35), lit),
        );
        // the arms, from each shoulder up and out to a hand under the board
        let reach = (2.0 * rh).round() as i32;
        let (sh, n) = (
            (y + 0.9 * rh).round() as i32,
            ((y + 0.9 * rh).round() as i32 - y1).max(1),
        );
        for sgn in [-1, 1] {
            for i in 0..=n {
                let ax = cx + sgn * ((1.5 * rh).round() as i32 + (reach - (1.5 * rh).round() as i32) * i / n);
                rect(pic, ax - 1, sh - i, ax + 1, sh - i + 1, arm, 1.0);
            }
        }
        // the board: a dark edge, the paper, a shaded lower lip, the handle
        rect(pic, x0 - 1, y0 - 1, x1 + 1, y1 + 1, edge, 1.0);
        rect(pic, x0, y0, x1, y1, lit(look.paper), 1.0);
        rect(pic, x0, y1 - 2, x1, y1, lit(look.lip), 1.0);
        match look.deco {
            SignDeco::Plain => {}
            SignDeco::Trim(c) => {
                // a painted border just inside the edge
                let c = lit(c);
                rect(pic, x0, y0, x1, y0 + 1, c, 1.0);
                rect(pic, x0, y0, x0 + 1, y1, c, 1.0);
                rect(pic, x1 - 1, y0, x1, y1, c, 1.0);
            }
            SignDeco::Planks(c) => {
                // two planks and the nail heads
                let c = lit(c);
                let mid = y0 + h / 2;
                rect(pic, x0, mid, x1, mid + 1, c, 1.0);
                for nx in [x0 + 1, x1 - 2] {
                    rect(pic, nx, y0 + 1, nx + 1, y0 + 2, c, 1.0);
                    rect(pic, nx, mid + 2, nx + 1, mid + 3, c, 1.0);
                }
            }
            SignDeco::Scroll(c) => {
                // the rolled ends, a little taller than the sheet
                let c = lit(c);
                rect(pic, x0 - 3, y0 - 2, x0 + 1, y1 + 2, c, 1.0);
                rect(pic, x1 - 1, y0 - 2, x1 + 3, y1 + 2, c, 1.0);
            }
            SignDeco::Zigzag(c) => {
                // papel picado teeth along the top
                let c = lit(c);
                let mut zx = x0;
                while zx < x1 {
                    rect(pic, zx, y0 - 2, (zx + 2).min(x1), y0, c, 1.0);
                    zx += 4;
                }
                rect(pic, x0, y1 - 3, x1, y1 - 2, c, 1.0);
            }
            SignDeco::Tubes(c) => {
                // the neon tube's frame, lit
                rect(pic, x0, y0, x1, y0 + 1, c, 1.0);
                rect(pic, x0, y1 - 1, x1, y1, c, 1.0);
                rect(pic, x0, y0, x0 + 1, y1, c, 1.0);
                rect(pic, x1 - 1, y0, x1, y1, c, 1.0);
            }
        }
        text(pic, name, 1, x0 + 4, y0 + 2, lit(look.ink), 1.0);
        // the hands over the board's lower edge
        for sgn in [-1, 1] {
            let hx = cx + sgn * reach;
            rect(pic, hx - 1, y1 - 2, hx + 1, y1 + 1, arm, 1.0);
        }
    }

    /// Fighter `k`'s record as the block writes it.
    pub(crate) fn record(&self, k: usize) -> Option<String> {
        let [w, l] = self.o.records?[k];
        Some(if w + l == 0 {
            "NEW".to_string()
        } else {
            format!("{w}-{l}")
        })
    }
}

// ---------------------------------------------------------------- the card
/// How wide a fighter's block is.
pub(crate) const BLOCK_W: i32 = 160;
pub(crate) const HEAD_H: i32 = 22;
pub(crate) const ROW_H: i32 = 24;

/// Where fighter `k`'s block has its top left once it has slid in: the left fighter's in the card's upper right
/// (under its name, whose lowest pixel row is `name_a_bottom`), the right fighter's in the lower left.
pub fn block_at(k: usize, name_a_bottom: i32) -> (i32, i32) {
    if k == 0 {
        (180, (name_a_bottom + 6).clamp(168, 200))
    } else {
        (20, 388)
    }
}

/// The card's extras at `t` over the card `out` (before the camera's zoom): the two blocks from beat 2 (the
/// requester's bubble is under the words: [`card_bubble`]). `g` is the card's own timeline (with `together` its `title`
/// times are the left name, VS on beat 3, the right name a tenth after the left). Nothing without `together`.
pub(crate) fn card_extras(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64, seed: u64, name_a_bottom: i32) {
    if !fx.together() {
        return;
    }
    if crate::bold::introlab::card_blocks(out, fx, g, t, seed, name_a_bottom) {
        return;
    }
    for k in 0..2 {
        let (team, rec) = (fx.teams.as_ref().map(|t| t[k].as_str()), fx.record(k));
        if team.is_none() && rec.is_none() {
            continue;
        }
        let u = t - g.beat - 0.03 * k as f64;
        if u < 0.0 {
            continue;
        }
        // it slides in from its own edge of the frame, in whole pixels
        let slide = ((1.0 - ease_out(u / 0.12)) * 200.0).round() as i32;
        let (bx, by) = block_at(k, name_a_bottom);
        let x0 = if k == 0 { bx + slide } else { bx - slide };
        let h = if team.is_some() { HEAD_H } else { 0 } + if rec.is_some() { ROW_H } else { 0 };
        let col = fx.col[k];
        rect(out, x0 + 2, by + 3, x0 + BLOCK_W + 2, by + h + 3, INK, 0.45);
        rect(out, x0 - 1, by - 1, x0 + BLOCK_W + 1, by + h + 1, INK, 1.0);
        let mut y = by;
        if let Some(team) = team {
            rect(out, x0, y, x0 + BLOCK_W, y + HEAD_H, col, 1.0);
            rect(out, x0, y + HEAD_H - 2, x0 + BLOCK_W, y + HEAD_H, deep(col), 1.0);
            text(out, "TEAM", 1, x0 + 6, y + 7, INK, 1.0);
            let (word, s) = fit(team, BLOCK_W - 40, &[2, 1]);
            text(out, &word, s, x0 + 34, y + if s == 2 { 3 } else { 7 }, INK, 1.0);
            y += HEAD_H;
        }
        if let Some(rec) = rec {
            rect(out, x0, y, x0 + BLOCK_W, y + ROW_H, INK, 0.92);
            rect(out, x0, y, x0 + 3, y + ROW_H, col, 1.0);
            text(out, "RECORD", 1, x0 + 9, y + 9, PALE, 1.0);
            text(out, &rec, 2, x0 + BLOCK_W - 8 - width(&rec, 2), y + 5, GOLD, 1.0);
        }
        // a few sparks where it stops
        let edge = if k == 0 { x0 as f64 } else { (x0 + BLOCK_W) as f64 };
        crate::title::bold::burst(
            out,
            seed ^ (0xB10C + k as u64),
            u - 0.10,
            (edge, f64::from(by + h / 2)),
            8,
            110.0,
            220.0,
            0.30,
            col,
        );
    }
}

/// The requester's bubble at `t` on a door's picture `out`, under the card's words: it drops in between the names
/// just after beat 1 and stays for the rest of the card, so VS lands on top of it and covers its middle.
/// Nothing without `together` or without a requester.
pub(crate) fn card_bubble(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64) {
    if !fx.together() {
        return;
    }
    let Some(handle) = fx.handle() else {
        return;
    };
    if crate::bold::introlab::card_bubble(out, fx, g, t) {
        return;
    }
    let t_in = g.title[0] + 0.14;
    let c = (180, 300);
    if t < t_in {
        return;
    }
    // it drops into place over three frames of a 30 fps video
    let u = (t - t_in) * 30.0;
    let dy = if u < 1.0 {
        -10
    } else if u < 2.0 {
        -5
    } else if u < 3.0 {
        -2
    } else {
        0
    };
    let pick = fx.pick.map(|p| (format!("MY PICK: {}", fx.names[p]), p));
    if fx.comment.is_empty() {
        // no comment: a plate with the credit
        let (name, s) = fit(handle, 280, &[2, 1]);
        let pick = fx.pick.map(|p| (format!("PICKS {}", fx.names[p]), p));
        let inner = width(&name, s)
            .max(width("REQUESTED BY", 1))
            .max(pick.as_ref().map_or(0, |(l, _)| width(l, 1)));
        let (w, h) = (inner + 22, 16 + 7 * s as i32 + if pick.is_some() { 20 } else { 8 });
        let (x0, y0) = (c.0 - w / 2, c.1 - h / 2 + dy);
        plate(out, x0, y0, x0 + w, y0 + h, INK, 1.0);
        rect(out, x0, y0, x0 + 3, y0 + h, GOLD, 1.0);
        text(out, "REQUESTED BY", 1, x0 + 12, y0 + 6, GOLD, 1.0);
        text(out, &name, s, x0 + 12, y0 + 17, WHITE, 1.0);
        if let Some((line, p)) = pick {
            text(out, &line, 1, x0 + 12, y0 + 21 + 7 * s as i32, tint(fx.col[p]), 1.0);
        }
        return;
    }
    // the whole comment: big on up to two lines, else small on up to three
    let (lines, s) = match wrap(&fx.comment, BUBBLE_W, 2) {
        Some(l) if l.len() <= 2 => (l, 2),
        _ => (wrap(&fx.comment, BUBBLE_W, 1).unwrap_or_default(), 1),
    };
    let mut lines = lines;
    if lines.len() > 3 {
        // what does not fit ends in two dots
        let per = ((BUBBLE_W + 1) / ADV) as usize;
        lines[2] = cut(&format!("{} {}", lines[2], lines[3]), per);
        lines.truncate(3);
    }
    let (name, sn) = fit(handle, BUBBLE_W, &[2, 1]);
    let pick = pick.map(|(l, p)| {
        let (l, sp) = fit(&l, BUBBLE_W, &[2, 1]);
        (l, sp, p)
    });
    let lead = 7 * s as i32 + 3 * s as i32;
    let inner = lines
        .iter()
        .map(|l| width(l, s))
        .max()
        .unwrap_or(0)
        .max(width(&name, sn))
        .max(pick.as_ref().map_or(0, |(l, sp, _)| width(l, *sp)));
    let (hn, hw) = (7 * sn as i32, lead * lines.len() as i32 - 3 * s as i32);
    let hp = pick.as_ref().map_or(0, |(_, sp, _)| 7 * *sp as i32 + 6);
    let (w, h) = ((inner + 46).max(150), 8 + hn + 6 + hw + hp + 8);
    let (x0, y0) = (c.0 - w / 2, c.1 - h / 2 + dy);
    plate(out, x0, y0, x0 + w, y0 + h, CREAM, 1.0);
    // the face of whoever wrote it
    let face = (f64::from(x0 + 18), f64::from(y0 + 18));
    px::disc(out, face, 11.0, INK, 1.0);
    px::disc(out, face, 10.0, [240.0, 138.0, 90.0], 1.0);
    rect(out, x0 + 14, y0 + 14, x0 + 16, y0 + 17, INK, 1.0);
    rect(out, x0 + 20, y0 + 14, x0 + 22, y0 + 17, INK, 1.0);
    rect(out, x0 + 14, y0 + 21, x0 + 22, y0 + 23, INK, 1.0);
    text(out, &name, sn, x0 + 36, y0 + 8, [112.0, 92.0, 160.0], 1.0);
    for (i, line) in lines.iter().enumerate() {
        text(out, line, s, x0 + 36, y0 + 8 + hn + 6 + lead * i as i32, INK, 1.0);
    }
    if let Some((line, sp, p)) = pick {
        text(out, &line, sp, x0 + 36, y0 + 8 + hn + 6 + hw + 6, deep(fx.col[p]), 1.0);
    }
}

/// The widest a line of the requester's bubble may be.
pub(crate) const BUBBLE_W: i32 = 252;

/// `text` broken at its spaces into lines at most `avail` pixels wide at `scale` (a word too long for a line is
/// broken inside it). `None` when `text` is empty.
pub(crate) fn wrap(text: &str, avail: i32, scale: u32) -> Option<Vec<String>> {
    let per = ((avail / scale as i32 + 1) / ADV).max(1) as usize;
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let mut word: Vec<char> = word.chars().collect();
        loop {
            let used = line.chars().count();
            let gap = usize::from(used > 0);
            if used + gap + word.len() <= per {
                if gap == 1 {
                    line.push(' ');
                }
                line.extend(word.iter());
                break;
            }
            if used > 0 {
                lines.push(std::mem::take(&mut line));
                continue;
            }
            // a word longer than a whole line
            line = word.drain(..per).collect();
            lines.push(std::mem::take(&mut line));
            if word.is_empty() {
                break;
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    (!lines.is_empty()).then_some(lines)
}

// ---------------------------------------------------------------- the ring
/// How tall a sign's board is, and its lettering's margin each side.
const SIGN_H: i32 = 11;
const SIGN_PAD: i32 = 4;

/// What a sign in the crowd is made of in an arena: each colour with how strongly the crowd's light lifts it
/// (the original card's paper is `CREAM` at 2.2). `glows`: the board makes its own light and is drawn as given.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SignLook {
    pub paper: (V3, f64),
    pub lip: (V3, f64),
    pub ink: (V3, f64),
    /// The outline; `None`: the holder's own colour, darkened (the original card).
    pub edge: Option<(V3, f64)>,
    pub deco: SignDeco,
    pub glows: bool,
}

/// What an arena's sign has besides its paper and its lettering.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SignDeco {
    Plain,
    /// A painted border in this colour.
    Trim((V3, f64)),
    /// A wooden board of two planks, nailed.
    Planks((V3, f64)),
    /// A scroll with rolled ends.
    Scroll((V3, f64)),
    /// Papel picado teeth along the top and a stripe at the foot.
    Zigzag((V3, f64)),
    /// A lit neon frame (drawn as given).
    Tubes(V3),
}

impl SignLook {
    /// The original arena's card: cream poster board, dark marker.
    pub(crate) const CARD: SignLook = SignLook {
        paper: (CREAM, 2.2),
        lip: (CREAM, 1.7),
        ink: (INK, 1.0),
        edge: None,
        deco: SignDeco::Plain,
        glows: false,
    };
}

/// How wide the board is for `name`.
fn sign_w(name: &str) -> i32 {
    width(name, 1) + 2 * SIGN_PAD
}

/// Where the signs' holders should be on the screen when the fight starts, in the order the requesters were typed:
/// the front row over the ring's upper right ropes (clear of both move banners), then over the upper left ropes
/// (under the left banner), then behind the ring's top corner. Further requesters take the free seat nearest
/// the top corner.
const SIGN_SPOTS: [(f64, f64); 3] = [(262.0, 132.0), (52.0, 150.0), (178.0, 118.0)];
/// The ring's top corner post on the screen when the fight starts, and how far its upper ropes drop a pixel across.
const RING_TOP: (f64, f64) = (180.0, 138.0);
const ROPE_DROP: f64 = 112.0 / 170.0;

/// The board over a head at `(x, y)` (radius `rh`) for a name `w` wide: `[x0, y0, x1, y1]`, as
/// [`OpeningFx::held_sign`] draws it.
fn board_at((x, y): (f64, f64), rh: f64, w: i32) -> [i32; 4] {
    let (cx, y1) = (x.round() as i32, (y - rh).round() as i32 - 2);
    [cx - w / 2, y1 - SIGN_H, cx - w / 2 + w, y1]
}

/// Whether a board fits: inside the safe area, over the ring's upper ropes, and two pixels clear of the boards
/// already placed.
fn board_fits(b: [i32; 4], placed: &[[i32; 4]]) -> bool {
    let [x0, y0, x1, y1] = b;
    let rope = |x: i32| RING_TOP.1 + (f64::from(x) - RING_TOP.0).abs() * ROPE_DROP;
    x0 > SAFE.0
        && x1 < SAFE.2
        && y0 > SAFE.1
        && f64::from(y1 + 3)
            < rope(x0).min(rope(x1)).min(if x0 <= 180 && 180 <= x1 {
                RING_TOP.1
            } else {
                f64::INFINITY
            })
        && placed
            .iter()
            .all(|p| x1 + 2 <= p[0] || p[2] + 2 <= x0 || y1 + 2 <= p[1] || p[3] + 2 <= y0)
}

/// The widest handle on the K.O. answer plate: the plate stays clear of the sign in the crowd beside it.
const ANSWER_W: i32 = 164;

impl PictureCtx {
    /// Who in the crowd holds a sign, and the name on it: one person for each requester, as the fight starts the
    /// one of the three front rows nearest to the requester's spot ([`SIGN_SPOTS`]) whose board fits
    /// ([`board_fits`]: in the safe area, over the ropes, clear of the other boards). A name too long for any seat
    /// is cut to fit; a requester for whom no seat is left gets no sign. Empty without a requester.
    pub(crate) fn opening_signs(&self) -> Vec<(usize, String)> {
        let Some(fx) = &self.opening else {
            return Vec::new();
        };
        let cam = self.camera(self.show.grid.t_fight);
        let crowd = &self.scene.crowd;
        let heads: Vec<V3> = crowd.iter().map(|q| [q.p[0], q.p[1] + 0.55 * q.ht, q.p[2]]).collect();
        let at = cam.wp(&heads);
        let dh = cam.depth(&heads);
        let (mut signs, mut placed): (Vec<(usize, String)>, Vec<[i32; 4]>) = (Vec::new(), Vec::new());
        for (k, handle) in fx.handles().iter().enumerate() {
            let spot = SIGN_SPOTS.get(k).copied().unwrap_or(SIGN_SPOTS[2]);
            // the whole name if a seat takes it, else cut shorter and shorter
            let found = [handle.clone(), fit(handle, 150, &[1]).0, fit(handle, 100, &[1]).0]
                .into_iter()
                .find_map(|name| {
                    let w = sign_w(&name);
                    let mut best: Option<(f64, usize)> = None;
                    for (j, q) in crowd.iter().enumerate() {
                        if q.row > 2 || signs.iter().any(|(s, _)| *s == j) || dh[j] <= 0.0 {
                            continue;
                        }
                        let rh = 0.15 * cam.f / dh[j];
                        let d = dmath::hypot(at[j].0 - spot.0, at[j].1 - spot.1);
                        if best.is_none_or(|(b, _)| d < b) && board_fits(board_at(at[j], rh, w), &placed) {
                            best = Some((d, j));
                        }
                    }
                    best.map(|(_, j)| (j, name, board_at(at[j], 0.15 * cam.f / dh[j], w)))
                });
            if let Some((j, name, board)) = found {
                placed.push(board);
                signs.push((j, name));
            }
        }
        signs
    }

    /// The opening's hooks in the ring, on the finished bytes: the lines above the ring during the countdown, the
    /// sign in the crowd from FIGHT!, and the answer to the requester's pick at the K.O. `card_closed`: the title
    /// card covers the frame.
    pub(crate) fn opening_ui(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, card_closed: bool) {
        let Some(fx) = &self.opening else {
            return;
        };
        if card_closed {
            return;
        }
        if !crate::bold::introlab::ring_words(self, fx, img, log, t) {
            self.opening_header(fx, img, log, t);
        }
        if let Some((line, won)) = fx.answer(self.win)
            && self.t_ko + 1.7 <= t
            && t < self.t_ko + 3.55
        {
            // two lines, the word then the handle, narrow enough to stand beside the fan with the sign
            let (word, handle) = line.split_once(", ").unwrap_or((&line, ""));
            let word = format!("{word},");
            let (handle, s) = fit(handle, ANSWER_W, &[2, 1]);
            let row = 7 * s as i32;
            let (w, h) = (width(&word, 2).max(width(&handle, s)) + 16, 14 + 5 + row + 8);
            // it comes up from four pixels lower
            let rise = if t < self.t_ko + 1.7 + 2.0 / 30.0 { 4 } else { 0 };
            let (x0, y0) = (180 - w / 2, 158 + rise);
            plate(img, x0, y0, x0 + w, y0 + h, if won { GOLD } else { PALE }, 1.0);
            text(img, &word, 2, 180 - width(&word, 2) / 2, y0 + 4, INK, 1.0);
            text(img, &handle, s, 180 - width(&handle, s) / 2, y0 + 4 + 14 + 5, INK, 1.0);
            log.note(x0 - 1, y0 - 1, x0 + w + 2, y0 + h + 3, Kind::Label, &line);
        }
    }

    /// WHO WINS?, the two answers and the credit line, from the card's break to FIGHT!.
    fn opening_header(&self, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let g = &self.show.grid;
        let t0 = g.t_doors.0 + 0.25;
        if !(t0 <= t && t < g.t_fight) {
            return;
        }
        let a = py_min(1.0, (g.t_fight - t) / 0.1);
        let mut y = SAFE.1 + 8;
        if fx.o.question {
            // it lands a size bigger for two frames
            let s = if t < t0 + 2.0 / 30.0 { 5 } else { 4 };
            let w = width("WHO WINS?", s);
            let (x, yy) = (180 - w / 2, y - (7 * (s as i32 - 4)) / 2);
            outlined(img, "WHO WINS?", s, x, yy, GOLD, a);
            log.note(x, yy, x + w, yy + 7 * s as i32, Kind::Caption, "WHO WINS?");
            y += 28 + 7;
            if t >= t0 + 0.10 {
                let [left, right] = fx.answers();
                let whole = format!("{left} OR {right}?");
                let s = if width(&whole, 2) <= LINE_W { 2 } else { 1 };
                let (w, h) = (width(&whole, s), 7 * s as i32 + 8);
                let x0 = 180 - w / 2;
                plate(img, x0 - 8, y, x0 + w + 8, y + h, INK, 0.9 * a);
                let step = ADV * s as i32;
                let mut x = x0;
                for (part, col) in [
                    (left.to_string(), tint(self.col[0])),
                    (" OR ".to_string(), WHITE),
                    (format!("{right}?"), tint(self.col[1])),
                ] {
                    text(img, &part, s, x, y + 4, col, a);
                    x += part.chars().count() as i32 * step;
                }
                log.note(x0 - 9, y - 1, x0 + w + 10, y + h + 3, Kind::Label, &whole);
                y += h + 6;
            }
        }
        if t < t0 + 0.18 {
            return;
        }
        let step = (1..3).filter(|&j| t >= g.count[j].0).count();
        let Some((line, side)) = fx.credit(step) else {
            return;
        };
        let (line, s) = fit(&line, 300, &[2, 1]);
        let (w, h) = (width(&line, s), 7 * s as i32 + 8);
        let x0 = 180 - w / 2;
        plate(img, x0 - 10, y, x0 + w + 8, y + h, INK, 0.9 * a);
        let edge = side.map_or(GOLD, |k| tint(self.col[k]));
        rect(img, x0 - 10, y, x0 - 7, y + h, edge, a);
        text(img, &line, s, x0, y + 4, WHITE, a);
        log.note(x0 - 11, y - 1, x0 + w + 10, y + h + 3, Kind::Label, &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> [String; 2] {
        ["FLUTE".to_string(), "TROMBONE".to_string()]
    }

    fn fx(o: Opening) -> OpeningFx {
        OpeningFx::new(&o, &names(), [[222.0, 232.0, 246.0], [120.0, 240.0, 184.0]])
    }

    #[test]
    fn clean_keeps_only_what_can_be_drawn() {
        assert_eq!(clean("  @band_kid \u{1F600}\u{e9}  22 ", 24), "@BAND_KID 22");
        assert_eq!(clean("\u{1F600}\u{1F600}", 24), "");
        assert_eq!(clean("flute   vs\ttrombone!!", 40), "FLUTE VS TROMBONE!!");
    }

    #[test]
    fn clean_cuts_with_two_dots() {
        assert_eq!(clean("abcdefghij", 6), "ABCD..");
        assert_eq!(clean("abcdef", 6), "ABCDEF");
        assert_eq!(clean("abc def ghi", 6), "ABC..");
    }

    #[test]
    fn a_comment_wraps_at_its_spaces() {
        // 6 letters a line at scale 1 in 35 pixels
        assert_eq!(
            wrap("AB CD EFG HIJKLMNOP", 35, 1).expect("lines"),
            ["AB CD", "EFG", "HIJKLM", "NOP"]
        );
        assert_eq!(wrap("   ", 35, 1), None);
        // every line fits
        for line in wrap(&"WHO WINS THIS ONE ".repeat(6), BUBBLE_W, 1).expect("lines") {
            assert!(width(&line, 1) <= BUBBLE_W, "{line}");
        }
    }

    #[test]
    fn a_board_fits_inside_the_safe_area_over_the_ropes_and_clear_of_the_others() {
        // over the upper right ropes, clear of everything
        let b = board_at((262.0, 132.0), 5.0, 120);
        assert!(board_fits(b, &[]));
        assert!(!board_fits(b, &[b]), "on another board");
        assert!(
            !board_fits(board_at((330.0, 132.0), 5.0, 120), &[]),
            "past the safe area"
        );
        assert!(
            !board_fits(board_at((178.0, 160.0), 5.0, 60), &[]),
            "on the ring's top corner"
        );
        assert!(
            !board_fits(board_at((178.0, 100.0), 5.0, 60), &[]),
            "above the safe area"
        );
        // the longest handle has somewhere to go
        assert!(board_fits(
            board_at((178.0, 118.0), 5.0, sign_w(&"W".repeat(HANDLE_MAX))),
            &[]
        ));
    }

    #[test]
    fn fit_steps_down_then_cuts() {
        assert_eq!(fit("WOODWINDS", 120, &[2, 1]), ("WOODWINDS".to_string(), 2));
        assert_eq!(fit("PERCUSSION X", 120, &[2, 1]), ("PERCUSSION X".to_string(), 1));
        let (cut, s) = fit("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 60, &[2, 1]);
        assert_eq!(s, 1);
        assert!(cut.ends_with("..") && width(&cut, 1) <= 60, "{cut}");
    }

    #[test]
    fn mask_draws_at_and_underscore() {
        let m = mask("@_", 1);
        assert_eq!((m.w, m.h), (11, 7));
        assert!((0..7).any(|y| m.row(y)[..5].iter().any(|&v| v != 0)), "the @");
        assert!(m.row(6)[6..11].iter().all(|&v| v != 0), "the underscore's line");
        assert!(m.row(0)[6..11].iter().all(|&v| v == 0));
    }

    #[test]
    fn credit_lines_follow_the_counts() {
        let all = fx(Opening {
            requested_by: vec!["@bandkid_22".into(), "@tbone.tina".into()],
            pick: Some("TROMBONE".into()),
            count: 7,
            ..Opening::default()
        });
        assert_eq!(all.credit(0).unwrap().0, "REQUESTED BY @BANDKID_22");
        assert_eq!(all.credit(1).unwrap(), ("THEIR PICK: TROMBONE".to_string(), Some(1)));
        assert_eq!(all.credit(2).unwrap().0, "+ 6 MORE ASKED FOR THIS");
        let two = fx(Opening {
            requested_by: vec!["@a".into(), "@b".into()],
            count: 2,
            ..Opening::default()
        });
        assert_eq!(two.credit(1).unwrap().0, "AND @B");
        assert_eq!(two.credit(2).unwrap().0, "AND @B", "nobody more: the line before stays");
        let one = fx(Opening {
            requested_by: vec!["@a".into()],
            ..Opening::default()
        });
        assert_eq!(one.credit(2).unwrap().0, "REQUESTED BY @A");
        let pick_and = fx(Opening {
            requested_by: vec!["@a".into(), "@b".into()],
            pick: Some("FLUTE".into()),
            ..Opening::default()
        });
        assert_eq!(pick_and.credit(2).unwrap().0, "AND @B");
        // nobody asked: the call to comment, only beside the question
        assert_eq!(fx(Opening::default()).credit(0), None);
        let q = fx(Opening {
            question: true,
            ..Opening::default()
        });
        assert_eq!(q.credit(2).unwrap().0, "COMMENT BEFORE FIGHT!");
    }

    #[test]
    fn a_pick_or_a_comment_without_a_handle_is_ignored() {
        let f = fx(Opening {
            requested_by: vec!["\u{1F600}".into()],
            pick: Some("FLUTE".into()),
            comment: "hello".into(),
            count: 4,
            ..Opening::default()
        });
        assert_eq!(f.handle(), None);
        assert_eq!(f.answer(0), None);
        assert_eq!(f.credit(1), None);
        assert!(f.comment.is_empty());
    }

    #[test]
    fn the_question_names_the_fighters_in_one_section() {
        let same = fx(Opening {
            teams: Some(["BRASS".into(), "BRASS".into()]),
            ..Opening::default()
        });
        assert_eq!(same.answers(), ["FLUTE", "TROMBONE"]);
        let two = fx(Opening {
            teams: Some(["WOODWINDS".into(), "BRASS".into()]),
            ..Opening::default()
        });
        assert_eq!(two.answers(), ["WOODWINDS", "BRASS"]);
        assert_eq!(fx(Opening::default()).answers(), ["FLUTE", "TROMBONE"]);
    }

    #[test]
    fn the_answer_follows_the_winner_and_a_new_fighter_has_no_numbers() {
        let f = fx(Opening {
            requested_by: vec!["@a".into()],
            pick: Some("TROMBONE".into()),
            records: Some([[0, 0], [7, 2]]),
            ..Opening::default()
        });
        assert_eq!(f.answer(1), Some(("CALLED IT, @A".to_string(), true)));
        assert_eq!(f.answer(0), Some(("NOT TODAY, @A".to_string(), false)));
        assert_eq!(f.record(0).as_deref(), Some("NEW"));
        assert_eq!(f.record(1).as_deref(), Some("7-2"));
    }
}
