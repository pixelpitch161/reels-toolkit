//! What the goose takes off the screen itself: the F of FIGHT!, the letters of the enemy's name, its health bar, the O of
//! K.O. Nothing here is the goose or what it holds; this is what is left behind, and what comes home at the end.
//!
//! Everything is read once from the fight's events; the hooks of `bf_picture::look` (`word_gap`, `foe_hud`, `foe_bar_off`,
//! `ends_number`, `over_ui`) then only ask for their time.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::HitSize;
use bf_picture::bold::hits::NUMBER_SAME;
use bf_picture::config::SAFE;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;
use bf_picture::ui::{self, HudPart, HudPlan, HudSide, NameFace};

use super::ink::{OUT, P2, add, dice, lerp, mul, smooth};
use super::loot::{Cut, Thing, sign};
use super::scene::{W2, mine, screen};
use super::track::oh;
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};

/// How long the F takes to shrink to a letter the goose can carry (seconds).
const SHRINK: f64 = 0.34;
/// How long a gap in the name stays open (beats), and how long the letters take to close it (seconds).
const OPEN: f64 = 1.0;
const CLOSE: f64 = 0.15;
/// How long a letter is on its way out of the name, and how long one that fell off falls (seconds).
const LEAP: f64 = 0.30;
const FALL: f64 = 0.75;
/// How long the new name stands over the enemy (seconds).
const CALLED: f64 = 0.85;
/// When the first letter sets out for home after the K.O. if the goose lost (seconds after the hit-stop), how far the next
/// ones are apart, and how long each flies.
pub(super) const HOME: f64 = 0.35;
pub(super) const NEXT: f64 = 0.07;
pub(super) const FLY: f64 = 0.55;
/// How long before the glide back everything it took is put back if it won (seconds).
const TIDY: f64 = 0.75;
/// How far the half of the bar hangs down from its last screw (radians).
const HANG: f64 = 0.245;
/// How long the bar takes back to its place at the end.
const MEND: f64 = 0.40;

/// A letter of the enemy's name on the score board.
#[derive(Clone, Copy, Debug)]
struct Letter {
    ch: char,
    /// When the beak closes on it, when it is out, when the gap closes; when the gap opens again, and it is back in it.
    held: f64,
    out: f64,
    shut: f64,
    open: f64,
    back: f64,
    /// It is not pulled out, it falls off.
    falls: bool,
    /// It is on the heap at the end, and flies home from there (`things.rs`); if not, it comes up from below.
    heaped: bool,
    /// How much lower it stands than the name's top row, where the board leans.
    low: i32,
}

/// The enemy's new name, over the enemy.
#[derive(Clone, Debug)]
struct Call {
    t: f64,
    name: String,
}

/// The enemy's health bar: when the beak has it, each screw comes out, it is off; the half that comes back.
#[derive(Clone, Copy, Debug)]
struct Bar {
    grab: f64,
    screws: [f64; 2],
    rip: f64,
    /// When the other half breaks off and where, and when it hits the board.
    half: Option<(f64, W2, f64)>,
    /// When what is missing sets out for the board, and when the bar is whole again.
    mend: f64,
    whole: f64,
}

/// Everything it takes off the score board and out of the words, worked out once.
#[derive(Clone, Debug, Default)]
pub(super) struct Board {
    /// The goose's side.
    k: usize,
    beat: f64,
    /// The enemy's colour.
    col: Rgb,
    /// The F of FIGHT! is gone from here on, and the O of K.O. (if it won).
    f: Option<f64>,
    o: Option<f64>,
    /// The numbers that fall off its ball: when the first hit of each landed, and when it falls.
    ends: Vec<(f64, f64)>,
    name: Vec<Letter>,
    calls: Vec<Call>,
    /// For each of [`Board::calls`], whether it stands under the ball.
    under: OnceLock<Vec<bool>>,
    bar: Option<Bar>,
    ko: f64,
    /// When everything is as it was.
    end: f64,
    /// Where the arena has the names and the bars, and the letters it has the enemy's name in.
    plan: HudPlan,
    face: NameFace,
}

