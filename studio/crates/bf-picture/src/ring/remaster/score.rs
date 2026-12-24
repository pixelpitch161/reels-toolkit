//! The scoreboard at the front of the ring, the front piece of the round boards: the same frame, the same lamps, the same
//! cloth and hem. What it says, from the outside in: a medal with the fighter's ball, the name and the record, the health
//! with its number, the three specials; on top a line of lamps that shows who is ahead.

use bf_core::dmath;

use super::super::entrance::px::{
    Area, Layer, Px, WI, change, clamp01, dither, f3, lerp, mixc, mul, outline, paint, paste, poly, put, sprite, steps,
    u3,
};
use super::hall::{Kit, hyp, luma, mean_luma, pattern, rect};
use super::letters::{self, BLOCK_H, Set, lamps, mask, stamp};
use super::mood::Hem;
use super::{INK, Now};
use crate::bold::opening::cut;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::title::TitleCard;
use crate::ui::{AbilityRow, DrawLog, Fighter, Hud, HudPart, HudPlan, HudSide, Kind, PxBox};

/// The board, both ends in it.
const X0: i32 = 8;
const X1: i32 = WI - 8;
const Y0: i32 = 442;
const Y1: i32 = Y0 + 59;
/// The lower end of the cloth that hangs from it.
pub(super) const FOOT: f64 = Y1 as f64 + 23.0;
/// Where the words of the left half begin and end, clear of the apps' buttons on the other side.
const OUTER: i32 = 62;
const INNER: i32 = 172;
/// The names and the records have the room between, and a wide record a little of the middle.
const ROOM: i32 = INNER - OUTER - 2;
const WIDE: i32 = 5;
/// The specials end a little sooner, beside the VS.
const ROW_INNER: i32 = 170;
/// The left bar, and the rows of everything.
const BAR: (i32, i32, i32, i32) = (OUTER + 1, OUTER + 81, Y0 + 22, Y0 + 30);
const NAME_Y: i32 = Y0 + 8;
const RECORD_Y: i32 = Y0 + 10;
const ROW_Y: i32 = Y0 + 33;
const ROW_H: i32 = 8;
/// How much room a name has beside the record.
const NAME_W: i32 = 86;
/// A medal's size, and where the left one begins.
const MEDAL: i32 = 44;
const MEDAL_X: i32 = 14;
/// Under this share of its health a fighter is nearly out.
const LOW: f64 = 0.25;

const WON: Px = [104, 232, 138];
const LOST: Px = [246, 92, 104];

/// Where the names and the bars are.
pub(super) fn plan() -> HudPlan {
    let (x0, x1, y0, y1) = BAR;
    HudPlan {
        bars: [(x0, x1, y0, y1), (WI - x1, WI - x0, y0, y1)],
        name_y: NAME_Y,
        tall: None,
        block: Some(NAME_W),
    }
}

/// The small 5 x 7 letters, the handles' `@` and `_` too, each only as wide as it is; `gap` is a space's width.
pub(super) fn words(s: &str, gap: i32) -> Img<u8> {
    spaced(s, gap, false)
}

/// As [`words`]; `thin`: without the middle column of the letters that can do without it.
fn spaced(s: &str, gap: i32, thin: bool) -> Img<u8> {
    let mut cols: Vec<[u8; 7]> = Vec::new();
    for ch in s.chars() {
        let m = crate::bold::opening::mask(ch.encode_utf8(&mut [0; 4]), 1);
        let used: Vec<[u8; 7]> = (0..m.w).map(|x| std::array::from_fn(|y| m.data[y * m.w + x])).collect();
        let on = |c: &[u8; 7]| c.iter().any(|v| *v > 0);
        match (used.iter().position(on), used.iter().rposition(on)) {
            (Some(a), Some(b)) => {
                let less = thin && b - a == 4 && "ABCDEFGHJKLNOPQRSUZ023456789".contains(ch);
                cols.extend((a..=b).filter(|x| !(less && *x == a + 2)).map(|x| used[x]));
                cols.push([0; 7]);
            }
            _ => cols.extend(vec![[0; 7]; gap as usize]),
        }
    }
    cols.pop();
    let w = cols.len().max(1);
    let mut out = Img::new(w, 7, 1);
    for (x, c) in cols.iter().enumerate() {
        for (y, v) in c.iter().enumerate() {
            out.data[y * w + x] = *v;
        }
    }
    out
}

