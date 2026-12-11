//! THROWAWAY try-outs for the intro card brainstorm (2026-12-11, thread "Make the intro card easier to read").
//!
//! `BF_INTROLAB="IT1,IC2"` switches codes on; without the variable nothing here changes a frame. The codes are the
//! idea page's. None of this is for merging: a picked idea is built properly, in its own design.

use std::sync::OnceLock;

use bf_core::grid::Grid;

use super::opening::{
    BLOCK_W, CREAM, GOLD, HEAD_H, INK, OpeningFx, PALE, ROW_H, WHITE, cut, fit, outlined, plate, put, rect, text, tint,
    width, wrap,
};
use super::px::{self, Surface};
use super::{deep, ease_out};
use crate::camera::V3;
use crate::font;
use crate::img::{Rgb8, RgbF};
use crate::ring::PictureCtx;
use crate::ui::{DrawLog, Kind};

// ---------------------------------------------------------------- the switch
fn codes() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| {
        std::env::var("BF_INTROLAB")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty())
            .collect()
    })
}

/// Whether try-out `code` is on.
pub fn on(code: &str) -> bool {
    codes().iter().any(|c| c == code)
}

// ---------------------------------------------------------------- timing (IT1)
/// When the card breaks: 3 beats and a tenth in; with IT1 a bar later, just before FIGHT!.
pub fn brk(g: &Grid) -> f64 {
    g.t_doors.0 + if on("IT1") { g.bar } else { 0.0 }
}

/// When the card's balls land in the ring: bar 1; with IT1 FIGHT!.
pub fn land(g: &Grid) -> f64 {
    if on("IT1") { g.t_fight } else { g.bar }
}

/// With IT1 the VS leaves the card on the count's "3": the request takes the middle.
pub fn hide_vs(g: &Grid, t: f64) -> bool {
    on("IT1") && t >= g.bar && t < g.dur - 2.0
}

/// When the requesters' signs go up in the crowd.
pub fn sign_from(p: &PictureCtx) -> f64 {
    let g = &p.show.grid;
    let Some(fx) = &p.opening else {
        return g.t_fight + 0.15;
    };
    if on("IC2") && !fx.comment.is_empty() {
        return subs(fx, g).last().map_or(g.t_fight + 0.15, |s| s.1);
    }
    if on("IC1") && !fx.comment.is_empty() {
        return g.t_fight + PIN_HOLD + PIN_FLY;
    }
    g.t_fight + 0.15
}

/// The record as the try-outs write it: IN2 in words.
fn rec(fx: &OpeningFx, k: usize, words: bool) -> Option<String> {
    let [w, l] = fx.o.records?[k];
    Some(if w + l == 0 {
        if words { "FIRST FIGHT".into() } else { "NEW".into() }
    } else if words {
        format!(
            "{w} WIN{} {l} LOSS{}",
            if w == 1 { "" } else { "S" },
            if l == 1 { "" } else { "ES" }
        )
    } else {
        format!("{w}-{l}")
    })
}

// ---------------------------------------------------------------- shapes
/// A broadcast slab (IL2): a parallelogram leaning right, a stripe of `accent` down its left edge, a light top edge.
#[allow(clippy::too_many_arguments)]
fn slab<S: Surface + ?Sized>(s: &mut S, x0: i32, y0: i32, x1: i32, y1: i32, fill: V3, accent: V3, a: f64) {
    let h = (y1 - y0).max(1);
    let lean = 6;
    // shadow
    for y in y0 + 2..y1 + 2 {
        let dx = lean - (y - y0) * lean / h;
        rect(s, x0 + dx + 2, y, x1 + dx + 2, y + 1, INK, 0.45 * a);
    }
    for y in y0..y1 {
        let dx = lean - (y - y0) * lean / h;
        rect(s, x0 + dx - 1, y, x1 + dx + 1, y + 1, INK, a);
        rect(s, x0 + dx, y, x1 + dx, y + 1, fill, a);
        rect(s, x0 + dx, y, x0 + dx + 4, y + 1, accent, a);
    }
    rect(
        s,
        x0 + lean + 4,
        y0,
        x1 + lean,
        y0 + 1,
        fill.map(|v| (v * 1.3 + 30.0).min(255.0)),
        a,
    );
}

/// A gold count badge: a dark disc in a gold ring with the count in it.
fn badge<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), r: f64, word: &str, scale: u32, a: f64) {
    px::disc(s, (c.0 + 1.0, c.1 + 2.0), r + 1.0, INK, 0.45 * a);
    px::disc(s, c, r + 1.0, INK, a);
    px::disc(s, c, r, GOLD, a);
    px::disc(s, c, r - 3.0, INK, a);
    let w = width(word, scale);
    text(
        s,
        word,
        scale,
        c.0.round() as i32 - w / 2,
        c.1.round() as i32 - 7 * scale as i32 / 2,
        GOLD,
        a,
    );
}

// ---------------------------------------------------------------- the bubble, anywhere
/// How the comment bubble is lettered.
#[derive(Clone, Copy, PartialEq)]
enum Size {
    /// Today's: two big lines, else up to three small ones.
    Today,
    /// Every line big, at most `n` of them (IL1, IT1).
    Big(usize),
}

/// The comment as IC3 shows it: its first sentence, at most 40 letters.
fn short(comment: &str) -> String {
    let mut end = comment.len();
    let b = comment.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if matches!(c, b'!' | b'?' | b'.') && i >= 8 {
            let mut j = i;
            while j + 1 < b.len() && matches!(b[j + 1], b'!' | b'?' | b'.') {
                j += 1;
            }
            end = j + 1;
            break;
        }
    }
    cut(comment[..end].trim(), 40)
}

