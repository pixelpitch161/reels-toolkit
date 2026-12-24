//! What the two signs over the entrances say: the name, the health, the record and the three specials; and the cloth
//! with a special's name that drops from its fighter's sign.
//!
//! They are drawn on the finished picture, so no dimming reaches them; what a fighter puts before them is laid back over
//! them (`front.rs`). The same signs stand in the hall too, for the light they throw.

use super::gates::rise;
use super::hall::Kit;
use super::letters::{Hang, Ink, small};
use super::px::{self, Area, Px, WI, change, clamp01, mixc, mul, paint, put, ramp_of, tone};
use super::{graded, u8s};
use crate::config::SAFE;
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{AbilityRow, DrawLog, Fighter, HudPart, HudPlan, HudSide, Kind, NameFace, PxBox, words};
use bf_core::dmath;

/// The rows of a sign, for the left one, before it leans: the names', the bar's, the record's, the specials' and how
/// far apart these are.
pub(super) const NAME_Y: i32 = 102;
const BAR: (i32, i32, i32, i32) = (OUTER, 134, 117, 127);
const RECORD_Y: i32 = 119;
const ROW_Y: i32 = 129;
const ROW_H: i32 = 9;
/// The outer end of all that is written on a sign: the safe area begins there. The specials' names stand behind their tags.
/// And the column no line of the sign goes past.
const OUTER: i32 = SAFE.0;
const MOVE_X: i32 = OUTER + 24;
const INNER: i32 = 163;
/// The inner end of the health number, and the least room between it and the name.
const NUMBER_X: i32 = 160;
/// How much room a name has.
pub(super) const NAME_W: i32 = 106;
/// The signs' face, from its top to its foot, for what must stay clear of it.
pub(super) const FACE: (i32, i32) = (96, 164);

const INK: Px = [6, 4, 12];

/// Where the names and the bars are on the two signs.
pub(super) fn plan() -> HudPlan {
    let (x0, x1, y0, y1) = BAR;
    HudPlan {
        bars: [(x0, x1, y0, y1), (WI - x1, WI - x0, y0, y1)],
        name_y: NAME_Y,
        tall: Some(NAME_W),
        block: None,
    }
}

/// Whether a sign has room for the fighter's `name`, as the HUD writes it, beside its health, and for the special `special`, without its tag if
/// need be.
pub fn sign_holds(name: &str, special: &str) -> bool {
    let name = crate::names::hud(name);
    let room = NUMBER_X - super::letters::tall_w("1000", 1) - 2 - BAR.0;
    NameFace::of(name, NAME_W).width(name) <= room && line_w(special, true) <= INNER - OUTER
}

/// How many pixels lower the signs stand at the picture's column `x` than where [`plan`] says: they lean.
pub(crate) fn sign_lean(x: i32) -> i32 {
    rise(f64::from(x.min(WI - 1 - x))).round() as i32
}

/// What one sign says at one moment.
pub(super) struct Says<'a> {
    pub f: &'a Fighter,
    pub rows: &'a [AbilityRow],
    /// The record, as `4-1`, and how far it hops on the beat.
    pub record: Option<String>,
    pub hop: i32,
    /// Letters of the name that are lit in a colour of their own: from, to, and the colour.
    pub lit: Option<(usize, usize, Px)>,
    /// What the health is shown multiplied by.
    pub hp_x: f64,
    /// How brightly its half burns, and how far a blow has knocked the sign.
    pub power: f64,
    pub shift: (i32, i32),
}

/// A place on one of the signs, told as if it were the left one.
#[derive(Clone, Copy)]
struct Pen {
    k: usize,
    dx: i32,
    dy: i32,
}

impl Pen {
    fn x(self, x: i32) -> i32 {
        (if self.k == 0 { x } else { WI - 1 - x }) + self.dx
    }

    /// The row `y` of the sign at its column `x`.
    fn y(self, x: f64, y: i32) -> i32 {
        y + rise(x).round() as i32 + self.dy
    }