/// Which characters of `from` are not in `to`, which has some fewer in the same order.
fn missing(from: &[(usize, char)], to: &str) -> Vec<usize> {
    // as it reads, blanks and dashes and all ("CTRA-ALTO" to "CTR-ALTO" is the first A, not the second)
    let mut rest = to.chars().peekable();
    let out: Vec<usize> = (from.iter())
        .filter(|(_, c)| rest.next_if_eq(c).is_none())
        .map(|q| q.0)
        .collect();
    if rest.peek().is_none() {
        return out;
    }
    // else its blanks and dashes are not where they were:
    let mut left = to.chars().filter(|c| c.is_alphanumeric()).peekable();
    // the letters first
    let mut keep: Vec<(usize, char, bool)> = from
        .iter()
        .map(|&(i, c)| (i, c, c.is_alphanumeric() && left.next_if_eq(&c).is_some()))
        .collect();
    // then blanks, dots and dashes, between the same letters
    let mut at = 0;
    for c in to.chars() {
        if let Some(j) = (at..keep.len()).find(|&j| {
            let (_, ch, on) = keep[j];
            ch == c && (on || !c.is_alphanumeric())
        }) {
            keep[j].2 = true;
            at = j + 1;
        }
    }
    keep.iter().filter(|q| !q.2).map(|q| q.0).collect()
}

/// Lays a canvas on the finished picture.
fn put(cv: &Canvas, img: &mut Img<u8>, a: f64) {
    for y in cv.y0.max(0)..(cv.y0 + cv.h).min(img.h as i32) {
        for x in cv.x0.max(0)..(cv.x0 + cv.w).min(img.w as i32) {
            if let Some(c) = cv.get(x, y) {
                for (v, c) in img.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                    *v = if a >= 1.0 {
                        c
                    } else {
                        lerp(f64::from(*v), f64::from(c), a.max(0.0)).round() as u8
                    };
                }
            }
        }
    }
}

impl Board {
    /// Reads it from the fight's events; `k` is the goose's side, `col` the enemy's colour.
    pub fn read(p: &PictureCtx, k: usize, col: Rgb) -> Board {
        let g = &p.show.grid;
        let won = p.win == k;
        let last = p.t_ko + 1e-6;
        let beat = g.beat;
        let first = |kind: &'static str| mine(p, k, kind).find(|e| e.t <= last);
        let mut b = Board {
            k,
            beat,
            col,
            f: first("tn_f").map(|e| e.f(3)),
            o: won.then(|| oh(p).0),
            // (what it drops out of its beak was no pop-up just now)
            ends: mine(p, k, "tn_drop")
                .filter(|e| e.t <= last && e.f(12) < e.t - 1e-3)
                .map(|e| (e.f(12), e.t))
                .collect(),
            ko: p.t_ko,
            end: g.t_glide,
            plan: p.hud_plan(),
            ..Board::default()
        };
        b.bar = first("tn_grab").map(|e| {
            let screw = |n: i64| {
                mine(p, k, "tn_screw")
                    .find(|e| e.t <= last && e.i(3) == n)
                    .map_or(f64::INFINITY, |e| e.t)
            };
            let mend = if won { g.t_glide - TIDY } else { p.t_hs + HOME };
            Bar {
                grab: e.t,
                screws: [screw(1), screw(2)],
                rip: first("tn_rip").map_or(f64::INFINITY, |e| e.t),
                half: first("tn_half").map(|e| (e.t, [e.f(3), e.f(4)], e.t + 0.5 * beat)),
                mend,
                whole: mend + MEND,
            }
        });
        b.letters(p, won);
        b
    }