/// The comment bubble with its centre at `c`, lettered `size`, in `a`; its box `[x0, y0, x1, y1]`. `comment`
/// false: the plate without the comment (REQUESTED BY and the handle). `age`: seconds since it first showed (the
/// typing and the wipe-in go by it).
#[allow(clippy::too_many_arguments)]
fn bubble<S: Surface + ?Sized>(
    s: &mut S,
    fx: &OpeningFx,
    c: (i32, i32),
    size: Size,
    comment: bool,
    a: f64,
    age: f64,
) -> [i32; 4] {
    // IP3 (a tilted note) and IM3 (a wipe-in) are drawn off the picture first, then laid on it
    let tilt = on("IP3");
    let wipe = on("IM3") && age < WIPE;
    if (tilt || wipe) && !OFF.with(std::cell::Cell::get) {
        OFF.with(|o| o.set(true));
        let draw = |im: &mut RgbF| bubble(im, fx, c, size, comment, 1.0, age);
        let mut b = RgbF::new(360, 640, 3);
        let mut w = RgbF::filled(360, 640, &[255.0, 255.0, 255.0]);
        let r = draw(&mut b);
        draw(&mut w);
        OFF.with(|o| o.set(false));
        let p = ease_out(age / WIPE);
        let edge = r[0] - 6 + ((r[2] - r[0] + 16) as f64 * p) as i32;
        let cy = (r[1] + r[3]) / 2;
        for y in (r[1] - 12).max(0)..(r[3] + 16).min(640) {
            let shift = if tilt {
                ((cy - y) as f64 / 13.0).round() as i32
            } else {
                0
            };
            for x in (r[0] - 12).max(0)..(r[2] + 16).min(360) {
                if wipe && x > edge {
                    continue;
                }
                let (pb, pw) = (b.px(x as usize, y as usize), w.px(x as usize, y as usize));
                let al = 1.0 - ((pw[0] - pb[0]) + (pw[1] - pb[1]) + (pw[2] - pb[2])) / (3.0 * 255.0);
                if al <= 0.004 {
                    continue;
                }
                let col = [pb[0] / al, pb[1] / al, pb[2] / al].map(|v| v.clamp(0.0, 255.0));
                s.mix(x + shift, y, col, al.min(1.0) * a);
            }
            if wipe && p < 1.0 && (r[1] - 2..r[3] + 4).contains(&y) {
                rect(s, edge - 1 + shift, y, edge + 2 + shift, y + 1, GOLD, a);
            }
        }
        return r;
    }
    let Some(handle) = fx.handle() else {
        return [0; 4];
    };
    let body = if on("IC3") {
        short(&fx.comment)
    } else {
        fx.comment.clone()
    };
    if !comment || body.is_empty() {
        let (name, sn) = fit(handle, 280, &[2, 1]);
        let pick = fx.pick.map(|p| (format!("PICKS {}", fx.names[p]), p));
        let ps = if on("IL1") { 2 } else { 1 };
        let inner = width(&name, sn)
            .max(width("REQUESTED BY", ps))
            .max(pick.as_ref().map_or(0, |(l, _)| width(l, ps)));
        let (w, h) = (
            inner + 22,
            16 + 7 * sn as i32 + 7 * (ps as i32 - 1) + if pick.is_some() { 12 + 7 * ps as i32 } else { 8 },
        );
        let (x0, y0) = (c.0 - w / 2, c.1 - h / 2);
        plate(s, x0, y0, x0 + w, y0 + h, INK, a);
        rect(s, x0, y0, x0 + 3, y0 + h, GOLD, a);
        text(s, "REQUESTED BY", ps, x0 + 12, y0 + 6, GOLD, a);
        let yn = y0 + 10 + 7 * ps as i32;
        text(s, &name, sn, x0 + 12, yn, WHITE, a);
        if let Some((line, p)) = pick {
            text(s, &line, ps, x0 + 12, yn + 7 * sn as i32 + 5, tint(fx.col[p]), a);
        }
        return [x0, y0, x0 + w, y0 + h];
    }
    let size = if on("IC3") && size == Size::Today {
        Size::Big(3)
    } else {
        size
    };
    let avail = if matches!(size, Size::Big(_)) {
        300
    } else {
        super::opening::BUBBLE_W
    };
    let (mut lines, s_) = match size {
        Size::Big(n) => {
            let mut l = wrap(&body, avail, 2).unwrap_or_default();
            if l.len() > n {
                let per = ((avail / 2 + 1) / font::ADV) as usize;
                let rest = l[n - 1..].join(" ");
                l.truncate(n - 1);
                l.push(cut(&rest, per));
            }
            (l, 2)
        }
        Size::Today => match wrap(&body, avail, 2) {
            Some(l) if l.len() <= 2 => (l, 2),
            _ => (wrap(&body, avail, 1).unwrap_or_default(), 1),
        },
    };
    if lines.len() > 3 && size == Size::Today {
        let per = ((avail + 1) / font::ADV) as usize;
        lines[2] = cut(&format!("{} {}", lines[2], lines[3]), per);
        lines.truncate(3);
    }
    let (chat, paper, tail, framed) = (on("IP1"), on("IP3"), on("IP2"), on("IP4"));
    let (name, sn) = fit(handle, avail, &[2, 1]);
    let pick = fx.pick.map(|p| {
        let (l, sp) = fit(&format!("MY PICK: {}", fx.names[p]), avail, &[2, 1]);
        (l, sp, p)
    });
    let count = fx.o.count.max(fx.handles.len() as u32);
    let heart_w = if chat && count > 1 {
        16 + width(&count.to_string(), 2) + 8
    } else {
        0
    };
    let lead = 7 * s_ as i32 + 3 * s_ as i32;
    let inner = lines
        .iter()
        .map(|l| width(l, s_))
        .max()
        .unwrap_or(0)
        .max(width(&name, sn) + heart_w)
        .max(
            pick.as_ref()
                .map_or(0, |(l, sp, _)| width(l, *sp) + if chat { 12 } else { 0 }),
        );
    let (hn, hw) = (7 * sn as i32, lead * lines.len() as i32 - 3 * s_ as i32);
    let hp = pick
        .as_ref()
        .map_or(0, |(_, sp, _)| 7 * *sp as i32 + if chat { 12 } else { 6 });
    let (w, h) = ((inner + 46).max(150), 8 + hn + 6 + hw + hp + 8);
    let (x0, y0) = (c.0 - w / 2, c.1 - h / 2);
    let (x1, y1) = (x0 + w, y0 + h);
    // the plate
    let fill = if chat {
        [30.0, 26.0, 48.0]
    } else if paper {
        [250.0, 247.0, 236.0]
    } else {
        CREAM
    };
    if chat {
        round_plate(s, x0, y0, x1, y1, fill, [86.0, 76.0, 128.0], a);
    } else {
        plate(s, x0, y0, x1, y1, fill, a);
    }
    if tail {
        // a speech tail from the bottom edge, pointing down and right, toward the crowd where the sign goes up
        let (bx0, bx1, tip) = (x1 - 52, x1 - 30, (x1 - 14, y1 + 14));
        for r in 0..=14 {
            let f = f64::from(r) / 14.0;
            let xa = (f64::from(bx0) + f64::from(tip.0 - bx0) * f).round() as i32;
            let xb = (f64::from(bx1) + f64::from(tip.0 - bx1) * f).round() as i32;
            rect(s, xa + 1, y1 + r + 2, xb + 3, y1 + r + 3, INK, 0.45 * a);
            rect(s, xa - 1, y1 + r, xb + 2, y1 + r + 1, INK, a);
        }
        for r in -1..=12 {
            let f = f64::from(r.max(0)) / 14.0;
            let xa = (f64::from(bx0) + f64::from(tip.0 - bx0) * f).round() as i32;
            let xb = (f64::from(bx1) + f64::from(tip.0 - bx1) * f).round() as i32;
            rect(s, xa, y1 + r, xb + 1, y1 + r + 1, fill, a);
        }
    }
    if framed && let Some(p) = fx.pick {
        {
            let pc = tint(fx.col[p]);
            rect(s, x0, y0, x1, y0 + 3, pc, a);
            rect(s, x0, y1 - 3, x1, y1, pc, a);
            rect(s, x0, y0, x0 + 3, y1, pc, a);
            rect(s, x1 - 3, y0, x1, y1, pc, a);
            for r in 0..18 {
                rect(s, x1 - 18 + r, y0 + r, x1, y0 + r + 1, pc, a);
            }
            rect(s, x1 - 18, y0 - 1, x1 + 1, y0, INK, a);
        }
    }
    let ty = |i: usize| y0 + 8 + hn + 6 + lead * i as i32;
    if paper {
        // ruled paper: a red margin left of the words, a blue rule under each line, tape on the top corners
        rect(s, x0 + 31, y0 + 2, x0 + 32, y1 - 2, [226.0, 120.0, 120.0], a);
        for i in 0..lines.len() {
            rect(
                s,
                x0 + 33,
                ty(i) + 7 * s_ as i32 + 1,
                x1 - 6,
                ty(i) + 7 * s_ as i32 + 2,
                [176.0, 198.0, 232.0],
                a,
            );
        }
        rect(
            s,
            x0 + 33,
            y0 + 8 + hn + 2,
            x1 - 6,
            y0 + 8 + hn + 3,
            [176.0, 198.0, 232.0],
            a,
        );
        for &tx in &[x0 - 6, x1 - 22] {
            rect(s, tx, y0 - 5, tx + 28, y0 + 6, [222.0, 210.0, 168.0], 0.82 * a);
            rect(s, tx, y0 - 5, tx + 28, y0 - 4, [246.0, 238.0, 210.0], 0.82 * a);
        }
    }
    // the face, or (IP1) an avatar with the handle's first letter
    let face = (f64::from(x0 + 18), f64::from(y0 + 18));
    if chat {
        let ac = fx.pick.map_or(GOLD, |p| tint(fx.col[p]));
        px::disc(s, face, 12.0, INK, a);
        px::disc(s, face, 11.0, ac, a);
        let initial: String = handle
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(1)
            .collect::<String>()
            .to_uppercase();
        text(s, &initial, 2, x0 + 13, y0 + 12, INK, a);
    } else {
        px::disc(s, face, 11.0, INK, a);
        px::disc(s, face, 10.0, [240.0, 138.0, 90.0], a);
        rect(s, x0 + 14, y0 + 14, x0 + 16, y0 + 17, INK, a);
        rect(s, x0 + 20, y0 + 14, x0 + 22, y0 + 17, INK, a);
        rect(s, x0 + 14, y0 + 21, x0 + 22, y0 + 23, INK, a);
    }
    let name_col = if chat { WHITE } else { [112.0, 92.0, 160.0] };
    text(s, &name, sn, x0 + 36, y0 + 8, name_col, a);
    if heart_w > 0 {
        let hx = x1 - heart_w - 4;
        heart(s, hx, y0 + 9, [240.0, 84.0, 112.0], a);
        text(s, &count.to_string(), 2, hx + 18, y0 + 8, [200.0, 196.0, 216.0], a);
    }
    // the comment, typed in (IM1) or whole
    let ink = if chat {
        [226.0, 224.0, 238.0]
    } else if paper {
        [36.0, 40.0, 92.0]
    } else {
        INK
    };
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let typed = if on("IM1") {
        ((age.max(0.0) * TYPE_RATE) as usize).min(total)
    } else {
        total
    };
    let mut left = typed;
    let mut cursor = None;
    for (i, line) in lines.iter().enumerate() {
        let n = line.chars().count().min(left);
        left -= n;
        let shown: String = line.chars().take(n).collect();
        text(s, &shown, s_, x0 + 36, ty(i), ink, a);
        if n < line.chars().count() && cursor.is_none() {
            cursor = Some((x0 + 36 + width(&shown, s_) + if n > 0 { s_ as i32 } else { 0 }, ty(i)));
        }
    }
    if let Some((cx, cy)) = cursor
        && (age * 4.0).fract() < 0.6
    {
        {
            rect(s, cx, cy, cx + 5 * s_ as i32, cy + 7 * s_ as i32, ink, a);
        }
    }
    if let Some((line, sp, p)) = pick {
        let shown = typed >= total && (!on("IM1") || age >= f64::from(total as u32) / TYPE_RATE + 0.12);
        if shown {
            let yp = y0 + 8 + hn + 6 + hw + 6;
            if chat {
                let lw = width(&line, sp);
                round_plate(
                    s,
                    x0 + 32,
                    yp - 3,
                    x0 + 32 + lw + 9,
                    yp + 7 * sp as i32 + 3,
                    tint(fx.col[p]),
                    INK,
                    a,
                );
                text(s, &line, sp, x0 + 37, yp, INK, a);
            } else {
                text(s, &line, sp, x0 + 36, yp, deep(fx.col[p]), a);
            }
        }
    }
    [x0, y0, x1, y1]
}

