//! The two slips of paper that name things through a turn (the better version's review, r10 3.3 and 3.4): the
//! special's slip ([`draw`]) and NEXT ([`next`]).
//!
//! - **The special's slip**: a torn strip in its side's ink with the shooter's ball, LV2, LV3 or LOW on a dark tag, and
//!   the special's name. It shoots out from under the rail on its side as the special is fired (a beat later where
//!   something that an earlier turn left goes off then: that has the page first), sways a little, swells
//!   on the one, and is torn off a beat after it. Where it would hide the shooter or the ball aimed at it does all that at
//!   the foot of the fight's room; and where it would hide a ball its blows land on it is torn off before the first of them:
//!   its name has been read by then, and the blow is what everybody waits for.
//! - **NEXT**: a small slip in its side's colour, stamped under the ball that shoots next on its turn's seventh beat,
//!   an arrow up to the ball. It goes as that ball's turn starts.

use bf_barfight::kit::Level;
use bf_barfight::{Match, Play, Side, Turn};
use bf_core::dmath;

use super::BarPicture;
use super::balls::drawn_r;
use super::camera::{gone_off, to_screen};
use super::hud::{UNDER_RAIL, note};
use super::lit::vnoise;
use super::paint::{self, Glass, INK, Ink, Layer, Letters, MAT, Stand, face, fat, mix, over};
use crate::bold::opening;
use crate::bold::px::Surface;
use crate::config::{SAFE, SAFE_BUTTONS, W, ease};
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

/// The slip's top; the row its foot stands on where it hangs at the foot of the fight's room; its height with a line of
/// words and with two; and the part of the frame it is painted on.
const TOP: i32 = 177;
const FOOT: i32 = 497;
const HIGH: (i32, i32) = (30, 41);
const ON: [i32; 4] = [0, 160, W as i32, 234];
/// The widest a slip is: across the safe zone.
const WIDEST: i32 = 318;
/// How many letters of a name still stand 21 pixels high.
const BIG_LETTERS: usize = 9;
/// Its ball's radius, and its tag's height.
const BALL: f64 = 12.0;
const TAG_H: i32 = 20;
/// How long it takes to shoot out, in seconds; and when after the one, and for how long, in beats and seconds, it is
/// torn off.
const OUT: f64 = 0.15;
const TORN: (f64, f64) = (1.0, 0.24);
/// Where it would hide a blow it is torn off this many beats before the first one lands, or as much sooner as it takes to
/// be gone by then.
const TORN_EARLY: f64 = 0.5;
/// How much it swells on the one.
const SWELLS: f64 = 0.15;
/// How many pixels of a ball's rim it may hide.
const HIDES: f64 = 2.0;

/// NEXT's size; how far under its ball's mat it stands; on which of its turn's beats it comes, and how long it takes to
/// be stamped, in seconds.
const NEXT: (i32, i32) = (56, 22);
const NEXT_OFF: f64 = 7.0;
const NEXT_ON: f64 = 6.0;
const STAMPED: f64 = 0.10;
/// How far its arrow stands out of it, with its ink.
const ARROW: f64 = 8.0;

/// A special's slip: its side, its tag, its name's lines with the size of their letters, how far it hangs from its place
/// under the rail, when it comes, and when it is torn off.
struct Slip {
    side: Side,
    tag: &'static str,
    lines: Vec<String>,
    size: u32,
    off: (i32, i32),
    comes: f64,
    torn: f64,
}

impl Slip {
    /// The slip of the turn `turn`; `None` where it fires no special.
    fn of(turn: &Turn) -> Option<Slip> {
        let Play::Special { level, name, .. } = &turn.play else {
            return None;
        };
        let name = opening::clean(&name.replace('\u{2019}', "'"), 40);
        let (lines, size) = set(&name);
        Some(Slip {
            side: turn.side,
            tag: match level {
                Level::Lv2 => "LV2",
                Level::Lv3 => "LV3",
                Level::Low => "LOW",
            },
            lines,
            size,
            off: (0, 0),
            comes: turn.t_aim,
            torn: f64::INFINITY,
        })
    }

