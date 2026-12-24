//! Everybody's health ([`Health`]), the bar over every ball and the numbers that pop where a hit lands ([`Numbers`]).
//!
//! A bar is in its side's ring colour; what was just lost stays white on it for a moment, and at [`LOW`] health and less
//! it is red and blinks. It hangs over its ball, and slides down to its ball's foot where it would cover the face of
//! somebody behind, or a special's name.
//!
//! A number says how much, and nothing else: white for a hit, orange for fire, green for poison, light green with a plus for
//! health won back. The hits of one attack on one fighter within a beat are one number that counts up. No number ever lies on
//! another or on a special's name: each gets its own place once, before the video starts ([`Numbers::place`]), so none ever
//! jumps.

use bf_dive::record::{Cause, Match, What};

use super::fighters::seg;
use super::hud::{INK, Paint, RED, WHITE, ease, ease_out, screen};
use super::pen::{Pen, mix};
use crate::bold::opening::width;
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

use super::banner::TOP_BAR;
use super::tricks::bar;
use super::tricks::whole::greyed;

/// Everybody's health at the start.
const FULL: f64 = 1000.0;
/// At this health, and below, a fighter is in the red: its LOW is ready.
pub(super) const LOW: f64 = 300.0;
/// How long what was just lost stays white on a bar, and how long it then takes to go, in seconds.
const WHITE_STAYS: f64 = 0.3;
const WHITE_GOES: f64 = 0.25;
/// How long health takes to come back on a bar.
const HEALS_IN: f64 = 0.25;
/// The empty part of a bar.
pub(super) const EMPTY: V3 = [58.0, 40.0, 70.0];

/// Everybody's health over the whole fight, counted from what each lost and won back in the order of its time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    /// By fighter: when its health changed, by how much, and what it had then.
    of: Vec<Vec<(f64, f64, f64)>>,
}

impl Health {
    /// Everybody's health in the recorded match `m`; `seen` is when a hit on a fighter shows that the record has at a second.
    pub fn new(m: &Match, seen: &dyn Fn(usize, f64) -> f64) -> Health {
        // (nothing: whoever is out has none left, whatever the count says)
        let mut changes: Vec<Vec<(f64, Option<f64>)>> = vec![Vec::new(); m.fighters.len()];
        for e in &m.log {
            let (who, by) = match e.what {
                What::Hurt { who, dmg, .. } => (who, Some(-f64::from(dmg))),
                What::Heal { who, amount, .. } => (who, Some(f64::from(amount))),
                What::Out { who, .. } => (who, None),
                _ => continue,
            };
            changes[who].push((seen(who, m.clock.at(e.beat)), by));
        }
        let of = changes.into_iter().map(|mut its| {
            its.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut now = FULL;
            let mut counted = Vec::with_capacity(its.len());
            for (t, by) in its {
                let by = by.unwrap_or(-now);
                now += by;
                if by != 0.0 {
                    counted.push((t, by, now));
                }
            }
            counted
        });
        Health { of: of.collect() }
    }

    /// What fighter `f` has at `t` seconds, 0 to 1000.
    pub fn at(&self, f: usize, t: f64) -> f64 {
        let last = self.of[f].iter().rfind(|c| c.0 <= t);
        last.map_or(FULL, |c| c.2.clamp(0.0, FULL))
    }

    /// Since when fighter `f` is at [`LOW`] health or less at `t`, if it is and still stands.
    pub fn low_since(&self, f: usize, t: f64) -> Option<f64> {
        let red = |v: f64| v > 0.0 && v <= LOW;
        if !red(self.at(f, t)) {
            return None;
        }
        let past = self.of[f].iter().rev().filter(|c| c.0 <= t);
        past.take_while(|c| red(c.2)).last().map(|c| c.0)
    }

    /// Fighter `f`'s bar at `t`: how much of it is full, and up to where it is still white from what it just lost, both
    /// from 0 to 1.
    pub fn shown(&self, f: usize, t: f64) -> (f64, f64) {
        let mut full = self.at(f, t);
        let mut white = 0.0;
        for &(at, by, _) in self.of[f].iter().rev().filter(|c| c.0 <= t) {
            let age = t - at;
            if age > WHITE_STAYS + WHITE_GOES {
                break;
            }
            if by < 0.0 {
                white -= by * (1.0 - ease((age - WHITE_STAYS) / WHITE_GOES));
            } else {
                full -= by * (1.0 - ease_out(age / HEALS_IN));
            }
        }
        let full = full.clamp(0.0, FULL);
        (full / FULL, (full + white).min(FULL) / FULL)
    }
}

