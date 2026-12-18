//! The opening's look (2026-12-11, `docs/studio/2026-12-11-intro-style-design.md`): the requester's comment as a
//! chat comment that stays up through the count on a broadcast bar and then flies to the requester's sign, the
//! names and VS as shining metal letters, each fighter's record in a chip in the HUD (wins green, losses red), and
//! a hop on every beat until FIGHT!.
//!
//! Only for a fight with an opening that has something on ([`OpeningFx::styled`]): every other frame is the one it
//! was.

use bf_core::grid::Grid;

use super::{BUBBLE_W, GOLD, INK, OpeningFx, WHITE, board_at, fit, rect, sign_w, text, tint, width, wrap};
use crate::bold::ease_out;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::SAFE;
use crate::font;
use crate::img::Rgb8;
use crate::ring::PictureCtx;
use crate::title::words::WordLayer;
use crate::ui::{DrawLog, Kind};

/// How far the plates hop on a beat, and how long they take to settle.
const HOP_PX: f64 = 3.0;
const HOP_S: f64 = 0.16;
/// The pinned comment: how long it takes to rise from the card to the top, how long it stays after FIGHT!, and
/// how long it takes to fly to the sign.
const RISE_S: f64 = 0.22;
const PIN_HOLD: f64 = 0.2;
const PIN_FLY: f64 = 0.3;
/// Where the comment flies when the first requester has no sign on the screen.
const FLY_TO: (f64, f64) = (262.0, 118.0);
/// The chat comment's colours: the card, its edge, the comment, the heart and its number.
const CHAT: V3 = [30.0, 26.0, 48.0];
const CHAT_EDGE: V3 = [86.0, 76.0, 128.0];
const CHAT_TEXT: V3 = [226.0, 224.0, 238.0];
const HEART: V3 = [240.0, 84.0, 112.0];
const SOFT: V3 = [200.0, 196.0, 216.0];
/// The record chips: the chip, wins, the dash, losses.
const CHIP: V3 = [30.0, 26.0, 44.0];
const WINS: V3 = [110.0, 232.0, 124.0];
const DASH: V3 = [150.0, 146.0, 166.0];
const LOSSES: V3 = [255.0, 112.0, 112.0];
/// What the comment card says when the requester wrote no comment.
const NO_COMMENT: &str = "ASKED FOR THIS FIGHT";

impl OpeningFx {
    /// Whether the opening has anything on, so its look applies.
    pub(crate) fn styled(&self) -> bool {
        self.o.together
            || self.o.question
            || !self.handles.is_empty()
            || self.o.records.is_some()
            || self.teams.is_some()
    }

    /// Whether the comment stays up through the count: a requester's comment on a card that has the bubble.
    pub(crate) fn pinned(&self) -> bool {
        self.together() && !self.comment.is_empty()
    }

    /// The requester's comment as it is drawn (empty without one).
    pub(crate) fn comment(&self) -> &str {
        &self.comment
    }
}

/// How far up the opening's plates are at `t` (negative: up): they hop on every beat and settle; still from FIGHT!.
pub(crate) fn bounce(g: &Grid, t: f64) -> i32 {
    if g.beat <= 0.0 || t >= g.t_fight {
        return 0;
    }
    let ph = (t / g.beat).rem_euclid(1.0) * g.beat;
    if ph < HOP_S {
        -((HOP_PX * (1.0 - ph / HOP_S)).round() as i32)
    } else {
        0
    }
}

// ---------------------------------------------------------------- the chat comment
/// The chat comment laid out: its lines and their scale, the handle and its scale, the pick line, the count and
/// the card's size.
struct Chat {
    lines: Vec<String>,
    s: u32,
    name: String,
    sn: u32,
    pick: Option<(String, u32, usize)>,
    count: u32,
    w: i32,
    h: i32,
}

/// The heart and its number: how wide, 0 when one person asked.
fn heart_w(count: u32) -> i32 {
    if count > 1 {
        16 + width(&count.to_string(), 2) + 8
    } else {
        0
    }
}

