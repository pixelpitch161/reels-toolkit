//! The panels of the show, all in the frame of the scoreboard: the comment of the viewer who asked for the fight, WHO WINS?,
//! each fighter's team and record, and the plate that says whether the viewer was right.

use super::super::entrance::px::{Area, Px, dither, f3, mixc, mul, paint, paste, poly, put, sprite, u3};
use super::INK;
use super::hall::{Kit, hyp, pattern, rect};
use super::letters::{Set, fit, grown, lamps, mask, stamp};
use super::score::words as small;
use super::words::{Cloth, cloth};
use crate::bold::opening::{OpeningFx, cut};
use crate::img::Img;

/// How wide the comment and the question are.
pub(super) const WIDE: i32 = 310;
/// Cream on dark, and the dark round letters on cloth.
const CREAM: Px = [255, 246, 228];
const DARK: Px = [26, 14, 30];

/// A dark panel of lamps in a metal frame.
fn frame(kit: &Kit, w: i32, h: i32) -> Img<u8> {
    let (m, led) = (&kit.look.metal, kit.look.led);
    let mut o = sprite(w as usize, h as usize);
    let shape = |e: f64| {
        let (r, b, c) = (f64::from(w - 1) - e, f64::from(h - 1) - e, 6.0 - 0.6 * e);
        [
            (e + c, e),
            (r - c, e),
            (r, e + c),
            (r, b - c),
            (r - c, b),
            (e + c, b),
            (e, b - c),
            (e, e + c),
        ]
    };
    for (e, c) in [(0.0, INK), (1.0, m[3]), (2.2, m[2]), (4.0, m[0]), (5.0, led)] {
        poly(&mut o, &shape(e), c);
    }
    rect(&mut o, (7, 1, w - 8, 1), m[4]);
    rect(&mut o, (7, h - 2, w - 8, h - 2), m[1]);
    for y in 0..h {
        for x in 0..w {
            let p = o.px(x as usize, y as usize);
            if x % 2 == 1 && y % 2 == 1 && p[3] > 0 && p[..3] == led {
                put(
                    &mut o,
                    x,
                    y,
                    u3([0, 1, 2].map(|i| f64::from(led[i]) + [12.0, 9.0, 16.0][i])),
                );
            }
        }
    }
    o
}

/// A word on cloth: cream, a dark line round it.
fn sewn(o: &mut Img<u8>, m: &Img<u8>, (x, y): (i32, i32), c: Px) {
    stamp(o, &grown(m, 1), (x - 1, y - 1), DARK);
    stamp(o, m, (x, y), c);
}

/// `s` in letters `h` high and at most `w` pixels wide: narrower ones when it is long, and cut short when even these are
/// too wide.
fn tight(s: &str, w: i32, h: i32) -> Img<u8> {
    let mut n = s.chars().count();
    loop {
        let set = fit(&cut(s, n), w, Set::new(h, 1.04, 0.0), h);
        let m = mask(&cut(s, n), set);
        if m.w as i32 <= w || n < 4 {
            return m;
        }
        n -= 1;
    }
}

/// `text` in lines at most `w` pixels wide.
fn wrapped(text: &str, w: i32, set: Set) -> Vec<Img<u8>> {
    // (one long word has a line of its own, in letters as narrow as it needs)
    let whole = |line: &str| {
        let m = mask(line, set);
        if m.w as i32 <= w { m } else { tight(line, w, set.h) }
    };
    let mut out: Vec<Img<u8>> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && mask(&longer, set).w as i32 > w {
            out.push(whole(&line));
            line = word.to_string();
        } else {
            line = longer;
        }
    }
    if !line.is_empty() {
        out.push(whole(&line));
    }
    out
}

/// Whether the comment is on the card at all.
fn on_card(fx: &OpeningFx) -> bool {
    fx.together() && fx.handle().is_some()
}

const HEART: [&str; 11] = [
    "..###...###..",
    ".#####.#####.",
    "#############",
    "#############",
    "#############",
    ".###########.",
    "..#########..",
    "...#######...",
    "....#####....",
    ".....###.....",
    "......#......",
];