/// What one half of the board has to say.
pub(super) struct Says<'a> {
    pub f: &'a Fighter,
    pub rows: &'a [AbilityRow],
    pub record: Option<String>,
    /// How far the record hops on the beat.
    pub hop: i32,
    /// Letters of the name in a colour of their own: from, to, which.
    pub lit: Option<(usize, usize, [u8; 3])>,
    pub hp_x: f64,
    /// How far a blow has moved this half.
    pub shift: (i32, i32),
}

pub(super) struct Score {
    base: Layer,
    /// The frame of the winner's half in gold.
    gold: [Layer; 2],
    medals: [Img<u8>; 2],
    /// A full bar in each fighter's own pattern.
    bars: [Rgb8; 2],
}

/// The outline of the board, `e` pixels inside of it: a box with its corners cut.
fn shape(e: f64) -> [(f64, f64); 8] {
    let (x0, y0, x1, y1) = (f64::from(X0), f64::from(Y0), f64::from(X1), f64::from(Y1));
    let (c, e2) = (7.0 + 0.4 * e, e);
    [
        (x0 + c, y0 + e2),
        (x1 - c, y0 + e2),
        (x1 - e2, y0 + c),
        (x1 - e2, y1 - c),
        (x1 - c, y1 - e2),
        (x0 + c, y1 - e2),
        (x0 + e2, y1 - c),
        (x0 + e2, y0 + c),
    ]
}

impl Score {
    pub(super) fn new(kit: &Kit, card: &TitleCard) -> Score {
        let base = still(kit);
        Score {
            gold: [0, 1].map(|k| golden(kit, &base, k)),
            base: Layer::new(&base),
            medals: [0, 1].map(|k| medal(kit, k, &card.ball_picture(k, 0.0, 18.0, None, 1.0))),
            bars: [0, 1].map(|k| full_bar(kit, k)),
        }
    }