/// The colour of a bar of the ring colour `ring` at `t`, `low` when its fighter is at [`LOW`] health or less: red then,
/// and blinking twice a `beat`.
pub(super) fn bar_colour(ring: V3, low: bool, t: f64, beat: f64) -> V3 {
    if !low {
        ring
    } else if (2.0 * t / beat).floor().rem_euclid(2.0) < 1.0 {
        RED
    } else {
        mix(RED, WHITE, 0.62)
    }
}

/// A health bar in the box `(x0, y0, x1, y1)` through `pen`: `shown` ([`Health::shown`]) of it full in `col` and white,
/// from its left end, or from its right one (`turned`), on a dark edge, in `a`.
pub(super) fn paint_bar(
    pen: &mut Pen,
    (x0, y0, x1, y1): (f64, f64, f64, f64),
    shown: (f64, f64),
    col: V3,
    turned: bool,
    a: f64,
) {
    let (w, h) = (x1 - x0, y1 - y0);
    pen.rect(x0 - 2.0, y0 - 1.0, w + 4.0, h + 2.0, INK, a);
    pen.rect(x0 - 1.0, y0 - 2.0, w + 2.0, h + 4.0, INK, a);
    pen.rect(x0, y0, w, h, EMPTY, a);
    // (whoever still stands has a pixel left)
    let long = |u: f64| if u <= 0.0 { 0.0 } else { (u * w).round().clamp(1.0, w) };
    let (full, white) = (long(shown.0), long(shown.1));
    let from = |len: f64| if turned { x1 - len } else { x0 };
    if white > full {
        pen.rect(from(white), y0, white, h, WHITE, a);
    }
    if full > 0.0 {
        let gloss = (0.36 * h).round().max(1.0);
        pen.rect(from(full), y0, full, h, col, a);
        pen.rect(from(full), y0, full, gloss, mix(col, WHITE, 0.5), a);
        pen.rect(from(full), y1 - 1.0, full, 1.0, mix(col, INK, 0.3), a);
    }
}

/// Where somebody's ball is on the screen: its middle and its radius.
pub(super) type OnScreen = ((f64, f64), f64);

/// Where a special's name is on the screen, and how much of it is there already (0 to 1).
pub(super) type NameAt = ((f64, f64, f64, f64), f64);

/// How long a number stands after its last hit, and from when it fades.
const STANDS: f64 = 0.95;
const FADES: f64 = 0.72;
/// How long a number takes to rise to its place, how far under it it starts, and how long it is a size bigger as it pops.
const RISES: f64 = 0.35;
const FROM_UNDER: f64 = 15.0;
const POPS: f64 = 0.07;
/// How long a number takes to count up to one more hit.
const COUNTS: f64 = 0.12;
/// From how much health on a number is big: about one in six.
const BIG: u32 = 150;
/// Room between two numbers.
const APART: i32 = 2;
/// The gap between a ball's bar and the ball, and between a number and the bar.
const BAR_GAP: f64 = 4.0;
const NUMBER_GAP: f64 = 3.0;
/// How much of a ball's radius is its face: a bar keeps off it.
const FACE: f64 = 0.72;
/// Where a bar goes that would cover a face: this far under its own ball's middle, in its radius.
const FOOT: f64 = 0.52;

/// What a number counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Hit,
    Fire,
    Poison,
    Heal,
}

impl Of {
    fn from(cause: Cause) -> Of {
        match cause {
            Cause::Burn | Cause::Fire => Of::Fire,
            Cause::Poison => Of::Poison,
            _ => Of::Hit,
        }
    }

    fn colour(self) -> V3 {
        match self {
            Of::Hit => WHITE,
            Of::Fire => [255.0, 158.0, 44.0],
            Of::Poison => [146.0, 226.0, 52.0],
            Of::Heal => [96.0, 255.0, 156.0],
        }
    }
}

/// One number: what one attack did to one fighter within a beat.
#[derive(Clone, Debug, PartialEq)]
struct Pop {
    who: usize,
    of: Of,
    /// When, and how much each time.
    hits: Vec<(f64, u32)>,
    /// How far from its usual place it stands, so that it lies on no other.
    off: (f64, f64),
}