impl Chat {
    fn of(fx: &OpeningFx) -> Option<Chat> {
        let handle = fx.handle()?;
        // the whole comment: big on up to two lines, else small on up to three
        let (lines, s) = if fx.comment.is_empty() {
            (vec![NO_COMMENT.to_string()], 1)
        } else {
            match wrap(&fx.comment, BUBBLE_W, 2) {
                Some(l) if l.len() <= 2 => (l, 2),
                _ => (wrap(&fx.comment, BUBBLE_W, 1).unwrap_or_default(), 1),
            }
        };
        let mut lines = lines;
        if lines.len() > 3 {
            let per = ((BUBBLE_W + 1) / font::ADV) as usize;
            lines[2] = super::cut(&format!("{} {}", lines[2], lines[3]), per);
            lines.truncate(3);
        }
        let count = fx.o.count.max(fx.handles.len() as u32);
        let (name, sn) = fit(handle, BUBBLE_W - heart_w(count), &[2, 1]);
        let pick = fx.pick.map(|p| {
            let (l, sp) = fit(&format!("MY PICK: {}", fx.names[p]), BUBBLE_W - 12, &[2, 1]);
            (l, sp, p)
        });
        let inner = lines
            .iter()
            .map(|l| width(l, s))
            .max()
            .unwrap_or(0)
            .max(width(&name, sn) + heart_w(count))
            .max(pick.as_ref().map_or(0, |(l, sp, _)| width(l, *sp) + 12));
        let hp = pick.as_ref().map_or(0, |(_, sp, _)| 7 * *sp as i32 + 12);
        let (w, h) = (
            (inner + 46).max(150),
            8 + 7 * sn as i32 + 6 + Chat::lines_h(&lines, s) + hp + 8,
        );
        Some(Chat {
            lines,
            s,
            name,
            sn,
            pick,
            count,
            w,
            h,
        })
    }

    fn lines_h(lines: &[String], s: u32) -> i32 {
        (7 * s as i32 + 3 * s as i32) * lines.len() as i32 - 3 * s as i32
    }
}

/// A plate with its corners cut by a pixel, an edge and a drop shadow.
#[allow(clippy::too_many_arguments)]
fn round_plate<S: Surface + ?Sized>(s: &mut S, x0: i32, y0: i32, x1: i32, y1: i32, fill: V3, edge: V3, a: f64) {
    rect(s, x0 + 2, y0 + 3, x1 + 2, y1 + 3, INK, 0.45 * a);
    rect(s, x0 + 1, y0 - 1, x1 - 1, y1 + 1, edge, a);
    rect(s, x0 - 1, y0 + 1, x1 + 1, y1 - 1, edge, a);
    rect(s, x0, y0, x1, y1, edge, a);
    rect(s, x0 + 1, y0, x1 - 1, y1, fill, a);
    rect(s, x0, y0 + 1, x1, y1 - 1, fill, a);
}

