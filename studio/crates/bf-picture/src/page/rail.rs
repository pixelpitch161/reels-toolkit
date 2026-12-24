//! The rail over the top of the screen through the match (the better version's review, r10 3.2): a board of walnut in
//! a brass frame, a piece of the bar's own counter, side A's half on the left. It says at a glance whose turn it is,
//! what everybody has left, and when it hits.
//!
//! - **The light** on it lies on the half that plays, and from the one on the half that was struck; the other half is
//!   dimmer.
//! - **Names and totals**: each side's name at its outer end, its HP at its inner one, the two against each other.
//! - **The strings**: one for every ball, as long as its HP, a brass clip on the shooter's. A blow makes its string
//!   twang, and what it took stands pale for a moment and drains. A popped ball's string has snapped: its ends curl up
//!   and a rest hangs between them. Through the aim the target's string says what the shot will take: for sure, pale;
//!   and what it may take, blinking on the beat.
//! - **The bar of music**: the turn's eight beats, four heads that fill up towards the one, which is big and red.
//! - **The lamps**: a side's three specials (2, 3 and ! for the low one), lit while they are ready, the low one
//!   red-hot, and a brass stud under a lamp for each time it can still be fired.
//! - Once the match gets loud, how loud stands at the head of the bar of music: *f*, *ff*, *fff*.
//!
//! It drops in as the bill is torn away. At the K.O. the beaten side's half loses its outer screw, swings down and hangs
//! there, and then the whole flies up out of the picture.

use std::sync::OnceLock;

use bf_barfight::kit::Level;
use bf_barfight::world::glass_ends;
use bf_barfight::{Match, Side};
use bf_core::dmath;
use bf_core::roster::team_name;

use super::hud::{Hud, Lamp, TurnOn, note};
use super::paint::{self, CREAM, INK, Ink, Layer, Letters, Stand, face, fat, mix, over};
use super::{BarArt, BarPicture};
use crate::bold::opening;
use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::{W, ease};
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

/// The board: its left, top, right and foot.
pub(super) const BOARD: [i32; 4] = [12, 91, 348, 172];
/// The part of the frame it takes with its shadow.
const REACH: [i32; 4] = [0, 76, W as i32, 196];
/// The brass of its frame: where the light falls, plain, and in its own shade.
const BRASS: [V3; 3] = [[255.0, 226.0, 150.0], [214.0, 160.0, 72.0], [120.0, 78.0, 30.0]];
/// The walnut.
const WALNUT: V3 = [66.0, 38.0, 24.0];
/// How much light the half that does not play keeps.
const WAITS: f64 = 0.70;

/// The strings: each side's left end, how long one is, the row the first one's top is on, and by how many a side has
/// how thick one is and how far apart they are.
const STRINGS: ([i32; 2], i32, i32) = ([20, 187], 153, 121);
const THICK: [(i32, i32); 4] = [(25, 0), (11, 3), (7, 2), (5, 2)];
/// The dark slot they run in.
const SLOT: V3 = [12.0, 8.0, 12.0];
/// How a string struck a moment ago swings: how far in its middle, for how long, and how often.
const TWANG: (f64, f64, f64) = (5.0, 0.25, 16.0);
/// How long the ends of a snapped string take to curl up, and how long they are then.
const SNAPS: (f64, i32) = (0.2, 30);

/// The rows of the names' and the totals' tops, the totals' size, and theirs while they have four digits.
const NAME_Y: i32 = 102;
const TOTAL: ((u32, i32), (u32, i32)) = ((3, 97), (2, 102));
/// A new leader's total, on its turn's last beat: its size and for how long it stands so.
const LEADS: (u32, f64) = (4, 0.3);
/// How far a name and a total stay apart at the least, with their ink; and how wide a name may be, beside any total.
const APART: i32 = 4;
const NAME_WIDE: i32 = 96;