/// The card's bubble at `t` when a try-out changes it (drawn under the card's words, as today's). `true`: drawn
/// here, today's is skipped.
pub(crate) fn card_bubble(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64) -> bool {
    let lab = on("IT1") || on("IC2") || on("IC3") || on("IL1") || style_bubble();
    if !lab || fx.handle().is_none() {
        return false;
    }
    if on("IT1") || (on("IC2") && !fx.comment.is_empty()) {
        // IT1: the request has the card's second act to itself (drawn over the card by `card_over`); IC2: the
        // comment is told in subtitles once the card breaks
        return true;
    }
    let t_in = g.title[0] + 0.14;
    if t < t_in {
        return true;
    }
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
    let size = if on("IL1") { Size::Big(3) } else { Size::Today };
    bubble(
        out,
        fx,
        (180, 300 + dy + hop(t, g.beat)),
        size,
        !on("IC2"),
        1.0,
        t - t_in,
    );
    true
}

// ---------------------------------------------------------------- the card's blocks (IN1, IN2, IL1, IL2)
/// The two blocks when a try-out changes them. `true`: drawn here (or left off), today's are skipped.
pub(crate) fn card_blocks(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64, seed: u64, name_a_bottom: i32) -> bool {
    if on("IN1") {
        // the records are in the ring, under the fighters, during the count
        return true;
    }
    if on("IK3") {
        ribbon_blocks(out, fx, g, t, name_a_bottom);
        return true;
    }
    let (words, big, slanted) = (on("IN2"), on("IL1"), on("IL2"));
    if !(words || big || slanted) {
        return false;
    }
    for k in 0..2 {
        let (team, record) = (fx.teams.as_ref().map(|t| t[k].clone()), rec(fx, k, words));
        if team.is_none() && record.is_none() {
            continue;
        }
        let u = t - g.beat - 0.03 * k as f64;
        if u < 0.0 {
            continue;
        }
        let bw = if words { 200 } else { BLOCK_W };
        let slide = ((1.0 - ease_out(u / 0.12)) * 220.0).round() as i32;
        let (bx, by) = if k == 0 {
            (340 - bw, (name_a_bottom + 6).clamp(168, 200))
        } else {
            (20, 388)
        };
        let x0 = if k == 0 { bx + slide } else { bx - slide };
        let col = fx.col[k];
        let head_h = if big || slanted { 24 } else { HEAD_H };
        let row_h = if big || slanted { 24 } else { ROW_H };
        let mut y = by;
        if slanted {
            if let Some(team) = &team {
                let (word, s) = fit(team, bw - 24, &[2, 1]);
                slab(out, x0, y, x0 + bw, y + head_h, col, GOLD, 1.0);
                text(out, &word, s, x0 + 14, y + (head_h - 7 * s as i32) / 2, INK, 1.0);
                y += head_h + 3;
            }
            if let Some(r) = &record {
                let (word, s) = fit(r, bw - 24, &[2, 1]);
                slab(out, x0 - 4, y, x0 + bw - 4, y + row_h, [22.0, 18.0, 36.0], col, 1.0);
                text(out, &word, s, x0 + 10, y + (row_h - 7 * s as i32) / 2, GOLD, 1.0);
            }
            continue;
        }
        let h = if team.is_some() { head_h } else { 0 } + if record.is_some() { row_h } else { 0 };
        rect(out, x0 + 2, by + 3, x0 + bw + 2, by + h + 3, INK, 0.45);
        rect(out, x0 - 1, by - 1, x0 + bw + 1, by + h + 1, INK, 1.0);
        if let Some(team) = &team {
            rect(out, x0, y, x0 + bw, y + head_h, col, 1.0);
            rect(out, x0, y + head_h - 2, x0 + bw, y + head_h, deep(col), 1.0);
            if big {
                let (word, s) = fit(team, bw - 16, &[2]);
                text(out, &word, s, x0 + 8, y + 5, INK, 1.0);
            } else {
                text(out, "TEAM", 1, x0 + 6, y + 7, INK, 1.0);
                let (word, s) = fit(team, bw - 40, &[2, 1]);
                text(out, &word, s, x0 + 34, y + if s == 2 { 3 } else { 7 }, INK, 1.0);
            }
            y += head_h;
        }
        if let Some(r) = &record {
            rect(out, x0, y, x0 + bw, y + row_h, INK, 0.92);
            rect(out, x0, y, x0 + 3, y + row_h, col, 1.0);
            if big || words {
                let (word, s) = fit(r, bw - 16, &[2, 1]);
                text(out, &word, s, x0 + 9, y + (row_h - 7 * s as i32) / 2, GOLD, 1.0);
            } else {
                text(out, "RECORD", 1, x0 + 9, y + 9, PALE, 1.0);
                text(out, r, 2, x0 + bw - 8 - width(r, 2), y + 5, GOLD, 1.0);
            }
        }
        let edge = if k == 0 { x0 as f64 } else { (x0 + bw) as f64 };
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
    true
}

// ---------------------------------------------------------------- over the card (IT1's second act)
/// Over the whole card, before the camera's zoom: IT1's second act, the request in the middle with the count in
/// a badge at its corner.
pub(crate) fn card_over(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64) {
    if !on("IT1") || t < g.bar || t >= brk(g) {
        return;
    }
    let u = (t - g.bar) * 30.0;
    let dy = [-14, -7, -3].get(u as usize).copied().unwrap_or(0);
    let has_comment = !fx.comment.is_empty() && fx.handle().is_some();
    let b = if fx.handle().is_some() {
        bubble(out, fx, (180, 300 + dy), Size::Big(5), has_comment, 1.0, 9.0)
    } else {
        [120, 270, 240, 330]
    };
    // the count: 3, 2, 1 in the badge, each landing a size bigger for two frames
    let step = (0..3).filter(|&j| t >= g.count[j].0).count().max(1) - 1;
    let word = g.count[step].1;
    let fresh = t - g.count[step].0 < 2.0 / 30.0;
    let (cx, cy) = (226.0, f64::from(b[3]) + 2.0);
    badge(
        out,
        (cx, cy),
        if fresh { 22.0 } else { 19.0 },
        word,
        if fresh { 4 } else { 3 },
        1.0,
    );
}

// ---------------------------------------------------------------- above the arena, during the count
/// The pinned bubble (IC1) stays at the top this long after FIGHT!, then flies to the sign in this long.
const PIN_HOLD: f64 = 0.2;
const PIN_FLY: f64 = 0.3;

/// IC2's subtitles: each line of the comment, when it shows and goes, from the card's break on.
fn subs(fx: &OpeningFx, g: &Grid) -> Vec<(f64, f64, String)> {
    let mut out = Vec::new();
    if fx.comment.is_empty() {
        return out;
    }
    // sentence by sentence, each wrapped into lines of up to 25 big letters
    let mut sentences: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = fx.comment.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        cur.push(c);
        let ends = matches!(c, '!' | '?' | '.') && !matches!(chars.get(i + 1), Some('!' | '?' | '.'));
        if ends {
            sentences.push(cur.trim().to_string());
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        sentences.push(cur.trim().to_string());
    }
    let mut t = brk(g) + 0.05;
    if let Some(h) = fx.handle() {
        let more = fx.o.count.saturating_sub(fx.handles.len() as u32);
        let who = if more > 0 {
            format!("{h} +{more} ASKED:")
        } else {
            format!("{h} ASKED:")
        };
        out.push((t, t + 1.0, who));
        t += 1.0;
    }
    let n = sentences.len();
    for (si, sentence) in sentences.iter().enumerate() {
        let lines = wrap(sentence, 311, 2).unwrap_or_default();
        let m = lines.len();
        for (li, line) in lines.into_iter().enumerate() {
            let mut shown = line.clone();
            if si == 0 && li == 0 {
                shown = format!("\"{shown}");
            }
            if si + 1 == n && li + 1 == m {
                shown.push('"');
            }
            let d = (line.chars().count() as f64 / 17.0).max(0.9);
            out.push((t, t + d, shown));
            t += d;
        }
    }
    if let Some(p) = fx.pick {
        out.push((t, t + 1.2, format!("MY PICK: {}", fx.names[p])));
    }
    out
}

/// The try-outs' words in the ring from the card's break: the header above the ring, the pinned comment, the
/// subtitles, the records under the fighters. `true`: today's header is not drawn.
pub(crate) fn ring_words(p: &PictureCtx, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, t: f64) -> bool {
    let g = &p.show.grid;
    let t0 = brk(g) + 0.25;
    let counting = t0 <= t && t < g.t_fight;
    if on("IN1") && g.bar <= t && t < g.t_fight + 0.25 {
        records_in_ring(p, fx, img, log, t);
    }
    let mut y = crate::config::SAFE.1 + 8;
    // IA5: a dark band under the words above the ring, so they read on every arena
    if on("IA5") && !on("IH1") && !on("IH2") && counting {
        for yy in 0..150 {
            let k = if yy < 90 {
                0.62
            } else {
                0.62 * (1.0 - f64::from(yy - 90) / 60.0)
            };
            rect(
                img,
                0,
                88 + yy,
                360,
                89 + yy,
                INK,
                k * py_min1((t - t0) / 0.12) * py_min1((g.t_fight - t) / 0.1),
            );
        }
    }
    let mut handled = on("IT1");
    // IC2: the comment as subtitles, one line at a time, at the top, from the break into the fight
    if on("IC2") && !fx.comment.is_empty() {
        handled = true;
        if counting && fx.o.question {
            let s = if t < t0 + 2.0 / 30.0 { 5 } else { 4 };
            let w = width("WHO WINS?", s);
            outlined(
                img,
                "WHO WINS?",
                s,
                180 - w / 2,
                y - (7 * (s as i32 - 4)) / 2,
                GOLD,
                py_min1((g.t_fight - t) / 0.1),
            );
        }
        // under WHO WINS? in the count; in the fight the first row the side banners leave free
        let rows = banner_rows(p, t);
        let free = |ys: i32| rows.iter().all(|&(a, b)| ys + 24 <= a || b <= ys - 2);
        let ys = if t < g.t_fight {
            y + 34
        } else {
            [y + 34, y, y + 68].into_iter().find(|&ys| free(ys)).unwrap_or(y + 68)
        };
        for (i, (a, b, line)) in subs(fx, g).into_iter().enumerate() {
            if a <= t && t < b {
                let w = width(&line, 2);
                let x0 = 180 - w / 2;
                let last = line.starts_with("MY PICK: ");
                let (bg, fg) = if i == 0 && fx.handle().is_some() {
                    (GOLD, INK)
                } else if last {
                    (fx.pick.map_or(GOLD, |k| tint(fx.col[k])), INK)
                } else {
                    ([26.0, 20.0, 44.0], WHITE)
                };
                rect(img, x0 - 7, ys - 1, x0 + w + 7, ys + 23, INK, 0.95);
                rect(img, x0 - 6, ys, x0 + w + 6, ys + 22, bg, 0.94);
                text(img, &line, 2, x0, ys + 4, fg, 1.0);
                log.note(x0 - 7, ys - 1, x0 + w + 7, ys + 23, Kind::Label, &line);
            }
        }
        return handled;
    }
    // IC1: the card's bubble survives the break, waits at the top through the count, then becomes the sign
    if on("IC1") && !fx.comment.is_empty() && fx.handle().is_some() {
        handled = true;
        let tb = brk(g);
        let end = g.t_fight + PIN_HOLD;
        if tb <= t && t < end + PIN_FLY {
            // its height, to know where its centre goes
            let mut probe = RgbF::new(360, 640, 3);
            let size = if on("IL1") { Size::Big(3) } else { Size::Today };
            OFF.with(|o| o.set(true));
            let b = bubble(&mut probe, fx, (180, 300), size, true, 1.0, 99.0);
            OFF.with(|o| o.set(false));
            let h = b[3] - b[1];
            let top = (y + h / 2) as f64;
            let k = ease_out((t - tb) / 0.22);
            let mut cy = 300.0 + (top - 300.0) * k;
            let mut cx = 180.0;
            let mut a = 1.0;
            if t >= end {
                let v = ease_out((t - end) / PIN_FLY);
                cx += (262.0 - 180.0) * v;
                cy += (118.0 - cy) * v;
                a = 1.0 - v;
            }
            // IH1 / IH2: the band restyled, sized to the pinned comment
            let pin = k * if t >= end {
                1.0 - ease_out((t - end) / PIN_FLY)
            } else {
                1.0
            };
            let bw = b[2] - b[0];
            let low = y + h + if on("IP2") { 14 } else { 0 };
            if on("IH1") {
                broadcast_bar(img, p, y - 10, low + 10, pin);
            }
            let shift = if on("IH2") {
                -(((1.0 - pin) * f64::from(low + 24)).round() as i32)
            } else {
                0
            };
            if on("IH2") {
                big_screen(
                    img,
                    180 - bw / 2 - 12,
                    y - 10 + shift,
                    180 + bw / 2 + 12,
                    low + 10 + shift,
                    pin,
                );
            }
            let age = t - (g.title[0] + 0.14);
            let r = bubble(
                img,
                fx,
                (cx.round() as i32, cy.round() as i32 + hop(t, g.beat)),
                size,
                true,
                a,
                age,
            );
            if on("IH2") && pin > 0.0 {
                screen_lines(
                    img,
                    180 - bw / 2 - 10,
                    y - 8 + shift,
                    180 + bw / 2 + 10,
                    low + 8 + shift,
                );
            }
            log.note(r[0], r[1], r[2], r[3], Kind::Label, "pinned comment");
        }
        return handled;
    }
    if handled || !counting {
        return handled;
    }
    let a = py_min1((g.t_fight - t) / 0.1);
    let step = (1..3).filter(|&j| t >= g.count[j].0).count();
    let handle = fx.handle().map(str::to_string);
    let more = fx.o.count.saturating_sub(fx.handles.len() as u32);
    let held = handle.as_ref().map(|h| {
        let mut l = format!("ASKED BY {h}");
        if more > 0 {
            l.push_str(&format!(" +{more}"));
        }
        l
    });
    // IA2: a sentence that builds with the count: who asks, WHO WINS?, the two answers
    if on("IA2") {
        if let Some(h) = &handle {
            let line = format!("{h} ASKS:");
            let (line, s) = fit(&line, 300, &[2, 1]);
            let w = width(&line, s);
            outlined(img, &line, s, 180 - w / 2, y, WHITE, a);
            y += 7 * s as i32 + 8;
        }
        if t >= g.count[1].0 || handle.is_none() {
            let fresh = t - g.count[1].0 < 2.0 / 30.0;
            let s = if fresh { 5 } else { 4 };
            let w = width("WHO WINS?", s);
            outlined(img, "WHO WINS?", s, 180 - w / 2, y - (7 * (s as i32 - 4)) / 2, GOLD, a);
        }
        y += 35;
        if t >= g.count[2].0 {
            answers_line(p, fx, img, log, y, a);
        }
        return true;
    }
    let slanted = on("IL2");
    // WHO WINS?
    if fx.o.question {
        if slanted {
            let s = 3;
            let w = width("WHO WINS?", s);
            slab(
                img,
                180 - w / 2 - 16,
                y,
                180 + w / 2 + 10,
                y + 7 * s as i32 + 10,
                GOLD,
                [22.0, 18.0, 36.0],
                a,
            );
            text(img, "WHO WINS?", s, 180 - w / 2, y + 5, INK, a);
            y += 7 * s as i32 + 10 + 6;
        } else {
            let s = if t < t0 + 2.0 / 30.0 { 5 } else { 4 };
            let w = width("WHO WINS?", s);
            outlined(img, "WHO WINS?", s, 180 - w / 2, y - (7 * (s as i32 - 4)) / 2, GOLD, a);
            log.note(
                180 - w / 2,
                y,
                180 + w / 2,
                y + 7 * s as i32,
                Kind::Caption,
                "WHO WINS?",
            );
            y += 35;
        }
    }
    if t >= t0 + 0.10 {
        if on("IA3") {
            y = poll(p, fx, img, log, y, a);
        } else if on("IA4") {
            y = scoreboard(p, fx, img, log, y, a);
        } else if fx.o.question {
            y = answers_line(p, fx, img, log, y, a);
        }
    }
    if t < t0 + 0.18 {
        return true;
    }
    // the credit line: held (IA1, IA3, IA4) or today's, which changes on each count
    let line = if on("IA1") || on("IA3") || on("IA4") {
        held.map(|l| (l, None))
    } else {
        fx.credit(step)
    };
    let Some((line, side)) = line else {
        return true;
    };
    let (line, s) = fit(&line, 300, if on("IL1") { &[2] } else { &[2, 1] });
    let (w, h) = (width(&line, s), 7 * s as i32 + 8);
    let x0 = 180 - w / 2;
    let edge = side.map_or(GOLD, |k| tint(p.col[k]));
    if slanted {
        slab(img, x0 - 14, y, x0 + w + 10, y + h, [22.0, 18.0, 36.0], edge, 0.95 * a);
    } else {
        plate(img, x0 - 10, y, x0 + w + 8, y + h, INK, 0.9 * a);
        rect(img, x0 - 10, y, x0 - 7, y + h, edge, a);
    }
    text(img, &line, s, x0, y + 4, WHITE, a);
    log.note(x0 - 11, y - 1, x0 + w + 10, y + h + 3, Kind::Label, &line);
    true
}

/// The rows the side banners take at `t` (the left fighter's at 100, the right one's at 140).
fn banner_rows(p: &PictureCtx, t: f64) -> Vec<(i32, i32)> {
    p.bold_fx
        .banners
        .iter()
        .filter(|b| {
            let (u, hold) = (t - b.t_in, b.t1.min(p.t_ko) - b.t_in);
            (-0.05..hold + 0.05).contains(&u)
        })
        .map(|b| {
            let scale = if b.low && b.name.chars().count() <= 14 { 3 } else { 2 };
            let y = if b.who == 0 { 100 } else { 140 };
            (y, y + 7 * scale + 14)
        })
        .collect()
}

fn py_min1(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// Today's answers line ("WOODWINDS OR BRASS?") at `y`; the next free row. IL2 lays it on two slabs.
fn answers_line(p: &PictureCtx, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, y: i32, a: f64) -> i32 {
    let [left, right] = fx.answers();
    let whole = format!("{left} OR {right}?");
    let s = if width(&whole, 2) <= 304 || on("IL1") { 2 } else { 1 };
    let (w, h) = (width(&whole, s), 7 * s as i32 + 8);
    let x0 = 180 - w / 2;
    if on("IL2") {
        let rq = format!("{right}?");
        let (wl, wr, wo) = (width(left, s), width(&rq, s), width("OR", s) + 14);
        let total = wl + 22 + wo + wr + 22;
        let xa = 180 - total / 2;
        let xb = xa + wl + 22 + wo;
        slab(img, xa, y, xa + wl + 22, y + h, tint(p.col[0]), GOLD, a);
        slab(img, xb, y, xb + wr + 22, y + h, tint(p.col[1]), GOLD, a);
        text(img, left, s, xa + 12, y + 4, INK, a);
        outlined(img, "OR", s, xa + wl + 22 + 10, y + 4, WHITE, a);
        text(img, &rq, s, xb + 12, y + 4, INK, a);
        log.note(xa - 1, y - 1, xb + wr + 30, y + h + 3, Kind::Label, &whole);
        return y + h + 6;
    }
    plate(img, x0 - 8, y, x0 + w + 8, y + h, INK, 0.9 * a);
    let step = font::ADV * s as i32;
    let mut x = x0;
    for (part, col) in [
        (left.to_string(), tint(p.col[0])),
        (" OR ".to_string(), WHITE),
        (format!("{right}?"), tint(p.col[1])),
    ] {
        text(img, &part, s, x, y + 4, col, a);
        x += part.chars().count() as i32 * step;
    }
    log.note(x0 - 9, y - 1, x0 + w + 10, y + h + 3, Kind::Label, &whole);
    y + h + 6
}

/// IA3: the answers as two chips in the fighters' colours; the requester's pick has a gold frame and a marker.
fn poll(p: &PictureCtx, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, y: i32, a: f64) -> i32 {
    let names = [fx.names[0].as_str(), fx.names[1].as_str()];
    let s = if names.iter().map(|n| width(n, 2) + 20).sum::<i32>() + 30 <= 316 {
        2
    } else {
        1
    };
    let ws = names.map(|n| width(n, s) + 20);
    let gap = 40;
    let total = ws[0] + gap + ws[1];
    let h = 7 * s as i32 + 12;
    let mut x = 180 - total / 2;
    for k in 0..2 {
        let (x0, x1) = (x, x + ws[k]);
        let picked = fx.pick == Some(k);
        if picked {
            rect(img, x0 - 3, y - 3, x1 + 3, y + h + 3, GOLD, a);
        }
        plate(img, x0, y, x1, y + h, tint(p.col[k]), a);
        rect(img, x0, y + h - 2, x1, y + h, deep(p.col[k]), a);
        text(img, names[k], s, x0 + 10, y + 6, INK, a);
        if picked {
            // a gold tab on the frame: the requester's pick
            let tw = width("THEIR PICK", 1) + 8;
            rect(img, x1 - tw + 3, y + h + 2, x1 + 3, y + h + 12, GOLD, a);
            text(img, "THEIR PICK", 1, x1 - tw + 7, y + h + 4, INK, a);
        }
        log.note(x0 - 3, y - 3, x1 + 3, y + h + 3, Kind::Label, names[k]);
        x = x1 + gap;
    }
    let ow = width("OR", 2);
    outlined(
        img,
        "OR",
        2,
        180 - total / 2 + ws[0] + (gap - ow) / 2,
        y + (h - 14) / 2,
        WHITE,
        a,
    );
    y + h + 16
}

/// IA4: one scoreboard bar: each fighter's name and record in its colour, VS in the middle.
fn scoreboard(p: &PictureCtx, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, y: i32, a: f64) -> i32 {
    let recs = [0, 1].map(|k| rec(fx, k, false).unwrap_or_default());
    let names = [fx.names[0].as_str(), fx.names[1].as_str()];
    let need = |s: u32| {
        (0..2)
            .map(|k| width(names[k], s) + width(&recs[k], 2) + 22)
            .sum::<i32>()
            + 34
    };
    let s = if need(2) <= 316 { 2 } else { 1 };
    let h = 24;
    let parts = [0, 1].map(|k| width(names[k], s) + width(&recs[k], 2) + 22);
    let total = parts[0] + 34 + parts[1];
    let x0 = 180 - total / 2;
    rect(img, x0 - 1, y - 1, x0 + total + 1, y + h + 1, INK, a);
    rect(img, x0 + 2, y + h + 1, x0 + total + 3, y + h + 3, INK, 0.45 * a);
    let mut x = x0;
    for k in 0..2 {
        let col = tint(p.col[k]);
        let (nw, rw) = (width(names[k], s), width(&recs[k], 2));
        if k == 0 {
            rect(img, x, y, x + nw + 12, y + h, col, a);
            text(img, names[k], s, x + 6, y + (h - 7 * s as i32) / 2, INK, a);
            rect(img, x + nw + 12, y, x + parts[0], y + h, [30.0, 24.0, 48.0], a);
            text(img, &recs[k], 2, x + nw + 17, y + 5, GOLD, a);
            x += parts[0];
            rect(img, x, y, x + 34, y + h, INK, a);
            outlined(img, "VS", 2, x + 17 - width("VS", 2) / 2, y + 5, GOLD, a);
            x += 34;
        } else {
            rect(img, x, y, x + rw + 10, y + h, [30.0, 24.0, 48.0], a);
            text(img, &recs[k], 2, x + 5, y + 5, GOLD, a);
            rect(img, x + rw + 10, y, x + parts[1], y + h, col, a);
            text(img, names[k], s, x + rw + 16, y + (h - 7 * s as i32) / 2, INK, a);
        }
    }
    log.note(x0 - 1, y - 1, x0 + total + 3, y + h + 3, Kind::Label, "scoreboard");
    y + h + 8
}

/// IN1: each fighter's team and record on a plate under its ball in the ring, through the count.
fn records_in_ring(p: &PictureCtx, fx: &OpeningFx, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
    let g = &p.show.grid;
    let cam = p.camera(t);
    let a = py_min1((g.t_fight + 0.25 - t) / 0.15);
    for k in 0..2 {
        let (at, r) = p.ball_on_screen(&cam, &p.fighter(k, t));
        let u = t - g.bar - 0.06 * k as f64;
        if u < 0.0 {
            continue;
        }
        let rise = ((1.0 - ease_out(u / 0.15)) * 10.0).round() as i32;
        let team = fx.teams.as_ref().map(|tm| tm[k].clone());
        let record = rec(fx, k, on("IN2"));
        let cx = at.0.round() as i32;
        let mut y = (at.1 + r).round() as i32 + 8 + rise;
        let col = p.col[k];
        if let Some(team) = team {
            let s = if on("IL1") { 2 } else { 1 };
            let w = width(&team, s);
            let x0 = (cx - w / 2 - 5).clamp(22, 338 - w - 10);
            plate(img, x0, y, x0 + w + 10, y + 7 * s as i32 + 4, tint(col), a);
            text(img, &team, s, x0 + 5, y + 2, INK, a);
            y += 7 * s as i32 + 6;
        }
        if let Some(rc) = record {
            // in words: the wins over the losses
            let rows: Vec<String> = match fx.o.records {
                Some(r) if on("IN2") && r[k][0] + r[k][1] > 0 => {
                    let [w, l] = r[k];
                    vec![
                        format!("{w} WIN{}", if w == 1 { "" } else { "S" }),
                        format!("{l} LOSS{}", if l == 1 { "" } else { "ES" }),
                    ]
                }
                _ => vec![rc],
            };
            let s = 2;
            let w = rows.iter().map(|r| width(r, s)).max().unwrap_or(0);
            let x0 = (cx - w / 2 - 6).clamp(22, 338 - w - 12);
            let h = rows.len() as i32 * 18 + 4;
            plate(img, x0, y, x0 + w + 12, y + h, INK, 0.92 * a);
            for (i, r) in rows.iter().enumerate() {
                let col = if i == 0 { GOLD } else { PALE };
                text(img, r, s, x0 + 6 + (w - width(r, s)) / 2, y + 4 + 18 * i as i32, col, a);
            }
            log.note(x0, y, x0 + w + 12, y + h, Kind::Label, "record");
        }
    }
}

// ---------------------------------------------------------------- the fight's HUD (IN3)
/// IN3: each fighter's record beside its name in the HUD, all fight.
pub(crate) fn hud_records(p: &PictureCtx, img: &mut Rgb8, bars: &[(i32, i32, i32, i32); 2], t: f64) {
    if !on("IN3") {
        return;
    }
    let Some(fx) = &p.opening else { return };
    if t >= p.show.grid.t_glide {
        return;
    }
    for (k, &(xa, xb, yb0, _)) in bars.iter().enumerate() {
        let Some(r) = rec(fx, k, false) else { continue };
        let y = yb0 - 3 - 7;
        let name = crate::names::drawn(&p.names[k]).to_string();
        let nw = width(&name, 1);
        let rw = width(&r, 1);
        let x = if k == 0 { xa + nw + 5 } else { xb - nw - 5 - rw - 6 };
        let y = y + if t < p.show.grid.t_fight + 0.3 {
            hop(t, p.show.grid.beat)
        } else {
            0
        };
        if on("IR1") {
            let c = deep(p.col[k]).map(|v| v * 0.85 + 20.0);
            rect(img, x - 3, y - 2, x + rw + 4, y + 9, tint(p.col[k]), 1.0);
            rect(img, x - 2, y - 1, x + rw + 3, y + 8, c, 1.0);
            text(img, &r, 1, x, y, WHITE, 1.0);
        } else if on("IR2") {
            rect(img, x - 2, y - 1, x + rw + 3, y + 8, INK, 1.0);
            rect(img, x - 1, y, x + rw + 2, y + 7, [30.0, 26.0, 44.0], 1.0);
            let (wins, losses) = r.split_once('-').unwrap_or((r.as_str(), ""));
            text(img, wins, 1, x, y, [110.0, 232.0, 124.0], 1.0);
            let xd = x + width(wins, 1) + 1;
            text(img, "-", 1, xd, y, [150.0, 146.0, 166.0], 1.0);
            text(img, losses, 1, xd + width("-", 1) + 1, y, [255.0, 112.0, 112.0], 1.0);
        } else {
            rect(img, x - 2, y - 1, x + rw + 3, y + 8, [40.0, 30.0, 10.0], 0.95);
            rect(img, x - 1, y, x + rw + 2, y + 7, [90.0, 70.0, 20.0], 0.95);
            text(img, &r, 1, x, y, GOLD, 1.0);
        }
        let _ = put::<Rgb8>;
    }
}

// ---------------------------------------------------------------- style try-outs (round 2, 2026-12-11)
thread_local! {
    /// Set while a bubble is drawn off the picture, so the inner draw is a plain one.
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// IM3: how long the wipe-in takes.
const WIPE: f64 = 0.30;
/// IM1: letters typed a second.
const TYPE_RATE: f64 = 40.0;

/// A plate with its corners cut by a pixel (rounded at this size), an edge colour and a drop shadow.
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
                rect(
                    s,
                    x + 2 * k as i32,
                    y + 2 * r as i32,
                    x + 2 * k as i32 + 2,
                    y + 2 * r as i32 + 2,
                    col,
                    a,
                );
            }
        }
    }
}