    /// How much lower a word of small letters stands that reaches from `a` to `b`, from the outer end `x` of its line.
    fn low(self, x: i32, (a, b): (i32, i32)) -> i32 {
        rise(f64::from(x + (a + b) / 2)).round() as i32
    }

    fn hang(self) -> Hang {
        if self.k == 0 { Hang::Left } else { Hang::Right }
    }

    /// A line of small letters from the outer end `x`; each word stays level, and the next one stands as much higher as
    /// the sign does. Gives its box.
    fn line(self, img: &mut Rgb8, s: &str, (x, y): (i32, i32), c: Px, narrow: bool) -> PxBox {
        let n = line_w(s, narrow);
        let x0 = if self.k == 0 { x + self.dx } else { WI - x - n + self.dx };
        let mut at = x0;
        let y = y + self.dy;
        let lows = self.lows(s, x, narrow);
        for (ch, low) in s.chars().zip(&lows) {
            if ch != ' ' {
                small(img, ch.encode_utf8(&mut [0; 4]), (at, y + low), Hang::Left, 1, c, None);
            }
            at += step(ch, narrow);
        }
        let low = lows.iter().min().copied().unwrap_or(0);
        (x0, y + low, x0 + n, y + low + 7)
    }

    /// For each letter of such a line, how much lower it stands.
    fn lows(self, s: &str, x: i32, narrow: bool) -> Vec<i32> {
        let n = line_w(s, narrow);
        // (the right sign's line is told from its other end)
        let of = |(a, b): (i32, i32)| if self.k == 0 { (a, b) } else { (n - b, n - a) };
        (words(s, &|c| step(c, narrow)).into_iter())
            .map(|w| self.low(x, of(w)))
            .collect()
    }
}

/// How far a small letter reaches: a space may be `narrow`.
fn step(ch: char, narrow: bool) -> i32 {
    if ch == ' ' && narrow { 3 } else { font::ADV }
}

fn line_w(s: &str, narrow: bool) -> i32 {
    (s.chars().map(|c| step(c, narrow)).sum::<i32>() - 1).max(0)
}