/// The comment of the viewer who asked for this fight: their letter in a ring, their name, how many asked, what they wrote
/// and whom they back.
pub(super) fn note(kit: &Kit, fx: &OpeningFx) -> Option<Img<u8>> {
    let handle = fx.handle().filter(|_| on_card(fx))?.to_uppercase();
    let look = kit.look;
    const X: i32 = 47;
    const ROOM: i32 = WIDE - X - 13;
    let text = if fx.comment().is_empty() {
        "ASKED FOR THIS FIGHT".to_string()
    } else {
        fx.comment().to_uppercase()
    };
    // large letters for a short comment, smaller ones for a longer one
    let sizes = [(15, 19, 2), (12, 14, 3), (9, 11, 4)];
    let (lines, h, step) = sizes
        .iter()
        .find_map(|&(h, step, most)| {
            [1.06, 0.96, 0.88].into_iter().find_map(|sx| {
                let l = wrapped(
                    &text,
                    ROOM,
                    Set {
                        gap: 1.8,
                        ..Set::new(h, sx, 0.0)
                    },
                );
                (l.len() <= most && l.iter().all(|m| m.w as i32 <= ROOM)).then_some((l, h, step))
            })
        })
        .unwrap_or_else(|| {
            let mut l = wrapped(&text, ROOM, Set::new(9, 0.8, 0.0));
            l.truncate(4);
            (l, 9, 11)
        });
    let foot = 31 + step * (lines.len() as i32 - 1) + h;
    let (tag_y, high) = match fx.pick() {
        Some(_) => (foot.max(65) + 6, foot.max(65) + 37),
        None => (0, foot.max(46) + 12),
    };
    let mut o = frame(kit, WIDE, high);
    // the letter in a ring of trim, before the pattern of the one they back
    let side = fx.pick();
    paint(&mut o, Area::new(8, 8, 44, 42), |x, y| {
        let r = hyp(f64::from(x) - 26.0, f64::from(y) - 25.0);
        Some(if r < 11.0 {
            match side {
                Some(k) => {
                    let p = pattern(&kit.pat[k], 2 * x, 90 + 2 * y);
                    let l = (1.18 - (f64::from(y) - 10.0) / 60.0).clamp(0.7, 1.2) * 1.05;
                    u3(p.map(|v| v * l))
                }
                None => mul(look.cloth, 1.1),
            }
        } else if r < 11.8 || (13.4..14.5).contains(&r) {
            INK
        } else if r < 13.4 {
            look.trim[2]
        } else {
            return None;
        })
    });
    let letter: String = handle.chars().filter(char::is_ascii_alphanumeric).take(1).collect();
    let m = mask(&letter, Set::new(13, 1.0, 0.0));
    sewn(&mut o, &m, (26 - m.w as i32 / 2, 19), [255, 250, 236]);
    // the heart with how many asked
    let mut room = ROOM;
    if fx.asked() > 1 {
        let n = mask(&fx.asked().to_string(), Set::new(15, 1.0, 0.0));
        let x = WIDE - 14 - n.w as i32;
        stamp(&mut o, &n, (x, 10), [244, 232, 244]);
        let x = x - 18;
        for (j, row) in HEART.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                let c = if j < 6 { [238, 58, 84] } else { [184, 32, 66] };
                put(&mut o, x + i as i32, 13 + j as i32, c);
            }
        }
        for (i, j) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            put(&mut o, x + i, 13 + j, [255, 176, 186]);
        }
        room = x - 8 - X;
    }
    lamps(&mut o, &tight(&handle, room, 15), (X, 10), look.trim[3], 0.2);
    for (i, m) in lines.iter().enumerate() {
        let at = (X, 31 + step * i as i32);
        for j in 0..m.h as i32 {
            for k in (0..m.w as i32).filter(|&k| super::letters::on(m, k, j)) {
                let c = if j < h / 2 { [242, 236, 252] } else { [216, 206, 236] };
                put(&mut o, at.0 + k, at.1 + j, c);
            }
        }
    }
    if let Some(k) = side {
        let m = tight(&format!("MY PICK: {}", kit.names[k]), 236, 13);
        let w = m.w as i32 + 17;
        let mut q = cloth(kit, Cloth::of(Some(k), w, 23, 0.72, 300, 0.70));
        for y in 0..23 {
            put(&mut q, 0, y, INK);
            put(&mut q, w - 1, y, INK);
        }
        paste(&mut o, &q, 44, tag_y);
        sewn(&mut o, &m, (52, tag_y + 5), [255, 250, 236]);
    }
    pins(kit, &mut o);
    Some(o)
}