/// IM2: how far up a plate hops at `t` (negative: up), 3 pixels on each beat, settling in a sixth of a second.
pub(crate) fn hop(t: f64, beat: f64) -> i32 {
    if !on("IM2") || beat <= 0.0 {
        return 0;
    }
    let ph = (t / beat).rem_euclid(1.0) * beat;
    if ph < 0.16 {
        -((3.0 * (1.0 - ph / 0.16)).round() as i32)
    } else {
        0
    }
}

/// IK1 and IK2: restyle a word of the card before it goes on the card. `j`: 0 and 2 the names, 1 the VS; `col`
/// the colour it was stamped in, `fighter` its fighter's own colour. IK1 lays the letters' depth on `layer` (behind,
/// so it is drawn first) and drops the stamp's flat shadow.
#[allow(clippy::too_many_arguments)]
pub(crate) fn style_word(
    wl: &mut crate::title::words::WordLayer,
    j: usize,
    col: V3,
    fighter: V3,
    beat: f64,
    t: f64,
    layer: &mut RgbF,
    alpha: &mut crate::img::Img<f64>,
) {
    let (depth, foil) = (on("IK1") && j != 1, on("IK2"));
    if !(depth || foil) || wl.w == 0 {
        return;
    }
    let (w, h) = (wl.w, wl.h);
    let shadow = crate::title::INK.map(|c| c * 0.5);
    let near = |p: &[f64], c: V3| (p[0] - c[0]).abs() + (p[1] - c[1]).abs() + (p[2] - c[2]).abs() < 6.0;
    let letter: Vec<bool> = (0..w * h)
        .map(|i| wl.alpha[i] > 0.5 && !near(&wl.rgb[i * 3..i * 3 + 3], shadow))
        .collect();
    if depth {
        for i in (1..=9).rev() {
            let (dx, dy) = (i / 2, i);
            let c = if i == 9 {
                INK
            } else {
                fighter.map(|v| v * (0.78 - 0.055 * i as f64))
            };
            for by in 0..h {
                for bx in 0..w {
                    let m = by * w + bx;
                    if !letter[m] {
                        continue;
                    }
                    let (tx, ty) = (bx + dx, by + dy);
                    if tx < w && ty < h && letter[ty * w + tx] {
                        continue;
                    }
                    let (x, y) = (wl.x + tx, wl.y + ty);
                    if x >= layer.w || y >= layer.h {
                        continue;
                    }
                    let wa = wl.alpha[m];
                    for (p, &cc) in layer.px_mut(x, y).iter_mut().zip(&c) {
                        *p = *p * (1.0 - wa) + cc * wa;
                    }
                    let ap = &mut alpha.px_mut(x, y)[0];
                    *ap = ap.max(wa);
                }
            }
        }
        for (al, &is) in wl.alpha.iter_mut().zip(&letter) {
            if !is {
                *al = 0.0;
            }
        }
    }
    if foil {
        let pale = col.map(|c| (c * 0.55 + 255.0 * 0.45).clamp(0.0, 255.0));
        let is_fill = |m: usize, rgb: &[f64]| {
            letter[m] && (near(&rgb[m * 3..m * 3 + 3], col) || near(&rgb[m * 3..m * 3 + 3], pale))
        };
        let rows: Vec<usize> = (0..w * h).filter(|&m| is_fill(m, &wl.rgb)).map(|m| m / w).collect();
        let (Some(&top), Some(&bot)) = (rows.iter().min(), rows.iter().max()) else {
            return;
        };
        let light = col.map(|c| c * 0.3 + 255.0 * 0.7);
        let dark = col.map(|c| c * 0.62);
        let ph = (t / beat).rem_euclid(1.0) * beat;
        let glint = (ph < 0.34).then(|| -12.0 + (w as f64 + 30.0) * ph / 0.34);
        let fills: Vec<usize> = (0..w * h).filter(|&m| is_fill(m, &wl.rgb)).collect();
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
}

/// Whether a style try-out changes the comment bubble (so the card draws the lab's bubble).
fn style_bubble() -> bool {
    ["IP1", "IP2", "IP3", "IP4", "IM1", "IM2", "IM3"].iter().any(|c| on(c))
}

/// IK3: the team on a slanted ribbon in the fighter's colour, the record in a round gold medal at the end nearest
/// the middle of the card.
fn ribbon_blocks(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64, name_a_bottom: i32) {
    for k in 0..2 {
        let (team, record) = (fx.teams.as_ref().map(|t| t[k].clone()), rec(fx, k, false));
        let u = t - g.beat - 0.03 * k as f64;
        if u < 0.0 || (team.is_none() && record.is_none()) {
            continue;
        }
        let col = fx.col[k];
        let bw = 196;
        let slide = ((1.0 - ease_out(u / 0.12)) * 220.0).round() as i32;
        let (bx, by) = if k == 0 {
            (340 - bw, (name_a_bottom + 8).clamp(170, 200))
        } else {
            (20, 388)
        };
        let x0 = if k == 0 { bx + slide } else { bx - slide };
        let (mx, rx0, rx1) = if k == 0 {
            (x0 + 25, x0 + 25, x0 + bw)
        } else {
            (x0 + bw - 25, x0, x0 + bw - 25)
        };
        let ry = by + 6;
        if let Some(team) = &team {
            let (word, s) = fit(team, bw - 70, &[2, 1]);
            slab(out, rx0, ry, rx1, ry + 24, tint(col), deep(col), 1.0);
            let tx = if k == 0 { rx0 + 32 } else { rx0 + 14 };
            text(out, &word, s, tx, ry + (24 - 7 * s as i32) / 2, INK, 1.0);
        }
        if let Some(r) = &record {
            // two short ribbon tails under the medal
            for i in 0..12 {
                rect(
                    out,
                    mx - 15 + i / 4,
                    ry + 28 + i,
                    mx - 5 + i / 4,
                    ry + 29 + i,
                    deep(col),
                    1.0,
                );
                rect(
                    out,
                    mx + 5 - i / 4,
                    ry + 28 + i,
                    mx + 15 - i / 4,
                    ry + 29 + i,
                    deep(col),
                    1.0,
                );
            }
            let c = (f64::from(mx), f64::from(ry + 12));
            px::disc(out, (c.0 + 1.0, c.1 + 2.0), 25.0, INK, 0.45);
            px::disc(out, c, 25.0, INK, 1.0);
            px::disc(out, c, 24.0, [170.0, 112.0, 26.0], 1.0);
            px::disc(out, c, 21.0, [240.0, 190.0, 64.0], 1.0);
            px::disc(out, (c.0 - 6.0, c.1 - 8.0), 7.0, [252.0, 222.0, 128.0], 0.45);
            let (word, s) = fit(r, 40, &[2, 1]);
            let w = width(&word, s);
            text(out, &word, s, mx - w / 2 + 1, ry + 12 - 7 * s as i32 / 2, INK, 1.0);
        }
        let edge = if k == 0 { x0 as f64 } else { (x0 + bw) as f64 };
        crate::title::bold::burst(
            out,
            0xB10C + k as u64,
            u - 0.10,
            (edge, f64::from(ry + 12)),
            8,
            110.0,
            220.0,
            0.30,
            col,
        );
    }
}

/// IH1: a crisp bar across the screen behind the pinned comment, each half edged in its fighter's colour.
fn broadcast_bar(img: &mut Rgb8, p: &PictureCtx, y0: i32, y1: i32, a: f64) {
    if a <= 0.0 {
        return;
    }
    rect(img, 0, y0, 360, y1, INK, 0.84 * a);
    for (yy, h) in [(y0 - 4, 4), (y1, 4)] {
        for x in 0..360 {
            let split = 180 + (yy - y0).signum() * 4;
            let c = if x < split { tint(p.col[0]) } else { tint(p.col[1]) };
            rect(img, x, yy, x + 1, yy + h, c, a);
        }
    }
    rect(img, 0, y0, 360, y0 + 1, [255.0, 255.0, 255.0], 0.12 * a);
}

/// IH2: a big screen hanging over the ring on two cables, behind the pinned comment.
fn big_screen(img: &mut Rgb8, x0: i32, y0: i32, x1: i32, y1: i32, a: f64) {
    if a <= 0.0 {
        return;
    }
    let metal = [74.0, 76.0, 90.0];
    for cx in [x0 + 26, x1 - 26] {
        rect(img, cx - 1, 0, cx + 1, y0 - 4, [34.0, 34.0, 44.0], a);
    }
    rect(img, x0 - 2, y0 + 4, x1 + 4, y1 + 6, INK, 0.5 * a);
    rect(img, x0 - 4, y0 - 4, x1 + 4, y1 + 4, INK, a);
    rect(img, x0 - 3, y0 - 3, x1 + 3, y1 + 3, metal, a);
    rect(img, x0 - 3, y0 - 3, x1 + 3, y0 - 2, [140.0, 142.0, 156.0], a);
    rect(img, x0, y0, x1, y1, [12.0, 12.0, 24.0], 0.96 * a);
    for (bx, by) in [(x0 - 2, y0 - 2), (x1, y0 - 2), (x0 - 2, y1), (x1, y1)] {
        rect(img, bx, by, bx + 2, by + 2, [170.0, 172.0, 186.0], a);
    }
}

/// IH2: the screen's scan lines, over whatever it shows.
fn screen_lines(img: &mut Rgb8, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in (y0..y1).step_by(3) {
        for x in x0..x1 {
            img.dim(x, y, 0.84);
        }
    }
    for x in x0..x1 {
        img.add(x, y0, [60.0, 90.0, 150.0], 0.25);
    }
}