    /// What becomes of the enemy's name.
    fn letters(&mut self, p: &PictureCtx, won: bool) {
        let (k, last) = (self.k, p.t_ko + 1e-6);
        let full = bf_picture::names::hud(&p.names[1 - k]);
        let never = f64::INFINITY;
        self.face = self.plan.face(&full);
        self.name = (full.chars().zip(self.plan.lows(1 - k, &full)))
            .map(|(ch, low)| Letter {
                ch,
                held: never,
                out: never,
                shut: never,
                open: never,
                back: never,
                falls: false,
                heaped: false,
                low,
            })
            .collect();
        for e in &p.rec.events {
            if e.who() != Some(k) || e.t > last {
                continue;
            }
            let (name, falls) = match e.kind.as_str() {
                "tn_pop" if e.i(3) == 1 => (e.s(5), false),
                "tn_name" => (e.s(3), true),
                _ => continue,
            };
            // the letters fall when the bar hits the board
            let t = match self.bar.and_then(|b| b.half) {
                Some((t0, _, hits)) if falls && (t0 - e.t).abs() < 1e-3 => hits,
                _ => e.t,
            };
            let held = mine(p, k, "tn_bite")
                .filter(|q| q.t <= e.t && q.f(3) >= e.t - 0.1)
                .last()
                .map_or(never, |q| q.t);
            let now: Vec<(usize, char)> = (self.name.iter().enumerate())
                .filter(|(_, l)| l.out == never)
                .map(|(i, l)| (i, l.ch))
                .collect();
            for (n, i) in missing(&now, name).into_iter().enumerate() {
                let l = &mut self.name[i];
                l.held = if falls { never } else { held };
                l.out = t + if falls { 0.05 * n as f64 } else { 0.0 };
                l.shut = t + OPEN * self.beat;
                l.falls = falls;
            }
            self.calls.push(Call {
                t: t + 0.04,
                name: name.to_string(),
            });
        }
        // and home again: those on the heap one after another, then the others
        let start = if won {
            self.end - TIDY - FLY + 0.10
        } else {
            p.t_hs + HOME
        };
        let mut n = 0;
        for (j, e) in mine(p, k, "tn_heap").filter(|e| e.t <= last).enumerate() {
            let ch = e.s(3).chars().next().unwrap_or('?');
            // (the first is the F of FIGHT!)
            if j > 0 || ch != 'F' {
                let of = |l: &&mut Letter| l.ch == ch && l.out < e.t && !l.falls && !l.heaped;
                if let Some(l) = self.name.iter_mut().filter(of).min_by(|a, b| a.out.total_cmp(&b.out)) {
                    l.heaped = !won;
                    l.back = start + NEXT * j as f64 + FLY;
                }
            }
            n = j + 1;
        }
        for l in self.name.iter_mut().filter(|l| l.out < never) {
            if l.back == never {
                l.back = start + NEXT * n as f64 + FLY;
                n += 1;
            }
            l.shut = l.shut.min(start - CLOSE);
            l.open = start;
        }
    }

    /// The letter that is missing from a big word.
    pub fn word_gap(&self, word: &str, t: f64) -> Option<usize> {
        match word {
            "FIGHT!" => self.f.filter(|&f| t >= f).map(|_| 0),
            "K.O." => self.o.filter(|&o| t >= o).map(|_| 2),
            _ => None,
        }
    }

    /// When the number over its ball whose first hit landed at `t0` falls off it.
    pub fn ends_number(&self, t0: f64) -> Option<f64> {
        (self.ends.iter())
            .filter(|e| (e.0 - t0).abs() < NUMBER_SAME)
            .min_by(|a, b| (a.0 - t0).abs().total_cmp(&(b.0 - t0).abs()))
            .map(|e| e.1)
    }

