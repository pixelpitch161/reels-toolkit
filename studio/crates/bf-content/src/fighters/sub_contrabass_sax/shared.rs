//! SUB-CONTRABASS SAX's picture: what its attacks' files share. The colours, the fighter's events round a frame,
//! seven-segment digits, the whole horn standing or lying (`tower`), the year plate's place, and where a fall of
//! TIMBER has got to.
//!
//! The floor is bright, so marks are dark lacquer, gold and blueprint blue with inked outlines, not added light.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{DrawnBall, Pic};
use bf_picture::ring::PictureCtx;

use super::look::{KEYS, LACQUER, SubContrabassSaxLook};

/// How far back its events are looked for, in seconds.
pub(super) const BACK: f64 = 9.0;
/// The red of a locked mark.
pub(super) const RED: V3 = [255.0, 84.0, 56.0];
/// Blueprint blue, and the white of its lines.
pub(super) const BLUE: V3 = [52.0, 96.0, 206.0];
pub(super) const CHALK: V3 = [236.0, 244.0, 255.0];
/// Light that darkens the floor, light that turns it to blueprint paper, and warm light.
pub(super) const DARKEN: V3 = [-0.55, -0.55, -0.45];
pub(super) const PAPER: V3 = [-0.62, -0.36, 0.2];
pub(super) const WARM: V3 = [1.3, 1.0, 0.35];

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

pub(super) fn dir(a: f64) -> [f64; 2] {
    [dmath::cos(a), dmath::sin(a)]
}

/// A flat arc of radius `r` round the ring-frame point `(x, z)` at height `y`, from angle `a0` to `a1`, on the
/// screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn world_arc(cam: &Cam, x: f64, z: f64, y: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

pub(super) fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64) -> Vec<(f64, f64)> {
    world_arc(cam, x, z, y, r, 0.0, TAU, 44)
}

/// The seven segments of a digit: top, top right, bottom right, bottom, bottom left, top left, middle.
fn segments(ch: char) -> [bool; 7] {
    let on = match ch {
        '0' => 0b0111111,
        '1' => 0b0000110,
        '2' => 0b1011011,
        '3' => 0b1001111,
        '4' => 0b1100110,
        '5' => 0b1101101,
        '6' => 0b1111101,
        '7' => 0b0000111,
        '8' => 0b1111111,
        '9' => 0b1101111,
        _ => 0,
    };
    std::array::from_fn(|i| on >> i & 1 == 1)
}

/// A number in seven-segment digits `h` pixels high, centred on `c` (a `.` is a point).
pub(super) fn digits(img: &mut Pic, c: (f64, f64), text: &str, h: f64, w: f64, col: V3, a: f64) {
    let dw = h * 0.52;
    let step = dw + h * 0.26;
    let n = text.chars().filter(|ch| *ch != '.').count() as f64;
    let dots = text.chars().filter(|ch| *ch == '.').count() as f64;
    let mut x = c.0 - (n * step + dots * h * 0.3 - h * 0.26) / 2.0;
    let (top, mid, bot) = (c.1 - h / 2.0, c.1, c.1 + h / 2.0);
    for ch in text.chars() {
        if ch == '.' {
            px::ink_disc(img, (x - h * 0.04, bot), w * 0.8, col, a);
            x += h * 0.3;
            continue;
        }
        let (l, r) = (x, x + dw);
        let segs = [
            ((l, top), (r, top)),
            ((r, top), (r, mid)),
            ((r, mid), (r, bot)),
            ((l, bot), (r, bot)),
            ((l, mid), (l, bot)),
            ((l, top), (l, mid)),
            ((l, mid), (r, mid)),
        ];
        for (seg, on) in segs.iter().zip(segments(ch)) {
            if on {
                px::ink_line(img, seg.0, seg.1, w, col, a);
            }
        }
        x += step;
    }
}