    /// Draws the board with what its halves say, and tells where the bars and the rows are. `own`: the other fighter's look
    /// may draw a part itself.
    pub(super) fn draw(
        &self,
        kit: &Kit,
        (img, log): (&mut Rgb8, &mut DrawLog),
        now: &Now,
        says: &[Says<'_>; 2],
        own: &dyn Fn(&mut Rgb8, HudPart, &HudSide<'_>) -> bool,
    ) -> Hud {
        self.base.lay(img, (0, 0));
        log.note(OUTER, Y0, WI - OUTER, Y1 - 2, Kind::Panel, "fight hud");
        ahead(kit, img, now);
        let rows = [0, 1].map(|k| self.half(kit, img, log, now, (k, &says[k]), own));
        if let Some(k) = (0..2).find(|&k| says[k].f.win) {
            // the winner's half of the frame turns to gold, and a light runs round it
            let g = &self.gold[k];
            g.lay(img, (0, 0));
            for (i, p) in g.art.data.as_chunks::<4>().0.iter().enumerate() {
                if p[3] > 0 {
                    let (x, y) = (g.x + (i % g.art.w) as i32, g.y + (i / g.art.w) as i32);
                    let way = if k == 0 { x } else { -x };
                    if (f64::from(way + y) - now.t * 130.0).rem_euclid(74.0) < 9.0 {
                        put(img, x, y, [255, 255, 246]);
                    }
                }
            }
        }
        Hud {
            top: Y0,
            bars: [0, 1].map(|k| {
                let (b, s) = (plan().bars[k], says[k].shift);
                (b.0 + s.0, b.1 + s.0, b.2 + s.1, b.3 + s.1)
            }),
            rows: Some(rows),
        }
    }

    fn half(
        &self,
        kit: &Kit,
        img: &mut Rgb8,
        log: &mut DrawLog,
        now: &Now,
        (k, s): (usize, &Says<'_>),
        own: &dyn Fn(&mut Rgb8, HudPart, &HudSide<'_>) -> bool,
    ) -> Vec<PxBox> {
        let look = kit.look;
        let (dx, dy) = s.shift;
        let f = s.f;
        let dead = f.ko;
        let hp = f.hp.clamp(0.0, f.hp_max);
        let c = kit.lit[k];
        // the left end of something `w` wide at the outer or at the inner end of this half
        let out = |w: i32| if k == 0 { OUTER } else { WI - OUTER - w } + dx;
        let inn = |w: i32| if k == 0 { INNER - w } else { WI - INNER } + dx;
        // (each thing's place is filed as it is at rest, whatever blow shakes the board)
        let file = |log: &mut DrawLog, x: i32, y: i32, (w, h): (i32, i32), kind: Kind, what: &str| {
            log.note(x - dx, y - dy, x - dx + w, y - dy + h, kind, what);
        };
        paste(
            img,
            &self.medals[k],
            if k == 0 { MEDAL_X } else { WI - MEDAL_X - MEDAL } + dx,
            Y0 + 9 + dy,
        );
        // twice a second something burns red when a fighter is nearly out
        let blink = dmath::sin(f.t * 4.0 * dmath::PI) > 0.0;
        let low = !dead && hp > 0.0 && hp <= LOW * f.hp_max;
        // the bar
        let strip = self.bar(kit, k, f, low && blink);
        let name_col = if dead { mul(c, 0.45) } else { c };
        let bar = plan().bars[k];
        let side = HudSide {
            f,
            side: k,
            bar: (bar.0 + dx, bar.1 + dx, bar.2 + dy, bar.3 + dy),
            y: NAME_Y + dy,
            col: name_col,
            foot: name_col,
            ink: INK,
            face: letters::block_face(&f.name, NAME_W),
            strip: Some(&strip),
        };
        if !own(img, HudPart::Bar, &side) {
            side.draw_bar(img);
        }
        let (w, h) = (strip.w as i32, strip.h as i32);
        file(
            log,
            side.bar.0,
            side.bar.2,
            (w, h),
            Kind::Panel,
            &format!("hp bar {}", f.name),
        );
        // the name, letter by letter
        if !own(img, HudPart::Name, &side) {
            let w = side.face.width(&f.name);
            let x0 = if k == 0 { side.bar.0 } else { side.bar.1 - w };
            let mut x = x0;
            for (i, ch) in f.name.chars().enumerate() {
                let c = match s.lit {
                    Some((a, b, c)) if (a..b).contains(&i) => c,
                    _ => name_col,
                };
                side.face.letter(img, ch, (x, side.y), c, c);
                x += side.face.step(ch);
            }
            file(log, x0, side.y, (w, BLOCK_H), Kind::Label, &f.name);
        }
        if let Some(r) = &s.record {
            let w = words(r, 3).w as i32;
            // (ten wins and more reach into the middle, and not over the name)
            let more = (w + NAME_W - ROOM).clamp(0, WIDE);
            let inn = |w: i32| inn(w) + if k == 0 { more } else { -more };
            record(kit, img, r, inn, RECORD_Y + s.hop + dy);
            file(log, inn(w), RECORD_Y + s.hop + dy, (w, 7), Kind::Label, r);
        }
        // the number
        let (number, col) = if dead {
            ("K.O.".to_string(), LOST)
        } else {
            let n = crate::np::f64_to_i64((hp * s.hp_x - 1e-6).ceil()).to_string();
            (n, if low && blink { [255, 128, 104] } else { [255, 246, 226] })
        };
        let set = Set {
            gap: 1.6,
            ..Set::new(9, if dead { 1.0 } else { 0.92 }, 0.0)
        };
        let m = mask(&number, set);
        let (w, y) = (m.w as i32, BAR.2 + dy);
        lamps(img, &m, (inn(w), y), col, 0.22);
        file(log, inn(w), y, (w, 9), Kind::Label, &number);
        // the specials
        (s.rows.iter().enumerate())
            .map(|(i, row)| {
                let on = row.unlocked && !dead;
                let glow = if on { row.glow.clamp(0.0, 1.0) } else { 0.0 };
                let y = ROW_Y + ROW_H * i as i32 + dy;
                let (tag, name) = row_words(&row.tag, &row.name);
                let (tw, nw) = (tag.as_ref().map_or(0, |t| t.w as i32 + 4), name.w as i32);
                let x = out(tw + nw);
                if glow > 0.0 {
                    // just used: a pill of light behind the name
                    let beat = if dmath::sin(now.t * 20.0) > 0.0 { 1.0 } else { 0.72 };
                    let pill = mul(c, beat);
                    let (x0, x1) = (x + tw - 2, x + tw + nw + 1);
                    change(img, Area::new(x0, y - 1, x1 + 1, y + 8), |px, py, was| {
                        let corner = (px == x0 || px == x1) && (py == y - 1 || py == y + 7);
                        if corner { was } else { mixc(was, pill, glow) }
                    });
                }
                let off = mixc(look.led, look.metal[3], 0.74);
                let (tc, nc) = if on {
                    (
                        [236, 226, 240],
                        mixc(c, [34, 18, 34], if glow > 0.5 { 1.0 } else { 0.0 }),
                    )
                } else {
                    (off, off)
                };
                if let Some(t) = &tag {
                    stamp(img, t, (x, y), tc);
                }
                stamp(img, &name, (x + tw, y), nc);
                if let Some(u) = row.sweep.filter(|u| on && (0.0..1.0).contains(u)) {
                    // unlocked: a light runs over the letters, from the outer end
                    let along = u * f64::from(nw + 10) - 5.0;
                    let at = f64::from(x + tw) + if k == 0 { along } else { f64::from(nw) - along };
                    change(img, Area::new(x + tw, y, x + tw + nw, y + 7), |px, _, was| {
                        let near = clamp01(1.0 - (f64::from(px) + 0.5 - at).abs() / 7.0);
                        if was == nc { mixc(was, [255; 3], near) } else { was }
                    });
                }
                file(log, x, y, (tw + nw, 7), Kind::Label, &row.name);
                (x, y, x + tw + nw, y + 7)
            })
            .collect()
    }

    /// The bar flat: what is left, what has just gone, and the dark rest. The right one runs the other way.
    fn bar(&self, kit: &Kit, k: usize, f: &Fighter, alarm: bool) -> Rgb8 {
        let led = kit.look.led;
        let full = &self.bars[k];
        let (w, h) = (full.w as i32, full.h as i32);
        let share = |v: f64| {
            if f.ko {
                0
            } else {
                ((v / f.hp_max).clamp(0.0, 1.0) * f64::from(w)).round() as i32
            }
        };
        let hp = share(f.hp).max(i32::from(f.hp > 0.0 && !f.ko));
        let was = share(f.trail.unwrap_or(f.hp)).max(hp);
        let more = if f.flash > 0.45 {
            90
        } else if alarm {
            60
        } else {
            0
        };
        let mut a = Img::new(w as usize, h as usize, 3);
        paint(&mut a, Area::new(0, 0, w, h), |i, y| {
            let x = if k == 0 { i } else { w - 1 - i };
            Some(if x == hp - 1 && hp < w {
                [255, 252, 240]
            } else if x < hp {
                let p = full.px(i as usize, y as usize);
                [p[0], p[1], p[2]].map(|v| v.saturating_add(more))
            } else if x < was {
                match y {
                    0 | 1 => [255, 244, 214],
                    2..5 => [250, 206, 120],
                    _ => [226, 120, 70],
                }
            } else {
                let c = mul(led, if i % 4 == 3 { 0.3 } else { 0.8 });
                if y >= 4 { c.map(|v| v.saturating_add(10)) } else { c }
            })
        });
        a
    }
}

/// Wins green, losses red, `NEW` in gold, on a plate of its own where a long one reaches over the name.
fn record(kit: &Kit, img: &mut Rgb8, r: &str, inn: impl Fn(i32) -> i32, y: i32) {
    let w = words(r, 3).w as i32;
    let mut x = inn(w);
    if w > ROOM - NAME_W + WIDE {
        rect(img, (x - 2, y - 2, x + w + 1, y + 8), kit.look.led);
    }
    let mut won = true;
    for ch in r.chars() {
        let c = match ch {
            '-' => {
                won = false;
                [170, 160, 186]
            }
            '0'..='9' if won => WON,
            '0'..='9' => LOST,
            _ => [255, 214, 96],
        };
        let m = words(ch.encode_utf8(&mut [0; 4]), 3);
        stamp(img, &m, (x, y), c);
        x += m.w as i32 + 1;
    }
}

/// A special's name in small letters: a long one has narrow spaces, then thin letters, and ends in two dots when even
/// these have no room; and how many of its characters are left.
fn special(name: &str, room: usize) -> (Img<u8>, usize) {
    let n = name.chars().count();
    let whole = [(3, false), (2, false), (2, true)].map(|(gap, thin)| spaced(name, gap, thin));
    if let Some(m) = whole.into_iter().find(|m| m.w <= room) {
        return (m, n);
    }
    (2..n)
        .rev()
        .map(|k| (spaced(&cut(name, k), 2, true), k))
        .find(|(m, _)| m.w <= room)
        .unwrap_or_else(|| (words("", 3), 0))
}

/// A special's tag and name in small letters: one with no room for both has narrow spaces, then a short tag, then none.
fn row_words(tag: &str, name: &str) -> (Option<Img<u8>>, Img<u8>) {
    let room = (ROW_INNER - OUTER) as usize;
    let fits = |t: &str, n: &Img<u8>| words(t, 3).w + 4 + n.w <= room;
    if tag.is_empty() {
        return (None, special(name, room).0);
    }
    // LV2 is 2, LOW is L
    let short: String = tag.chars().filter(char::is_ascii_digit).take(1).collect();
    let short = if short.is_empty() { tag[..1].to_string() } else { short };
    for (t, gap) in [(tag, 3), (tag, 2), (&short, 2)] {
        let n = words(name, gap);
        if fits(t, &n) {
            return (Some(words(t, 3)), n);
        }
    }
    (None, special(name, room).0)
}

/// Whether the scoreboard has room for the fighter's `name`, and for its special `move_name` or the most of it.
pub(in crate::ring) fn holds(name: &str, move_name: &str) -> bool {
    let face = letters::block_face(name, NAME_W);
    let n = move_name.chars().count();
    face.width(name) <= NAME_W && special(move_name, (ROW_INNER - OUTER) as usize).1 >= n.min(20)
}

/// One line of lamps along the upper edge: the leader's part is the longer one.
fn ahead(kit: &Kit, img: &mut Rgb8, now: &Now) {
    let lead = (now.hp[0] - now.hp[1]).clamp(-1.0, 1.0);
    let mid = 180.0 + 118.0 * lead;
    let y = Y0 + 4;
    for x in (16..WI - 15).filter(|x| x % 4 != 3) {
        let c = kit.lit[usize::from(f64::from(x) >= mid)];
        put(img, x, y, mixc(c, [255, 253, 244], 0.35));
        put(img, x, y + 1, c);
        put(img, x, y + 2, mul(c, 0.55));
    }
    let (x, y) = (mid.round(), f64::from(y));
    poly(
        img,
        &[
            (x - 4.0, y - 3.0),
            (x + 4.0, y - 3.0),
            (x + 1.0, y + 4.0),
            (x - 1.0, y + 4.0),
        ],
        INK,
    );
    poly(
        img,
        &[(x - 3.0, y - 2.0), (x + 3.0, y - 2.0), (x, y + 3.0)],
        [255, 250, 232],
    );
}

/// A full bar: the fighter's own pattern made of lamps.
fn full_bar(kit: &Kit, k: usize) -> Rgb8 {
    let (w, h) = (BAR.1 - BAR.0, BAR.3 - BAR.2);
    let of = |x: i32, y: i32| pattern(&kit.pat[k], 30 + 2 * x, 150 + 2 * y);
    let mean = mean_luma(w, h, of);
    let c = f3(letters::vivid(kit.col[k], 255.0));
    let mut a = Img::new(w as usize, h as usize, 3);
    paint(&mut a, Area::new(0, 0, w, h), |x, y| {
        let k = (0.62 + 0.38 * luma(of(x, y)) / mean).clamp(0.5, 1.3);
        let k = k * [1.12, 1.16, 1.05, 0.98, 0.92, 0.84, 0.72, 0.56][y as usize];
        let light = [0.55, 0.22].get(y as usize).copied().unwrap_or(0.0);
        let col = std::array::from_fn(|i| lerp(c[i] * k, [255.0, 252.0, 240.0][i], light));
        Some(u3(if x % 4 == 3 { col.map(|v| v * 0.72) } else { col }))
    });
    a
}

/// The board without its words.
fn still(kit: &Kit) -> Img<u8> {
    let look = kit.look;
    let m = &look.metal;
    let mut o = sprite(W, H);
    poly(&mut o, &shape(-1.0), INK);
    poly(&mut o, &shape(0.0), m[3]);
    poly(
        &mut o,
        &shape(1.0).map(|(x, y)| (if x < 180.0 { x + 1.0 } else { x }, y + 1.0)),
        m[2],
    );
    poly(&mut o, &shape(3.0), m[0]);
    poly(&mut o, &shape(4.0), look.led);
    rect(&mut o, (X0 + 7, Y0, X1 - 7, Y0), m[4]);
    rect(&mut o, (X0 + 7, Y1 - 1, X1 - 7, Y1), m[1]);
    // the lamps that are off, and a little of each fighter's colour in them
    for y in Y0..=Y1 {
        for x in X0..=X1 {
            let p = o.px_mut(x as usize, y as usize);
            if p[3] == 0 || p[..3] != look.led {
                continue;
            }
            let k = usize::from(x >= 180);
            let far = (f64::from(x) - if k == 0 { 62.0 } else { 298.0 }).abs();
            let g = steps(clamp01(1.0 - far / 120.0), 8.0, x, y) * 0.16;
            let dot = if x % 2 == 1 && y % 2 == 1 {
                [13.0, 10.0, 18.0]
            } else {
                [0.0; 3]
            };
            let own = f3(kit.col[k]);
            let c = u3(std::array::from_fn(|i| f64::from(look.led[i]) + dot[i] + g * own[i]));
            p[..3].copy_from_slice(&c);
        }
    }
    hang(kit, &mut o);
    // where the two halves meet, and the frames of the bars
    rect(&mut o, (178, Y0 + 9, 181, Y1 - 4), m[1]);
    rect(&mut o, (178, Y0 + 9, 178, Y1 - 4), m[2]);
    rect(&mut o, (181, Y0 + 9, 181, Y1 - 4), m[0]);
    for (x0, x1, y0, y1) in plan().bars {
        rect(&mut o, (x0 - 2, y0 - 2, x1 + 1, y1 + 1), m[1]);
        rect(&mut o, (x0 - 1, y0 - 1, x1, y1), m[0]);
        rect(&mut o, (x0 - 2, y1 + 1, x1 + 1, y1 + 1), m[2]);
    }
    let vs = mask("VS", Set::new(9, 0.88, 0.0));
    let (w, y) = (vs.w as i32, Y0 + 40);
    let x = 180 - w / 2;
    rect(&mut o, (x - 2, y - 3, x + w + 1, y + 10), m[0]);
    for j in 0..vs.h as i32 {
        for i in 0..w {
            if letters::on(&vs, i, j) {
                put(&mut o, x + i, y + j, look.gold[if j < 4 { 0 } else { 2 }]);
            }
        }
    }
    o
}

/// The cloth under the board, in both patterns, with the same lower edge as the cloth round the ring.
fn hang(kit: &Kit, o: &mut Img<u8>) {
    const TALL: i32 = 22;
    let look = kit.look;
    let (x0, w) = (X0 + 5, X1 - X0 - 9);
    let mut a = sprite(w as usize, TALL as usize);
    let wave = |x: i32, a: f64| dmath::sin(f64::from(x) / a);
    paint(&mut a, Area::new(0, 0, w, TALL), |x, y| {
        let k = usize::from(x0 + x >= 180);
        let i = y.min(14);
        let u = f64::from(x + 5);
        let fold = 0.86 + 0.16 * dmath::sin(u / 5.1 + 1.4 * dmath::sin(u / 17.0)) + 0.06 * dmath::sin(u / 2.3);
        let p = pattern(&kit.pat[k], 2 * (x0 + x), 210 + 2 * i);
        let own = f3(kit.col[k]);
        let k = fold * if i < 2 { 0.42 } else { 1.02 - 0.022 * f64::from(i) };
        Some(u3(std::array::from_fn(|c| {
            k * match look.apron {
                None => lerp(p[c], own[c] * 0.6, 0.25),
                Some(h) => f64::from(h[c]) * 0.9,
            }
        })))
    });
    let fold: Vec<f64> = (0..w).map(|x| 0.5 + 0.5 * wave(x, 5.1)).collect();
    let h0 = if matches!(look.hem, Hem::Tassel | Hem::Fringe) {
        15
    } else {
        13
    };
    super::hall::hem(look, &mut a, &fold, h0);
    paste(o, &a, x0, Y1 + 1);
}

/// The metal of the frame of half `k`, in gold.
fn golden(kit: &Kit, base: &Img<u8>, k: usize) -> Layer {
    let (m, gold) = (&kit.look.metal, &kit.look.gold);
    let mut o = sprite(W, H);
    for y in Y0..=Y1 {
        for x in if k == 0 { X0..180 } else { 180..X1 + 1 } {
            let edge = !(Y0 + 5..=Y1 - 5).contains(&y) || !(X0 + 5..=X1 - 5).contains(&x);
            let p = base.px(x as usize, y as usize);
            let c = match &p[..3] {
                c if p[3] == 0 || !edge || c == kit.look.led => continue,
                c if c == m[4] => gold[0],
                c if c == m[3] => gold[2],
                c if c == m[2] || c == m[1] => gold[3],
                _ => continue,
            };
            put(&mut o, x, y, c);
        }
    }
    Layer::new(&o)
}

/// The end of the board: a square of the fighter's cloth with their ball in a ring.
fn medal(kit: &Kit, k: usize, ball: &Img<u8>) -> Img<u8> {
    let m = &kit.look.metal;
    let n = MEDAL - 2;
    let mut o = sprite(n as usize, n as usize);
    let own = f3(kit.col[k]);
    paint(&mut o, Area::new(0, 0, n, n), |x, y| {
        let p = pattern(&kit.pat[k], 40 + 2 * x, 120 + 2 * y);
        let sh = 1.02 - 0.5 * f64::from(y) / f64::from(n);
        let r = hyp(f64::from(x) - 20.5, f64::from(y) - 20.5);
        let c: [f64; 3] = std::array::from_fn(|i| {
            if r < 19.0 {
                own[i] * (1.0 - r / 40.0).clamp(0.5, 1.0) * 0.30
            } else if r < 20.0 {
                p[i] * sh * 0.5
            } else {
                p[i] * sh
            }
        });
        Some(match (x, y) {
            (_, 0) => m[4],
            (0, _) | (_, 41) | (41, _) => m[2],
            _ => dither(c, 6.0, x, y),
        })
    });
    // (what a ball wears may reach over the edge; here it does not)
    let mut inside = o.clone();
    paste(&mut inside, ball, 21 - ball.w as i32 / 2, 21 - ball.h as i32 / 2);
    for y in 1..n - 1 {
        for x in 1..n - 1 {
            let c = inside.px(x as usize, y as usize);
            put(&mut o, x, y, [c[0], c[1], c[2]]);
        }
    }
    outline(&o, INK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_board_says_is_clear_of_the_buttons() {
        let (_, _, x1, y1) = crate::config::SAFE;
        let (bx, _, _, _) = crate::config::SAFE_BUTTONS;
        assert!(WI - OUTER <= bx && WI - OUTER <= x1);
        assert!(ROW_Y + 2 * ROW_H + 7 <= y1);
        assert!(OUTER >= crate::config::SAFE.0);
    }

    #[test]
    fn the_names_and_the_tags_get_narrower_until_they_fit() {
        for name in ["TUBA", "CONTRABASS CLARINET", "SUB-CONTRABASS SAX"] {
            assert!(letters::block_face(name, NAME_W).width(name) <= NAME_W, "{name}");
        }
        for special in [
            "NEITHER ENGLISH NOR A HORN",
            "FIVE AND A HALF METRES",
            "PULLED INTO A MEETING",
        ] {
            let (tag, name) = row_words("LV2", special);
            let w = tag.map_or(0, |t| t.w as i32 + 4) + name.w as i32;
            assert!(w <= ROW_INNER - OUTER, "{special} {w}");
            assert!(holds("TUBA", special), "{special}");
        }
        assert_eq!(words("LV2", 3).w, row_words("LV2", "TRILL").0.expect("a tag").w);
    }
}