    /// Where the F of FIGHT! is (its middle), and how many pixels a font pixel of it has.
    pub fn f_spot(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<(P2, f64)> {
        let t0 = p.show.grid.t_fight;
        p.count_letter(f.cam, f.t.clamp(t0 + 1e-6, t0 + 0.7), 0)
    }

    /// The F is as big as it was in FIGHT! when the beak has it, and gets smaller on its way: that size (pixels to a font
    /// pixel) and how far it has shrunk, while it does.
    pub fn shrinking(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<(f64, f64)> {
        let took = self.f.filter(|&t| f.t >= t && f.t < t + SHRINK)?;
        Some((self.f_spot(p, f)?.1, smooth(took, took + SHRINK, f.t)))
    }

    /// Where the O of K.O. is.
    pub fn o_spot(&self, p: &PictureCtx) -> Option<P2> {
        Some(p.ko_letter(2)?.0)
    }

    /// The inner, empty end of the enemy's health bar.
    pub fn bar_spot(&self) -> P2 {
        let (xa, xb, y0, y1) = self.plan.bars[1 - self.k];
        let x = if self.k == 0 { xa } else { xb };
        (f64::from(x), 0.5 * f64::from(y0 + y1) + f64::from(self.plan.lean(x)))
    }

    /// Where letter `n` that goes to the heap (from 0, the F with them) belongs on the board, and when it is there: `None`
    /// for the F of FIGHT!.
    pub fn slot(&self, back: f64) -> Option<P2> {
        let i = self
            .name
            .iter()
            .position(|l| l.heaped && (l.back - back).abs() < 1e-6)?;
        Some(self.place(i, back))
    }

    /// How much of its room each letter has at `t`.
    fn room(l: &Letter, t: f64) -> f64 {
        if t >= l.open {
            smooth(l.open, l.open + CLOSE, t)
        } else if t >= l.shut {
            1.0 - smooth(l.shut, l.shut + CLOSE, t)
        } else {
            1.0
        }
    }

    /// The left ends of all the letters at `t`, px from the first one's, and how long the name is.
    fn lay(&self, t: f64) -> (Vec<f64>, f64) {
        let mut x = 0.0;
        let at = (self.name.iter())
            .map(|l| {
                let was = x;
                x += f64::from(self.face.step(l.ch)) * Board::room(l, t);
                was
            })
            .collect();
        let gap = self.face.step('A') - self.face.size('A').0;
        (at, x - f64::from(gap))
    }

    /// The middle of letter `i` on the screen at `t`.
    fn place(&self, i: usize, t: f64) -> P2 {
        let (xa, xb, ..) = self.plan.bars[1 - self.k];
        let (at, long) = self.lay(t);
        let x0 = if self.k == 1 {
            f64::from(xa)
        } else {
            f64::from(xb) - long
        };
        let (w, h) = self.face.size(self.name[i].ch);
        let x = x0 + at[i] + 0.5 * f64::from(w);
        (x, f64::from(self.plan.name_y + self.name[i].low) + 0.5 * f64::from(h))
    }

    /// The enemy's side of the HUD: true if nothing else is to be drawn there.
    pub fn hud(&self, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        match part {
            HudPart::Name => self.draw_name(img, at, t),
            HudPart::Bar => self.draw_bar(img, at, t),
        }
    }

    fn draw_name(&self, img: &mut Img<u8>, at: &HudSide<'_>, t: f64) -> bool {
        // (another name than its own is not this one's business)
        let same = at.f.name.chars().eq(self.name.iter().map(|l| l.ch));
        let begun = self.name.iter().any(|l| t >= l.held.min(l.out) && t < l.back + 0.12);
        if !same || !begun {
            return false;
        }
        for (i, l) in self.name.iter().enumerate() {
            if l.ch == ' ' || (t >= l.out && t < l.back) {
                continue;
            }
            let c = self.place(i, t);
            let half = 0.5 * f64::from(self.face.size(l.ch).0);
            let (mut x, mut y) = ((c.0 - half).round() as i32, at.y + l.low);
            let (mut col, mut foot) = (at.col, at.foot);
            if t >= l.held && t < l.out {
                // it feels what is coming
                x += (dmath::sin(t * 91.0) * 1.4).round() as i32;
                y += (dmath::sin(t * 73.0) * 1.4).round() as i32;
                (col, foot) = ([255, 246, 220], [255, 246, 220]);
            } else if t >= l.back && t < l.back + 0.12 {
                (col, foot) = ([255; 3], [255; 3]);
                y -= 1;
            }
            self.face.letter(img, l.ch, (x, y), col, foot);
        }
        true
    }

    /// The bar is off the board.
    pub fn bar_off(&self, t: f64) -> bool {
        self.bar.is_some_and(|b| t >= b.rip && t < b.whole)
    }

    fn draw_bar(&self, img: &mut Img<u8>, at: &HudSide<'_>, t: f64) -> bool {
        let Some(b) = self.bar.filter(|b| t >= b.grab && t < b.whole) else {
            return false;
        };
        self.patch(img, at);
        let (xa, xb, y0, y1) = at.bar;
        if t < b.rip {
            // still on the board: shaken, and lower at its inner end with every screw
            let sag: f64 = (b.screws.iter().zip([3.0, 4.0]))
                .map(|(&s, far)| {
                    let a = t - s;
                    if a < 0.0 {
                        return 0.0;
                    }
                    far * (1.0 - dmath::exp(-a * 16.0) * dmath::cos(a * 40.0))
                })
                .sum();
            let sag = sag * (1.0 - smooth(b.mend, b.whole, t));
            let calm = if t < self.ko { 1.0 } else { 0.0 };
            let tug = calm * dmath::sin(t * 46.0) * (1.2 + 0.25 * sag);
            let mut whole = img.clone();
            at.draw_bar(&mut whole);
            let wide = f64::from(xb - xa);
            for x in (xa - 2)..(xb + 2) {
                let out = f64::from(if self.k == 0 { xb - x } else { x - xa }) / wide;
                let d = ((sag + tug) * out).round() as i32;
                // (the winner's frame is a pixel wider)
                let m = if at.f.win { 2 } else { 1 };
                let low = at.lean(x);
                for y in (y0 - m + low)..(y1 + m + low) {
                    if x < xa - m || x >= xb + m || x < 0 || y + d < 0 || y + d >= img.h as i32 {
                        continue;
                    }
                    let c = [0, 1, 2].map(|i| whole.px(x as usize, y as usize)[i]);
                    img.px_mut(x as usize, (y + d) as usize).copy_from_slice(&c);
                }
            }
            return true;
        }
        true
    }

    /// Where the last screw is.
    fn screw(&self, at: &HudSide<'_>) -> P2 {
        let (xa, xb, y0, y1) = at.bar;
        let x = if self.k == 0 { xb - 4 } else { xa + 4 };
        (f64::from(x), 0.5 * f64::from(y0 + y1) + f64::from(at.lean(x)))
    }

    /// The outer half of the bar, its screw at `c`, its broken end `down` radians under level, at the board's scale times
    /// `s`.
    fn outer(&self, img: &mut Img<u8>, at: &HudSide<'_>, c: P2, down: f64, s: f64) {
        let mut cv = Canvas::round(c, 90, 90);
        let ang = if self.k == 0 { PI + down } else { -down };
        self.half(at.f).draw(&mut cv, c, ang, 0.72 * s, 1.36);
        put(&cv, img, 1.0);
    }

    /// That half, as full as the enemy is.
    fn half(&self, f: &ui::Fighter) -> Thing {
        Thing::Bar {
            lit: f.hp / f.hp_max,
            col: self.col,
            cut: Cut::Outer,
            bend: 0.0,
            stretch: 1.0,
        }
    }

    /// The wall behind the bar, paler where it hung, with its four holes.
    fn patch(&self, img: &mut Img<u8>, at: &HudSide<'_>) {
        let (xa, xb, y0, y1) = at.bar;
        for y in (y0 - 1)..(y1 + 1) {
            for x in (xa - 1)..(xb + 1) {
                let edge = x == xa - 1 || x == xb || y == y0 - 1 || y == y1;
                let c = if edge { [96, 88, 120] } else { [64, 56, 84] };
                img.px_mut(x as usize, (y + at.lean(x)) as usize).copy_from_slice(&c);
            }
        }
        for (x, y) in [(xa + 2, y0), (xb - 4, y0), (xa + 2, y1 - 2), (xb - 4, y1 - 2)] {
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let c = if j == 0 { [6, 4, 12] } else { [24, 18, 36] };
                img.px_mut((x + i) as usize, (y + j + at.lean(x)) as usize)
                    .copy_from_slice(&c);
            }
        }
    }

    /// What flies and falls about the board, over everything on it, and the enemy's new name.
    pub fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<u8>) {
        let t = f.t;
        if t < p.show.grid.t_fight || t >= self.end {
            return;
        }
        self.loose_letters(img, t);
        self.loose_bar(p, f, img);
        self.call(p, f, img);
    }

