//! Its panel on the VS card: the giant toy looks over its name and claps its two cymbals together as the VS slams down, and again as the other name
//! does. Nothing here may read the fight: the app draws the card before there is one.

use bf_core::dmath;
use bf_picture::img::RgbF;
use bf_picture::title::layout::{self, Layout};

use super::applause::giant;
use super::monkey::{self, Eyes, FACE, FUR};
use crate::fighters::shared::lay::{INK, Lay, P2, Rgb, WHITE};

/// How many pictures there are, at the card's 15 a second: more than the card ever shows.
pub(crate) const PICTURES: usize = 32;
/// The pictures it claps on: the VS slams on beat 2, the other name on beat 3, the card breaks on beat 4.
const CLAPS: [f64; 4] = [6.0, 13.0, 20.0, 26.0];
/// The picture for a card that stands still: the plates are open.
pub(crate) const STILL: usize = 10;
/// How far a cymbal is from the middle when they are open, how high it is to either side of its hand, and how wide it is seen then.
const OPEN: f64 = 46.0;
const TALL: f64 = 45.0;
const WIDE: f64 = 31.0;
/// How big its head is.
const HEAD: f64 = 1.16;
const YELLOW: Rgb = [255, 214, 74];

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where things are on a half of the card: the head, the clap, and to which side the arms' elbows go (up or down).
struct Place {
    head: P2,
    clap: P2,
    shoulders: [P2; 2],
    elbows: [P2; 2],
    looks: P2,
}

fn place(lower: bool) -> Place {
    if lower {
        Place {
            head: (168.0, 588.0),
            clap: (117.0, 431.0),
            shoulders: [(104.0, 600.0), (232.0, 600.0)],
            elbows: [(4.0, 520.0), (252.0, 470.0)],
            looks: (-0.35, -0.9),
        }
    } else {
        Place {
            head: (190.0, 68.0),
            clap: (243.0, 209.0),
            shoulders: [(128.0, 96.0), (252.0, 96.0)],
            elbows: [(118.0, 210.0), (372.0, 150.0)],
            looks: (0.35, 0.9),
        }
    }
}

/// How open the plates are on picture `i` (0 shut, 1), and how many pictures ago they last clapped.
fn plates(i: usize) -> (f64, f64) {
    let x = i as f64;
    let last = CLAPS.iter().rev().find(|c| x >= **c);
    let next = CLAPS.iter().find(|c| x < **c);
    let since = last.map_or(99.0, |c| x - c);
    let opened = ss(0.6, 4.0, since);
    // they swing out a little before they come together
    let to = next.map_or(99.0, |c| c - x);
    let shuts = match to as usize {
        1 => 0.45,
        2 => 0.95,
        3 => 1.1,
        _ => 1.0,
    };
    (opened * shuts, since)
}

/// Picture `i`, over the panel as it was.
pub(crate) fn draw(base: &mut RgbF, card: &Layout, i: usize) {
    grooves(base);
    let bare = base.clone();
    let side = layout::side();
    for lower in [true, false] {
        // the card moves the panel along the crack as time goes: the toy stays where it is
        let d = layout::dd();
        let t = (i as f64 + 0.5) / 15.0;
        let drift = (t - 0.86) * 36.0 * if lower { -1.0 } else { 1.0 };
        let off = ((d[0] * drift).round(), (d[1] * drift).round());
        let l = toy(i, lower, off);
        let mut only = Lay::frame();
        for y in 0..base.h as i32 {
            for x in 0..base.w as i32 {
                if (side.px(x as usize, y as usize)[0] < 0.0) == lower
                    && let Some(c) = l.get(x, y)
                {
                    only.put(x, y, c);
                }
            }
        }
        only.on(base, 1.0);
    }
    shade(base, &bare, card);
}

/// The panel is turned brass: fine rings round the place where it claps.
fn grooves(base: &mut RgbF) {
    let side = layout::side();
    let at = [false, true].map(|lower| place(lower).clap);
    for y in 0..base.h {
        for x in 0..base.w {
            let c = at[usize::from(side.px(x, y)[0] < 0.0)];
            let r = dmath::hypot(x as f64 - c.0, y as f64 - c.1);
            let k = match r.rem_euclid(26.0) {
                v if v < 2.0 => 0.84,
                v if v < 4.0 => 1.07,
                v if (13.0..14.0).contains(&v) => 0.92,
                _ => 1.0,
            };
            for v in base.px_mut(x, y) {
                *v *= k;
            }
        }
    }
}

