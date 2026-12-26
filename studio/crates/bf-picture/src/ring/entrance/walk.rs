//! The card and the walk in. Each half of the card is a fighter's tunnel seen from the front, in the pattern of its panel,
//! with the ball in the mouth. When the card opens, the halves shrink into the entrances of the hall, the balls roll down
//! the ways with a tail of light and hop into the ring, and the names fly onto the signs. At the end of the video all of it
//! runs back, so the last frame goes into the first.

use std::sync::OnceLock;

use bf_core::dmath;

use super::cloth::box_blur;
use super::gates::{self, big_mouth};
use super::hall::{Hall, Kit};
use super::letters::{Hang, Ink, SLAB_PAD, TALL_H, level, slab, small, small_w, tall, tall_w};
use super::mood::Gate;
use super::people::{Heat, People, Seat, Stir};
use super::px::{Area, HI, WI, back_out, bayer, bulb, change, clamp01, dither, dot, ease_out, f3, glow, hold};
use super::px::{lerp, mixc, mul, outline, paint, paste, put, ramp_of, rnd, scaled, sprite, steps, tinted, tone, u3};
use super::signs;
use crate::bold::opening::{OpeningFx, look::bounce};
use crate::config::{H, SAFE, SAFE_BUTTONS, W};
use crate::img::{Img, Rgb8};
use crate::title::TitleCard;
use crate::title::walk::{BALL_R, Walk};
use crate::ui::{DrawLog, Kind};

/// The row of the slanted cut between the halves at column `x`.
fn cut(x: f64) -> f64 {
    366.0 - 0.5 * x
}

/// The left end of the cut, and its direction to the right.
pub(super) fn cut_line() -> ([f64; 2], [f64; 2]) {
    let long = 1.25_f64.sqrt();
    ([0.0, cut(0.0)], [1.0 / long, -0.5 / long])
}

/// How many degrees the cut is turned.
const CUT_DEG: f64 = 26.565;
/// The middle of each ball on the card, and of each entrance's mouth in the hall.
const MID: [(f64, f64); 2] = [(80.0, 208.0), (280.0, 322.0)];
const MOUTH: [(f64, f64); 2] = [(81.0, 186.0), (278.0, 186.0)];
/// How big the halves are when they are as small as the entrances.
const SMALL: f64 = 0.34;
/// The ball's radius on its way down.
const ROLL_R: f64 = 30.0;
/// From this row on the hall's front rows stand before the card.
const FANS_Y: i32 = 548;
/// The rows of the two plates with team and record, and their width before the outline.
const PLATE_Y: [i32; 2] = [148, 330];
const PLATE_W: i32 = 184;
/// The row the left fighter's name begins on.
const NAME_TOP: i32 = 97;
/// Where `VS` stands.
const VS_AT: (f64, f64) = (180.0, 274.0);

/// A fighter's name on the card: its picture and the place of its top left, and its middle on the sign.
struct Name {
    art: Img<u8>,
    at: (f64, f64),
    home: (f64, f64),
    /// How big it is there.
    end: f64,
    /// The boxes of its lines, for the safe-zone check.
    boxes: Vec<(i32, i32, i32, i32, String)>,
}

/// The card, painted once.
pub(super) struct Card {
    /// Each half in every picture of its pattern, painted when it is first asked for.
    halves: [Vec<OnceLock<Img<u8>>>; 2],
    names: [Name; 2],
    /// Each fighter's team and record.
    plates: [Option<Img<u8>>; 2],
    plate_y: [i32; 2],
    /// `VS`, or the word that stands in its place, with its middle.
    middle: (Img<u8>, (f64, f64)),
    series: Option<Img<u8>>,
    /// The hall's front rows.
    fans: Vec<Seat>,
}

/// Which way the light of a half turns, and where it is, for every pixel of the card on its own half: the angle round the
/// ball, and how strong its rays are there.
fn rays(k: usize) -> &'static [(f32, f32)] {
    static ALL: [OnceLock<Vec<(f32, f32)>>; 2] = [const { OnceLock::new() }; 2];
    ALL[k].get_or_init(|| {
        let (cx, cy) = MID[k];
        let mut out = Vec::with_capacity(W * H);
        for y in 0..HI {
            for x in 0..WI {
                let (dx, dy) = (f64::from(x) - cx, f64::from(y) - cy);
                let d = (dx * dx + dy * dy).sqrt();
                let f = if d > 50.0 && own(k, x, y) {
                    clamp01(1.0 - (d - 60.0).abs() / 190.0)
                } else {
                    0.0
                };
                out.push((if f > 0.0 { dmath::atan2(dy, dx) as f32 } else { 0.0 }, f as f32));
            }
        }
        out
    })
}

/// Whether a pixel of the card belongs to half `k`.
fn own(k: usize, x: i32, y: i32) -> bool {
    (f64::from(y) >= cut(f64::from(x))) == (k == 1)
}

/// How far a pixel is below the cut, seen from half `k`.
fn off_cut(k: usize, x: i32, y: i32) -> f64 {
    let e = f64::from(y) - cut(f64::from(x));
    if k == 1 { e } else { -e }
}