    fn loose_letters(&self, img: &mut Img<u8>, t: f64) {
        for (i, l) in self.name.iter().enumerate().filter(|(_, l)| l.ch != ' ') {
            let thing = Thing::Letter {
                ch: l.ch,
                rim: self.col,
            };
            let a = t - l.out;
            let long = if l.falls { FALL } else { LEAP };
            if (0.0..long).contains(&a) {
                let c = self.place(i, l.out);
                let r = |n: u64| dice(4100 + i as u64, n);
                // (away from the near edge of the picture)
                let side = if self.k == 0 { -1.0 } else { 1.0 };
                let (at, turn, s) = if l.falls {
                    let up = 60.0 * r(1) + 50.0;
                    let at = (c.0 + side * (8.0 + 26.0 * r(2)) * a, c.1 - up * a + 330.0 * a * a);
                    (at, -side * a * (5.0 + 7.0 * r(3)), lerp(0.42, 0.80, a / long))
                } else {
                    let u = a / long;
                    ((c.0, c.1 - 34.0 * u * (2.0 - u)), 0.0, lerp(0.45, 1.05, u.sqrt()))
                };
                let mut cv = Canvas::round(at, 26, 26);
                thing.lying(&mut cv, at, turn, s);
                put(&cv, img, 1.0 - smooth(0.6 * long, long, a));
            }
            // home from below, where it fell
            let v = 1.0 - (l.back - t) / 0.35;
            if !l.heaped && l.out < f64::INFINITY && (0.0..1.0).contains(&v) {
                let c = self.place(i, l.back);
                let at = (c.0, c.1 + 90.0 * (1.0 - v) * (1.0 - v));
                let mut cv = Canvas::round(at, 26, 26);
                thing.lying(&mut cv, at, (1.0 - v) * 3.0, lerp(0.9, 0.42, v));
                put(&cv, img, smooth(0.0, 0.3, v));
            }
        }
    }