/// A number as it is drawn: its words, the size of their cells, their box's top left and the box with the dark edge.
struct Drawn {
    text: String,
    cell: i32,
    at: (i32, i32),
    bx: [i32; 4],
    a: f64,
}

impl Pop {
    fn from(&self) -> f64 {
        self.hits[0].0
    }

    fn until(&self) -> f64 {
        self.hits[self.hits.len() - 1].0 + STANDS
    }

    fn lives(&self, t: f64) -> bool {
        t >= self.from() && t < self.until()
    }

    fn sum(&self) -> u32 {
        self.hits.iter().map(|h| h.1).sum()
    }

    /// The number as it stands at `t`, its fighter's ball where it was hit now at `ball` on the screen, `off` from its usual
    /// place.
    fn drawn(&self, t: f64, ((x, y), r): OnScreen, off: (f64, f64)) -> Drawn {
        let last = self.hits.iter().rfind(|h| h.0 <= t).map_or(self.from(), |h| h.0);
        // (the first hit at once, the next ones counted up)
        let more = |h: &(f64, u32)| f64::from(h.1) * ((t - h.0) / COUNTS).clamp(0.0, 1.0);
        let n = f64::from(self.hits[0].1) + self.hits[1..].iter().map(more).sum::<f64>();
        let text = match self.of {
            Of::Heal => format!("+{}", n.round()),
            _ => format!("{}", n.round()),
        };
        let cell = if self.sum() >= BIG { 3 } else { 2 } + i32::from(t - last < POPS);
        let (w, h) = (width(&text, cell as u32) + bolder(cell), 7 * cell);
        // it starts on the ball's head and rises over its bar
        let foot = y - r - BAR_GAP - bar_size(r).1 - 2.0 - NUMBER_GAP;
        let up = ease_out((t - self.from()) / RISES);
        let y0 = (foot + FROM_UNDER * (1.0 - up) + off.1).round() as i32 - h;
        let x0 = (x + off.0).round() as i32 - w / 2;
        let e = edge(cell);
        // inside the safe zone, under the top bar; it makes way for the buttons a little before it comes down to them
        let y0 = y0.clamp(TOP_BAR as i32 + 2 + e, SAFE.3 - h - e);
        let beside = seg(
            f64::from(y0 + h + e),
            f64::from(SAFE_BUTTONS.1) - 30.0,
            f64::from(SAFE_BUTTONS.1),
        );
        let right = f64::from(SAFE.2) - beside * f64::from(SAFE.2 - SAFE_BUTTONS.0);
        let x0 = x0.min(right.floor() as i32 - w - e).max(SAFE.0 + e);
        Drawn {
            text,
            cell,
            at: (x0, y0),
            bx: [x0 - e, y0 - e, x0 + w + e, y0 + h + e],
            a: 1.0 - seg(t - last, FADES, STANDS),
        }
    }
}

/// How thick the dark edge round a number of `cell` pixels a cell is.
fn edge(cell: i32) -> i32 {
    if cell >= 3 { 2 } else { 1 }
}

/// How much thicker than a cell its strokes are: the small numbers are bolder than the font, to be read at arm's length.
fn bolder(cell: i32) -> i32 {
    i32::from(cell < 3)
}

/// The letters of `text` at `cell` pixels a cell. (Its noughts are plain: the font's own, with its stroke, looks like an 8
/// this small.)
fn letters(text: &str, cell: i32) -> Img<u8> {
    let m = font::text_mask(&text.replace('0', "O"), cell as u32);
    let more = bolder(cell) as usize;
    let mut bold: Img<u8> = Img::new(m.w + more, m.h, 1);
    for y in 0..m.h {
        for x in (0..m.w).filter(|&x| m.row(y)[x] != 0) {
            bold.data[y * bold.w + x..=y * bold.w + x + more].fill(255);
        }
    }
    bold
}

/// Whether two boxes come closer than `gap` to each other.
fn touch(a: [i32; 4], b: [i32; 4], gap: i32) -> bool {
    a[0] < b[2] + gap && b[0] < a[2] + gap && a[1] < b[3] + gap && b[1] < a[3] + gap
}

/// How wide and how high the bar over a ball of radius `r` is, in whole pixels.
pub(super) fn bar_size(r: f64) -> (f64, f64) {
    (
        2.0 * (0.72 * r).round().clamp(12.0, 26.0),
        if r < 17.0 {
            4.0
        } else if r < 34.0 {
            5.0
        } else {
            6.0
        },
    )
}