/// Half `k` of the card, without the ball, the smoke and the light that moves; `n`: which picture of its pattern.
fn half(kit: &Kit, card: &TitleCard, k: usize, n: usize) -> Img<u8> {
    let (look, ramp, own_tint) = (kit.look, &kit.ramp[k], f3(kit.tint[k]));
    let (cx, cy) = MID[k];
    // the pattern, a little crisper than the panel has it
    let panel = card.pattern(k, n);
    let mut p: Vec<[f64; 3]> = vec![[0.0; 3]; W * H];
    for c in 0..3 {
        let one: Vec<f32> = panel.data.iter().skip(c).step_by(3).map(|&v| v as f32).collect();
        for ((to, wide), v) in p.iter_mut().zip(box_blur(&one, 30)).zip(&one) {
            let v = f64::from(*v);
            to[c] = (v + (v - f64::from(wide)) * 0.45).clamp(0.0, 255.0);
        }
    }
    let mean = p.iter().map(|c| c[0] + c[1] + c[2]).sum::<f64>() / (3 * p.len()) as f64;
    let mean = (mean * 1.1).max(1.0);
    let night = f3(look.hall[3]);
    let mut o = sprite(W, H);
    paint(&mut o, Area::FRAME, |x, y| {
        let (dx, dy) = (f64::from(x) - cx, f64::from(y) - cy);
        let d = (dx * dx + dy * dy).sqrt();
        let c = p[y as usize * W + x as usize];
        let light = (1.30 - (d - 90.0).max(0.0) / 330.0).clamp(0.52, 1.3)
            * ((f64::from(y) + 90.0) / 150.0).clamp(0.60, 1.0)
            * ((700.0 - f64::from(y)) / 160.0).clamp(0.5, 1.0);
        // far from the mouth it goes into the dark of the hall
        let dark = dmath::pow((d - 130.0).max(0.0) / 230.0, 1.3) + clamp01(1.0 - (f64::from(y) + 6.0) / 90.0) * 0.5;
        let dark = steps(clamp01(dark) * 0.55, 9.0, x, y);
        let lum = 0.55 + 0.75 * (0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]) / mean;
        let near = clamp01(1.0 - (d - 90.0) / 90.0);
        let v = std::array::from_fn(|i| {
            c[i] * light * (1.0 - dark) + night[i] * lum * dark + own_tint[i] * near * near * 0.22
        });
        Some(dither(v, 6.0, x, y))
    });
    big_mouth(&kit.side(k), &mut o, (cx, cy));
    for (_, (pic, a)) in card.across().iter().filter(|d| d.0 == k) {
        lay_across(&mut o, k, pic, a);
    }
    // the metal along the cut
    paint(&mut o, Area::FRAME, |x, y| {
        let e = off_cut(k, x, y);
        match e {
            _ if !(0.0..11.0).contains(&e) => None,
            _ if e < 5.0 => {
                let joint = if x % 24 < 1 { 0.25 } else { 0.0 };
                Some(tone(clamp01(0.92 - e * 0.17 - joint), look.metal, 0.4, x, y))
            }
            _ if e < 8.0 => Some(tone(0.97, ramp, 0.3, x, y)),
            _ if e < 9.6 => Some(ramp[4]),
            _ => Some(look.hall[0]),
        }
    });
    if k == 0 && matches!(look.gate, Gate::Curtain | Gate::Gala) {
        for x in (6..WI).step_by(17) {
            let c = if look.gate == Gate::Gala {
                gates::LAMPS[x as usize % 4]
            } else {
                gates::WARM
            };
            bulb(&mut o, x, cut(f64::from(x)).round() as i32 - 3, 3.0, c, 1.0);
        }
    }
    for y in 0..HI {
        for x in 0..WI {
            o.px_mut(x as usize, y as usize)[3] = if own(k, x, y) { 255 } else { 0 };
        }
    }
    o
}

/// Lays a look's own thing on its half. One that lies along the classic card's divider moves with it to the new cut; any
/// other keeps its place.
fn lay_across(o: &mut Img<u8>, k: usize, pic: &crate::img::RgbF, a: &Img<f64>) {
    let far = crate::title::layout::side();
    let (mut all, mut near) = (0usize, 0usize);
    for (v, s) in a.data.iter().zip(&far.data) {
        if *v > 0.5 {
            all += 1;
            near += usize::from(s.abs() < 30.0);
        }
    }
    let along = near * 2 > all;
    // a thing over the left half that would reach into the name moves up if it has the room
    let rows = (0..HI).filter(|&y| a.row(y as usize).iter().any(|v| *v > 0.5));
    let (top, foot) = rows.fold((HI, 0), |(t, _), y| (t.min(y), y));
    let up = if k == 0 && (NAME_TOP - 4..160).contains(&foot) {
        foot - (NAME_TOP - 5)
    } else {
        0
    };
    let up = if top > up + 2 { up } else { 0 };
    for x in 0..WI {
        let low = if along {
            (cut(f64::from(x)) - (470.0 - f64::from(x) * 300.0 / 360.0)).round() as i32
        } else if k == 1 {
            -14
        } else {
            -up
        };
        for y in 0..HI {
            let v = a.px(x as usize, y as usize)[0];
            let to = y + low;
            if v <= 0.0 || !(0..HI).contains(&to) || !own(k, x, to) {
                continue;
            }
            let c = pic.px(x as usize, y as usize);
            let under = o.px(x as usize, to as usize);
            let c = std::array::from_fn(|i| lerp(f64::from(under[i]), c[i], v));
            put(o, x, to, u3(c));
        }
    }
}