/// The bar of music: its middle row; its staff's columns; its heads' columns, the bar line's, and the same where the
/// loudness stands before them.
const MUSIC_Y: i32 = 161;
const STAFF: [(i32, i32); 2] = [(86, 276), (108, 276)];
const HEADS: [[i32; 8]; 2] = [
    [97, 119, 141, 163, 197, 221, 243, 265],
    [120, 138, 156, 174, 202, 222, 240, 258],
];
const BAR_LINE: [i32; 2] = [179, 187];
/// A head's half axes, and the one's.
const HEAD: (f64, f64) = (5.8, 4.3);
const THE_ONE: (f64, f64) = (9.0, 6.6);
/// The one's red, and the same as it strikes.
const ONE_RED: V3 = [255.0, 60.0, 44.0];
/// Where the loudness stands.
const LOUD_X: i32 = 97;

/// The lamps: the columns of each side's three, their row, their size, and the row of the studs under them.
const LAMPS: ([[i32; 3]; 2], i32, (usize, usize), i32) = ([[20, 39, 58], [286, 305, 324]], 151, (16, 15), 167);
/// How long before the first one it takes to drop in, in beats, and from how far up.
const DROPS: (f64, f64) = (0.4, 190.0);
/// At the K.O.: how far down the beaten half swings, in degrees, about which point of the board (the inner screw, as it
/// is for side A's half), and how hard it shakes the picture.
const HANGS: (f64, (f64, f64), f64) = (9.0, (178.0, 94.0), 4.0);
/// How many beats before the winners come it flies up, how long that takes, and how far.
const LEAVES: (f64, f64, f64) = (0.55, 0.5, 200.0);

/// The signs *f* as a score prints it, a pixel a letter.
const FORTE: [&str; 15] = [
    ".......###",
    "......##.#",
    "......##..",
    ".....###..",
    ".....##...",
    "..#######.",
    "....###...",
    "....##....",
    "...###....",
    "...##.....",
    "...##.....",
    "..###.....",
    "..##......",
    "#.##......",
    ".##.......",
];

/// The rail of one match.
pub(super) struct Rail {
    /// The sides' names as it writes them, whether in letters as wide as they are bold or in narrow ones as high (a long
    /// name has room whole only so), and their inks.
    names: [String; 2],
    narrow: [bool; 2],
    inks: [Ink; 2],
    /// The board with the light on neither half, on side A's and on side B's.
    boards: OnceLock<[Layer; 3]>,
    /// The two halves as they are when the beaten side's breaks.
    broken: OnceLock<[Layer; 2]>,
}

impl Rail {
    /// The rail of the match `m`, drawn with `art`.
    pub(super) fn new(m: &Match, art: &BarArt) -> Rail {
        let names = [Side::A, Side::B].map(|side| {
            let balls = m.balls.iter().filter(|b| b.side == side).count();
            named(&opening::clean(&art.names[side.index()], 40), balls)
        });
        Rail {
            narrow: names.each_ref().map(|name| opening::width(name, 2) > NAME_WIDE),
            names,
            inks: Ink::of(art.colors),
            boards: OnceLock::new(),
            broken: OnceLock::new(),
        }
    }