/// Draws the sign of side `k`; `own` may draw its bar and its name itself ([`crate::look::Look::foe_hud`]). `sign`: the
/// still picture of both. Gives the boxes of its three rows.
pub(super) fn sign(
    kit: &Kit,
    sign: &px::Layer,
    k: usize,
    s: &Says<'_>,
    img: &mut Rgb8,
    log: &mut DrawLog,
    own: &dyn Fn(&mut Rgb8, HudPart, &HudSide<'_>) -> bool,
) -> Vec<PxBox> {
    let (dx, dy) = s.shift;
    let pen = Pen { k, dx, dy };
    // the sign itself, as bright as its half
    let g = (0.35 + 0.65 * s.power).min(1.2);
    let mine = |x: i32| (x < WI / 2) == (k == 0);
    for y in 0..sign.art.h as i32 {
        for x in (0..sign.art.w as i32).filter(|&x| mine(x + sign.x)) {
            let p = sign.art.px(x as usize, y as usize);
            if p[3] > 0 {
                let c = graded([0, 1, 2].map(|i| f64::from(p[i]) * g));
                put(img, x + sign.x + dx, y + sign.y + dy, c);
            }
        }
    }
    // (each thing's place is filed as it is at rest, whatever blow shakes the sign)
    let file = |log: &mut DrawLog, (x0, y0, x1, y1): PxBox, kind: Kind, what: &str| {
        log.note(x0 - dx, y0 - dy, x1 - dx, y1 - dy, kind, what);
    };
    let f = s.f;
    let look = kit.look;
    let own_ramp = &kit.ramp[k];
    let dead = f.ko;
    let hp = f.hp.clamp(0.0, f.hp_max);
    let red = ramp_of([255, 60, 50]);
    // nearly out: the bar and the number beat red, twice a second
    let alarm = !dead && hp <= 0.25 * f.hp_max && hp > 0.0 && dmath::sin(f.t * 4.0 * dmath::PI) > 0.0;
    // the bar
    let strip = bar(kit, k, f, if alarm { &red } else { own_ramp });
    let (light, tint) = if dead {
        ([110, 100, 126], [70, 62, 86])
    } else {
        (kit.light[k], kit.tint[k])
    };
    let (light, tint) = (graded(px::f3(light)), graded(px::f3(tint)));
    let plan = plan();
    let shifted = |b: PxBox| (b.0 + dx, b.1 + dx, b.2 + dy, b.3 + dy);
    let side = HudSide {
        f,
        side: k,
        bar: shifted(plan.bars[k]),
        y: plan.name_y + dy,
        col: light,
        foot: tint,
        ink: INK,
        face: NameFace::of(&f.name, NAME_W),
        strip: Some(&strip),
    };
    if !own(img, HudPart::Bar, &side) {
        for x in 0..strip.w as i32 {
            for y in 0..strip.h as i32 {
                let c = strip.px(x as usize, y as usize);
                let at = if k == 0 { x } else { strip.w as i32 - 1 - x };
                put(img, side.bar.0 + x, pen.y(f64::from(BAR.0 + at), BAR.2 + y), u8s(c));
            }
        }
    }
    let (xa, xb, ya, yb) = side.bar;
    file(log, (xa, ya, xb, yb), Kind::Panel, &format!("hp bar {}", f.name));
    // the name
    if !own(img, HudPart::Name, &side) {
        let ink = Ink::shaded(light, tint).out(INK);
        let x = pen.x(if k == 0 { BAR.0 } else { BAR.0 - 1 });
        super::letters::name(
            img,
            side.face,
            &f.name,
            (x, side.y),
            pen.hang(),
            ink,
            &plan.lows(k, &f.name),
            s.lit,
        );
        let w = side.face.width(&f.name);
        let x0 = if k == 0 { x } else { x - w };
        file(log, (x0, side.y, x0 + w, side.y + 12), Kind::Label, &f.name);
    }
    // the number
    let (number, top, foot) = if dead {
        ("K.O.".to_string(), [255, 120, 96], [226, 48, 48])
    } else {
        let n = crate::np::f64_to_i64((hp * s.hp_x - 1e-6).ceil()).to_string();
        if alarm {
            (n, [255, 120, 96], [226, 48, 48])
        } else {
            (n, [255, 250, 238], [226, 208, 214])
        }
    };
    let back = if k == 0 { Hang::Right } else { Hang::Left };
    let x = pen.x(if k == 0 { NUMBER_X } else { NUMBER_X - 1 });
    let w = super::letters::tall_w(&number, 1);
    let y = pen.y(f64::from(NUMBER_X - w / 2), NAME_Y);
    super::letters::tall(
        img,
        &number,
        (x, y),
        back,
        Ink::shaded(top, foot).out(INK),
        &super::letters::level,
    );
    let x0 = if k == 0 { x - w } else { x };
    file(log, (x0, y, x0 + w, y + 12), Kind::Label, &number);
    // the record
    if let Some(r) = &s.record {
        let w = line_w(r, false);
        let mut at = if k == 0 { INNER - 4 - w } else { WI - INNER + 4 } + dx;
        let (mut wins, x0) = (true, at);
        let y = pen.y(f64::from(INNER - 4 - w / 2), RECORD_Y + s.hop);
        // a long one (from ten wins on) has its own plate over the end of the bar
        let room = INNER - 4 - BAR.1;
        if w > room {
            for x in BAR.1 - (w - room) - 2..BAR.1 + 1 {
                for row in BAR.2 - 1..=BAR.3 {
                    put(img, pen.x(x), pen.y(f64::from(x), row), graded(px::f3(look.hall[0])));
                }
            }
        }
        for ch in r.chars() {
            let c = match ch {
                '-' => {
                    wins = false;
                    [190, 180, 210]
                }
                '0'..='9' if wins => [120, 236, 120],
                '0'..='9' => [255, 104, 96],
                _ => [255, 214, 96],
            };
            small(img, ch.encode_utf8(&mut [0; 4]), (at, y), Hang::Left, 1, c, None);
            at += font::ADV;
        }
        file(log, (x0, y, x0 + w, y + 7), Kind::Label, r);
    }
    // the specials
    let dim = look.dim.map(|c| graded(px::f3(c)));
    (s.rows.iter().enumerate())
        .map(|(j, row)| {
            let on = row.unlocked && !dead;
            let glow = if on { row.glow.clamp(0.0, 1.0) } else { 0.0 };
            let y = ROW_Y + ROW_H * j as i32;
            // a name with no room loses its wide spaces, then its tag
            let narrow = line_w(&row.name, false) > INNER - MOVE_X;
            let no_tag = row.tag.is_empty() || line_w(&row.name, narrow) > INNER - MOVE_X;
            let from = if no_tag { OUTER } else { MOVE_X };
            let w = line_w(&row.name, narrow);
            // (the row a column of the name starts on, going with its word)
            let lows = pen.lows(&row.name, from, narrow);
            let ends: Vec<i32> = (row.name.chars())
                .scan(0, |x, c| {
                    *x += step(c, narrow);
                    Some(*x)
                })
                .collect();
            let top = |x: i32| {
                let at = if k == 0 { x - from } else { w - 1 - (x - from) };
                let i = ends.iter().position(|&e| at < e).unwrap_or(lows.len().max(1) - 1);
                y - 1 + dy + lows.get(i).copied().unwrap_or(0)
            };
            if glow > 0.0 {
                // just used: the row burns
                let beat = 0.5 + 0.5 * dmath::sin(f.t * 5.0 * dmath::PI);
                let c = mixc(own_ramp[3], own_ramp[4], beat);
                for x in (from - 2)..(from + w + 2) {
                    let (px, py) = (pen.x(x), top(x));
                    change(img, Area::new(px, py, px + 1, py + 9), |_, _, was| mixc(was, c, glow));
                }
            }
            let (tag, name) = if on { (tint, light) } else { (dim[1], dim[0]) };
            let name = mixc(name, [255, 255, 248], glow);
            if !no_tag {
                let b = pen.line(img, &row.tag, (OUTER, y), tag, false);
                file(log, b, Kind::Label, &row.tag);
            }
            let b = pen.line(img, &row.name, (from, y), name, narrow);
            file(log, b, Kind::Label, &row.name);
            if let Some(u) = row.sweep.filter(|u| on && (0.0..1.0).contains(u)) {
                // unlocked: a light runs over the letters, from the outer end
                let at = f64::from(from - 5) + u * f64::from(w + 10);
                for x in (at as i32 - 7)..(at as i32 + 8) {
                    let near = clamp01(1.0 - (f64::from(x) + 0.5 - at).abs() / 7.0);
                    let (px, py) = (pen.x(x), top(x));
                    change(img, Area::new(px, py, px + 1, py + 9), |_, _, c| {
                        if c == name { mixc(c, [255, 255, 255], near) } else { c }
                    });
                }
            }
            (b.0, b.1, b.2, b.3)
        })
        .collect()
}

/// The health bar flat, in the fighter's cloth: what is left, what has just gone, and the empty rest. The right one runs
/// the other way.
fn bar(kit: &Kit, k: usize, f: &Fighter, ramp: &[Px; 7]) -> Rgb8 {
    const GONE: [Px; 4] = [[60, 8, 20], [150, 20, 34], [226, 60, 50], [255, 150, 110]];
    let (w, h) = (BAR.1 - BAR.0, BAR.3 - BAR.2);
    let piece = kit.cloth[k].cut(w, h, 1.0).every_x(40.0);
    let dark = kit.look.hall[0];
    let share = |v: f64| {
        if f.ko {
            0.0
        } else {
            (v / f.hp_max).clamp(0.0, 1.0) * f64::from(w)
        }
    };
    let hp = share(f.hp);
    let was = share(f.trail.unwrap_or(f.hp)).max(hp);
    let gold = kit.look.metal[kit.look.metal.len() - 2];
    let mut a = Img::new(w as usize, h as usize, 3);
    paint(&mut a, Area::new(0, 0, w, h), |i, y| {
        let x = if k == 0 { i } else { w - 1 - i };
        let u = f64::from(x) + 0.5;
        if y == 0 || y == h - 1 {
            return Some(if f.win { gold } else { dark });
        }
        // the quarters
        let q = (u * 4.0).rem_euclid(f64::from(w));
        if y > h - 5 && x > 2 && x < w - 2 && q.min(f64::from(w) - q) < 3.9 {
            return Some(dark);
        }
        if hp > 0.0 && (u - hp).abs() < 0.5 {
            return Some([255, 252, 240]);
        }
        Some(if u < hp {
            let v = if y == 1 {
                0.97
            } else {
                0.60 + 0.26 * piece.at(x, y) - 0.035 * (f64::from(y) - 3.0).abs()
            };
            let c = graded(px::f3(tone(clamp01(v), ramp, 0.5, x, y)));
            mixc(c, [255, 255, 255], 0.5 * f.flash)
        } else if u < was {
            if was - hp > 0.5 {
                [255, 236, 200]
            } else {
                tone(0.4, &GONE, 0.5, x, y)
            }
        } else {
            let c = mul(kit.look.hall[1], 0.7);
            if x % 12 == 0 {
                c.map(|v| v.saturating_add(14))
            } else {
                c
            }
        })
    });
    a
}

/// A special's cloth: when it comes and goes, and how it looks.
pub(super) struct Drop {
    pub k: usize,
    pub t0: f64,
    pub from: f64,
    pub to: f64,
    pub name: String,
    pub art: Img<u8>,
    /// The other side's cloth hangs at the same time and there is no room beside it.
    pub low: bool,
    /// The words are not on it: its look plays with them.
    pub bare: bool,
}

impl Drop {
    const Y: i32 = 163;
    /// How long it takes to come down and to go up again.
    const DOWN: f64 = 0.20;
    const UP: f64 = 0.22;

    /// Where it hangs at `t`, and how many of its rows are out from under the sign: its left end and the row it hangs
    /// from. `None` while it is up.
    pub(super) fn at(&self, t: f64) -> Option<(i32, i32, i32)> {
        let (d, hold) = (t - self.from, self.to - self.from);
        if !(0.0..hold).contains(&d) {
            return None;
        }
        let u = if d < hold - Drop::UP {
            px::back_out(d / Drop::DOWN, 1.7)
        } else {
            1.0 - px::ease_out((d - hold + Drop::UP) / Drop::UP)
        };
        let (w, h) = (self.art.w as i32, self.art.h as i32);
        let rows = ((f64::from(h) * u).round() as i32).clamp(1, h);
        let over = ((u - 1.0).max(0.0) * 14.0).round() as i32;
        let x = if self.k == 0 { 5 } else { WI - 5 - w };
        Some((x, Drop::Y + over + if self.low { h + 2 } else { 0 }, rows))
    }

    /// Draws it, moved sideways by `shake`.
    pub(super) fn draw(&self, img: &mut Rgb8, t: f64, shake: i32) {
        let Some((x, y, rows)) = self.at(t) else {
            return;
        };
        let (w, h) = (self.art.w as i32, self.art.h as i32);
        for i in 0..w {
            let far = f64::from(if self.k == 0 { i } else { w - 1 - i }) / f64::from(w);
            let dy = (1.3 * dmath::sin(f64::from(i) * 0.06 + t * 7.0) * far).round() as i32;
            for j in 0..rows {
                let p = self.art.px(i as usize, (h - rows + j) as usize);
                if p[3] > 0 {
                    put(img, x + shake + i, y + j + dy, u8s(p));
                }
            }
        }
    }
}