/// The health bars over the balls and the numbers, over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbers {
    pub(super) health: Health,
    pops: Vec<Pop>,
    beat: f64,
    /// When the bars come and when they go.
    shows: (f64, f64),
    /// When each fighter is knocked out.
    outs: Vec<Option<f64>>,
}

/// How a fighter's bar over its ball looks beside its fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BarLook {
    /// How much of it shows, 0 to 1.
    pub a: f64,
    /// How crooked it hangs, clockwise, degrees.
    pub hang: f64,
    /// How grey it is, 0 to 1.
    pub grey: f64,
}

#[cfg(test)]
impl BarLook {
    /// As ever.
    pub const SAME: BarLook = BarLook {
        a: 1.0,
        hang: 0.0,
        grey: 0.0,
    };
}

impl Numbers {
    /// The bars and numbers of the recorded match `m`; the bars stand from bar 1's end until `ko`, when the last knock-out
    /// is seen, or without one until the last bar starts. `seen` is when a hit on a fighter shows that the record has at a
    /// second: a number comes with its hit.
    pub fn new(m: &Match, ko: Option<f64>, seen: &dyn Fn(usize, f64) -> f64) -> Numbers {
        let last = f64::from(m.clock.bars - 1) * m.clock.bar - 0.4;
        let until = ko.filter(|_| m.winner.is_some()).map_or(last, |ko| ko.min(last));
        let mut pops: Vec<Pop> = Vec::new();
        // the number each attack on each fighter is counted in now: which turn's, whose, and the number
        let mut open: Vec<(u32, Option<usize>, usize)> = Vec::new();
        for e in &m.log {
            let (who, by, n, of) = match e.what {
                What::Hurt { who, by, dmg, from, .. } => (who, by, dmg, Of::from(from)),
                What::Heal { who, by, amount, .. } => (who, Some(by), amount, Of::Heal),
                _ => continue,
            };
            if n == 0 {
                continue;
            }
            let t = seen(who, m.clock.at(e.beat));
            let same = open.iter().find(|&&(sn, its, i)| {
                let p = &pops[i];
                (sn, its, p.who, p.of) == (e.sn, by, who, of) && t <= p.from() + m.clock.beat() + 1e-6
            });
            match same {
                Some(&(_, _, i)) => pops[i].hits.push((t, n.into())),
                None => {
                    open.retain(|&(sn, _, _)| sn + 2 > e.sn);
                    open.push((e.sn, by, pops.len()));
                    pops.push(Pop {
                        who,
                        of,
                        hits: vec![(t, n.into())],
                        off: (0.0, 0.0),
                    });
                }
            }
        }
        let mut outs = vec![None; m.fighters.len()];
        for o in &m.outs {
            outs[o.who] = Some(seen(o.who, m.clock.at(o.beat)));
        }
        Numbers {
            health: Health::new(m, seen),
            pops,
            beat: m.clock.beat(),
            shows: (m.clock.bar, until),
            outs,
        }
    }

    /// Finds every number its place: the nearest one to its usual where it never comes near another as long as both
    /// stand, nor near a special's `name`. `ball` is where fighter `f`'s ball as it was at `then` is on the screen at `now`.
    pub(super) fn place(
        &mut self,
        name: impl Fn(f64) -> Option<NameAt>,
        ball: impl Fn(usize, f64, f64) -> Option<OnScreen>,
    ) {
        // how far a number may move, the nearest first and rather up than down
        let mut ways: Vec<(f64, f64)> = (-6..=6)
            .flat_map(|y| (-14..=14).map(move |x| (f64::from(x) * 7.0, f64::from(y) * 9.0)))
            .collect();
        let far = |&(x, y): &(f64, f64)| x.abs() + if y > 0.0 { 2.5 * y } else { -1.1 * y };
        ways.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for i in 0..self.pops.len() {
            let (before, rest) = self.pops.split_at_mut(i);
            let p = &mut rest[0];
            let steps = ((p.until() - p.from()) * 30.0).ceil() as usize;
            let mut moments: Vec<(f64, OnScreen, Vec<[i32; 4]>)> = Vec::new();
            for k in 0..=steps {
                let t = (p.from() + k as f64 / 30.0).min(p.until() - 1e-6);
                let Some(own) = ball(p.who, p.from(), t) else { continue };
                let others = before.iter().filter(|q| q.lives(t));
                let others = others.filter_map(|q| Some(q.drawn(t, ball(q.who, q.from(), t)?, q.off).bx));
                let word = name(t).map(|((x0, y0, x1, y1), _)| [x0, y0, x1, y1].map(|v| v.round() as i32));
                moments.push((t, own, others.chain(word).collect()));
            }
            let clash = |off: (f64, f64)| {
                let on = |(t, own, others): &(f64, OnScreen, Vec<[i32; 4]>)| {
                    let bx = p.drawn(*t, *own, off).bx;
                    others.iter().any(|&o| touch(bx, o, APART))
                };
                moments.iter().filter(|m| on(m)).count()
            };
            let best = ways.iter().find(|&&way| clash(way) == 0);
            p.off = match best {
                Some(&way) => way,
                None => ways.iter().copied().min_by_key(|&way| clash(way)).unwrap_or_default(),
            };
        }
    }