    /// The rail over the finished frame at `t`: from the first one on, dropping in just before, to the K.O.
    pub(super) fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let times = &pic.screen.times;
        let beat = times.bar / 4.0;
        let comes = (t - (times.bar - DROPS.0 * beat)) / (DROPS.0 * beat);
        if comes <= 0.0 || t >= times.won.unwrap_or(times.last) {
            return;
        }
        if comes < 1.0 {
            // it falls into its place, a little too far, and springs back
            let left = 1.0 - comes;
            let up = -DROPS.1 * left * left + 4.0 * dmath::sin(comes * dmath::PI);
            self.moved(img, pic, t, (0.0, up));
            return;
        }
        let Some(ko) = times.ko.filter(|&ko| t >= ko) else {
            self.paint(img, log, pic, t);
            return;
        };
        let (b, long) = ((t - ko) / beat, times.ko_lasts() / beat);
        let up = -LEAVES.2 * ease((b - (long - LEAVES.0)) / LEAVES.1);
        let breaks = 2.0_f64.min(long / 2.0) * beat - 0.09;
        let u = t - ko - breaks;
        if u < 0.0 {
            self.paint(img, log, pic, t);
            return;
        }
        // the beaten half swings down on its inner screw, bounces and hangs there; the other stays
        let beaten = pic.m.winner.map_or(0, |w| w.other().index());
        let halves = self.broken.get_or_init(|| {
            [[REACH[0], W as i32 / 2 - 1], [W as i32 / 2 - 1, REACH[2]]].map(|[x0, x1]| {
                let mut half = Layer::new([x0, REACH[1], x1, REACH[3]]);
                self.paint(&mut half, &mut DrawLog::new(), pic, ko + breaks);
                half
            })
        });
        let (deg, (px, py), jolts) = HANGS;
        let swing = deg * (1.0 - dmath::exp(-u / 0.10) * dmath::cos(17.0 * u));
        let (about, turn) = if beaten == 0 {
            ((px, py), -swing)
        } else {
            ((W as f64 - px, py), swing)
        };
        halves[1 - beaten].lay_turned(img, (0.0, 0.0), (0.0, up), 0.0, 1.0);
        halves[beaten].lay_turned(img, about, (0.0, up), turn.to_radians(), 1.0);
        let out = if beaten == 0 { 1.0 } else { -1.0 };
        for (from, col, n, dice) in [
            (60.0, self.inks[beaten].col, 12, 21),
            (112.0, [150.0, 96.0, 52.0], 10, 12),
        ] {
            let x = if beaten == 0 { from } else { W as f64 - from };
            splinters(img, (x, 178.0), col, n, u, dice + out as u64);
        }
        if up == 0.0 {
            self.names_only(log);
        }
        let (dx, dy) = paint::shake(u - 0.10, jolts, 5);
        paint::jolt(img, (dx.round() as i32, dy.round() as i32));
    }

    /// The rail as it is at `t`, moved by `by`: nothing on it is there to be read yet.
    fn moved(&self, img: &mut Rgb8, pic: &BarPicture, t: f64, by: (f64, f64)) {
        let mut whole = Layer::new(REACH);
        self.paint(&mut whole, &mut DrawLog::new(), pic, t);
        whole.lay(img, (by.0.round() as i32, by.1.round() as i32), 1.0);
    }

    /// How wide the name of the side `s` is on it.
    fn wide(&self, s: usize) -> i32 {
        opening::width(&self.names[s], if self.narrow[s] { 1 } else { 2 })
    }

    /// Files the names of a broken rail, which stay to be read.
    fn names_only(&self, log: &mut DrawLog) {
        for (s, name) in self.names.iter().enumerate() {
            let w = self.wide(s);
            let x = if s == 0 {
                STRINGS.0[0] + 1
            } else {
                STRINGS.0[1] + STRINGS.1 - 1 - w
            };
            note(log, [x, NAME_Y, x + w, NAME_Y + 14], name);
        }
    }

    /// Paints the whole rail as it is at `t`, in its place.
    fn paint<S: Surface>(&self, s: &mut S, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let (m, hud) = (&*pic.m, &pic.screen.hud);
        let bar = m.clock.bar;
        let turn = hud.turn_at(t);
        // whose half the light is on: his who plays, from the one on his who was struck
        let lit = turn.map(|turn| if t < turn.t_one { turn.side } else { turn.side.other() });
        let boards = self.boards.get_or_init(|| [None, Some(0), Some(1)].map(board));
        boards[lit.map_or(0, |side| side.index() + 1)].put(s);
        let since_beat = t.rem_euclid(bar / 4.0);
        for (i, side) in [Side::A, Side::B].into_iter().enumerate() {
            let light = if lit == Some(side) || lit.is_none() { 1.0 } else { WAITS };
            let trembles = hud.total(m, side, t) < bf_barfight::time::LOW_UNDER;
            let shake = if trembles { dmath::exp(-since_beat / 0.12) } else { 0.0 };
            self.strings(s, hud, m, (side, light), t, shake);
            // (over the strings: a new leader's total stands on them for a moment)
            self.words(s, log, hud, m, (side, light), t);
            for (level, x) in [Level::Lv2, Level::Lv3, Level::Low].into_iter().zip(LAMPS.0[i]) {
                // a ready lamp pulses on beats 1 and 3
                let pulse = dmath::exp(-t.rem_euclid(bar / 2.0) / 0.16);
                let (how, left) = hud.lamp(m, side, level, t);
                lamp(s, log, (level, x), how, left, &self.inks[i], pulse);
            }
        }
        if let Some(turn) = turn {
            self.music(s, turn, bar, t);
        }
    }

    /// The side's name and its total at `t`, in `light`.
    fn words<S: Surface>(
        &self,
        s: &mut S,
        log: &mut DrawLog,
        hud: &Hud,
        m: &Match,
        (side, light): (Side, f64),
        t: f64,
    ) {
        let i = side.index();
        let ink = &self.inks[i];
        let (x0, x1) = (STRINGS.0[i], STRINGS.0[i] + STRINGS.1);
        let small = |size: u32, face: (V3, V3), drop: (i32, i32)| Letters {
            face: (face.0.map(|v| v * light), face.1.map(|v| v * light)),
            ink: 1,
            drop: Some((drop, INK)),
            ..Letters::plain(size, INK)
        };
        let name = mix([255.0; 3], ink.col, 0.30);
        // (the names a pixel in: the ink round them ends where the safe zone does)
        let (outer, inner) = if i == 0 {
            ((x0 + 1, Stand::Left), (x1, Stand::Right))
        } else {
            ((x1 - 1, Stand::Right), (x0, Stand::Left))
        };
        let at = |x: i32, y: i32| (f64::from(x), f64::from(y));
        let letters = Letters {
            tall: self.narrow[i],
            ..small(if self.narrow[i] { 1 } else { 2 }, (name, name), (1, 1))
        };
        let on = letters.write(s, &self.names[i], at(outer.0, NAME_Y), outer.1, 1.0);
        note(log, on, &self.names[i]);
        let total = whole(hud.total(m, side, t)).to_string();
        // the side that has just taken the lead: in its own light tone for a moment, and big where its name leaves room
        let led = hud.led(side, t).is_some_and(|u| u < LEADS.1);
        let room = STRINGS.1 - self.wide(i) - APART;
        let ((size, y), (less, lower)) = TOTAL;
        let (size, y) = match total.len() {
            4.. => (less, lower),
            _ if led && opening::width(&total, LEADS.0) <= room => (LEADS.0, y),
            _ => (size, y),
        };
        let cream = [255.0, 246.0, 226.0];
        let face = if led { ([255.0; 3], ink.light) } else { (cream, cream) };
        let on = small(size, face, (0, 2)).write(s, &total, at(inner.0, y), inner.1, 1.0);
        note(log, on, &total);
    }

    /// The side's strings at `t`, in `light`, each trembling by `shake` pixels.
    fn strings<S: Surface>(&self, s: &mut S, hud: &Hud, m: &Match, (side, light): (Side, f64), t: f64, shake: f64) {
        let i = side.index();
        let ink = &self.inks[i];
        let team = &hud.team[i];
        let n = team.len().clamp(1, THICK.len());
        let (thick, gap) = THICK[n - 1];
        let (left, long, top) = (STRINGS.0[i], STRINGS.1, STRINGS.2);
        let foot = top + n as i32 * (thick + gap) - gap;
        // the dark slot they run in
        rect(s, [left - 2, top - 2, left + long + 2, foot + 2], SLOT);
        rect(s, [left - 2, foot + 2, left + long + 2, foot + 3], [112.0, 74.0, 44.0]);
        let turn = hud.turn_at(t);
        let empty = ink.col.map(|v| 0.26 * v + 8.0);
        for (k, &ball) in team.iter().enumerate() {
            let y0 = top + k as i32 * (thick + gap);
            // from the outer end to the inner one
            let at = |j: i32| if i == 0 { left + j } else { left + long - 1 - j };
            if let Some(u) = hud.popped(ball, t) {
                snapped(
                    s,
                    &at,
                    y0 + thick / 2,
                    ink.col.map(|v| 0.5 * v),
                    if n < 4 { 15.0 } else { 11.0 },
                    u,
                );
                continue;
            }
            let now = hud.left(m, ball, t);
            let part = |share: f64| (share.clamp(0.0, 1.0) * f64::from(long)).round() as i32;
            // a ball still in has two pixels of string at the least
            let has = part(now.hp).max(2);
            let lost = part(now.hp + now.lost).max(has);
            let (sure, maybe) = turn.map_or((has, has), |turn| {
                let [least, most] = turn.takes(m, ball, t);
                (part(now.hp - least).min(has), part(now.hp - most).min(has))
            });
            let blinks = t.rem_euclid(m.clock.bar / 4.0) < m.clock.bar / 8.0;
            let swing = now.struck.filter(|&u| u < TWANG.1).map_or(shake, |u| {
                TWANG.0 * (1.0 - u / TWANG.1) * dmath::cos(2.0 * dmath::PI * TWANG.2 * u)
            });
            let notches: Vec<i32> = notches((m.balls.len() / 2) as u8).map(part).collect();
            for j in 0..long {
                let x = at(j);
                let along = f64::from(j) / f64::from(long);
                let bent = swing * dmath::sin(dmath::PI * along) * dmath::cos(0.16 * f64::from(j));
                let y = y0 + bent.round() as i32;
                let (col, k) = if j < has {
                    let col = if j >= sure {
                        mix(ink.col, CREAM, 0.62)
                    } else if j >= maybe && blinks {
                        mix(ink.col, CREAM, 0.40)
                    } else {
                        ink.col.map(|v| v * ink.stripe(x, y0))
                    };
                    (col, light)
                } else if j < lost {
                    ([255.0, 244.0, 222.0], 1.0)
                } else {
                    (empty, 1.0)
                };
                // (a column of the slot's dark on either side of where a glass is empty)
                if notches.iter().any(|&at| j == at || j + 1 == at) {
                    rect(s, [x, y, x + 1, y + thick], SLOT);
                    continue;
                }
                for r in 0..thick {
                    let c = match r {
                        0 if j < has => mix(col, [255.0; 3], 0.45),
                        r if r == thick - 1 && j < has => col.map(|v| 0.62 * v),
                        _ => col,
                    };
                    s.mix(x, y + r, c.map(|v| v * k), 1.0);
                }
            }
            if turn.is_some_and(|turn| turn.ball == Some(ball) && t < turn.t_one) {
                clip(
                    s,
                    if i == 0 { left - 6 } else { left + long - 2 },
                    y0 - 3,
                    thick + 6,
                    i == 1,
                );
            }
        }
    }

    /// The bar of music at `t` in the turn `turn`: the heads of its eight beats, those that have come filled in the
    /// shooter's colour, the one now in a light ring; and how loud the match is.
    fn music<S: Surface>(&self, s: &mut S, turn: &TurnOn, bar: f64, t: f64) {
        let ink = &self.inks[turn.side.index()];
        let beat = (t - turn.t_aim) / (bar / 4.0) + 1e-9;
        let loud = usize::from(turn.loud > 0);
        let (x0, x1) = STAFF[loud];
        for line in [-5, 0, 5] {
            rect(s, [x0, MUSIC_Y + line, x1, MUSIC_Y + line + 1], [150.0, 112.0, 70.0]);
        }
        rect(
            s,
            [BAR_LINE[loud], MUSIC_Y - 7, BAR_LINE[loud] + 2, MUSIC_Y + 8],
            [236.0, 204.0, 150.0],
        );
        if loud > 0 {
            // a new one is struck in on beat 1
            let u = t - turn.t_aim;
            let k = if turn.louder && u < 0.12 {
                1.8 - 0.8 * u / 0.12
            } else {
                1.0
            };
            forte(s, usize::from(turn.loud) + 1, k);
        }
        for (i, x) in HEADS[loud].into_iter().enumerate() {
            let one = i == 4;
            let (rx, ry) = if one { THE_ONE } else { HEAD };
            let done = beat >= i as f64;
            let now = done && beat < i as f64 + 1.0;
            let mut lay = |more: f64, col: V3| {
                let (m, n) = paint::head(rx + more, ry + more, -20.0);
                over(s, &m, (x - n, MUSIC_Y - n), col, 1.0);
            };
            if now {
                lay(3.3, if one { [255.0, 226.0, 170.0] } else { ink.light });
            }
            lay(1.0, INK);
            lay(
                0.0,
                match (one, now, done) {
                    (true, true, _) => [255.0, 250.0, 236.0],
                    (true, ..) => ONE_RED,
                    (_, _, true) => mix(ink.col, [255.0; 3], 0.15),
                    _ => [96.0, 70.0, 54.0],
                },
            );
        }
    }
}

