//! What stands under the ring, over the front rows: the requester's comment from the card through the count, until it flies
//! to their sign at FIGHT!; or the question who wins, with who asked for the fight; and after the K.O. what it says to the
//! requester's pick.

use bf_core::grid::Grid;

use super::hall::Kit;
use super::letters::{Hang, Ink, level, small, small_w, tall, tall_w};
use super::px::{Area, Px, back_out, clamp01, ease_out, lerp, outline, paint, paste, put, scaled, sprite, tone};
use crate::bold::opening::{OpeningFx, cut, fit, look::bounce, wrap};
use crate::config::{SAFE, SAFE_BUTTONS};
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// Its columns with the outline, left of the apps' buttons, and the row it stands on.
const LEFT: i32 = SAFE.0;
const WIDE: i32 = SAFE_BUTTONS.0 - SAFE.0 - 2;
const FOOT: i32 = SAFE.3;
const EDGE: Px = [10, 6, 18];
/// How long the comment stays after FIGHT!, and how long it flies to the requester's sign.
const HOLD: f64 = 0.2;
const FLY: f64 = 0.3;
/// When it comes: after the left name's beat.
const COMES: f64 = 0.14;
/// The small letters' height at a size.
const fn row(sc: i32) -> i32 {
    7 * sc
}

/// The comment as it is written: its lines, their size, the width of the tag with the pick, and whether that tag stands
/// beside the last line.
struct Words {
    lines: Vec<String>,
    sc: i32,
    pick: Option<(String, usize)>,
    beside: bool,
}

impl Words {
    fn of(kit: &Kit, fx: &OpeningFx) -> Words {
        const ROOM: i32 = WIDE - 22;
        let text = if fx.comment().is_empty() {
            "ASKED FOR THIS FIGHT"
        } else {
            fx.comment()
        };
        let (mut lines, sc) = match wrap(text, ROOM, 2) {
            Some(l) if l.len() <= 2 => (l, 2),
            _ => (wrap(text, ROOM, 1).unwrap_or_default(), 1),
        };
        if lines.len() > 3 {
            let per = ((ROOM + 1) / crate::font::ADV) as usize;
            lines[2] = cut(&format!("{} {}", lines[2], lines[3]), per);
            lines.truncate(3);
        }
        let last = lines.last().map_or(0, |l| small_w(l, sc));
        let fits = |tag: &String| last + tall_w(tag, 1) + 10 + 25 <= WIDE;
        // beside the last line if one of the two ways to say it has the room there
        let tags = fx
            .pick()
            .map(|p| (["MY PICK", "PICK"].map(|w| format!("{w}: {}", kit.names[p])), p));
        let beside = tags.as_ref().is_some_and(|(t, _)| t.iter().any(fits));
        let pick = tags.map(|([long, short], p)| (if beside && !fits(&long) { short } else { long }, p));
        Words {
            lines,
            sc,
            pick,
            beside,
        }
    }

    /// The height of a line with the room after it.
    fn step(&self) -> i32 {
        if self.sc == 2 { 17 } else { 11 }
    }

    fn h(&self) -> i32 {
        let text = 25 + self.step() * self.lines.len() as i32 + if self.sc == 2 { 2 } else { 4 };
        text + match (&self.pick, self.beside) {
            (Some(_), false) => 17,
            (Some(_), true) if self.sc == 1 => 5,
            _ => 0,
        }
    }
}

/// Whether the comment is on the card at all.
fn on_card(fx: &OpeningFx) -> bool {
    fx.together() && fx.handle().is_some()
}

/// How high the comment is with its outline; 0 when there is none.
pub(super) fn note_h(kit: &Kit, fx: &OpeningFx) -> i32 {
    if on_card(fx) { Words::of(kit, fx).h() + 2 } else { 0 }
}