/// A small pixel heart, 14 by 12, its top left at `(x, y)`.
fn heart<S: Surface + ?Sized>(s: &mut S, x: i32, y: i32, col: V3, a: f64) {
    const ROWS: [&str; 6] = [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
    for (r, row) in ROWS.iter().enumerate() {
        for (k, ch) in row.chars().enumerate() {
            if ch == 'X' {
                let (x, y) = (x + 2 * k as i32, y + 2 * r as i32);
                rect(s, x, y, x + 2, y + 2, col, a);
            }
        }
    }
}

/// The requester's comment as a chat comment with its centre at `c`, in `a`: a dark card, an avatar with the
/// handle's first letter in the colour of the requester's pick, the handle, a heart with how many asked, the
/// comment, and the pick on a pill in its fighter's colour. Its box, or `None` without a requester. (Bar Fight's
/// line-up card pins it too.)
pub(crate) fn chat_card<S: Surface + ?Sized>(s: &mut S, fx: &OpeningFx, c: (i32, i32), a: f64) -> Option<[i32; 4]> {
    let handle = fx.handle()?;
    let ch = Chat::of(fx)?;
    let (x0, y0) = (c.0 - ch.w / 2, c.1 - ch.h / 2);
    let (x1, y1) = (x0 + ch.w, y0 + ch.h);
    round_plate(s, x0, y0, x1, y1, CHAT, CHAT_EDGE, a);
    // the avatar
    let face = (f64::from(x0 + 18), f64::from(y0 + 18));
    px::disc(s, face, 12.0, INK, a);
    px::disc(s, face, 11.0, fx.pick.map_or(GOLD, |p| tint(fx.col[p])), a);
    let initial: String = handle.chars().filter(char::is_ascii_alphanumeric).take(1).collect();
    text(s, &initial.to_uppercase(), 2, x0 + 13, y0 + 12, INK, a);
    text(s, &ch.name, ch.sn, x0 + 36, y0 + 8, WHITE, a);
    let hw = heart_w(ch.count);
    if hw > 0 {
        let hx = x1 - hw - 4;
        heart(s, hx, y0 + 9, HEART, a);
        text(s, &ch.count.to_string(), 2, hx + 18, y0 + 8, SOFT, a);
    }
    // the comment
    let top = y0 + 8 + 7 * ch.sn as i32 + 6;
    let lead = 10 * ch.s as i32;
    let ink = if fx.comment.is_empty() { SOFT } else { CHAT_TEXT };
    for (i, line) in ch.lines.iter().enumerate() {
        text(s, line, ch.s, x0 + 36, top + lead * i as i32, ink, a);
    }
    // the pick on its pill
    if let Some((line, sp, p)) = &ch.pick {
        let yp = top + Chat::lines_h(&ch.lines, ch.s) + 6;
        let lw = width(line, *sp);
        round_plate(
            s,
            x0 + 32,
            yp - 3,
            x0 + 32 + lw + 9,
            yp + 7 * *sp as i32 + 3,
            tint(fx.col[*p]),
            INK,
            a,
        );
        text(s, line, *sp, x0 + 37, yp, INK, a);
    }
    Some([x0, y0, x1, y1])
}

// ---------------------------------------------------------------- the count
/// The broadcast bar from `y0` to `y1` across the picture, in `a`: dark, with a stripe at its top and its foot in
/// the left fighter's colour on the left and the right fighter's on the right, and a faint light top line.
fn broadcast_bar(img: &mut Rgb8, col: &[V3; 2], y0: i32, y1: i32, a: f64) {
    if a <= 0.0 {
        return;
    }
    rect(img, 0, y0, 360, y1, INK, 0.84 * a);
    for (yy, split) in [(y0 - 4, 176), (y1, 184)] {
        rect(img, 0, yy, split, yy + 4, tint(col[0]), a);
        rect(img, split, yy, 360, yy + 4, tint(col[1]), a);
    }
    rect(img, 0, y0, 360, y0 + 1, [255.0, 255.0, 255.0], 0.12 * a);
}

impl PictureCtx {
    /// When the requesters' signs go up in the crowd: as the pinned comment reaches the first one, else just after
    /// FIGHT!.
    pub(crate) fn sign_from(&self) -> f64 {
        let g = &self.show.grid;
        match &self.opening {
            Some(fx) if fx.pinned() => g.t_fight + PIN_HOLD + PIN_FLY,
            _ => g.t_fight + 0.15,
        }
    }

    /// The middle of the first requester's sign on the screen at `t`, if it has one in front of the camera.
    fn first_sign_at(&self, t: f64) -> Option<(f64, f64)> {
        let (j, name) = self.signs.first()?;
        let q = self.scene.crowd.get(*j)?;
        let cam = self.camera(t);
        let head = [[q.p[0], q.p[1] + 0.55 * q.ht, q.p[2]]];
        let d = cam.depth(&head)[0];
        if d <= 0.0 {
            return None;
        }
        let b = board_at(cam.wp(&head)[0], 0.15 * cam.f / d, sign_w(name));
        Some((f64::from(b[0] + b[2]) / 2.0, f64::from(b[1] + b[3]) / 2.0))
    }

    /// The comment through the count: it lifts out of the breaking card and rises to the top onto the broadcast
    /// bar, stays there until just after FIGHT!, then flies to the first requester's sign and fades. Only while it
    /// stays there is it filed in `log`.
    pub(super) fn pinned_comment(&self, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let g = &self.show.grid;
        let (tb, end) = (g.t_doors.0, g.t_fight + PIN_HOLD);
        if !(tb <= t && t < end + PIN_FLY) {
            return;
        }
        let Some(ch) = Chat::of(fx) else {
            return;
        };
        let top = SAFE.1 + 8;
        let k = ease_out((t - tb) / RISE_S);
        let (mut cx, mut cy) = (180.0, 300.0 + (f64::from(top + ch.h / 2) - 300.0) * k);
        let (mut a, mut bar) = (1.0, k);
        if t >= end {
            let v = ease_out((t - end) / PIN_FLY);
            let (tx, ty) = self.first_sign_at(end + PIN_FLY).unwrap_or(FLY_TO);
            cx += (tx - cx) * v;
            cy += (ty - cy) * v;
            a = 1.0 - v;
            bar *= 1.0 - v;
        }
        broadcast_bar(img, &self.col, top - 10, top + ch.h + 10, bar);
        let c = (cx.round() as i32, cy.round() as i32 + bounce(g, t));
        let stands = k >= 1.0 && t < end;
        if let Some(r) = chat_card(img, fx, c, a)
            && stands
        {
            log.note(r[0] - 1, r[1] - 1, r[2] + 3, r[3] + 4, Kind::Label, &fx.comment);
        }
    }

    /// The broadcast bar behind WHO WINS?, the answers and the credit lines, `y0` to `y1`, from the card's break
    /// to FIGHT!.
    pub(super) fn header_bar(&self, img: &mut Rgb8, y0: i32, y1: i32, t: f64) {
        let g = &self.show.grid;
        let t0 = g.t_doors.0 + 0.25;
        let a = ((t - t0) / 0.12).clamp(0.0, 1.0) * ((g.t_fight - t) / 0.1).clamp(0.0, 1.0);
        broadcast_bar(img, &self.col, y0 - 10, y1 + 10, a);
    }
}

// ---------------------------------------------------------------- the HUD
/// Each fighter's record in a chip beside its name in the HUD (`bars`: each fighter's HP bar as the HUD drew it),
/// wins in green and losses in red, NEW in gold; it hops with the beat until FIGHT!.
pub(crate) fn hud_records(p: &PictureCtx, img: &mut Rgb8, bars: &[(i32, i32, i32, i32); 2], t: f64) {
    let Some(fx) = &p.opening else {
        return;
    };
    let g = &p.show.grid;
    if t >= g.t_glide {
        return;
    }
    for (k, &(xa, xb, yb0, _)) in bars.iter().enumerate() {
        let Some(r) = fx.record(k) else {
            continue;
        };
        let nw = width(crate::names::drawn(&p.names[k]), 1);
        let rw = width(&r, 1);
        let x = if k == 0 { xa + nw + 5 } else { xb - nw - 5 - rw - 6 };
        let y = yb0 - 10 + bounce(g, t);
        rect(img, x - 2, y - 1, x + rw + 3, y + 8, INK, 1.0);
        rect(img, x - 1, y, x + rw + 2, y + 7, CHIP, 1.0);
        match r.split_once('-') {
            Some((wins, losses)) => {
                text(img, wins, 1, x, y, WINS, 1.0);
                let xd = x + width(wins, 1) + 1;
                text(img, "-", 1, xd, y, DASH, 1.0);
                text(img, losses, 1, xd + width("-", 1) + 1, y, LOSSES, 1.0);
            }
            None => text(img, &r, 1, x, y, GOLD, 1.0),
        }
    }
}

// ---------------------------------------------------------------- the card's names
/// A name or VS of the card as shining metal, before it goes on the card: pale at the top, its colour `col` (the
/// colour it was stamped in) in the middle, a darker shade at the foot, and a glint sweeping across on each beat.
pub(crate) fn shine(wl: &mut WordLayer, col: V3, beat: f64, t: f64) {
    let (w, h) = (wl.w, wl.h);
    if w == 0 || beat <= 0.0 {
        return;
    }
    let near = |p: &[f64], c: V3| (p[0] - c[0]).abs() + (p[1] - c[1]).abs() + (p[2] - c[2]).abs() < 6.0;
    let pale = col.map(|c| (c * 0.55 + 255.0 * 0.45).clamp(0.0, 255.0));
    let fills: Vec<usize> = (0..w * h)
        .filter(|&m| {
            wl.alpha[m] > 0.5 && (near(&wl.rgb[m * 3..m * 3 + 3], col) || near(&wl.rgb[m * 3..m * 3 + 3], pale))
        })
        .collect();
    let (Some(top), Some(bot)) = (fills.iter().map(|m| m / w).min(), fills.iter().map(|m| m / w).max()) else {
        return;
    };
    let light = col.map(|c| c * 0.3 + 255.0 * 0.7);
    let dark = col.map(|c| c * 0.62);
    let ph = (t / beat).rem_euclid(1.0) * beat;
    let glint = (ph < 0.34).then(|| -12.0 + (w as f64 + 30.0) * ph / 0.34);
    for m in fills {
        let (bx, by) = (m % w, m / w);
        let f = (by - top) as f64 / (bot - top).max(1) as f64;
        let mut c = if f < 0.45 {
            let u = f / 0.45;
            [0, 1, 2].map(|k| light[k] + (col[k] - light[k]) * u)
        } else {
            let u = (f - 0.45) / 0.55;
            [0, 1, 2].map(|k| col[k] + (dark[k] - col[k]) * u)
        };
        if near(&wl.rgb[m * 3..m * 3 + 3], pale) && f < 0.5 {
            c = c.map(|v| v * 0.5 + 255.0 * 0.5);
        }
        if let Some(g) = glint {
            let d = bx as f64 + (by - top) as f64 * 0.55 - g;
            if (-2.5..2.5).contains(&d) {
                c = c.map(|v| v * 0.12 + 255.0 * 0.88);
            }
        }
        wl.rgb[m * 3..m * 3 + 3].copy_from_slice(&c);
    }
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Opening;

    use super::*;

    fn fx(o: Opening) -> OpeningFx {
        let names = ["FLUTE".to_string(), "TROMBONE".to_string()];
        OpeningFx::new(&o, &names, [[222.0, 232.0, 246.0], [120.0, 240.0, 184.0]])
    }

    #[test]
    fn nothing_on_is_not_styled_and_a_comment_needs_the_card() {
        assert!(!fx(Opening::default()).styled());
        let o = Opening {
            requested_by: vec!["bandkid_22".into()],
            comment: "flute vs trombone please".into(),
            ..Default::default()
        };
        assert!(fx(o.clone()).styled() && !fx(o.clone()).pinned());
        assert!(fx(Opening { together: true, ..o }).pinned());
    }

    #[test]
    fn the_heart_counts_the_larger_of_the_count_and_the_handles() {
        let o = Opening {
            requested_by: vec!["a".into(), "b".into(), "c".into()],
            comment: "go".into(),
            count: 2,
            ..Default::default()
        };
        assert_eq!(Chat::of(&fx(o.clone())).map(|c| c.count), Some(3));
        let o = Opening { count: 7, ..o };
        assert_eq!(Chat::of(&fx(o)).map(|c| c.count), Some(7));
        assert_eq!(heart_w(1), 0, "one asker: no heart");
    }

    #[test]
    fn without_a_comment_the_card_says_they_asked() {
        let o = Opening {
            requested_by: vec!["bandkid_22".into()],
            ..Default::default()
        };
        assert_eq!(Chat::of(&fx(o)).map(|c| c.lines), Some(vec![NO_COMMENT.to_string()]));
        assert!(Chat::of(&fx(Opening::default())).is_none(), "nobody asked: no card");
    }

    #[test]
    fn the_bounce_hops_on_the_beat_and_stops_at_fight() {
        let g = Grid::new(132.0);
        assert_eq!(bounce(&g, g.beat * 2.0), -3);
        assert_eq!(bounce(&g, g.beat * 2.0 + 0.2), 0);
        assert_eq!(bounce(&g, g.t_fight), 0);
        assert_eq!(bounce(&g, g.t_fight + 0.01), 0);
    }
}