/// The name of a side of `balls` balls of the fighter shown as `shown`, whole: the two longest (CONTRABASS CLARINETS and
/// SUB-CONTRABASS SAXES) as players say them.
fn named(shown: &str, balls: usize) -> String {
    let name = team_name(shown, balls);
    if opening::width(&name, 1) <= NAME_WIDE {
        return name;
    }
    team_name(&shown.replace("CONTRABASS", "CONTRA"), balls)
}

/// HP as a total shows it: whole, and never 0 while there is any.
pub(super) fn whole(hp: f64) -> i64 {
    if hp <= 0.0 { 0 } else { (hp.round() as i64).max(1) }
}

/// The box `b` in `col`.
fn rect<S: Surface + ?Sized>(s: &mut S, [x0, y0, x1, y1]: [i32; 4], col: V3) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.mix(x, y, col, 1.0);
        }
    }
}

/// The board with its frame and its shadow, the light on side `lit`'s half.
fn board(lit: Option<usize>) -> Layer {
    let [x0, y0, x1, y1] = BOARD;
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut on = Layer::new(REACH);
    let plank = paint::slab(w, h, &[]);
    paint::shadow(&mut on, &plank, (x0, y0), (2, 6), 4, 0.6);
    over(&mut on, &fat(&plank, 2), (x0 - 2, y0 - 2), INK, 1.0);
    for y in 0..h as i32 {
        let v = f64::from(y) / (h - 1) as f64;
        for x in 0..w as i32 {
            let u = 2.0 * f64::from(x) / (w - 1) as f64 - 1.0;
            let grain = paint::wood(WALNUT, f64::from(x), f64::from(y), 5);
            // the lacquer's gloss on the upper edge, and darker down to the foot
            let gloss = dmath::exp(-(u / 0.42) * (u / 0.42)) * dmath::exp(-((v - 0.10) / 0.10) * ((v - 0.10) / 0.10));
            let mut col = [0, 1, 2].map(|k| grain[k] * (1.18 - 0.55 * v) + gloss * [90.0, 70.0, 46.0][k]);
            if let Some(side) = lit {
                let off = (f64::from(x) - w as f64 * [0.25, 0.75][side]) / 70.0;
                let glow = dmath::exp(-off * off) * (1.0 - 0.75 * v);
                col = mix(col, [255.0, 220.0, 150.0], 0.30 * glow);
            }
            on.mix(x0 + x, y0 + y, col, 1.0);
        }
    }
    on.tooth();
    let mut line = |b: [i32; 4], col: V3| rect(&mut on, b, col);
    line([x0, y0, x0 + 1, y1], BRASS[1]);
    line([x0 + 1, y0, x0 + 2, y1], BRASS[2]);
    line([x1 - 2, y0, x1 - 1, y1], BRASS[1]);
    line([x1 - 1, y0, x1, y1], BRASS[2]);
    line([x0, y0, x1, y0 + 1], BRASS[0]);
    line([x0, y0 + 1, x1, y0 + 2], BRASS[1]);
    line([x0, y1 - 2, x1, y1 - 1], BRASS[1]);
    line([x0, y1 - 1, x1, y1], BRASS[2]);
    // the post between the halves
    let middle = (x0 + x1) / 2;
    line([middle - 1, y0 + 2, middle + 1, y1 - 24], BRASS[2]);
    on
}