/// The requester's comment: their letter in the colour of their pick, their name, how many asked, what they wrote.
fn note(kit: &Kit, fx: &OpeningFx) -> Option<Img<u8>> {
    let handle = fx.handle().filter(|_| on_card(fx))?;
    let words = Words::of(kit, fx);
    let (w, h, hall) = (WIDE, words.h(), &kit.look.hall);
    let mut p = sprite(w as usize, h as usize);
    paint(&mut p, Area::new(0, 0, w, h), |x, y| {
        let (a, b) = (x.min(w - 1 - x), y.min(h - 1 - y));
        (a + b >= 3).then(|| match a.min(b) {
            0 => hall[6],
            1 => hall[4],
            _ => tone(0.17 - 0.0006 * f64::from(y), hall, 0.4, x, y),
        })
    });
    let own: Px = fx.pick().map_or([255, 226, 120], |k| kit.ramp[k][4]);
    paint(&mut p, Area::new(6, 1, 30, 24), |x, y| {
        let (a, b) = (f64::from(x) - 17.5, f64::from(y) - 12.5);
        let r = (a * a + b * b).sqrt();
        (r < 9.6).then_some(if r < 8.6 { own } else { EDGE })
    });
    let letter: String = handle.chars().filter(char::is_ascii_alphanumeric).take(1).collect();
    small(&mut p, &letter, (14, 6), Hang::Left, 2, [30, 16, 30], None);
    // the heart with how many asked
    let mut room = w - 34 - 9;
    if fx.asked() > 1 {
        let n = fx.asked().to_string();
        small(&mut p, &n, (w - 9, 6), Hang::Right, 2, [206, 194, 226], None);
        let x0 = w - 9 - small_w(&n, 2) - 22;
        const HEART: [&str; 6] = [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
        for (y, line) in HEART.iter().enumerate() {
            for (x, _) in line.chars().enumerate().filter(|c| c.1 == 'X') {
                for i in 0..4 {
                    put(
                        &mut p,
                        x0 + 2 * x as i32 + i % 2,
                        7 + 2 * y as i32 + i / 2,
                        [242, 82, 110],
                    );
                }
            }
        }
        room = x0 - 8 - 34;
    }
    let (name, sc) = fit(handle, room, &[2, 1]);
    small(
        &mut p,
        &name,
        (34, if sc == 2 { 6 } else { 9 }),
        Hang::Left,
        sc as i32,
        [250, 244, 255],
        None,
    );
    let ink = if fx.comment().is_empty() {
        [186, 174, 210]
    } else {
        [226, 216, 242]
    };
    for (i, line) in words.lines.iter().enumerate() {
        small(
            &mut p,
            line,
            (11, 25 + words.step() * i as i32),
            Hang::Left,
            words.sc,
            ink,
            None,
        );
    }
    if let Some((pick, k)) = &words.pick {
        let (tw, r) = (tall_w(pick, 1) + 10, &kit.ramp[*k]);
        let mut t = sprite(tw as usize, 16);
        paint(&mut t, Area::new(0, 0, tw, 16), |_, y| {
            Some(match y {
                0 => r[6],
                15 => r[2],
                _ => r[4],
            })
        });
        tall(&mut t, pick, (5, 2), Hang::Left, Ink::plain([34, 16, 26]), &level);
        paste(&mut p, &t, w - tw - 8, h - 21);
    }
    Some(outline(&p, EDGE))
}

/// A dark plate, its edge in the left fighter's colour on the left and in the right one's on the right.
fn plate(kit: &Kit, w: i32, h: i32) -> Img<u8> {
    let mut p = sprite(w as usize, h as usize);
    paint(&mut p, Area::new(0, 0, w, h), |x, y| {
        let e = x.min(w - 1 - x).min(y).min(h - 1 - y);
        Some(if e < 2 {
            kit.light[usize::from(x >= w / 2)]
        } else {
            tone(0.13, &kit.look.hall, 0.4, x, y)
        })
    });
    p
}

/// WHO WINS? with the two answers, and the line of who asked for the fight as it is during count `step`.
fn question(kit: &Kit, fx: &OpeningFx, step: usize) -> Option<Img<u8>> {
    let credit = fx.credit(step);
    // (as high as its highest moment, so it never jumps)
    let credits = (0..3).any(|s| fx.credit(s).is_some());
    let gold = [255, 226, 120];
    if !fx.asks() {
        let (line, side) = credit?;
        let (line, sc) = fit(&line, WIDE - 20, &[2, 1]);
        let mut p = plate(kit, WIDE, row(sc as i32) + 14);
        let ink = side.map_or([250, 244, 255], |k| kit.light[k]);
        small(&mut p, &line, (WIDE / 2, 7), Hang::Mid, sc as i32, ink, None);
        return Some(outline(&p, EDGE));
    }
    let [a, b] = fx.answers().map(str::to_uppercase);
    let whole = |s: &str| format!("{a}{s}{b}?");
    let sc = if small_w(&whole(" OR "), 2) <= WIDE - 14 { 2 } else { 1 };
    let h = 8 + row(3) + 6 + row(sc) + if credits { 5 + row(1) } else { 0 } + 7;
    let mut p = plate(kit, WIDE, h);
    small(&mut p, "WHO WINS?", (WIDE / 2, 8), Hang::Mid, 3, gold, None);
    let y = 8 + row(3) + 6;
    let mut x = (WIDE - small_w(&whole(" OR "), sc)) / 2;
    for (part, ink) in [
        (a, kit.light[0]),
        (" OR ".to_string(), [250, 244, 255]),
        (format!("{b}?"), kit.light[1]),
    ] {
        small(&mut p, &part, (x, y), Hang::Left, sc, ink, None);
        x += part.chars().count() as i32 * crate::font::ADV * sc;
    }
    if let Some((line, side)) = credit {
        let (line, _) = fit(&line, WIDE - 14, &[1]);
        let ink = side.map_or([206, 194, 226], |k| kit.light[k]);
        small(&mut p, &line, (WIDE / 2, y + row(sc) + 5), Hang::Mid, 1, ink, None);
    }
    Some(outline(&p, EDGE))
}

/// What the K.O. says to the requester's pick: CALLED IT on gold, NOT TODAY on paper.
fn answer(fx: &OpeningFx, win: usize) -> Option<(Img<u8>, String)> {
    let (line, won) = fx.answer(win)?;
    let (word, handle) = line.split_once(", ").unwrap_or((&line, ""));
    let word = format!("{word},");
    let (handle, sc) = fit(handle, WIDE - 24, &[2, 1]);
    let sc = sc as i32;
    let w = small_w(&word, 2).max(small_w(&handle, sc)) + 16;
    let h = 5 + row(2) + 4 + row(sc) + 5;
    let mut p = sprite(w as usize, h as usize);
    let (paper, lip): (Px, Px) = if won {
        ([255, 226, 120], [206, 160, 60])
    } else {
        ([232, 226, 240], [164, 154, 186])
    };
    paint(&mut p, Area::new(0, 0, w, h), |_, y| {
        Some(if y >= h - 2 { lip } else { paper })
    });
    small(&mut p, &word, (8, 5), Hang::Left, 2, [22, 12, 30], None);
    small(&mut p, &handle, (8, 5 + row(2) + 4), Hang::Left, sc, [22, 12, 30], None);
    Some((outline(&p, EDGE), line))
}

/// All of it, painted once.
pub(super) struct Under {
    note: Option<Img<u8>>,
    says: String,
    /// Whether the comment stays up through the count, or leaves with the card.
    pinned: bool,
    questions: [Option<Img<u8>>; 3],
    answer: Option<(Img<u8>, String)>,
}

/// A moment under the ring, and what it follows.
pub(super) struct When<'a> {
    pub t: f64,
    pub grid: &'a Grid,
    pub t_ko: f64,
    /// The middle of the first requester's sign, where the comment flies.
    pub sign: (f64, f64),
}