/// How a name is written: its lines and their size.
fn lines_of(name: &str, avail: i32, most: i32) -> (Vec<String>, i32) {
    let widest = |l: &[String], sc: i32| l.iter().all(|s| tall_w(s, sc) <= avail);
    let one = vec![name.to_string()];
    for sc in (2..=most).rev() {
        if widest(&one, sc) {
            return (one, sc);
        }
    }
    // two lines, as even as its spaces allow
    let cuts = name
        .char_indices()
        .filter(|c| c.1 == ' ' || c.1 == '-')
        .map(|c| c.0 + usize::from(c.1 == '-'));
    let two = cuts
        .map(|i| vec![name[..i].trim().to_string(), name[i..].trim().to_string()])
        .min_by_key(|l| l.iter().map(|s| tall_w(s, 2)).max());
    match two {
        Some(l) if widest(&l, 2) => (l, 2),
        _ => (one, 1),
    }
}

impl Name {
    fn new(kit: &Kit, card: &TitleCard, k: usize, top: i32, most: i32) -> Name {
        let c = card.name_colour(k).map(|v| v.clamp(0.0, 255.0) as u8);
        let ramp = ramp_of(tinted(c));
        let name = &kit.names[k];
        // the left one has the frame's whole width, the right one ends where the apps' buttons begin
        let room = if k == 0 {
            (SAFE.0, SAFE.2)
        } else {
            (SAFE.0, SAFE_BUTTONS.0)
        };
        let (lines, sc) = lines_of(name, room.1 - room.0 - 4, most);
        let arts: Vec<Img<u8>> = lines.iter().map(|l| slab(kit.look, l, sc, [&ramp, &ramp])).collect();
        let step = TALL_H * sc + 3;
        let w = arts.iter().map(|a| a.w).max().unwrap_or(1);
        let mut art = sprite(w, arts[0].h + step as usize * (arts.len() - 1));
        let x = if k == 0 {
            180.0 - w as f64 / 2.0
        } else if w > 200 {
            f64::from(room.0 + room.1) / 2.0 - w as f64 / 2.0
        } else {
            f64::from(room.0 + 2 - SLAB_PAD)
        };
        // (its letters begin at `top`; one line stands in the middle of a row four times as high as the font)
        let gap = if lines.len() > 1 {
            0
        } else {
            (TALL_H * most.min(3) - TALL_H * sc).max(0) / 2
        };
        let y = top + gap - SLAB_PAD;
        let mut boxes = Vec::new();
        for (i, (a, l)) in arts.iter().zip(&lines).enumerate() {
            let lx = if k == 0 || w > 200 { (w - a.w) as i32 / 2 } else { 0 };
            let ly = step * i as i32;
            paste(&mut art, a, lx, ly);
            let (bx, by) = (x.round() as i32 + lx + SLAB_PAD, y + ly + SLAB_PAD);
            boxes.push((bx, by, bx + tall_w(l, sc), by + TALL_H * sc, l.clone()));
        }
        let tw = tall_w(name, 1).min(signs::NAME_W);
        let half = f64::from(tw) / 2.0;
        Name {
            at: (x, f64::from(y)),
            home: (
                if k == 0 { 14.0 + half } else { 346.0 - half },
                f64::from(signs::NAME_Y + TALL_H / 2),
            ),
            end: f64::from(tw) / f64::from(w as i32 - 2 * SLAB_PAD - (sc + 1) / 2 - 1),
            art,
            boxes,
        }
    }
}

/// The plate with a fighter's team and record; `None` when the fight file gives neither.
fn plate(kit: &Kit, fx: &OpeningFx, k: usize) -> Option<Img<u8>> {
    const HEAD: i32 = 22;
    let (team, record) = (fx.team(k), fx.record(k));
    if !fx.together() || (team.is_none() && record.is_none()) {
        return None;
    }
    let ramp = &kit.ramp[k];
    let top = if team.is_some() { HEAD } else { 0 };
    let (w, h) = (
        PLATE_W,
        top + if record.is_some() { 19 } else { 0 } + if team.is_none() { 2 } else { 0 },
    );
    let weave = kit.cloth[k].cut(w, h, 1.5);
    let mut p = sprite(w as usize, h as usize);
    paint(&mut p, Area::new(0, 0, w, h), |x, y| {
        let e = x.min(w - 1 - x).min(y).min(h - 1 - y);
        Some(match e {
            0 | 1 => ramp[5],
            2 => kit.look.hall[0],
            _ if y < top - 1 => tone(
                clamp01(0.62 + 0.10 * weave.at(x, y) - 0.008 * f64::from(y)),
                ramp,
                0.5,
                x,
                y,
            ),
            _ if y == top - 1 => ramp[5],
            _ => tone(0.14, &kit.look.hall, 0.5, x, y),
        })
    });
    if let Some(team) = team {
        let dark = [24, 14, 34];
        let team = team.to_uppercase();
        small(&mut p, "TEAM", (9, 8), Hang::Left, 1, dark, None);
        if small_w(&team, 2) < w - 44 {
            small(&mut p, &team, (38, 5), Hang::Left, 2, [255, 253, 246], Some(dark));
        } else {
            tall(
                &mut p,
                &team,
                (38, 6),
                Hang::Left,
                Ink::plain([255, 253, 246]).out(dark),
                &level,
            );
        }
    }
    if let Some(rec) = record {
        let y = h - 17;
        small(&mut p, "RECORD", (9, y + 3), Hang::Left, 1, [176, 164, 206], None);
        let mut x = w - 9 - small_w(&rec, 2);
        let mut col = if rec.contains('-') {
            [126, 240, 126]
        } else {
            [255, 226, 120]
        };
        for ch in rec.chars() {
            let c = if ch == '-' { [190, 180, 210] } else { col };
            small(&mut p, &ch.to_string(), (x, y), Hang::Left, 2, c, None);
            if ch == '-' {
                col = [255, 108, 98];
            }
            x += small_w("00", 2) - small_w("0", 2);
        }
    }
    Some(outline(&p, [10, 6, 18]))
}