/// Where a ball's string is notched with `balls` a side, shares of its HP: where one of its glasses is empty and bursts, as
/// the band round its mat is ([`super::mat::Band`]).
fn notches(balls: u8) -> impl Iterator<Item = f64> {
    glass_ends(balls).iter().copied()
}

/// A string that snapped `u` seconds ago, on the row `y`, its pixel `j` in the column `at(j)`, in `col`: its two ends
/// spring back to the sides and curl up, and a rest `sign` pixels high hangs between them.
fn snapped<S: Surface + ?Sized>(s: &mut S, at: &dyn Fn(i32) -> i32, y: i32, col: V3, sign: f64, u: f64) {
    let long = STRINGS.1;
    let e = ease(u / SNAPS.0);
    let end = (f64::from(long / 2) + f64::from(SNAPS.1 - long / 2) * e).round() as i32;
    for j in 0..end {
        let k = f64::from(j) / f64::from(end);
        let bent = (2.6 * dmath::sin(9.0 * k) * k * (1.0 + 2.0 * (1.0 - e))).round() as i32;
        for x in [at(j), at(long - 1 - j)] {
            rect(s, [x, y - 1 + bent, x + 1, y + 1 + bent], col);
        }
    }
    let m = paint::rest(sign);
    let c = (at(long / 2) - (m.w / 2) as i32, y - (m.h / 2) as i32);
    over(s, &m, c, [226.0, 210.0, 186.0], e);
}