    /// How wide its tag is, its words are, and it is in all.
    fn wide(&self) -> (i32, i32, i32) {
        let tag = opening::width(self.tag, 2) + 12;
        let words = self
            .lines
            .iter()
            .map(|l| opening::width(l, self.size))
            .max()
            .unwrap_or(0);
        (tag, words, 34 + tag + 8 + words + 14)
    }

    /// How high it is.
    fn high(&self) -> i32 {
        if self.lines.len() > 1 { HIGH.1 } else { HIGH.0 }
    }

    /// Where it starts from the left.
    fn left(&self) -> i32 {
        if self.side == Side::A {
            SAFE.0
        } else {
            SAFE.2 - self.wide().2
        }
    }

    /// The box it hangs in `off` its place under the rail.
    fn on(&self, off: (i32, i32)) -> [i32; 4] {
        let (x0, y0) = (self.left() + off.0, TOP + off.1);
        [x0, y0, x0 + self.wide().2, y0 + self.high()]
    }

    /// The slip where it hangs through its turn `turn` of `pic`'s match: under the rail, or, where it would hide the shooter
    /// or the ball aimed at there and hides less of them at the foot of the fight's room, there; until a beat after the one,
    /// or, where it would hide a ball a blow lands on by then, until just before the first blow.
    fn hung(mut self, pic: &BarPicture, turn: &Turn) -> Slip {
        let beat = pic.m.clock.bar / 4.0;
        let across = if self.side == Side::A {
            0
        } else {
            SAFE_BUTTONS.0 - SAFE.2
        };
        let foot = (across, FOOT - self.high() - TOP);
        // (the widest reach under the phone's buttons there)
        let fits = self.wide().2 <= SAFE_BUTTONS.0 - SAFE.0;
        if !gone_off(turn).is_empty() {
            self.comes += beat;
        }
        let aims = |off| self.hides(pic, off, (self.comes + OUT, turn.t_one), |t| before(turn, t));
        let blows = |off| {
            self.hides(pic, off, (turn.t_one, turn.t_one + TORN.0 * beat), |t| {
                struck(turn, t, beat)
            })
        };
        let (mut off, mut hidden) = ((0, 0), (aims((0, 0)), blows((0, 0))));
        if fits && (hidden.0 > HIDES || hidden.1 > HIDES) {
            let there = (aims(foot), blows(foot));
            let better = if (hidden.0 - there.0).abs() > HIDES {
                there.0 < hidden.0
            } else {
                there.1 < hidden.1
            };
            if better {
                (off, hidden) = (foot, there);
            }
        }
        let first = (turn.hits.iter().map(|h| h.t))
            .filter(|&t| t >= turn.t_one)
            .fold(turn.t_one + beat, f64::min);
        let early = (TORN_EARLY * beat).max(TORN.1);
        let torn = if hidden.1 > HIDES {
            first - early
        } else {
            turn.t_one + TORN.0 * beat
        };
        // (K.O.! slams in where it hangs)
        let ko = (pic.m.t_ko).filter(|&t| t >= turn.t_one && t < turn.t_end);
        let torn = ko.map_or(torn, |ko| torn.min(ko - early));
        (self.off, self.torn) = (off, torn);
        self
    }

    /// The most pixels it hides of one of the balls `about` gives for a moment, hanging `off` its place under the rail, from
    /// the first to the second of `times`. Looked at every quarter beat.
    fn hides(
        &self,
        pic: &BarPicture,
        off: (i32, i32),
        (from, to): (f64, f64),
        about: impl Fn(f64) -> Vec<usize>,
    ) -> f64 {
        let m = &pic.m;
        let [x0, y0, x1, y1] = self.on(off).map(f64::from);
        let step = m.clock.bar / 16.0;
        let steps = ((to - from) / step).ceil().max(0.0) as u32;
        let hidden = |t: f64| {
            let view = pic.camera(t);
            let far = |ball: usize| {
                let (x, y) = pic.scene.lives.place(ball, t);
                let (x, y) = to_screen(view, x, y);
                drawn_r(view.2) - dmath::hypot(x - x.clamp(x0, x1), y - y.clamp(y0, y1))
            };
            about(t).into_iter().map(far).fold(0.0, f64::max)
        };
        (0..=steps)
            .map(|k| hidden((from + f64::from(k) * step).min(to)))
            .fold(0.0, f64::max)
    }