/// `VS` on a small ring of its own, half in each fighter's colour.
fn versus(kit: &Kit) -> Img<u8> {
    const N: i32 = 74;
    let look = kit.look;
    let mid = f64::from(N) / 2.0 - 0.5;
    let mut v = sprite(N as usize, N as usize);
    paint(&mut v, Area::new(0, 0, N, N), |x, y| {
        let d = (f64::from(x) - mid).abs() / 36.0 + (f64::from(y) - mid).abs() / 27.0;
        Some(match d {
            _ if d >= 1.04 => return None,
            _ if d >= 0.97 => [10, 6, 18],
            _ if d >= 0.86 => tone(0.66, &kit.ramp[usize::from(x >= N / 2)], 0.3, x, y),
            _ if d >= 0.81 => look.edge,
            _ => dither(f3(look.canvas).map(|c| c * (1.0 - 0.35 * d)), 6.0, x, y),
        })
    });
    let q = slab(look, "VS", 2, [&look.ask, &look.ask]);
    paste(&mut v, &q, (N - q.w as i32 + 1) / 2, (N - q.h as i32) / 2 + 1);
    v
}

/// The word in place of `VS`, turned along the cut, as big as it can be in `room` pixels.
fn turned(word: &str, room: i32) -> (Img<u8>, (f64, f64)) {
    const GOLD: [f64; 3] = [255.0, 226.0, 120.0];
    let at = (191.0, cut(191.0) + 1.0);
    let sc = (2..=6).rev().find(|sc| small_w(word, *sc) <= room).unwrap_or(2);
    let s = crate::title::words::stamp_words(W, H, &[(word, at.0, at.1)], sc as u32, 1.0, GOLD, 1.0, CUT_DEG, true);
    let l = &s.layer;
    let mut art = sprite(l.w, l.h);
    for (i, px) in art.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if l.alpha[i] > 0.5 {
            let c = u3([0, 1, 2].map(|c| l.rgb[i * 3 + c]));
            *px = [c[0], c[1], c[2], 255];
        }
    }
    (art, (l.x as f64 + l.w as f64 / 2.0, l.y as f64 + l.h as f64 / 2.0))
}

/// What the card needs to know of its moment.
pub(super) struct Moment<'a> {
    pub t: f64,
    /// Where the ring draws each fighter now: its middle and its radius.
    pub spots: [((f64, f64), f64); 2],
    /// Each fighter's instrument, turned by so many degrees from the way it stands on the card.
    pub turn: &'a dyn Fn(usize, f64, f64) -> Option<std::sync::Arc<Img<u8>>>,
}

impl Card {
    pub(super) fn new(kit: &Kit, card: &TitleCard, hall: &Hall) -> Card {
        Card::with_fans(kit, card, hall.front().cloned().collect())
    }

    /// The card with these people before it.
    pub(super) fn with_fans(kit: &Kit, card: &TitleCard, mut fans: Vec<Seat>) -> Card {
        fans.retain(|s| s.y > FANS_Y);
        let fx = card.opening();
        let plates = [0, 1].map(|k| fx.and_then(|fx| plate(kit, fx, k)));
        let note = fx.map_or(0, |fx| super::under::note_h(kit, fx));
        let series = (!card.series().is_empty()).then(|| {
            let tag = card.series();
            let mut a = sprite(small_w(tag, 1) as usize + 2, 9);
            small(&mut a, tag, (1, 1), Hang::Left, 1, [255, 214, 96], Some([16, 10, 26]));
            a
        });
        let down = if series.is_some() { 13 } else { 0 };
        let left = Name::new(kit, card, 0, NAME_TOP + down, if series.is_some() { 3 } else { 4 });
        // the right name stands between its plate and the comment
        let low = SAFE.3 - note - 1;
        let long = lines_of(&kit.names[1], SAFE_BUTTONS.0 - SAFE.0 - 4, 4).0.len() > 1;
        // a word in the place of VS is turned along the cut, and the plate under it makes room if it can
        let word = card.middle_word().filter(|_| plates[1].is_some());
        let (up, top, most) = match (long, note > 64) {
            (true, _) => (6, 369, 2),
            (_, true) => (4, low - TALL_H * 3 - 6, 3),
            _ if word.is_some() => (-13, 390, 3),
            // (without a comment under it there is room for some air)
            _ => (0, if note == 0 { 387 } else { 377 }, 4),
        };
        let right = Name::new(kit, card, 1, top, most);
        let middle = match card.middle_word() {
            Some(w) => turned(w, if word.is_some() && up > 0 { 170 } else { 214 }),
            None => (versus(kit), VS_AT),
        };
        Card {
            halves: [0, 1].map(|k| (0..card.pictures(k)).map(|_| OnceLock::new()).collect()),
            names: [left, right],
            plates,
            plate_y: [PLATE_Y[0] + down, PLATE_Y[1] - up],
            middle,
            series,
            fans,
        }
    }

