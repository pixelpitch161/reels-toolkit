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
/// false: the plate without the comment (REQUESTED BY and the handle).
fn bubble<S: Surface + ?Sized>(
    s: &mut S,
    fx: &OpeningFx,
    c: (i32, i32),
    size: Size,
    comment: bool,
    a: f64,
) -> [i32; 4] {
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
    let (name, sn) = fit(handle, avail, &[2, 1]);
    let pick = fx.pick.map(|p| {
        let (l, sp) = fit(&format!("MY PICK: {}", fx.names[p]), avail, &[2, 1]);
        (l, sp, p)
    });
    let lead = 7 * s_ as i32 + 3 * s_ as i32;
    let inner = lines
        .iter()
        .map(|l| width(l, s_))
        .max()
        .unwrap_or(0)
        .max(width(&name, sn))
        .max(pick.as_ref().map_or(0, |(l, sp, _)| width(l, *sp)));
    let (hn, hw) = (7 * sn as i32, lead * lines.len() as i32 - 3 * s_ as i32);
    let hp = pick.as_ref().map_or(0, |(_, sp, _)| 7 * *sp as i32 + 6);
    let (w, h) = ((inner + 46).max(150), 8 + hn + 6 + hw + hp + 8);
    let (x0, y0) = (c.0 - w / 2, c.1 - h / 2);
    plate(s, x0, y0, x0 + w, y0 + h, CREAM, a);
    let face = (f64::from(x0 + 18), f64::from(y0 + 18));
    px::disc(s, face, 11.0, INK, a);
    px::disc(s, face, 10.0, [240.0, 138.0, 90.0], a);
    rect(s, x0 + 14, y0 + 14, x0 + 16, y0 + 17, INK, a);
    rect(s, x0 + 20, y0 + 14, x0 + 22, y0 + 17, INK, a);
    rect(s, x0 + 14, y0 + 21, x0 + 22, y0 + 23, INK, a);
    text(s, &name, sn, x0 + 36, y0 + 8, [112.0, 92.0, 160.0], a);
    for (i, line) in lines.iter().enumerate() {
        text(s, line, s_, x0 + 36, y0 + 8 + hn + 6 + lead * i as i32, INK, a);
    }
    if let Some((line, sp, p)) = pick {
        text(s, &line, sp, x0 + 36, y0 + 8 + hn + 6 + hw + 6, deep(fx.col[p]), a);
    }
    [x0, y0, x0 + w, y0 + h]
}

/// The card's bubble at `t` when a try-out changes it (drawn under the card's words, as today's). `true`: drawn
/// here, today's is skipped.
pub(crate) fn card_bubble(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64) -> bool {
    let lab = on("IT1") || on("IC2") || on("IC3") || on("IL1");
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
    bubble(out, fx, (180, 300 + dy), size, !on("IC2"), 1.0);
    true
}

// ---------------------------------------------------------------- the card's blocks (IN1, IN2, IL1, IL2)
/// The two blocks when a try-out changes them. `true`: drawn here (or left off), today's are skipped.
pub(crate) fn card_blocks(out: &mut RgbF, fx: &OpeningFx, g: &Grid, t: f64, seed: u64, name_a_bottom: i32) -> bool {
    if on("IN1") {
        // the records are in the ring, under the fighters, during the count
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
        bubble(out, fx, (180, 300 + dy), Size::Big(5), has_comment, 1.0)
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
    if on("IA5") && counting {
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
            let b = bubble(&mut probe, fx, (180, 300), size, true, 1.0);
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
            let r = bubble(img, fx, (cx.round() as i32, cy.round() as i32), size, true, a);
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
        rect(img, x - 2, y - 1, x + rw + 3, y + 8, [40.0, 30.0, 10.0], 0.95);
        rect(img, x - 1, y, x + rw + 2, y + 7, [90.0, 70.0, 20.0], 0.95);
        text(img, &r, 1, x, y, GOLD, 1.0);
        let _ = put::<Rgb8>;
    }
}