    /// Paints it in its place under the rail, with its ball from `pic`, and says where its words are.
    fn paint(&self, pic: &BarPicture) -> (Layer, Vec<([i32; 4], String)>) {
        let mut on = Layer::new(ON);
        let ink = Ink::of(pic.art.colors)[self.side.index()];
        let ((tag_w, words_w, wide), high) = (self.wide(), self.high());
        let left = self.side == Side::A;
        let x0 = self.left();
        // a strip cut on the slant, its outer end torn
        let mut m: Img<u8> = Img::new((wide + 2) as usize, high as usize, 1);
        for y in 0..high {
            let slant = (high - 1 - y) * 8 / high;
            let torn = (3.0 * vnoise(f64::from(y) / 1.6, self.tag.len() as f64, 11)) as i32;
            let (from, to) = (slant, wide - 8 - torn + slant);
            let row = m.row_mut(y as usize);
            if left {
                row[from as usize..to as usize].fill(1);
            } else {
                let w = row.len();
                row[w - to as usize..w - from as usize].fill(1);
            }
        }
        paint::shadow(&mut on, &m, (x0, TOP), (3, 5), 3, 0.6);
        over(&mut on, &fat(&m, 2), (x0 - 2, TOP - 2), INK, 1.0);
        for y in 0..high {
            for (x, _) in m.row(y as usize).iter().enumerate().filter(|&(_, &on)| on != 0) {
                let (px, py) = (x0 + x as i32, TOP + y);
                let paper = 0.88 + 0.20 * vnoise(f64::from(px) / 5.0, f64::from(y) / 5.0, 7);
                let col = match y {
                    0 | 1 => mix(ink.col, [255.0; 3], 0.55),
                    y if y >= high - 3 => ink.col.map(|v| 0.62 * v),
                    _ => ink.col.map(|v| v * paper * ink.stripe(px, py)),
                };
                on.mix(px, py, col, 1.0);
            }
        }
        on.tooth();
        let middle = f64::from(TOP) + f64::from(high) / 2.0;
        let (ball, tag, words) = if left {
            (x0 + 17, x0 + 36, x0 + 36 + tag_w + 8)
        } else {
            (
                x0 + wide - 17,
                x0 + wide - 36 - tag_w,
                x0 + wide - 36 - tag_w - 8 - words_w,
            )
        };
        let dark = paint::slab(tag_w as usize, TAG_H as usize, &[1]);
        over(&mut on, &dark, (tag, middle.round() as i32 - TAG_H / 2), INK, 1.0);
        let tag_col = if self.tag == "LOW" {
            [255.0, 120.0, 90.0]
        } else {
            [255.0, 236.0, 196.0]
        };
        let at = (f64::from(tag) + f64::from(tag_w) / 2.0, middle);
        let mut said = vec![(
            Letters::plain(2, tag_col).write(&mut on, self.tag, at, Stand::Middle, 1.0),
            self.tag.to_string(),
        )];
        let letters = Letters {
            drop: Some(((0, 2), INK)),
            ..Letters::inked(self.size, ([255.0, 255.0, 248.0], [255.0, 240.0, 206.0]))
        };
        let step = 7.0 * f64::from(self.size) + 4.0;
        let first = middle - step * (self.lines.len() as f64 - 1.0) / 2.0;
        for (i, line) in self.lines.iter().enumerate() {
            let at = (f64::from(words) + f64::from(words_w) / 2.0, first + step * i as f64);
            said.push((letters.write(&mut on, line, at, Stand::Middle, 1.0), line.clone()));
        }
        let glass = Glass {
            sprites: &pic.art.sprites[self.side.index()],
            ink,
            r: BALL,
            ring: 3.0,
            bright: 1.05,
            out: false,
        };
        glass.draw(&mut on, (f64::from(ball), middle), (2.0, 4.0), 0.5);
        (on, said)
    }
}