/// The brass clip on the end of the shooter's string, its left column `x`, its top row `y`, `h` high; mirrored on side
/// B's.
fn clip<S: Surface + ?Sized>(s: &mut S, x: i32, y: i32, h: i32, mirrored: bool) {
    let mut m: Img<u8> = Img::new(8, h.max(1) as usize, 1);
    for r in 0..h {
        let wide = (8 - (r - (h - 1) / 2).abs()).max(1) as usize;
        let row = m.row_mut(r as usize);
        if mirrored {
            row[8 - wide..].fill(1);
        } else {
            row[..wide].fill(1);
        }
    }
    over(s, &fat(&m, 1), (x - 1, y - 1), INK, 1.0);
    over(s, &m, (x, y), [255.0, 244.0, 200.0], 1.0);
}

/// The lamp of a side's special of `level` in the column `x`: how it is, how often it can still be fired, and how far
/// a ready one is in its `pulse`.
fn lamp<S: Surface + ?Sized>(
    s: &mut S,
    log: &mut DrawLog,
    (level, x): (Level, i32),
    how: Lamp,
    left: usize,
    ink: &Ink,
    pulse: f64,
) {
    let (_, y, (w, h), studs) = LAMPS;
    let body = paint::slab(w, h, &[1]);
    over(s, &fat(&body, 1), (x - 1, y - 1), INK, 1.0);
    let white = [255.0; 3];
    let low = level == Level::Low;
    let (top, foot) = if low {
        ([255.0, 170.0, 110.0], [226.0, 40.0, 30.0])
    } else {
        (mix(ink.col, white, 0.60), ink.col)
    };
    let sign = match how {
        Lamp::Off => {
            over(s, &body, (x, y), [34.0, 22.0, 20.0], 1.0);
            rect(
                s,
                [x + 1, y + h as i32 - 1, x + w as i32 - 1, y + h as i32],
                [70.0, 48.0, 38.0],
            );
            None
        }
        Lamp::Used => {
            over(s, &body, (x, y), ink.col.map(|v| 0.34 * v + 8.0), 1.0);
            Some([14.0, 8.0, 12.0])
        }
        Lamp::Ready => {
            let k = 0.55 * pulse;
            face(s, &body, (x, y), (mix(top, white, k), mix(foot, white, k)), 1.0);
            Some(if low { [255.0, 250.0, 230.0] } else { INK })
        }
        Lamp::Fires => {
            face(s, &body, (x, y), ([255.0, 252.0, 240.0], top), 1.0);
            Some(INK)
        }
    };
    if let Some(col) = sign {
        let word = match level {
            Level::Lv2 => "2",
            Level::Lv3 => "3",
            Level::Low => "!",
        };
        let at = (f64::from(x) + w as f64 / 2.0, f64::from(y) + h as f64 / 2.0);
        let on = Letters::plain(2, col).write(s, word, at, Stand::Middle, 1.0);
        note(log, on, word);
    }
    for k in 0..left.min(2) as i32 {
        let x = x + 3 + 7 * k;
        rect(s, [x - 1, studs - 1, x + 4, studs + 4], INK);
        rect(s, [x, studs, x + 3, studs + 3], BRASS[0]);
    }
}