    /// Draws the card, the walk in and the way back over the finished picture of the hall.
    pub(super) fn draw(
        &self,
        (kit, people): (&Kit, &People),
        card: &TitleCard,
        img: &mut Rgb8,
        log: &mut DrawLog,
        now: &Moment<'_>,
    ) {
        let Some(w) = card.walk() else { return };
        let (g, t) = (card.grid(), now.t);
        let end = t > g.dur / 2.0;
        if !end && t > w.land + 0.5 || end && t < w.back_hop - 0.02 {
            return;
        }
        // one clock that runs through the loop
        let tt = if end { t - g.dur } else { t };
        let ease = |u: f64| u * u * (3.0 - 2.0 * u);
        let (big, seen) = if end {
            (
                ease(clamp01((t - w.back_grow) / (w.back_full - w.back_grow))),
                t >= w.back_grow,
            )
        } else {
            (
                1.0 - dmath::pow(clamp01((t - w.open) / (w.small - w.open)), 1.7),
                t < w.small,
            )
        };
        let q = SMALL + (1.0 - SMALL) * big;
        let styled = !end && t < w.open && card.opening().is_some_and(OpeningFx::styled);
        let hop = if styled { f64::from(bounce(g, t)) } else { 0.0 };
        let jolt = if end || t >= w.open { (0.0, 0.0) } else { card.shake(t) };
        let jolt = (jolt.0.round(), jolt.1.round());
        // how hard each fighter has just come: 1 on its name's beat, gone after a moment
        let hit = [0, 1].map(|k| {
            let u = tt - g.title[2 * k];
            if end || u < 0.0 { 0.0 } else { dmath::exp(-u / 0.07) }
        });
        if seen {
            for (k, hit) in hit.iter().enumerate() {
                let n = card.picture_at(k, tt);
                let art = self.halves[k][n].get_or_init(|| half(kit, card, k, n));
                self.lay_half(kit, img, art, k, q, jolt, (tt, g.beat, *hit));
            }
            let heat = Heat {
                beat: tt / g.beat,
                energy: 0.55,
                ..Heat::default()
            };
            for s in &self.fans {
                s.draw(img, people, heat, Stir::default());
            }
            if let Some(tag) = &self.series
                && big >= 1.0
            {
                paste(img, tag, 180 - tag.w as i32 / 2 + jolt.0 as i32, SAFE.1 + jolt.1 as i32);
            }
        }
        for (k, hit) in hit.iter().enumerate() {
            self.ball(kit, card, img, k, now, w, (q, seen, end), *hit, jolt);
        }
        for k in (0..2).filter(|_| seen) {
            self.lay_name(kit, img, log, k, 1.0 - big, (jolt.0, jolt.1 + hop), hit[k], tt);
        }
        if end || t >= w.open + 0.16 {
            return;
        }
        self.said(card, img, log, (t, w.open), (jolt.0, jolt.1 + hop));
    }