fn toy(i: usize, lower: bool, off: P2) -> Lay {
    let mut l = Lay::frame();
    let q = place(lower);
    let at = |p: P2| (p.0 - off.0, p.1 - off.1);
    let (open, since) = plates(i);
    // its whole head goes down a little with every clap, and its hat up
    let hit = dmath::exp(-0.5 * since);
    let jump = if since < 8.0 {
        15.0 * (since * (5.0 - since) / 6.25).max(0.0)
    } else {
        0.0
    };
    let eyes = if since < 3.0 { Eyes::Big } else { Eyes::Open };
    let mut head = Lay::frame();
    let c = at((q.head.0, q.head.1 + 5.0 * hit));
    giant(&mut head, c, HEAD, q.looks, eyes, hit, jump);
    head.edge(3, INK);
    head.edge(1, WHITE);
    let c = at(q.clap);
    if since < 4.0 {
        let out = [86.0, 96.0, 78.0, 52.0][since as usize];
        let mut s = Lay::round(c, 110.0, 110.0);
        s.poly(&monkey::crash(c, out, 0.6 * out, 13, 0.1 + 0.2 * since), WHITE);
        let mut s = s.ink(3);
        s.poly(&monkey::crash(c, 0.82 * out, 0.5 * out, 13, 0.1 + 0.2 * since), YELLOW);
        l.lay(&s);
        monkey::rays(&mut l, c, out + 6.0, out + 28.0 + 6.0 * since, 12, 0.2, 3.0, WHITE);
    }
    if lower {
        // (its arms go up from behind its head)
        arms(&mut l, &q, open, at);
        l.lay(&head);
    } else {
        l.lay(&head);
        arms(&mut l, &q, open, at);
    }
    l
}

/// Both arms, a cymbal at the end of each.
fn arms(l: &mut Lay, q: &Place, open: f64, at: impl Fn(P2) -> P2) {
    for (k, sg) in [-1.0, 1.0].into_iter().enumerate() {
        let c = at((q.clap.0 + sg * (5.0 + (OPEN - 5.0) * open), q.clap.1));
        let wide = 5.0 + (WIDE - 5.0) * open;
        let hand = (c.0 + sg * (0.35 * wide + 4.0), c.1 + 2.0);
        let mut s = Lay::frame();
        let p = monkey::bez(at(q.shoulders[k]), at(q.elbows[k]), hand, 24);
        s.line(&p, 30.0, FUR[1]);
        s.line(&p, 24.0, FUR[0]);
        let lit: Vec<P2> = p.iter().map(|p| (p.0 - 4.0, p.1 - 5.0)).collect();
        s.line(&lit, 6.0, FUR[2]);
        s.edge(3, INK);
        s.edge(1, WHITE);
        let b = monkey::board(c, 1.0, 0.0);
        let mut disc = Lay::frame();
        monkey::part(&mut disc, b, 1.0, |g| {
            monkey::brass(g, (0.0, 0.0), wide, TALL, sg * 9.0 * open)
        });
        disc.edge(2, INK);
        disc.edge(1, WHITE);
        l.lay(&s);
        l.lay(&disc);
        // its fingers round the strap
        for i in 0..3 {
            let y = hand.1 - 11.0 + 11.0 * f64::from(i);
            l.part(|l| {
                l.oval((hand.0, y), 10.0, 6.5, 0.0, [214, 164, 104]);
                l.oval((hand.0, y - 1.0), 9.0, 5.3, 0.0, FACE);
            });
        }
    }
}

/// What of it lies under the name is in its shade, so that the name reads.
fn shade(base: &mut RgbF, bare: &RgbF, card: &Layout) {
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            if base.px(x, y) == bare.px(x, y) {
                continue;
            }
            let word = &card.words[if side.px(x, y)[0] > 0.0 { 0 } else { 2 }];
            let off = |p: usize, mid: f64, half: f64| ((p as f64 - mid).abs() - half).max(0.0) / 14.0;
            // half a letter of the card's font is three of its pixels wide and high
            let half = 3.0 * f64::from(word.scale);
            let far = dmath::hypot(off(x, word.cx, half * word.text.len() as f64), off(y, word.cy, half));
            let k = 1.0 - 0.5 * (1.0 - ss(0.0, 1.0, far));
            for c in base.px_mut(x, y) {
                *c *= k;
            }
        }
    }
}