/// How loud it is at the head of the bar of music: `n` signs *f*, `k` times their size, in brass; three red-hot.
fn forte<S: Surface + ?Sized>(s: &mut S, n: usize, k: f64) {
    let (step, h) = (6, FORTE.len());
    let mut m: Img<u8> = Img::new(FORTE[0].len() + step * (n - 1), h, 1);
    for (y, row) in FORTE.iter().enumerate() {
        for (x, _) in row.bytes().enumerate().filter(|&(_, b)| b == b'#') {
            for j in 0..n {
                m.row_mut(y)[x + j * step] = 1;
            }
        }
    }
    let m = if k == 1.0 { m } else { paint::grown(&m, k) };
    let at = (LOUD_X - (m.w / 2) as i32, MUSIC_Y - (m.h / 2) as i32);
    let cols = if n > 2 {
        ([255.0, 226.0, 150.0], [255.0, 110.0, 50.0])
    } else {
        ([255.0, 246.0, 214.0], [236.0, 186.0, 104.0])
    };
    over(s, &fat(&m, 1), (at.0 - 1, at.1 - 1), INK, 1.0);
    face(s, &m, at, cols, 1.0);
}

/// Splinters of the colour `col` flying from `c`, `n` of them, `u` seconds after it broke: out, down and gone in 0.6 s.
fn splinters(img: &mut Rgb8, c: (f64, f64), col: V3, n: u64, u: f64, dice: u64) {
    if u >= 0.6 {
        return;
    }
    for i in 0..n {
        let roll = |k: u64| px::rnd(dice, 7 * i + k);
        let way = roll(0) * 2.0 * dmath::PI;
        let far = 8.0 + (30.0 + 80.0 * u) * dmath::pow(roll(1), 0.8);
        let at = (
            c.0 + far * dmath::cos(way),
            c.1 + 0.6 * far * dmath::sin(way) + 340.0 * u * u * (0.6 + 0.6 * roll(2)),
        );
        let (size, turn) = (3.0 + 5.0 * roll(3), roll(4) * 6.0 + 9.0 * u);
        let pts: Vec<(f64, f64)> = (0..3)
            .map(|k| {
                let w = turn + 2.09 * f64::from(k) + 0.6 * roll(5);
                let r = size * (0.6 + 0.5 * roll(6));
                (at.0 + r * dmath::cos(w), at.1 + r * dmath::sin(w))
            })
            .collect();
        let col = if i % 3 == 0 { mix(col, [255.0; 3], 0.6) } else { col };
        px::ink_poly(img, &pts, col, 1.0);
    }
}
