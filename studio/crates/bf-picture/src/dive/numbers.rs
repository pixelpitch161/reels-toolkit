//! Everybody's health ([`Health`]), the bar over every ball and the numbers that pop where a hit lands ([`Numbers`]).
//!
//! A bar is in its side's ring colour; what was just lost stays white on it for a moment, and at [`LOW`] health and less
//! it is red and blinks. It hangs over its ball, and slides down to its ball's foot where it would cover the face of
//! somebody behind.
//!
//! A number says how much, and nothing else: white for a hit, orange for fire, green for poison, light green with a plus for
//! health won back. The hits of one attack on one fighter within a beat are one number that counts up. No number ever lies on
//! another: each gets its own place once, before the video starts ([`Numbers::place`]), so none ever jumps.

use bf_dive::record::{Cause, Match, What};

use super::fighters::seg;
use super::hud::{INK, Paint, RED, WHITE, ease, ease_out, screen};
use super::pen::{Pen, mix};
use crate::bold::opening::width;
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS};
use crate::font;
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

use super::banner::TOP_BAR;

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
const EMPTY: V3 = [58.0, 40.0, 70.0];

/// Everybody's health over the whole fight, counted from what each lost and won back in the order of its time.
#[derive(Clone, Debug, PartialEq)]
pub struct Health {
    /// By fighter: when its health changed, by how much, and what it had then.
    of: Vec<Vec<(f64, f64, f64)>>,
}