    fn loose_bar(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<u8>) {
        let (Some(b), t) = (self.bar, f.t) else { return };
        let (xa, xb, y0, y1) = self.plan.bars[1 - self.k];
        let sgn = if self.k == 0 { 1.0 } else { -1.0 };
        // two little screws, out of its inner end
        for (n, &s) in b.screws.iter().enumerate() {
            let a = t - s;
            if (0.0..0.7).contains(&a) && t < b.mend {
                let x = if self.k == 0 { xa + 3 } else { xb - 4 };
                let up = 95.0 - 25.0 * n as f64;
                let c = (
                    f64::from(x) + sgn * (26.0 + 22.0 * n as f64) * a,
                    f64::from(y0 + 2 + self.plan.lean(x)) - up * a + 420.0 * a * a,
                );
                let mut cv = Canvas::round(c, 7, 7);
                cv.disc(c, 4.1, OUT);
                cv.disc(c, 3.0, [226, 222, 236]);
                let w = a * 16.0;
                for q in -2..=2 {
                    let q = 1.1 * f64::from(q);
                    let d = add(c, (q * dmath::cos(w), q * dmath::sin(w)));
                    cv.put(d.0.round() as i32, d.1.round() as i32, OUT);
                }
                put(&cv, img, 1.0 - smooth(0.5, 0.7, a));
            }
        }
        let lit = p.hp_at(1 - self.k, t) / 100.0;
        let foe = ui::Fighter::new("", p.col[1 - self.k], 100.0 * lit);
        let side = HudSide {
            f: &foe,
            side: 1 - self.k,
            bar: (xa, xb, y0, y1),
            y: self.plan.name_y,
            col: [0; 3],
            ink: [0; 3],
            foot: [0; 3],
            face: self.face,
            strip: None,
        };
        // the outer half flies home
        if let Some((t0, from, hits)) = b.half {
            let screw = self.screw(&side);
            if t >= t0 && t < hits {
                let v = (t - t0) / (hits - t0);
                let a = screen(f.cam, from, R + 0.6);
                let c = (
                    lerp(a.0, screw.0, v),
                    lerp(a.1, screw.1, v * v) - 70.0 * 4.0 * v * (1.0 - v),
                );
                self.outer(img, &side, c, HANG + 0.6 + TAU * 1.5 * (v - 1.0), lerp(1.5, 1.0, v));
            } else if t >= hits && t < b.whole {
                // crooked on its one screw: it still says how much is left
                let straight = smooth(b.mend, b.whole, t);
                let a = t - hits;
                let mut hang = HANG + (0.55 * dmath::exp(-a * 3.2) + 0.035) * dmath::cos(a * TAU * 1.6);
                for h in p
                    .bold_fx
                    .pops
                    .iter()
                    .filter(|h| h.vic != self.k && h.t > hits && t >= h.t)
                {
                    let v = t - h.t;
                    let far = if h.size == HitSize::Tap { 0.05 } else { 0.16 };
                    hang += far * dmath::exp(-v * 5.0) * dmath::sin(v * TAU * 2.4);
                }
                self.outer(img, &side, screw, hang.max(-0.1) * (1.0 - straight), 1.0);
            }
            clonk(img, screw, t - hits);
        }
        // and at the end what is missing: from where the goose burst, or up from below, into its place
        if t >= b.mend && t < b.whole + 0.25 && t >= b.rip {
            let v = ((t - b.mend) / (b.whole - b.mend)).min(1.0);
            let cut = if b.half.is_some() { Cut::Inner } else { Cut::Whole };
            let grip = 19.0;
            let x = if self.k == 0 {
                f64::from(xa) + grip
            } else {
                f64::from(xb) - grip
            };
            let to = (x, 0.5 * f64::from(y0 + y1) + f64::from(self.plan.lean(x as i32)));
            if v < 1.0 {
                let u = 1.0 - v;
                let mut c = add(to, (-sgn * 30.0 * u, 190.0 * u * u));
                if self.o.is_none() {
                    let from = screen(f.cam, p.fighter(self.k, self.ko).p, R);
                    c = (lerp(from.0, to.0, v), lerp(from.1, to.1, v * v) - 60.0 * 4.0 * v * u);
                }
                let ang = if self.k == 0 { 0.0 } else { PI };
                let mut cv = Canvas::round(c, 140, 120);
                let bar = Thing::Bar {
                    lit,
                    col: self.col,
                    cut,
                    bend: 0.0,
                    stretch: 1.0,
                };
                let turn = if self.o.is_none() { TAU * u } else { 1.1 * u };
                bar.draw(&mut cv, c, ang + sgn * turn, 0.72, 1.36);
                put(&cv, img, 1.0);
            }
            clonk(img, to, t - b.whole);
        }
    }