/// The two pins the wires are tied to.
pub(super) const PINS: i32 = 10;

fn pins(kit: &Kit, o: &mut Img<u8>) {
    let t = &kit.look.trim;
    for x in [PINS, o.w as i32 - 1 - PINS] {
        for (r, c) in [(4.6, INK), (3.6, t[2])] {
            paint(o, Area::new(x - 5, 0, x + 6, 9), |i, j| {
                (hyp(f64::from(i - x), f64::from(j - 4)) < r).then_some(c)
            });
        }
        put(o, x - 1, 2, t[3]);
        put(o, x, 2, t[3]);
        rect(o, (x - 2, 6, x + 2, 6), t[1]);
    }
}

/// WHO WINS? with the two answers, and the line of who asked for the fight as it is during count `step`.
pub(super) fn question(kit: &Kit, fx: &OpeningFx, step: usize) -> Option<Img<u8>> {
    let credit = fx.credit(step);
    let mid = |m: &Img<u8>| (WIDE - m.w as i32) / 2;
    let line = |o: &mut Img<u8>, y: i32, h: i32, (text, side): (String, Option<usize>)| {
        let m = tight(&text.to_uppercase(), WIDE - 26, h);
        lamps(o, &m, (mid(&m), y), side.map_or(CREAM, |k| kit.lit[k]), 0.2);
    };
    if !fx.asks() {
        let mut o = frame(kit, WIDE, 34);
        line(&mut o, 11, 13, credit?);
        pins(kit, &mut o);
        return Some(o);
    }
    // (as high as its highest moment, so it never jumps)
    let credits = (0..3).any(|s| fx.credit(s).is_some());
    let mut o = frame(kit, WIDE, if credits { 84 } else { 66 });
    let m = mask("WHO WINS?", Set::new(24, 1.1, 0.0));
    lamps(&mut o, &m, (mid(&m), 10), kit.look.gold[2], 0.3);
    let [a, b] = fx.answers().map(str::to_uppercase);
    let whole = format!("{a} OR {b}?");
    let set = fit(&whole, WIDE - 26, Set::new(13, 1.04, 0.0), 11);
    // (each part where it stands in the whole line, so all three are one line)
    let m = mask(&whole, set);
    let x = mid(&m);
    let ends = [a.chars().count(), a.chars().count() + 4].map(|n| {
        let to = whole.chars().take(n).collect::<String>();
        mask(&to, set).w as i32
    });
    for j in 0..m.h as i32 {
        for i in (0..m.w as i32).filter(|&i| super::letters::on(&m, i, j)) {
            let c = if i < ends[0] {
                kit.lit[0]
            } else if i < ends[1] {
                CREAM
            } else {
                kit.lit[1]
            };
            put(
                &mut o,
                x + i,
                42 + j,
                if j < 6 { mixc(c, [255, 253, 244], 0.5) } else { c },
            );
        }
    }
    if let Some(c) = credit {
        line(&mut o, 63, 10, c);
    }
    pins(kit, &mut o);
    Some(o)
}

/// How big a fighter's plate on the card is when it says both.
pub(super) const PLATE: (i32, i32) = (170, 52);