    /// How much of the bars shows at `t`.
    fn shown(&self, t: f64) -> f64 {
        let (from, until) = self.shows;
        seg(t, from - 0.3 * self.beat, from + 0.2 * self.beat) * (1.0 - seg(t, until, until + 0.4))
    }

    /// The bar of each fighter whose ball is on the screen, by fighter: its box. `name`: where a special's name is.
    fn boxes(&self, balls: &[Option<OnScreen>], name: Option<NameAt>) -> Vec<Option<(f64, f64, f64, f64)>> {
        let faces: Vec<Option<OnScreen>> = balls.iter().map(|b| b.map(|(c, r)| (c, FACE * r))).collect();
        let bar = |f: usize| {
            let ((x, y), r) = balls[f]?;
            let (w, h) = bar_size(r);
            let x0 = (x - w / 2.0).round();
            let (over, foot) = (y - r - BAR_GAP - h, y + FOOT * r);
            let (left, right, top, low) = (x0 - 2.0, x0 + w + 2.0, over - 2.0, over + h + 2.0);
            // how far it would lie in the face of somebody else, or on the name
            let into = |&(g, face): &(usize, &Option<OnScreen>)| {
                let ((fx, fy), fr) = (*face).filter(|_| g != f)?;
                let dx = (left - fx).max(fx - right).max(0.0);
                let dy = (top - fy).max(fy - low).max(0.0);
                Some(fr - bf_core::dmath::hypot(dx, dy))
            };
            let deep = faces.iter().enumerate().filter_map(|g| into(&g)).fold(0.0, f64::max);
            let named = name.map_or(0.0, |((nx0, ny0, nx1, ny1), k)| {
                let on = (right.min(nx1) - left.max(nx0)).min(low.min(ny1) - top.max(ny0));
                k * ease(on / 3.0)
            });
            let y0 = (over + (foot - over) * ease(deep / 3.0).max(named)).round();
            Some((x0, y0, x0 + w, y0 + h))
        };
        (0..balls.len()).map(bar).collect()
    }

    /// The bars at `t` on the frame `img` over the `balls`, by fighter (`None`: not on the stage), clear of a special's
    /// `name`; `look` says how one looks beside that.
    pub(super) fn draw_bars(
        &self,
        img: &mut Rgb8,
        t: f64,
        balls: &[Option<OnScreen>],
        name: Option<NameAt>,
        paint: &Paint,
        look: &dyn Fn(usize) -> BarLook,
    ) {
        let a = self.shown(t);
        if a <= 0.0 {
            return;
        }
        let mut pen = Pen::new(img, screen());
        for (f, bx) in self.boxes(balls, name).into_iter().enumerate() {
            // (gone with whoever is out, once what it lost has run off it)
            let left = self.outs[f].map_or(1.0, |out| 1.0 - seg(t - out, WHITE_STAYS, WHITE_STAYS + WHITE_GOES));
            let look = look(f);
            let left = left * look.a;
            let (Some(bx), true) = (bx, left > 0.0) else { continue };
            let col = bar_colour(paint.ring(f), self.health.low_since(f, t).is_some(), t, self.beat);
            let col = if look.grey > 0.0 { greyed(col, look.grey) } else { col };
            let shown = self.health.shown(f, t);
            if look.hang == 0.0 {
                paint_bar(&mut pen, bx, shown, col, false, a * left);
                continue;
            }
            // (it hangs by its left end)
            let (long, y) = (bx.2 - bx.0, 0.5 * (bx.1 + bx.3));
            let ang = look.hang * bf_core::dmath::PI / 180.0;
            let end = (
                bx.0 + long * bf_core::dmath::cos(ang),
                y + long * bf_core::dmath::sin(ang),
            );
            pen.raw(|s| bar::paint(s, (bx.0, y), end, bx.3 - bx.1, shown, col, a * left));
        }
    }