/// A special's name in lines and the size of its letters: 21 pixels high up to [`BIG_LETTERS`] of them, else 14, on two
/// lines where one would be too wide.
fn set(name: &str) -> (Vec<String>, u32) {
    if name.chars().count() <= BIG_LETTERS {
        return (vec![name.to_string()], 3);
    }
    // the ball, the tag and the slip's ends take this much of its width
    let room = WIDEST - (34 + opening::width("LV2", 2) + 12 + 8 + 14);
    if opening::width(name, 2) <= room {
        return (vec![name.to_string()], 2);
    }
    let split = (name.char_indices().filter(|&(_, c)| c == ' '))
        .map(|(i, _)| (&name[..i], &name[i + 1..]))
        .min_by_key(|(a, b)| a.len().max(b.len()));
    match split {
        Some((a, b)) => (vec![a.to_string(), b.to_string()], 2),
        None => (vec![opening::fit(name, room, &[2]).0], 2),
    }
}

/// The balls the turn `turn` is about at `t` as it aims: its shooter and the ball aimed at.
fn before(turn: &Turn, t: f64) -> Vec<usize> {
    let aimed = turn.aim.as_ref().map(|aim| aim.ball);
    turn.ball.into_iter().chain(aimed).filter(|_| t < turn.t_one).collect()
}

/// The balls the turn's blows are about at `t`: each from a `beat` before its first one, and until a beat after its last.
fn struck(turn: &Turn, t: f64, beat: f64) -> Vec<usize> {
    (turn.hits.iter())
        .filter(|h| h.t >= turn.t_one && (h.t - beat..=h.t + beat).contains(&t))
        .map(|h| h.ball)
        .collect()
}

/// The turn whose special's slip shows at `t` in `pic`'s match, and the slip.
fn showing(pic: &BarPicture, t: f64) -> Option<(&Turn, Slip)> {
    let m = &*pic.m;
    let beat = m.clock.bar / 4.0;
    let gone = |turn: &Turn| turn.t_one + TORN.0 * beat + TORN.1;
    let turn = m.turns.iter().find(|turn| turn.t_aim <= t && t < gone(turn))?;
    let slip = Slip::of(turn).filter(|_| m.t_ko.is_none_or(|ko| t < ko + 2.0 * beat))?;
    let slip = slip.hung(pic, turn);
    (slip.comes <= t && t < slip.torn + TORN.1).then_some((turn, slip))
}

/// The box the slip that shows at `t` hangs in, with its ink: no number of a blow stands there.
pub(super) fn hangs(pic: &BarPicture, t: f64) -> Option<[f64; 4]> {
    let (_, slip) = showing(pic, t)?;
    let [x0, y0, x1, y1] = slip.on(slip.off);
    Some([x0 - 2, y0 - 2, x1 + 2, y1 + 2].map(f64::from))
}

/// What the slip that shows at `t` keeps free of numbers where it hangs under the rail: the columns from and to, and the
/// row its ink ends on, which comes down with it and rises to the rail again as it is torn off.
pub(super) fn keeps(pic: &BarPicture, t: f64) -> Option<((f64, f64), f64)> {
    let (_, slip) = showing(pic, t).filter(|(_, slip)| slip.off.1 == 0)?;
    let [x0, _, x1, y1] = slip.on(slip.off).map(f64::from);
    let there = ease((t - slip.comes) / OUT).min(1.0 - ease((t - slip.torn) / TORN.1));
    let rail = f64::from(UNDER_RAIL);
    Some(((x0 - 2.0, x1 + 2.0), rail + there * (y1 + 2.0 - rail)))
}