    /// One half, `q` times as big as the card: its light turns, smoke creeps out of its mouth.
    #[allow(clippy::too_many_arguments)]
    fn lay_half(
        &self,
        kit: &Kit,
        img: &mut Rgb8,
        art: &Img<u8>,
        k: usize,
        q: f64,
        (jx, jy): (f64, f64),
        (tt, beat, hit): (f64, f64, f64),
    ) {
        let c = MID[k];
        let gone = (1.0 - q) / (1.0 - SMALL);
        let full = q > 0.999;
        let m = if full {
            (c.0 + jx, c.1 + jy)
        } else {
            (lerp(c.0, MOUTH[k].0, gone), lerp(c.1, MOUTH[k].1, gone))
        };
        // what is left of the half while it shrinks: at last only the mouth in its frame
        let e = (gone * 1.12).min(1.0);
        let left = [lerp(0.0, c.0 - 98.0, e), lerp(f64::from(WI), c.0 + 98.0, e)];
        let rows = [lerp(0.0, c.1 - 86.0, e), lerp(f64::from(HI), c.1 + 70.0, e)];
        let own_at = |x: i32, y: i32| {
            let (fx, fy) = (f64::from(x), f64::from(y));
            own(k, x, y) && (full || fx >= left[0] && fx < left[1] && fy >= rows[0] && fy < rows[1])
        };
        let sg = if k == 1 { 1.0 } else { -1.0 };
        let (tint, light) = (f3(kit.tint[k]), kit.light[k]);
        let mist = f3(mixc(kit.tint[k], kit.look.fog, 0.55));
        let (o1, o2) = (
            ((tt * 16.0) as i32).rem_euclid(720),
            ((-tt * 9.0) as i32).rem_euclid(720),
        );
        let pulse = 1.0 + 0.35 * dmath::exp(-tt.rem_euclid(beat) / 0.12) + 1.2 * hit;
        let rays = rays(k);
        let area = Area::new(
            (m.0 - c.0 * q).floor() as i32,
            (m.1 - c.1 * q).floor() as i32,
            (m.0 + (f64::from(WI) - c.0) * q).ceil() as i32 + 1,
            (m.1 + (f64::from(HI) - c.1) * q).ceil() as i32 + 1,
        );
        let from =
            |v: i32, m: f64, c: f64, top: i32| ((c + (f64::from(v) + 0.5 - m) / q).floor() as i32).clamp(0, top - 1);
        let area = if full { Area::FRAME } else { area };
        paint(img, area, |i, j| {
            let (x, y) = (from(i, m.0, c.0, WI), from(j, m.1, c.1, HI));
            if !own_at(x, y) {
                return None;
            }
            if !full {
                // light runs round what is left
                let far = (2.0 / q).ceil() as i32;
                if [(far, 0), (-far, 0), (0, far), (0, -far)]
                    .iter()
                    .any(|d| !own_at(x + d.0, y + d.1))
                {
                    return Some(light);
                }
            }
            let p = art.px(x as usize, y as usize);
            let base = [p[0], p[1], p[2]];
            if off_cut(k, x, y) < 11.0 {
                return Some(base);
            }
            let mut v = f3(base);
            let (an, f) = rays[y as usize * W + x as usize];
            let (an, f) = (f64::from(an), f64::from(f));
            if f > 0.0 {
                let a = if dmath::sin(an * 9.0 + tt * 0.9 * sg) > 0.35 {
                    0.30
                } else {
                    0.0
                };
                let b = if dmath::sin(an * 5.0 - tt * 0.6) > 0.5 {
                    0.16
                } else {
                    0.0
                };
                let lift = steps(clamp01((a + b) * f * pulse), 7.0, x, y);
                v = std::array::from_fn(|n| v[n] + lift * tint[n]);
            }
            let (fx, fy) = (f64::from(x), f64::from(y));
            let low = clamp01(1.3 - (fy - (c.1 + 64.0)).abs() / 40.0) * clamp01(1.3 - (fx - c.0).abs() / 170.0);
            if low > 0.0 {
                let n = kit.smoke[0].at(x + o1, y) * 0.8 + kit.smoke[1].at(x + o2, y) * 0.7;
                let s = steps(clamp01(n * low * 1.5) * 0.85, 7.0, x, y);
                v = std::array::from_fn(|n| v[n] * (1.0 - 0.55 * s) + s * mist[n]);
            }
            Some(hold(v))
        });
    }

    /// A name: on the card, with light running over it, or `g` of the way to its place on the sign.
    #[allow(clippy::too_many_arguments)]
    fn lay_name(
        &self,
        kit: &Kit,
        img: &mut Rgb8,
        log: &mut DrawLog,
        k: usize,
        g: f64,
        (dx, dy): (f64, f64),
        hit: f64,
        tt: f64,
    ) {
        let n = &self.names[k];
        let (w, h) = (n.art.w as f64, n.art.h as f64);
        let mid = (n.at.0 + w / 2.0, n.at.1 + h / 2.0);
        if g > 0.0 {
            let z = lerp(1.0, n.end, g);
            let (x, y) = (lerp(mid.0, n.home.0, g), lerp(mid.1, n.home.1, g));
            let a = scaled(&n.art, z, z);
            paste(
                img,
                &a,
                (x - a.w as f64 / 2.0).round() as i32,
                (y - a.h as f64 / 2.0).round() as i32,
            );
            return;
        }
        let mut art = n.art.clone();
        // light runs over the letters once a bar, the right name's a moment later
        let run = (tt * 240.0 - 70.0 * k as f64).rem_euclid(420.0) - 40.0;
        let ink = kit.look.ink;
        change(&mut art, Area::new(0, 0, w as i32, h as i32), |x, y, c| {
            let e = f64::from(x) + 0.5 * f64::from(y) - run;
            if c == ink || !(0.0..18.0).contains(&e) && hit < 0.3 {
                c
            } else {
                mixc(c, [255, 253, 244], if hit >= 0.3 { 0.5 * hit } else { 0.42 })
            }
        });
        let z = 1.0 + 0.14 * hit;
        let art = if hit > 0.05 { scaled(&art, z, z) } else { art };
        let (x, y) = (mid.0 + dx - art.w as f64 / 2.0, mid.1 + dy - art.h as f64 / 2.0);
        paste(img, &art, x.round() as i32, y.round() as i32);
        if hit <= 0.05 {
            for (x0, y0, x1, y1, line) in &n.boxes {
                log.note(*x0, *y0, *x1, *y1, Kind::Caption, line);
            }
        }
    }