impl Health {
    /// Everybody's health in the recorded match `m`.
    pub fn new(m: &Match) -> Health {
        let mut of: Vec<Vec<(f64, f64, f64)>> = vec![Vec::new(); m.fighters.len()];
        let mut now = vec![FULL; m.fighters.len()];
        for e in &m.log {
            let (who, by) = match e.what {
                What::Hurt { who, dmg, .. } => (who, -f64::from(dmg)),
                What::Heal { who, amount, .. } => (who, f64::from(amount)),
                // (whoever is out has none left, whatever the count says)
                What::Out { who, .. } if now[who] > 0.0 => (who, -now[who]),
                _ => continue,
            };
            now[who] += by;
            of[who].push((m.clock.at(e.beat), by, now[who]));
        }
        Health { of }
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

/// How long a number stands after its last hit, and from when it fades.
const STANDS: f64 = 0.95;
const FADES: f64 = 0.72;
/// How long a number takes to rise to its place, how far under it it starts, and how long it is a size bigger as it pops.
const RISES: f64 = 0.35;
const FROM_UNDER: f64 = 15.0;
const POPS: f64 = 0.07;
/// How long a number takes to count up to one more hit.
const COUNTS: f64 = 0.12;
/// From how much health on a number is big, and from how much it is middling.
const BIG: u32 = 150;
const MIDDLE: u32 = 60;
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
        let size = match self.sum() {
            BIG.. => 3,
            MIDDLE.. => 2,
            _ => 2,
        };
        let cell = size + i32::from(t - last < POPS);
        let (w, h) = (width(&text, cell as u32), 7 * cell);
        // it starts on the ball's head and rises over its bar
        let foot = y - r - BAR_GAP - bar_size(r).1 - 2.0 - NUMBER_GAP;
        let up = ease_out((t - self.from()) / RISES);
        let y0 = (foot + FROM_UNDER * (1.0 - up) + off.1).round() as i32 - h;
        let x0 = (x + off.0).round() as i32 - w / 2;
        let e = edge(cell);
        // inside the safe zone, under the top bar
        let y0 = y0.clamp(TOP_BAR as i32 + 2 + e, SAFE.3 - h - e);
        let right = if y0 + h + e > SAFE_BUTTONS.1 {
            SAFE_BUTTONS.0
        } else {
            SAFE.2
        };
        let x0 = x0.min(right - w - e).max(SAFE.0 + e);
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

/// Whether two boxes come closer than `gap` to each other.
fn touch(a: [i32; 4], b: [i32; 4], gap: i32) -> bool {
    a[0] < b[2] + gap && b[0] < a[2] + gap && a[1] < b[3] + gap && b[1] < a[3] + gap
}

/// How wide and how high the bar over a ball of radius `r` is, in whole pixels.
fn bar_size(r: f64) -> (f64, f64) {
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

impl Numbers {
    /// The bars and numbers of the recorded match `m`; the bars stand from bar 1's end until `until`, when the K.O. is
    /// seen.
    pub fn new(m: &Match, until: f64) -> Numbers {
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
            let t = m.clock.at(e.beat);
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
            outs[o.who] = Some(m.clock.at(o.beat));
        }
        Numbers {
            health: Health::new(m),
            pops,
            beat: m.clock.beat(),
            shows: (m.clock.bar, until),
            outs,
        }
    }

    /// Finds every number its place: the nearest one to its usual where it never comes near another as long as both
    /// stand. `ball` is where fighter `f`'s ball as it was at `then` is on the screen at `now`.
    pub(super) fn place(&mut self, ball: impl Fn(usize, f64, f64) -> Option<OnScreen>) {
        // how far a number may move, the nearest first and rather up than down
        let mut ways: Vec<(f64, f64)> = (-5..=2)
            .flat_map(|y| (-7..=7).map(move |x| (f64::from(x) * 7.0, f64::from(y) * 9.0)))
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
                moments.push((t, own, others.collect()));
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

    /// The bar of each fighter whose ball is on the screen at `t`, by fighter: its box.
    fn boxes(&self, balls: &[Option<OnScreen>]) -> Vec<Option<(f64, f64, f64, f64)>> {
        let faces: Vec<Option<OnScreen>> = balls.iter().map(|b| b.map(|(c, r)| (c, FACE * r))).collect();
        let bar = |f: usize| {
            let ((x, y), r) = balls[f]?;
            let (w, h) = bar_size(r);
            let x0 = (x - w / 2.0).round();
            let (over, foot) = (y - r - BAR_GAP - h, y + FOOT * r);
            // how far it would lie in the face of somebody else
            let into = |&(g, face): &(usize, &Option<OnScreen>)| {
                let ((fx, fy), fr) = (*face).filter(|_| g != f)?;
                let dx = (x0 - 2.0 - fx).max(fx - x0 - w - 2.0).max(0.0);
                let dy = (over - 2.0 - fy).max(fy - over - h - 2.0).max(0.0);
                Some(fr - bf_core::dmath::hypot(dx, dy))
            };
            let deep = faces.iter().enumerate().filter_map(|g| into(&g)).fold(0.0, f64::max);
            let y0 = (over + (foot - over) * ease(deep / 3.0)).round();
            Some((x0, y0, x0 + w, y0 + h))
        };
        (0..balls.len()).map(bar).collect()
    }

    /// The bars at `t` on the frame `img` over the `balls`, by fighter (`None`: not on the stage).
    pub(super) fn draw_bars(&self, img: &mut Rgb8, t: f64, balls: &[Option<OnScreen>], paint: &Paint) {
        let a = self.shown(t);
        if a <= 0.0 {
            return;
        }
        let mut pen = Pen::new(img, screen());
        for (f, bx) in self.boxes(balls).into_iter().enumerate() {
            // (gone with whoever is out, once what it lost has run off it)
            let left = self.outs[f].map_or(1.0, |out| 1.0 - seg(t - out, WHITE_STAYS, WHITE_STAYS + WHITE_GOES));
            let (Some(bx), true) = (bx, left > 0.0) else { continue };
            let col = bar_colour(paint.ring(f), self.health.low_since(f, t).is_some(), t, self.beat);
            paint_bar(&mut pen, bx, self.health.shown(f, t), col, false, a * left);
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
            let m = font::text_mask(&n.text, n.cell as u32);
            let e = edge(n.cell);
            let mut pen = Pen::new(img, screen());
            let (x, y) = (f64::from(n.at.0), f64::from(n.at.1));
            let dark = font::dilate(&m, e as u32);
            let e = f64::from(e);
            pen.mask(&dark, (x - e, y - e), 1.0, INK, n.a);
            let col = p.of.colour();
            // lit from above
            let half = 7 * n.cell as usize / 2;
            let row = |rows: std::ops::Range<usize>| {
                let mut part = m.clone();
                for y in (0..part.h).filter(|y| !rows.contains(y)) {
                    let w = part.w;
                    part.data[y * w..(y + 1) * w].fill(0);
                }
                part
            };
            pen.mask(&row(0..half), (x, y), 1.0, mix(col, WHITE, 0.35), n.a);
            pen.mask(&row(half..m.h), (x, y), 1.0, col, n.a);
            log.note(n.bx[0], n.bx[1], n.bx[2], n.bx[3], Kind::Label, &n.text);
        }
    }
}