    /// The enemy's new name over (or under) its ball.
    fn call(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<u8>) {
        let t = f.t;
        let Some((n, c)) =
            (self.calls.iter().enumerate()).rfind(|(_, c)| t >= c.t && t < c.t + CALLED && t < self.ko + 0.05)
        else {
            return;
        };
        let under = self
            .under
            .get_or_init(|| self.calls.iter().map(|c| self.crowded(p, c)).collect())[n];
        let cell = Board::cell(&c.name);
        let a = t - c.t;
        // it lands flat, stretches, and stands
        let wob = 0.42 * dmath::exp(-a * 11.0) * dmath::cos(a * 34.0);
        let out = smooth(CALLED - 0.14, CALLED, a);
        let size = (0.55 + 0.45 * smooth(0.0, 0.05, a)) * (1.0 - 0.8 * out);
        let foe = &f.fs[1 - self.k];
        let ball = screen(f.cam, foe.p, R + foe.lift);
        let at = add(Board::stand(&c.name, ball, under), (0.0, -4.0 * smooth(0.1, CALLED, a)));
        let mut cv = Canvas::round(at, 170, 40);
        sign(
            &mut cv,
            &c.name,
            at,
            cell,
            mul((1.0 + wob, 1.0 - 0.8 * wob), size),
            self.col,
        );
        put(&cv, img, 1.0 - out);
    }

    /// How many pixels a font pixel of a name over the enemy has.
    fn cell(name: &str) -> f64 {
        if name.chars().count() <= 9 { 3.0 } else { 2.0 }
    }

    /// The middle of the name for a ball at `ball`: in the safe zone.
    fn stand(name: &str, ball: P2, under: bool) -> P2 {
        let half = 0.5 * 6.0 * Board::cell(name) * name.chars().count() as f64 + 4.0;
        let x = ball.0.clamp(
            f64::from(SAFE.0) + half,
            f64::from(SAFE.2).max(f64::from(SAFE.0) + 2.0 * half) - half,
        );
        (x, ball.1 + if under { 47.0 } else { -52.0 })
    }

    /// Whether numbers stand where the name would be over the ball, more than under it.
    fn crowded(&self, p: &PictureCtx, c: &Call) -> bool {
        let half = 3.0 * Board::cell(&c.name) * c.name.chars().count() as f64;
        let mut hits = [0.0; 2];
        for i in 0..6 {
            let t = c.t + 0.13 * f64::from(i);
            let cam = p.camera(t);
            let foe = p.fighter(1 - self.k, t);
            let ball = screen(&cam, foe.p, R + foe.lift);
            for (_, b) in p.numbers_at(t) {
                for (n, h) in hits.iter_mut().enumerate() {
                    let at = Board::stand(&c.name, ball, n == 1);
                    let w = (at.0 + half).min(b.2) - (at.0 - half).max(b.0);
                    let v = (at.1 + 13.0).min(b.3) - (at.1 - 13.0).max(b.1);
                    *h += w.max(0.0) * v.max(0.0);
                }
            }
        }
        hits[0] > hits[1] + 1.0
    }
}