    /// A ball: in the mouth of its tunnel, on its way down with a tail of light, or on the way back.
    #[allow(clippy::too_many_arguments)]
    fn ball(
        &self,
        kit: &Kit,
        card: &TitleCard,
        img: &mut Rgb8,
        k: usize,
        now: &Moment<'_>,
        w: &Walk,
        (q, seen, end): (f64, bool, bool),
        hit: f64,
        jolt: (f64, f64),
    ) {
        type Spot = (f64, f64, f64);
        let t = now.t;
        let side = |x: f64| if k == 0 { x } else { f64::from(WI - 1) - x };
        let mix = |a: Spot, b: Spot, u: f64| (lerp(a.0, b.0, u), lerp(a.1, b.1, u), lerp(a.2, b.2, u));
        let ring: Spot = (now.spots[k].0.0, now.spots[k].0.1, now.spots[k].1);
        let (top, foot): (Spot, Spot) = ((side(84.0), 188.0, ROLL_R), (side(40.0), 262.0, ROLL_R));
        let home: Spot = (MID[k].0 + jolt.0, MID[k].1 + jolt.1, BALL_R);
        let hump = |u: f64| dmath::sin(dmath::PI * u);
        let part = |a: f64, b: f64| clamp01((t - a) / (b - a));
        let ease = |u: f64| u * u * (3.0 - 2.0 * u);
        // where it is, how high over the ground, and how strong its tail is
        let (p, z, tail) = if end {
            if t < w.back_ramp {
                let u = part(w.back_hop, w.back_ramp);
                (mix(ring, foot, u), 40.0 * hump(u), 0.0)
            } else if t < w.back_grow {
                (mix(foot, top, part(w.back_ramp, w.back_grow)), 0.0, 0.8)
            } else {
                (mix(top, home, ease(part(w.back_grow, w.back_full))), 0.0, 0.0)
            }
        } else if t < w.ramp {
            let u = part(w.open, w.ramp);
            let u = ease_out(u);
            (mix(home, top, u), if t > w.open { 26.0 * hump(u) } else { 0.0 }, 0.0)
        } else if t < w.hop {
            (mix(top, foot, dmath::pow(part(w.ramp, w.hop), 1.35)), 0.0, 1.0)
        } else if t < w.land {
            let u = part(w.hop, w.land);
            (mix(foot, ring, u), 44.0 * hump(u), 0.6)
        } else {
            // the canvas gives a ring of light where it landed
            let d = (t - w.land) / 0.3;
            if d < 1.0 {
                let r = 20.0 + 60.0 * d;
                let light = kit.light[k];
                paint(img, Area::round(ring.0, ring.1 + 14.0, r * 1.1, r * 0.66), |i, j| {
                    let (a, b) = ((f64::from(i) - ring.0) / r, (f64::from(j) - ring.1 - 14.0) / (r * 0.6));
                    let e = (a * a + b * b).sqrt();
                    ((e - 1.0).abs() < 0.10 && bayer(i, j) > d).then_some(light)
                });
            }
            return;
        };
        let (x, y, r) = p;
        if tail > 0.0 {
            // where it was at an earlier moment
            let was = |q: f64| -> Spot {
                if end {
                    return mix(foot, top, clamp01((q - w.back_ramp) / (w.back_grow - w.back_ramp)));
                }
                if q < w.ramp {
                    return mix((side(82.0), 166.0, 12.0), top, (1.0 - (w.ramp - q) / 0.2).max(0.0));
                }
                if q < w.hop {
                    return mix(top, foot, dmath::pow((q - w.ramp) / (w.hop - w.ramp), 1.35));
                }
                let u = (q - w.hop) / (w.land - w.hop);
                let a = mix(foot, ring, u);
                (a.0, a.1 - 44.0 * hump(u), a.2)
            };
            comet(kit, img, k, &was, t, tail);
            // sparks off the lights along the way
            let back = was(t - 0.05);
            let (ux, uy) = (back.0 - x, back.1 - y);
            for i in 0..26 {
                let f = |n: i64| rnd([(t * 30.0).round() as i64 * 2 + k as i64, i, n]);
                let sx = x + ux * f(0) * 1.6 + (f(1) - 0.5) * r * 2.5;
                let sy = y - z + uy * f(0) * 1.6 + r * 0.55 - f(2) * 26.0;
                dot(
                    img,
                    sx,
                    sy,
                    if f(3) > 0.5 { [255, 250, 236] } else { kit.light[k] },
                    f(3) > 0.6,
                );
            }
        }
        let big = r > 44.0;
        if big || z > 0.0 {
            // its shadow
            let sy = y + r * 0.92 + if big { 0.0 } else { 2.0 };
            let whole = seen && q > 0.99;
            change(img, Area::round(x, sy, r * 0.92, r * 0.26), |i, j, c| {
                let (a, b) = ((f64::from(i) - x) / (r * 0.92), (f64::from(j) - sy) / (r * 0.26));
                let on = a * a + b * b < 1.0 && (!(big && whole) || own(k, i, j));
                if on { mul(c, 0.45) } else { c }
            });
        }
        if hit > 0.02 {
            // it comes with a ring of light
            let u = 1.0 - hit;
            let far = r + 10.0 + 74.0 * u;
            let light = f3(kit.light[k]);
            change(img, Area::round(x, y, far + 6.0, far + 6.0), |i, j, c| {
                let (a, b) = (f64::from(i) - x, f64::from(j) - y);
                let d = ((a * a + b * b).sqrt() - far).abs();
                if d < 1.0 + 6.0 * hit && own(k, i, j) && bayer(i, j) < 0.25 + hit {
                    u3(std::array::from_fn(|n| lerp(f64::from(c[n]), light[n], 0.55)))
                } else {
                    c
                }
            });
        }
        if !big {
            glow(img, x, y - z, r * 1.55, mul(kit.tint[k], 0.45), 0.8, 6.0);
        }
        // one whole turn on the way, so it stands in the ring as it stood on the card
        let turned = if end {
            part(w.back_hop, w.back_grow)
        } else {
            part(w.ramp, w.land) - 1.0
        } * 360.0;
        let on_way = if end { t < w.back_grow } else { t > w.ramp };
        let spr = on_way
            .then(|| (now.turn)(k, r, if k == 0 { turned } else { -turned }))
            .flatten();
        let r = r * (1.0 + 0.05 * hit);
        // (on the way back it is the first moments' ball already, with nothing on it yet)
        // (what it has only on for the card shrinks away as it leaves)
        let (t, on) = if end {
            (t - w.dur, 1.0)
        } else {
            (t, 1.0 - (t - w.open) / 0.12)
        };
        let b = card.ball_picture(k, t, r, spr.as_deref(), on);
        let half = (b.w / 2) as f64;
        paste(
            img,
            &b,
            (x - half - 0.5).round() as i32,
            (y - z - half - 0.5).round() as i32,
        );
    }