/// The slip of the special the turn now fires, over the finished frame at `t`.
pub(super) fn draw(img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
    let beat = pic.m.clock.bar / 4.0;
    let Some((turn, slip)) = showing(pic, t) else {
        return;
    };
    let (paper, words) = slip.paint(pic);
    let out = if slip.side == Side::A { 1.0 } else { -1.0 };
    let wide = f64::from(slip.wide().2);
    let outer = (
        if slip.side == Side::A { 0.0 } else { W as f64 },
        f64::from(TOP) + f64::from(slip.high()) / 2.0,
    );
    let place = (f64::from(slip.off.0), f64::from(slip.off.1));
    let (u, off) = (t - slip.comes, t - slip.torn);
    if off >= 0.0 {
        // torn off: it drops and tumbles out at its side
        let v = off / TORN.1;
        let by = (
            place.0 - out * (wide + 60.0) * dmath::pow(v, 1.6),
            place.1 + 46.0 * v * v,
        );
        paper.lay_turned(img, outer, by, (out * 16.0 * v).to_radians(), 1.0);
        return;
    }
    let left = (1.0 - u / OUT).max(0.0);
    let slides = -out * (wide + 40.0) * left * left;
    let hit = t - turn.t_one;
    let swell = if hit >= 0.0 {
        SWELLS * dmath::exp(-hit / 0.09)
    } else {
        0.0
    };
    if left > 0.0 || swell > 0.01 {
        paper.lay_turned(img, outer, (place.0 + slides, place.1), 0.0, 1.0 + swell);
    } else {
        // it hangs there and sways a pixel, twice a bar
        let sway = dmath::sin(u / beat * dmath::PI).round() as i32;
        paper.lay(img, (slip.off.0, slip.off.1 + sway), 1.0);
    }
    if left <= 0.0 {
        let (dx, dy) = slip.off;
        for ([x0, y0, x1, y1], word) in words {
            note(log, [x0 + dx, y0 + dy, x1 + dx, y1 + dy], &word);
        }
    }
}

/// The ball that shoots after the turn on at `t`, and when NEXT says so.
fn after(m: &Match, t: f64) -> Option<(usize, f64)> {
    let k = m.turns.iter().position(|turn| turn.t_aim <= t && t < turn.t_end)?;
    let ball = m.turns.get(k + 1)?.ball?;
    Some((ball, m.turns[k].t_aim + NEXT_ON * m.clock.bar / 4.0))
}

/// Where NEXT's middle stands for a ball at the page point `ball`, the camera looking through `view`, and whether it stands
/// under it: it does, but where that is too low.
fn next_at(ball: (f64, f64), view: (f64, f64, f64)) -> ((f64, f64), bool) {
    let (x, y) = to_screen(view, ball.0, ball.1);
    let mat = MAT * drawn_r(view.2);
    let half = (f64::from(NEXT.0) / 2.0, f64::from(NEXT.1) / 2.0);
    let under = y + mat + super::mat::foot(drawn_r(view.2)) + NEXT_OFF + half.1;
    let (cy, up) = if under + half.1 + 2.0 <= f64::from(SAFE.3) {
        (under, true)
    } else {
        (y - mat - NEXT_OFF - half.1, false)
    };
    let cy = cy.clamp(f64::from(UNDER_RAIL) + half.1 + 2.0, f64::from(SAFE.3) - half.1 - 2.0);
    let right = if cy + half.1 > f64::from(SAFE_BUTTONS.1) {
        SAFE_BUTTONS.0
    } else {
        SAFE.2
    };
    let cx = x.clamp(f64::from(SAFE.0) + half.0 + 2.0, f64::from(right) - half.0 - 2.0);
    ((cx, cy), up)
}