/// The mark of something that hits the board at `c`, `a` seconds ago: a few short strokes flying apart.
fn clonk(img: &mut Img<u8>, c: P2, a: f64) {
    if !(0.0..0.22).contains(&a) {
        return;
    }
    let u = a / 0.22;
    let mut cv = Canvas::round(c, 44, 44);
    for i in 0..8 {
        let w = TAU * (f64::from(i) + 0.5) / 8.0;
        let d = (dmath::cos(w), dmath::sin(w));
        let (r0, r1) = (lerp(8.0, 30.0, u.sqrt()), lerp(20.0, 34.0, u));
        let tone = [mix([255, 236, 150], [255; 3], 1.0 - u); 3];
        cv.rod(
            add(c, mul(d, r0)),
            add(c, mul(d, r1)),
            1.8 * (1.0 - u) + 0.4,
            0.8,
            0.0,
            tone,
            OUT,
        );
    }
    put(&cv, img, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board on which the goose of side `k` has taken letters out of `name`, one `to` after the other, a second apart.
    fn board(k: usize, name: &str, to: &[&str]) -> Board {
        let never = f64::INFINITY;
        let mut b = Board {
            k,
            beat: 0.4,
            end: 100.0,
            ko: 90.0,
            name: name
                .chars()
                .map(|ch| Letter {
                    ch,
                    held: never,
                    out: never,
                    shut: never,
                    open: never,
                    back: never,
                    falls: false,
                    heaped: false,
                    low: 0,
                })
                .collect(),
            ..Board::default()
        };
        for (n, to) in to.iter().enumerate() {
            let now: Vec<(usize, char)> = (b.name.iter().enumerate())
                .filter(|(_, l)| l.out == never)
                .map(|(i, l)| (i, l.ch))
                .collect();
            for i in missing(&now, to) {
                b.name[i].out = 1.0 + n as f64;
                b.name[i].shut = 1.4 + n as f64;
            }
        }
        b
    }

    fn reads(b: &Board, t: f64) -> String {
        (b.name.iter()).filter(|l| t < l.out).map(|l| l.ch).collect::<String>()
    }

    #[test]
    fn the_name_loses_the_right_letters() {
        for (name, to) in [
            ("TRUMPET", vec!["RUMPET", "RUMPE", "RUMP"]),
            ("BASS SAX", vec!["BASS AX", "BASS A", "BASS"]),
            ("SNARE DRUM", vec!["NARE DRUM", "ARE DRUM", "REDRUM"]),
            (
                "CONTRA-ALTO CL.",
                vec!["CNTRA-ALTO CL.", "CTRA-ALTO CL.", "CTR-ALTO CL."],
            ),
            ("TARGET DUMMY", vec!["TARGET DUMY", "TARGET DUM"]),
            ("ACCORDION", vec!["ACORN"]),
        ] {
            let b = board(0, name, &to);
            for (n, to) in to.iter().enumerate() {
                assert_eq!(reads(&b, 1.5 + n as f64), *to);
            }
        }
    }

    /// In both corners the outer end of the name stays where it is, the letters keep their places while the gap is open,
    /// and then close it.
    #[test]
    fn the_letters_close_up_toward_the_corner() {
        let bars = ui::fight_bars();
        for k in [0, 1] {
            let b = board(k, "TRUMPET", &["RUMPET", "RUMPE", "RUMP"]);
            let (xa, xb, _, _) = bars[1 - k];
            for t in [0.0, 1.2, 1.7, 2.2, 5.0] {
                let on: Vec<f64> = (0..7).filter(|&i| t < b.name[i].out).map(|i| b.place(i, t).0).collect();
                for w in on.windows(2) {
                    assert!(w[1] - w[0] > 5.9, "side {k}, {t}: no letter on another");
                }
                if k == 1 && t < 1.0 || k == 1 && t > 1.6 {
                    assert!(
                        (on[0] - 2.5 - f64::from(xa)).abs() < 1e-6,
                        "the left one starts at its bar"
                    );
                }
                if k == 0 && (t < 3.0 || t > 4.0) {
                    let end = on[on.len() - 1] + 2.5;
                    let gap = if (2.0..2.4).contains(&t) { 6.0 } else { 0.0 };
                    assert!(
                        (end + gap - f64::from(xb)).abs() < 1e-6,
                        "the right one ends at its bar: {t}"
                    );
                }
            }
            // T out: nothing has moved yet
            for i in 1..7 {
                assert_eq!(b.place(i, 0.5), b.place(i, 1.3));
            }
            let moved = b.place(1, 5.0).0 - b.place(1, 0.5).0;
            assert_eq!(moved, if k == 0 { 12.0 } else { -6.0 });
        }
    }

    /// A board nothing was taken from leaves the words, the bar and the numbers alone.
    #[test]
    fn an_untouched_board_changes_nothing() {
        let b = Board::default();
        for t in [0.0, 5.0, 60.0] {
            assert_eq!((b.word_gap("FIGHT!", t), b.word_gap("K.O.", t)), (None, None));
            assert!(!b.bar_off(t) && b.ends_number(t).is_none());
        }
        let b = Board {
            f: Some(4.0),
            o: Some(50.0),
            ..Board::default()
        };
        assert_eq!((b.word_gap("FIGHT!", 3.9), b.word_gap("FIGHT!", 4.0)), (None, Some(0)));
        assert_eq!((b.word_gap("K.O.", 49.0), b.word_gap("K.O.", 50.5)), (None, Some(2)));
        assert_eq!(b.word_gap("3", 60.0), None);
    }
}