impl Under {
    pub(super) fn new(kit: &Kit, fx: Option<&OpeningFx>) -> Under {
        let pinned = fx.is_some_and(OpeningFx::pinned);
        let ask = fx.filter(|_| !pinned);
        Under {
            note: fx.and_then(|fx| note(kit, fx)),
            says: fx.map_or_else(String::new, |fx| fx.comment().to_string()),
            pinned,
            questions: [0, 1, 2].map(|s| ask.and_then(|fx| question(kit, fx, s))),
            answer: fx.and_then(|fx| answer(fx, kit.win)),
        }
    }

    /// When the requesters' signs go up in the crowd: as the comment reaches the first one, else just after FIGHT!.
    pub(super) fn sign_from(&self, g: &Grid) -> f64 {
        g.t_fight + if self.pinned { HOLD + FLY } else { 0.15 }
    }

    /// Draws what is there at the moment. It comes up from below the frame.
    pub(super) fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, now: &When<'_>) {
        let (t, g) = (now.t, now.grid);
        if let Some(p) = &self.note {
            self.comment(img, log, now, p);
        }
        let t0 = g.t_doors.0 + 0.25;
        if t0 <= t && t < g.t_fight + 0.14 {
            // the counts bring the next line
            let step = (1..3).filter(|&j| t >= g.count[j].0).count();
            if let Some(p) = &self.questions[step] {
                let u = back_out(clamp01((t - t0) / 0.18), 1.2) * (1.0 - clamp01((t - g.t_fight) / 0.14));
                let y = FOOT - p.h as i32 + bounce(g, t);
                paste(img, p, LEFT, y + ((1.0 - u) * 220.0).round() as i32);
                if u == 1.0 {
                    log.note(LEFT, y, LEFT + p.w as i32, y + p.h as i32, Kind::Label, "WHO WINS?");
                }
            }
        }
        if let Some((p, line)) = &self.answer {
            let u = t - now.t_ko - 1.7;
            if (0.0..1.85).contains(&u) {
                let up = back_out(clamp01(u / 0.16), 1.6) * (1.0 - clamp01((u - 1.71) / 0.14));
                let mid = (LEFT + LEFT + WIDE) / 2;
                let (x, y) = (mid - p.w as i32 / 2, FOOT - 12 - p.h as i32);
                paste(img, p, x, y + ((1.0 - up) * 200.0).round() as i32);
                if up == 1.0 {
                    log.note(x, y, x + p.w as i32, y + p.h as i32, Kind::Label, line);
                }
            }
        }
    }

    fn comment(&self, img: &mut Rgb8, log: &mut DrawLog, now: &When<'_>, p: &Img<u8>) {
        let (t, g) = (now.t, now.grid);
        let u = t - g.title[0] - COMES;
        let end = if self.pinned { g.t_fight + HOLD } else { g.t_doors.0 };
        let (w, h) = (p.w as i32, p.h as i32);
        if u < 0.0 || t >= end + FLY {
            return;
        }
        let y = FOOT - h + bounce(g, t);
        if t < end {
            let up = back_out(clamp01(u / 0.16), 1.2);
            paste(img, p, LEFT, y + ((1.0 - up) * 180.0).round() as i32);
            if up == 1.0 {
                log.note(LEFT, y, LEFT + w, y + h, Kind::Label, &self.says);
            }
            return;
        }
        let v = (t - end) / FLY;
        if !self.pinned {
            // it goes down again with the card
            paste(img, p, LEFT, y + (ease_out(v) * 180.0).round() as i32);
            return;
        }
        // it flies up to the requester's sign and is as small as that when it is there
        let v = v * v * (3.0 - 2.0 * v);
        let z = lerp(1.0, 0.2, v);
        let a = scaled(p, z, z);
        let mid = (
            f64::from(LEFT) + f64::from(w) / 2.0,
            f64::from(FOOT) - f64::from(h) / 2.0,
        );
        let (x, y) = (lerp(mid.0, now.sign.0, v), lerp(mid.1, now.sign.1, v));
        paste(
            img,
            &a,
            (x - a.w as f64 / 2.0).round() as i32,
            (y - a.h as f64 / 2.0).round() as i32,
        );
    }
}