/// The tower: the whole horn standing on `base` (ring frame), `len` long, tipped `tilt` radians from upright
/// toward `u`, `wide` to either side.
#[allow(clippy::too_many_arguments)]
pub(super) fn tower(
    img: &mut Pic,
    cam: &Cam,
    base: [f64; 2],
    u: [f64; 2],
    tilt: f64,
    len: f64,
    y0: f64,
    wide: f64,
    al: f64,
) {
    if len < 0.08 {
        return;
    }
    let (sn, cs) = (dmath::sin(tilt), dmath::cos(tilt));
    // its width lies across its fall once it is down, and faces the camera while it stands (a horn falling
    // across the picture would otherwise be seen edge on)
    let o = bold::at(cam, base[0], base[1], 0.0);
    let ex = bold::at(cam, base[0] + 1.0, base[1], 0.0);
    let ez = bold::at(cam, base[0], base[1] + 1.0, 0.0);
    let (ay, by) = (ex.1 - o.1, ez.1 - o.1);
    let flat = dmath::hypot(ay, by).max(1e-9);
    let mut right = [by / flat, -ay / flat];
    let across = [-u[1], u[0]];
    if right[0] * across[0] + right[1] * across[1] < 0.0 {
        right = [-right[0], -right[1]];
    }
    let mix = [across[0] * sn + right[0] * cs, across[1] * sn + right[1] * cs];
    let len_n = dmath::hypot(mix[0], mix[1]).max(1e-9);
    let n = [mix[0] / len_n, mix[1] / len_n];
    let y0 = y0 * cs + 0.2 * sn;
    // the camera looks down from high up, so the upright horn is drawn half as tall again as it lies
    let tall = 1.0 + 0.5 * cs;
    // a point `s` along the horn, `side` across it and `up` off its back
    let at = |s: f64, side: f64, up: f64| {
        bold::at(
            cam,
            base[0] + u[0] * (sn * s - cs * up) + n[0] * side,
            base[1] + u[1] * (sn * s - cs * up) + n[1] * side,
            y0 + cs * s * tall + sn * up,
        )
    };
    let ppu = bold::px_per_unit(cam, base[0], base[1], y0);
    // the two tubes, side by side
    for side in [-1.0, 1.0] {
        let c = side * wide * 0.5;
        let quad = [
            at(0.0, c - wide * 0.46, 0.0),
            at(0.0, c + wide * 0.46, 0.0),
            at(len, c + wide * 0.46, 0.0),
            at(len, c - wide * 0.46, 0.0),
        ];
        px::ink_poly(img, &quad, LACQUER, al);
        px::line(
            img,
            at(0.1, c - wide * 0.2, 0.0),
            at(len * 0.96, c - wide * 0.2, 0.0),
            1.5,
            [86.0, 80.0, 104.0],
            0.9 * al,
        );
    }
    // the bow at the top, the keys down one tube, and the bell on its back near the top
    px::ink_disc(img, at(len, 0.0, 0.0), wide * 0.96 * ppu, LACQUER, al);
    px::arc(
        img,
        at(len, 0.0, 0.0),
        wide * 0.6 * ppu,
        2.0,
        PI,
        TAU,
        [86.0, 80.0, 104.0],
        0.9 * al,
    );
    for i in 1..=6 {
        let s = len * f64::from(i) / 7.5;
        px::ink_disc(img, at(s, wide * 0.5, 0.0), (0.11 * ppu).max(2.5), KEYS, al);
    }
    let bell = at(len * 0.8, 0.0, 0.42);
    let rb = (0.34 + 0.14 * (len / 2.9).min(1.3)) * ppu;
    px::ink_disc(img, bell, rb, LACQUER, al);
    px::ring(img, bell, rb * 0.92, (rb * 0.16).max(2.0), KEYS, al);
    px::disc(img, bell, rb * 0.55, [120.0, 84.0, 30.0], al);
}