/// Fighter `k`'s team on a strip of their cloth, over a row of lamps with their record.
pub(super) fn plate(kit: &Kit, fx: &OpeningFx, k: usize) -> Option<Img<u8>> {
    let look = kit.look;
    let (team, record) = (fx.team(k), fx.record(k));
    let w = PLATE.0;
    let h = match (team, &record) {
        (Some(_), Some(_)) => PLATE.1,
        (None, None) => return None,
        _ => 30,
    };
    let mut o = frame(kit, w, h);
    if let Some(team) = team {
        let y0 = if k == 0 { 60 } else { 480 };
        paste(&mut o, &cloth(kit, Cloth::of(Some(k), w - 8, 22, 0.98, y0, 0.72)), 4, 4);
        let word = small("TEAM", 3);
        let x = 15 + word.w as i32;
        sewn(&mut o, &word, (10, 12), [255, 244, 224]);
        let m = tight(&team.to_uppercase(), w - 9 - x, 13);
        sewn(&mut o, &m, (x, 9), CREAM);
    }
    if let Some(r) = record {
        let y = h - 21;
        let word = small("RECORD", 3);
        stamp(&mut o, &word, (11, y + 3), mixc(look.led, look.metal[4], 0.95));
        let part = |s: &str| mask(s, Set::new(14, 1.05, 0.0));
        let mut x = w - 12;
        let parts: Vec<(&str, Px)> = match r.split_once('-') {
            Some((a, b)) => vec![(b, [246, 92, 104]), ("-", [206, 196, 220]), (a, [104, 232, 138])],
            None => vec![(&r, [255, 214, 96])],
        };
        for (s, c) in parts {
            let m = part(s);
            x -= m.w as i32;
            lamps(&mut o, &m, (x, y), c, 0.24);
            x -= 3;
        }
    }
    Some(o)
}

/// What the K.O. says to the requester's pick: CALLED IT on the house's metal, with a heart, or NOT TODAY.
pub(super) fn answer(kit: &Kit, fx: &OpeningFx) -> Option<(Img<u8>, String)> {
    let (line, won) = fx.answer(kit.win)?;
    let (look, t) = (kit.look, &kit.look.trim);
    let m = small(&cut(&line.to_uppercase(), 46), 3);
    let from = if won { 15 } else { 8 };
    let (w, h) = (m.w as i32 + from + 8, 15);
    let mut o = sprite(w as usize + 2, h as usize + 2);
    rect(&mut o, (0, 0, w + 1, h + 1), INK);
    rect(&mut o, (1, 1, w, h), t[2]);
    rect(&mut o, (1, 1, w, 1), t[3]);
    rect(&mut o, (1, h, w, h), t[1]);
    rect(&mut o, (3, 3, w - 2, h - 2), look.metal[0]);
    if won {
        for (j, row) in [".#.#.", "#####", "#####", ".###.", "..#.."].iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                put(&mut o, 7 + i as i32, 6 + j as i32, [246, 92, 104]);
            }
        }
    }
    stamp(
        &mut o,
        &m,
        (from + 1, 5),
        if won { [255, 236, 190] } else { [214, 206, 230] },
    );
    Some((o, line))
}

/// A colour in steps, as the cloth has it.
pub(super) fn woven(c: [f64; 3], x: i32, y: i32) -> Px {
    dither(c, 6.0, x, y)
}

/// A light over a colour.
pub(super) fn over(c: Px, l: Px, k: f64) -> Px {
    let (a, b) = (f3(c), f3(l));
    u3(std::array::from_fn(|i| a[i] + k * b[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_of_any_length_stays_inside_its_panel() {
        let long = "I THINK THE SUB-CONTRABASS SAX WILL SIT ON EVERYBODY AND NEVER GET UP AGAIN";
        for text in ["OK", long, "SUPERCALIFRAGILISTICEXPIALIDOCIOUS WINS", ""] {
            for h in [9, 13] {
                for l in wrapped(text, 200, Set::new(h, 1.04, 0.0)) {
                    assert!(l.w <= 200, "{text}: {}", l.w);
                }
            }
        }
        assert!(tight("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA", 90, 9).w <= 90);
    }
}