/// The box NEXT will take, with its arrow and its ink, as the camera sees the page at `t`, where it comes before `until`:
/// no number of a blow at `t` that lasts until then stands there.
pub(super) fn next_hangs(pic: &BarPicture, t: f64, until: f64) -> Option<[f64; 4]> {
    let (ball, _) = after(&pic.m, t).filter(|&(_, from)| from < until)?;
    let ((cx, cy), up) = next_at(pic.scene.lives.place(ball, t), pic.camera(t));
    let (w, h) = (f64::from(NEXT.0) / 2.0 + 2.0, f64::from(NEXT.1) / 2.0 + 2.0);
    let (over, under) = if up { (ARROW, 0.0) } else { (0.0, ARROW) };
    Some([cx - w, cy - h - over, cx + w, cy + h + under])
}

/// NEXT under the ball that shoots next, over the finished frame at `t`, the camera looking through `view`: from its
/// turn's seventh beat until that ball's turn starts.
pub(super) fn next(img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
    let m = &pic.m;
    let Some((ball, from)) = after(m, t).filter(|&(_, from)| t >= from) else {
        return;
    };
    let u = t - from;
    let at = pic.scene.lives.place(ball, t);
    let ((cx, cy), up) = next_at(at, view);
    let ink = Ink::of(pic.art.colors)[m.balls[ball].side.index()];
    let (x, _) = to_screen(view, at.0, at.1);
    let grow = 1.0 + 0.7 * (1.0 - u / STAMPED).max(0.0);
    let (w, h) = NEXT;
    let slip = paint::grown(&paint::slab(w as usize, h as usize, &[1]), grow);
    let at = (
        (cx - slip.w as f64 / 2.0).round() as i32,
        (cy - slip.h as f64 / 2.0).round() as i32,
    );
    paint::shadow(img, &slip, at, (2, 4), 2, 0.55);
    over(img, &fat(&slip, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
    // an arrow on its edge towards the ball, where the ball is
    let mut arrow: Img<u8> = Img::new(11, 6, 1);
    for j in 0..arrow.h {
        arrow.row_mut(if up { 5 - j } else { j })[j..11 - j].fill(1);
    }
    let tip = (x.round() as i32).clamp(at.0 + 8, at.0 + slip.w as i32 - 9);
    let tip = (
        tip - 5,
        if up {
            at.1 - arrow.h as i32
        } else {
            at.1 + slip.h as i32
        },
    );
    over(img, &fat(&arrow, 2), (tip.0 - 2, tip.1 - 2), INK, 1.0);
    let light = mix(ink.col, [255.0; 3], 0.35);
    face(img, &slip, at, (light, ink.col), 1.0);
    over(img, &arrow, tip, if up { light } else { ink.col }, 1.0);
    let letters = Letters {
        grow,
        ..Letters::plain(
            2,
            if paint::dark(ink.col) {
                [255.0, 252.0, 240.0]
            } else {
                INK
            },
        )
    };
    let on = letters.write(img, "NEXT", (cx + 0.5, cy + 0.5), Stand::Middle, 1.0);
    if u >= STAMPED {
        note(log, on, "NEXT");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every special's name fits its slip and the slip the safe zone, in letters 14 pixels high at the least, on two
    /// lines at the most, and whole.
    #[test]
    fn every_slip_fits() {
        for special in bf_barfight::kit::KITS.iter().flat_map(|kit| &kit.specials) {
            let name = opening::clean(&special.name.replace('\u{2019}', "'"), 40);
            let (lines, size) = set(&name);
            assert_eq!(lines.join(" "), name);
            let slip = Slip {
                side: Side::A,
                tag: "LV2",
                lines,
                size,
                off: (0, 0),
                comes: 0.0,
                torn: 0.0,
            };
            assert!(size >= 2 && slip.lines.len() <= 2, "{name}");
            assert!(slip.wide().2 <= SAFE.2 - SAFE.0, "{name}: {} wide", slip.wide().2);
        }
    }

    /// NEXT is not as wide as it looks for nothing: its letters keep clear of its ends.
    #[test]
    fn next_fits_its_slip() {
        assert!(opening::width("NEXT", 2) + 8 <= NEXT.0 && 14 + 6 <= NEXT.1);
    }
}