/// Where the year's plate goes on the screen: beside the ball `dm` at `pos`, on the side away from the lane it
/// draws along `d`, so the plate never covers the lane.
pub(super) fn plate_c(img: &Pic, cam: &Cam, pos: [f64; 2], d: [f64; 2], dm: &DrawnBall) -> (f64, f64) {
    let (a, b) = (
        bold::at(cam, pos[0], pos[1], 0.0),
        bold::at(cam, pos[0] + d[0], pos[1] + d[1], 0.0),
    );
    let len = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    let (ux, uy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
    let (w, h) = img.size();
    let reach = dm.rp * 1.25 + 40.0 + 44.0 * ux.abs();
    (
        (dm.s.0 - ux * reach).clamp(84.0, w as f64 - 84.0),
        (dm.s.1 - uy * reach).clamp(90.0, h as f64 - 150.0),
    )
}

/// One fall at a frame's time: where it stands, its aim, how long the tower is, how far it has tipped, the lane
/// (its length and half-width), whether it has locked, and its age since the landing.
pub(super) struct Fall {
    pub(super) base: [f64; 2],
    pub(super) foot: [f64; 2],
    pub(super) aim: f64,
    pub(super) show: f64,
    pub(super) tilt: f64,
    pub(super) len: f64,
    pub(super) half: f64,
    pub(super) locked: bool,
    pub(super) to_land: f64,
    pub(super) landed: Option<f64>,
}

impl SubContrabassSaxLook {
    /// How much bigger than a ball it is drawn at `t` (the record breaker).
    pub(super) fn scale_at(&self, p: &PictureCtx, t: f64) -> f64 {
        let (mut s, mut top) = (1.0, 1.0);
        for e in recent(p, self.k, t, 1e9) {
            let age = t - e.t;
            match e.kind.as_str() {
                "record" => {
                    top = e.f(4);
                    s = 1.0 + (top - 1.0) * bold::ease_out((age / 0.4).min(1.0));
                }
                "record_end" => s = 1.0 + (top - 1.0) * (1.0 - bold::ease_out((age / 0.3).min(1.0))),
                _ => {}
            }
        }
        s
    }

    /// The fall under way at `t`, if any. `me` is where the ball is now and `th` its bell's aim.
    pub(super) fn fall(&self, p: &PictureCtx, t: f64, me: [f64; 2], th: f64) -> Option<Fall> {
        let mut out: Option<(&Event, Option<&Event>)> = None;
        for e in recent(p, self.k, t, 3.0) {
            match e.kind.as_str() {
                "fx_timber" => out = Some((e, None)),
                "timber_lock" => {
                    if let Some(o) = &mut out {
                        o.1 = Some(e);
                    }
                }
                "fx_timber_end" => out = None,
                _ => {}
            }
        }
        let (e0, lock) = out?;
        let age = t - e0.t;
        let (to_lock, to_land, to_up) = (e0.f(3), e0.f(5), e0.f(6));
        if age > to_up + 0.02 {
            return None;
        }
        let (len0, half) = (e0.f(7), e0.f(8));
        let (foot, aim, len) = match lock {
            Some(l) => ([l.f(3), l.f(4)], l.f(5), l.f(6)),
            None => (me, th, len0),
        };
        let rise = bold::ease_out((age / to_lock.max(1e-6)).min(1.0));
        // it starts to go over the moment it locks, slowly, then all at once
        let over = ((age - to_lock) / (to_land - to_lock).max(1e-6)).clamp(0.0, 1.0);
        let (tilt, show, base, landed) = if age < to_lock {
            (0.05 * dmath::sin(t * 9.0) * rise, len * rise, foot, None)
        } else if age < to_land {
            (PI / 2.0 * over * over, len, foot, None)
        } else {
            // it lies, and hauls itself to where the bell fell
            let u = dir(aim);
            let tip = [foot[0] + u[0] * len, foot[1] + u[1] * len];
            let left = dmath::hypot(tip[0] - me[0], tip[1] - me[1]);
            (PI / 2.0, left.min(len), me, Some(age - to_land))
        };
        Some(Fall {
            base,
            foot,
            aim,
            show,
            tilt,
            len,
            half,
            locked: lock.is_some(),
            to_land: to_land - age,
            landed,
        })
    }
}