    /// What is said about the fighters: teams and records, and `VS`. They leave as the card opens.
    fn said(&self, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, (t, open): (f64, f64), (dx, dy): (f64, f64)) {
        let g = card.grid();
        let out = 1.0 - if t > open { ease_out((t - open) / 0.16) } else { 0.0 };
        for (k, p) in self.plates.iter().enumerate() {
            let u = t - g.beat - 0.03 * k as f64;
            let Some(p) = p.as_ref().filter(|_| u >= 0.0) else {
                continue;
            };
            let u = back_out(clamp01(u / 0.16), 1.4) * out;
            let w = p.w as i32;
            let x = if k == 0 { SAFE.2 - w } else { SAFE.0 };
            let slid = (1.0 - u) * if k == 0 { 240.0 } else { -240.0 };
            let at = ((f64::from(x) + slid + dx).round() as i32, self.plate_y[k] + dy as i32);
            paste(img, p, at.0, at.1);
            if u == 1.0 {
                log.note(x, at.1, x + w, at.1 + p.h as i32, Kind::Label, "team and record");
            }
        }
        let u = t - g.title[1];
        let z = back_out(clamp01(u / 0.14), 2.2) * out;
        if u >= 0.0 && z > 0.25 {
            let (art, at) = &self.middle;
            let a = if (z - 1.0).abs() < 1e-9 {
                art.clone()
            } else {
                scaled(art, z, z)
            };
            let (x, y) = (at.0 + dx - a.w as f64 / 2.0, at.1 + dy - a.h as f64 / 2.0);
            paste(img, &a, x.round() as i32, y.round() as i32);
        }
    }
}

/// The light that stays behind a ball: where it was in the last moments, bright in the middle.
fn comet(kit: &Kit, img: &mut Rgb8, k: usize, was: &dyn Fn(f64) -> (f64, f64, f64), t: f64, strong: f64) {
    const N: i32 = 26;
    /// Where, how big, and how old.
    type Spot = (f64, f64, f64, f64);
    let spots: Vec<Spot> = (0..=N)
        .map(|j| {
            let (x, y, r) = was(t - 0.016 * f64::from(j));
            let old = f64::from(j) / f64::from(N);
            (x, y, r * (1.0 - 0.45 * old), old)
        })
        .collect();
    let ends = |f: &dyn Fn(&Spot) -> f64| {
        spots
            .iter()
            .map(f)
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let (xs, ys) = (ends(&|s| s.0), ends(&|s| s.1));
    let fade: Vec<(f64, f64)> = spots
        .iter()
        .map(|s| (dmath::pow(1.0 - s.3, 0.8), dmath::pow(1.0 - s.3, 0.9)))
        .collect();
    let light = f3(kit.light[k]);
    let core = f3(mixc(kit.light[k], [255, 250, 240], 0.45));
    let area = Area::new(xs.0 as i32 - 34, ys.0 as i32 - 34, xs.1 as i32 + 35, ys.1 as i32 + 35);
    change(img, area, |i, j, c| {
        let (mut a, mut b) = (0.0f64, 0.0f64);
        for (s, f) in spots.iter().zip(&fade) {
            let (dx, dy) = (f64::from(i) - s.0, f64::from(j) - s.1);
            let d2 = (dx * dx + dy * dy) / (s.2 * s.2);
            if d2 < 1.0 {
                a = a.max(f.0);
            }
            if d2 < 0.25 {
                b = b.max(f.1);
            }
        }
        if a <= 0.0 {
            return c;
        }
        let e = bayer(i, j) * 0.9;
        let a = clamp01((a * 6.0 + e).floor() / 6.0 * 0.75 * strong);
        let b = clamp01((b * 5.0 + e).floor() / 5.0 * 0.95 * strong);
        let c = f3(c);
        u3(std::array::from_fn(|n| {
            let v = lerp(c[n], c[n].max(light[n]), a);
            lerp(v, core[n], b)
        }))
    });
}