    /// The numbers at `t` on the frame `img`, filed in `log`; `ball` as [`Numbers::place`] had it.
    pub(super) fn draw(
        &self,
        img: &mut Rgb8,
        log: &mut DrawLog,
        t: f64,
        ball: impl Fn(usize, f64, f64) -> Option<OnScreen>,
    ) {
        for p in self.pops.iter().filter(|p| p.lives(t)) {
            let Some(at) = ball(p.who, p.from(), t) else { continue };
            let n = p.drawn(t, at, p.off);
            let m = letters(&n.text, n.cell);
            let e = f64::from(edge(n.cell));
            let mut pen = Pen::new(img, screen());
            let (x, y) = (f64::from(n.at.0), f64::from(n.at.1));
            pen.mask(&font::dilate(&m, e as u32), (x - e, y - e), 1.0, INK, n.a);
            // lit from above
            let col = p.of.colour();
            let top = m.h / 2;
            let half = |from: usize, rows: usize| {
                Img::from_vec(m.w, rows, 1, m.data[from * m.w..(from + rows) * m.w].to_vec())
            };
            pen.mask(&half(0, top), (x, y), 1.0, mix(col, WHITE, 0.4), n.a);
            pen.mask(&half(top, m.h - top), (x, y + top as f64), 1.0, col, n.a);
            log.note(n.bx[0], n.bx[1], n.bx[2], n.bx[3], Kind::Label, &n.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{many, pictures, recorded, rings};
    use super::super::{DivePicture, ball_on, cam_at, picture_time};
    use super::*;
    use crate::config::{H, W, safe_overshoot};

    /// Where a special's name is on the screen of `pic` at `t`.
    fn name(pic: &DivePicture, t: f64) -> Option<NameAt> {
        pic.banners.name_at(&pic.geo.view(cam_at(&pic.cam, t), (0.0, 0.0)), t)
    }

    /// Everybody's ball on the screen of `pic` at `t`.
    fn balls(pic: &DivePicture, t: f64) -> Vec<Option<OnScreen>> {
        let view = pic.geo.view(cam_at(&pic.cam, t), (0.0, 0.0));
        let tp = picture_time(&pic.cues, t);
        (0..pic.m.fighters.len())
            .map(|f| ball_on(&pic.fighters, &view, f, tp))
            .collect()
    }

    /// Everybody's health is counted from what was lost and won back: it ends where the record ends, is never more than
    /// the start's nor less than none, and whoever is out has none.
    #[test]
    fn health_is_counted_to_the_records_end() {
        for m in recorded().iter().chain(many()) {
            let health = Health::new(m, &|_, t| t);
            for (f, &hp) in m.hp.iter().enumerate() {
                assert_eq!(health.at(f, 1e9), f64::from(hp), "{:?} {}: fighter {f}", m.kind, m.seed);
                assert_eq!(health.at(f, 0.0), 1000.0);
                let red = |t: f64| health.low_since(f, t).is_some();
                for &(at, _, _) in &health.of[f] {
                    let has = health.at(f, at);
                    assert_eq!(red(at), has > 0.0 && has <= 300.0, "{has}");
                    let (full, white) = health.shown(f, at + 0.01);
                    assert!((0.0..=1.0).contains(&full) && white >= full && white <= 1.0);
                }
            }
            for o in &m.outs {
                assert_eq!(health.at(o.who, m.clock.at(o.beat)), 0.0);
            }
        }
    }

    /// What was just lost stays white on the bar for a moment and then goes; what comes back grows.
    #[test]
    fn the_loss_stays_white_for_a_moment() {
        let m = &recorded()[0];
        let health = Health::new(m, &|_, t| t);
        // (the TUBA hits the FLUTE for 90 on beat 20)
        let t = m.clock.at(20.0);
        let (before, hit, later) = (
            health.shown(0, t - 0.01),
            health.shown(0, t + 0.05),
            health.shown(0, t + 0.7),
        );
        assert!((before.0 - before.1).abs() < 1e-9 && (before.0 - hit.1).abs() < 1e-9);
        assert!((hit.1 - hit.0 - 0.09).abs() < 1e-9, "{hit:?}");
        assert!((later.0 - hit.0).abs() < 1e-9 && (later.1 - later.0).abs() < 1e-9);
    }

    /// The numbers of a fight add up to everything anybody lost and won back, one number an attack, fighter and beat.
    #[test]
    fn numbers_say_what_was_lost() {
        for m in recorded().iter().chain(&many()[..60]) {
            let numbers = Numbers::new(m, None, &|_, t| t);
            for f in 0..m.fighters.len() {
                let sum = |heal: bool| {
                    let its = numbers.pops.iter().filter(|p| p.who == f && (p.of == Of::Heal) == heal);
                    its.map(Pop::sum).sum::<u32>()
                };
                let (mut lost, mut back) = (0, 0);
                for e in &m.log {
                    match e.what {
                        What::Hurt { who, dmg, .. } if who == f => lost += u32::from(dmg),
                        What::Heal { who, amount, .. } if who == f => back += u32::from(amount),
                        _ => {}
                    }
                }
                assert_eq!(
                    (sum(false), sum(true)),
                    (lost, back),
                    "{:?} {}: fighter {f}",
                    m.kind,
                    m.seed
                );
            }
            for p in &numbers.pops {
                assert!(p.hits.windows(2).all(|w| w[0].0 <= w[1].0));
                assert!(p.hits[p.hits.len() - 1].0 - p.from() <= m.clock.beat() + 1e-5);
            }
        }
    }

    /// No number ever lies on another, all stay inside the safe zone and under the top bar, and none jumps from one frame to
    /// the next, but goes with the camera: every frame of a dozen fights, 4 v 4 and Free For All of six among them.
    #[test]
    fn numbers_never_lie_on_each_other() {
        let mut crowds = 0;
        for (m, pic) in pictures() {
            let mut last: Vec<(usize, [i32; 4], OnScreen)> = Vec::new();
            for f in 0..pic.nf() {
                let t = f as f64 / 30.0;
                let now = pic.now(t, [0.0; 3]);
                let live = pic.numbers.pops.iter().enumerate().filter(|(_, p)| p.lives(t));
                let boxes: Vec<(usize, [i32; 4], OnScreen)> = live
                    .filter_map(|(i, p)| {
                        let ball = ball_on(&pic.fighters, &now.view, p.who, picture_time(&pic.cues, p.from()))?;
                        Some((i, p.drawn(t, ball, p.off).bx, ball))
                    })
                    .collect();
                for (k, &(i, b, ball)) in boxes.iter().enumerate() {
                    assert_eq!(
                        safe_overshoot(b[0], b[1], b[2], b[3]),
                        0,
                        "{:?} at {t:.2}: {b:?}",
                        m.kind
                    );
                    assert!(f64::from(b[1]) >= TOP_BAR);
                    for &(j, o, _) in &boxes[k + 1..] {
                        let what = |i: usize| (pic.numbers.pops[i].who, pic.numbers.pops[i].sum());
                        assert!(
                            !touch(b, o, 0),
                            "{:?} at {t:.2}: {:?} {b:?} on {:?} {o:?}",
                            m.kind,
                            what(i),
                            what(j)
                        );
                    }
                    // (it is a size bigger as it pops, and wider as it counts up: one of its sides or its middle stays)
                    if let Some((_, was, ((x, y), _))) = last.iter().find(|l| l.0 == i) {
                        let across = [b[0] - was[0], b[2] - was[2], (b[0] + b[2] - was[0] - was[2]) / 2];
                        let down = [b[1] - was[1], b[3] - was[3]];
                        let least = |all: &[i32]| all.iter().map(|v| v.abs()).min();
                        let step = least(&across).max(least(&down)).unwrap_or(0);
                        let camera = (ball.0.0 - x).abs().max((ball.0.1 - y).abs());
                        let far = f64::from(step) - camera;
                        assert!(
                            far <= 6.0,
                            "{:?} at {t:.2}: a number jumps {far}: {was:?} {b:?}",
                            m.kind
                        );
                    }
                }
                crowds += usize::from(boxes.len() >= 4);
                last = boxes;
            }
        }
        assert!(crowds > 60, "{crowds} frames with four numbers and more");
    }

    /// No bar covers another fighter's face, nor another bar, while all stand; one slides to its ball's foot for that.
    #[test]
    fn bars_keep_off_faces() {
        let (mut over, mut at_foot) = (0, 0);
        for (m, pic) in pictures() {
            for turn in &m.turns {
                // (just before it sets off: whoever was hit has landed)
                let t = m.clock.at(turn.start()) - 0.02;
                let balls = balls(pic, t);
                let still = |f: usize| {
                    let b = self::balls(pic, t - 0.1);
                    b[f].zip(balls[f])
                        .is_some_and(|(a, b)| (a.0.0 - b.0.0).abs() + (a.0.1 - b.0.1).abs() < 4.0)
                };
                let standing = |f: &usize| pic.numbers.outs[*f].is_none_or(|o| o > t) && still(*f);
                let on: Vec<usize> = (0..balls.len()).filter(standing).collect();
                let boxes = pic.numbers.boxes(&balls, name(pic, t));
                for &f in &on {
                    let (Some(b), Some((c, r))) = (boxes[f], balls[f]) else {
                        continue;
                    };
                    if b.1 < c.1 - r {
                        over += 1;
                    } else {
                        at_foot += 1;
                    }
                    for &g in on.iter().filter(|&&g| g != f) {
                        let (Some(o), Some(((x, y), r))) = (boxes[g], balls[g]) else {
                            continue;
                        };
                        // (the recorded fights are the test game's, slips and all: there two can be on one square)
                        if (c.0 - x).abs() + (c.1 - y).abs() < 4.0 {
                            continue;
                        }
                        let (dx, dy) = ((b.0 - x).max(x - b.2).max(0.0), (b.1 - y).max(y - b.3).max(0.0));
                        let face = 0.6 * r;
                        assert!(
                            dx * dx + dy * dy >= face * face,
                            "{:?} at {t:.2}: {f}'s bar on {g}'s face",
                            m.kind
                        );
                        let apart = b.2 <= o.0 || o.2 <= b.0 || b.3 <= o.1 || o.3 <= b.1;
                        assert!(
                            apart,
                            "{:?} at {t:.2} beat {}: {f}'s bar on {g}'s",
                            m.kind,
                            m.clock.beat_of(t)
                        );
                    }
                }
            }
        }
        assert!(
            over > 500 && at_foot > 40,
            "{over} over their balls, {at_foot} at their feet"
        );
    }

    /// A bar is in its side's ring colour as long as its health is as long, white where some was just lost, and red and
    /// light by turns at 300 health and less.
    #[test]
    fn bars_are_drawn_as_long_as_the_health() {
        let m = &recorded()[0];
        let numbers = Numbers::new(m, None, &|_, t| t);
        let paint = Paint {
            colors: &rings(m),
            rings: &rings(m),
            kit: None,
            stands: &[],
        };
        let balls = [Some(((100.0, 300.0), 24.0)), Some(((200.0, 300.0), 24.0))];
        let count = |t: f64, like: V3| {
            let mut img: Rgb8 = Img::new(W, H, 3);
            numbers.draw_bars(&mut img, t, &balls, None, &paint, &|_| BarLook::SAME);
            let bx = numbers.boxes(&balls, None)[0].expect("a bar");
            let row = bx.3 as usize - 2;
            let px = (bx.0 as usize..bx.2 as usize).map(|x| img.px(x, row).to_vec());
            (
                px.filter(|p| (0..3).all(|c| f64::from(p[c].abs_diff(like[c] as u8)) < 3.0))
                    .count(),
                bx.2 - bx.0,
            )
        };
        let gold = rings(m)[0];
        let (all, wide) = count(m.clock.at(6.0), gold);
        assert_eq!(all as f64, wide);
        // (90 lost on beat 20: 910 left)
        let t = m.clock.at(20.0) + 0.1;
        assert_eq!(count(t, gold).0 as f64, (0.91 * wide).round());
        assert_eq!(count(t, WHITE).0 as f64, wide - (0.91 * wide).round());
        let low = (0..600)
            .map(|i| 0.1 * f64::from(i))
            .find(|&t| numbers.health.low_since(0, t).is_some());
        let half = m.clock.beat() / 2.0;
        let red = (0..4).map(|i| count(low.expect("a low") + 0.6 + half * f64::from(i), RED).0 > 0);
        let red: Vec<bool> = red.collect();
        assert!(
            red[0] != red[1] && red[1] != red[2] && red[2] != red[3],
            "{red:?} it blinks"
        );
    }
}
