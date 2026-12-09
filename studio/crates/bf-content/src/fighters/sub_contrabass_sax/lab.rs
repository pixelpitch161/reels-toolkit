//! SUB-CONTRABASS SAX's try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::subsax`)
//! sends, drawn so each idea of its brainstorm page looks as it would in the app. A first pass: the looks proper
//! are the second page's job, once the mechanics are picked. It goes with the workbench when the picks are built.
//!
//! The floor is bright, so marks are dark lacquer, gold and blueprint blue with inked outlines, not added light.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::look::{KEYS, LACQUER, SubContrabassSaxLook};

/// How far back the try-outs' events are looked for, in seconds.
pub(super) const BACK: f64 = 9.0;
/// The red of a locked mark.
pub(super) const RED: V3 = [255.0, 84.0, 56.0];
/// Blueprint blue, and the white of its lines.
pub(super) const BLUE: V3 = [52.0, 96.0, 206.0];
pub(super) const CHALK: V3 = [236.0, 244.0, 255.0];
/// The violet of the octave drop.
const VIOLET: V3 = [150.0, 96.0, 232.0];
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

/// The fighter's events of the last `back` seconds and of the next `fwd`.
pub(super) fn around(p: &PictureCtx, k: usize, t: f64, back: f64, fwd: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t + fwd).max(i0);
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
    pub(super) big: bool,
}

impl SubContrabassSaxLook {
    /// How much bigger than a ball it is drawn at `t` (the biggest ball, the record breaker).
    pub(super) fn scale_at(&self, p: &PictureCtx, t: f64) -> f64 {
        let (mut base, mut s) = (1.0, 1.0);
        let mut top = 1.0;
        for e in recent(p, self.k, t, 1e9) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_size" => {
                    base = e.f(3);
                    s = base;
                }
                "record" => {
                    top = e.f(4);
                    s = base + (top - base) * bold::ease_out((age / 0.4).min(1.0));
                }
                "record_end" => s = base + (top - base) * (1.0 - bold::ease_out((age / 0.3).min(1.0))),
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
        let (len0, half, big) = (e0.f(7), e0.f(8), e0.i(9) == 1);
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
            (PI / 2.0 * over * over * over, len, foot, None)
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
            big,
        })
    }

    /// The try-outs' marks on the floor.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let me = c.fs[k].p;
        let th = c.fs[k].th;
        let beat = p.show.grid.beat;
        let lk = self.looks;
        let mut years: Option<(f64, f64, bool)> = None;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_front" if lk[0] == 0 => {
                    // a wavefront: a gold band inside its cone, the floor shaking behind it
                    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
                    let r = 0.15 + speed * age;
                    if r < reach {
                        let fade = 1.0 - (r / reach) * (r / reach);
                        floor::sector(ic, c, Family::Brass, x, z, r, fade, c.t, WARM, 1.6, ang, half);
                        if r > 0.8 {
                            floor::sector(
                                ic,
                                c,
                                Family::Quake,
                                x,
                                z,
                                r - 0.45,
                                fade * 0.7,
                                c.t,
                                DARKEN,
                                0.8,
                                ang,
                                half,
                            );
                        }
                    }
                }
                "crack" => {
                    // the open crack: the floor is dark along it
                    let (glow, open) = (e.f(5), e.f(6));
                    let left = glow + open - age;
                    if age > glow && left > 0.0 && !self.crack_gone(p, e, t) {
                        let k_in = (left / 0.4).min(1.0);
                        let n = (e.fields.len() - 6) / 2;
                        for i in 0..n {
                            let (x, z) = (e.f(7 + 2 * i), e.f(8 + 2 * i));
                            floor::shade(ic, c, x, z, 0.22, 0.5 * k_in);
                        }
                    }
                }
                "timber" if lk[1] == 0 => {
                    // where it fell: a scorched lane that fades
                    let (x, z, ang, len) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    if age < 1.2 {
                        let u = dir(ang);
                        let b = [x + u[0] * len, z + u[1] * len];
                        floor::lane(ic, c, [x, z], b, 0.7, DARKEN, 0.8 * (1.0 - age / 1.2));
                        for (n, lag) in [0.0, 0.1].into_iter().enumerate() {
                            let w = (age - lag) / 0.45;
                            if (0.0..1.0).contains(&w) {
                                let rr = 0.4 + 1.6 * bold::ease_out(w);
                                floor::band(
                                    ic,
                                    c,
                                    Family::Quake,
                                    b[0],
                                    b[1],
                                    rr,
                                    1.0 - w,
                                    c.t,
                                    WARM,
                                    1.4 - 0.4 * n as f64,
                                );
                            }
                        }
                    }
                }
                "fx_step" if lk[if e.f(6) > 1.4 { 5 } else { 2 }] == 0 => {
                    // a footfall: the floor jumps round the foot
                    let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
                    let u = age / 0.4;
                    if u < 1.0 {
                        let rr = reach * (0.35 + 0.65 * bold::ease_out(u));
                        floor::band(ic, c, Family::Quake, x, z, rr, 1.0 - u, c.t, WARM, 1.3);
                        floor::shade(ic, c, x, z, 0.5, 0.45 * (1.0 - u));
                    }
                }
                "octave" if age < 0.4 => {
                    let (ang, half, reach) = (e.f(5), e.f(6), e.f(7));
                    let u = age / 0.4;
                    let r = 0.6 + (reach - 0.6) * bold::ease_out(u);
                    floor::sector(
                        ic,
                        c,
                        Family::Air,
                        me[0],
                        me[1],
                        r,
                        1.0 - u,
                        c.t,
                        [0.5, 0.2, 1.3],
                        1.8,
                        ang,
                        half,
                    );
                }
                "far" if lk[4] == 0 => {
                    // 13 METRES: the floor rolls everywhere but round the sax
                    let (secs, r0) = (e.f(3), e.f(4));
                    if age < secs {
                        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
                        for i in 0..5 {
                            let r = r0 + 0.25 + ((c.t * 1.9 + f64::from(i) * 0.9) % 4.5);
                            floor::band(ic, c, Family::Quake, me[0], me[1], r, 0.85 * k_in, c.t, DARKEN, 1.2);
                        }
                        floor::ring(ic, c, me[0], me[1], r0, 0.07, WARM, 1.1 * k_in);
                        floor::disc(ic, c, me[0], me[1], r0, [0.35, 0.3, 0.12], 0.5 * k_in);
                    }
                }
                "patent" => {
                    // an outline of the patent drawing: a disc of blueprint paper
                    let (i, r, secs) = (e.i(3), e.f(6), e.f(7));
                    if age < secs {
                        let at = self.patent_at(p, e, i, t);
                        floor::disc(ic, c, at[0], at[1], r, PAPER, 0.85 * (age / 0.2).min(1.0));
                    }
                }
                "patent_built" if age < 0.5 => {
                    floor::shade(ic, c, e.f(4), e.f(5), 1.0, 0.6 * (1.0 - age / 0.5));
                }
                "years" => years = Some((e.t, e.f(3), false)),
                "years_lock" => {
                    if let Some(y) = &mut years {
                        y.2 = true;
                    }
                }
                "built" => {
                    years = None;
                    // it is built: the lane flashes and stays scorched for a moment
                    let (x, z, ang, half) = (e.f(3), e.f(4), e.f(5), e.f(7));
                    if age < 1.4 {
                        let u = dir(ang);
                        let b = [x + u[0] * 9.0, z + u[1] * 9.0];
                        if age < 0.18 {
                            floor::lane(ic, c, [x, z], b, half, WARM, 1.6);
                        } else {
                            floor::lane(ic, c, [x, z], b, half, DARKEN, 0.9 * (1.0 - age / 1.4));
                        }
                    }
                }
                _ => {}
            }
        }
        // 164 YEARS: the ring turns to blueprint paper with its grid, and the outline's lane is lit
        if let Some((t0, secs, locked)) = years
            && lk[6] <= 1
        {
            let age = t - t0;
            if age < secs + 0.05 {
                let k_in = (age / (1.2 * beat)).min(1.0);
                floor::disc(ic, c, 0.0, 0.0, 9.0, PAPER, 0.9 * k_in);
                for i in -3..=3 {
                    let s = f64::from(i) * 0.86;
                    floor::lane(ic, c, [s, -A], [s, A], 0.035, [0.5, 0.6, 0.75], 0.9 * k_in);
                    floor::lane(ic, c, [-A, s], [A, s], 0.035, [0.5, 0.6, 0.75], 0.9 * k_in);
                }
                let u = dir(th);
                let b = [me[0] + u[0] * 9.0, me[1] + u[1] * 9.0];
                let tint = if locked { [1.1, 0.5, 0.3] } else { [0.45, 0.55, 0.7] };
                floor::lane(ic, c, me, b, 1.0, tint, 0.55 * k_in);
            }
        }
        // TIMBER: the shadow of what is about to fall
        if let Some(fl) = self.fall(p, t, me, th)
            && fl.landed.is_none()
            && lk[1] == 0
        {
            let u = dir(fl.aim);
            let b = [fl.foot[0] + u[0] * fl.len, fl.foot[1] + u[1] * fl.len];
            let k_in = if fl.locked {
                0.95
            } else {
                0.5 * (fl.show / fl.len.max(1e-6))
            };
            floor::lane(ic, c, fl.foot, b, fl.half, DARKEN, k_in);
        }
        self.vis_canvas(p, ic, c);
    }

    /// Whether the crack of the event `e` was closed early by `t` (a fourth crack opened).
    fn crack_gone(&self, p: &PictureCtx, e: &Event, t: f64) -> bool {
        let id = e.i(3);
        recent(p, self.k, t, t - e.t + 1e-6).any(|x| x.kind == "crack_end" && x.i(3) == id)
    }

    /// Where outline `i` of the patent drawing placed by `e` is at `t`.
    fn patent_at(&self, p: &PictureCtx, e: &Event, i: i64, t: f64) -> [f64; 2] {
        let mut at = [e.f(4), e.f(5)];
        for x in recent(p, self.k, t, t - e.t + 1e-6) {
            if (x.kind == "patent_at" || x.kind == "patent_lock") && x.i(3) == i && x.t >= e.t {
                at = [x.f(4), x.f(5)];
            }
        }
        at
    }

    /// The try-outs' marks over the picture.
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let beat = p.show.grid.beat;
        let lk = self.looks;
        let rad = R * self.scale_at(p, t);
        let mouth = [pos[0] + rad * dmath::cos(th), pos[1] + rad * dmath::sin(th)];
        let mut years: Option<(f64, f64, bool)> = None;
        let mut hum_until = f64::NEG_INFINITY;
        let mut air: Option<(bool, f64, f64)> = None;
        let mut octave_on: Option<f64> = None;
        let mut record: Option<(f64, f64)> = None;

        for e in around(p, k, t, BACK, 1.2) {
            let age = t - e.t;
            if age < 0.0 {
                // a crack is on its run before its event: it grows toward where it will stop
                if e.kind == "crack" {
                    let run = e.f(4);
                    let w = 1.0 + age / run.max(1e-6);
                    if w > 0.0 {
                        self.crack_line(img, cam, e, w, 0.0, t);
                    }
                }
                continue;
            }
            match e.kind.as_str() {
                "fx_aim" => {
                    // the bell's cone while it creeps: two edges and the breath going in
                    let (half, secs, n) = (e.f(6), e.f(7), e.i(8));
                    let hold = secs + (n - 1).max(0) as f64 * 0.5 * beat;
                    if age < hold {
                        let u = (age / secs.max(1e-6)).min(1.0);
                        let a = if age < secs { 0.35 + 0.65 * u } else { 0.5 };
                        let reach = 1.2 + 2.4 * bold::ease_out(u);
                        for sg in [-1.0, 1.0] {
                            let d = dir(th + sg * half);
                            let q0 = bold::at(cam, mouth[0] + d[0] * 0.15, mouth[1] + d[1] * 0.15, 0.05);
                            let q1 = bold::at(cam, mouth[0] + d[0] * reach, mouth[1] + d[1] * reach, 0.05);
                            px::ink_line(img, q0, q1, 2.5, bold::GOLD, a);
                        }
                        if age < secs {
                            for i in 0..3 {
                                let r = 1.5 - ((age * 2.4 + f64::from(i) * 0.45) % 1.35);
                                let arc =
                                    world_arc(cam, mouth[0], mouth[1], 0.05, r, th - half * 0.8, th + half * 0.8, 10);
                                px::polyline(img, &arc, 1.5, bold::WHITE, 0.7 * u);
                            }
                        }
                    }
                }
                "fx_front" if lk[0] == 0 => {
                    // the wavefront itself: a thick gold arc with a dark one on its heels
                    let (x, z, ang, half, speed, reach) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
                    let r = 0.15 + speed * age;
                    if r < reach {
                        let u = r / reach;
                        let arc = world_arc(cam, x, z, 0.06, r, ang - half, ang + half, 18);
                        px::ink_polyline(img, &arc, 6.0 - 3.0 * u, bold::GOLD, 1.0 - u * u * u);
                        if r > 0.5 {
                            let back = world_arc(cam, x, z, 0.04, r - 0.28, ang - half * 0.92, ang + half * 0.92, 18);
                            px::polyline(img, &back, 3.0 - 1.5 * u, LACQUER, 0.8 * (1.0 - u));
                        }
                        if age < 0.12 {
                            let at = bold::at(cam, x, z, R);
                            px::ink_star(
                                img,
                                at,
                                12.0 + 60.0 * age,
                                5.0,
                                8,
                                e.t * 5.0,
                                bold::WHITE,
                                1.0 - age / 0.12,
                            );
                        }
                    }
                }
                "crack" => {
                    let (glow, open) = (e.f(5), e.f(6));
                    if age < glow + open && !self.crack_gone(p, e, t) {
                        let heat = if age < glow {
                            1.0
                        } else {
                            (1.0 - (age - glow) / 0.5).max(0.0)
                        };
                        self.crack_line(img, cam, e, 1.0, if age < glow { 1.0 + age / glow } else { heat }, t);
                        if age >= glow {
                            let u = (age - glow) / 0.4;
                            if u < 1.0 {
                                // it erupts: teeth of floor stand up all along it
                                let n = (e.fields.len() - 6) / 2;
                                for i in 0..n {
                                    let (x, z) = (e.f(7 + 2 * i), e.f(8 + 2 * i));
                                    let h = (0.5 + 0.5 * px::rnd(e.i(3) as u64, i as u64))
                                        * 1.1
                                        * dmath::sin(PI * u.min(1.0));
                                    let tooth = [
                                        bold::at(cam, x - 0.13, z, 0.0),
                                        bold::at(cam, x + 0.13, z, 0.0),
                                        bold::at(cam, x, z, h),
                                    ];
                                    px::ink_poly(img, &tooth, if i % 2 == 0 { LACQUER } else { bold::GOLD }, 1.0);
                                }
                                let mid = n / 2;
                                let at = bold::at(cam, e.f(7 + 2 * mid), e.f(8 + 2 * mid), 0.3);
                                px::chips(img, at, age - glow, 0.4, 12, 60.0, (e.t * 1000.0) as u64, LACQUER);
                            }
                        }
                    }
                }
                "timber" if age < 0.5 && lk[1] == 0 => {
                    // it lands: a flash at the bell's end and dust along its whole length
                    let (x, z, ang, len, hit) = (e.f(3), e.f(4), e.f(5), e.f(6), e.i(7) == 1);
                    let u = dir(ang);
                    let tip = bold::at(cam, x + u[0] * len, z + u[1] * len, 0.2);
                    let w = age / 0.5;
                    if w < 0.4 {
                        let size = if hit { 30.0 } else { 18.0 };
                        px::ink_star(img, tip, size + 80.0 * w, 12.0, 10, e.t * 7.0, bold::WHITE, 1.0);
                    }
                    for i in 0..5 {
                        let s = len * (0.15 + 0.2 * f64::from(i));
                        let q = bold::at(cam, x + u[0] * s, z + u[1] * s, 0.1);
                        px::chips(img, q, age, 0.5, 5, 40.0, (e.t * 1000.0) as u64 + i as u64, LACQUER);
                    }
                    px::chips(img, tip, age, 0.5, 10, 70.0, (e.t * 1000.0) as u64 + 9, KEYS);
                }
                "fx_step" if age < 0.3 && lk[if e.f(6) > 1.4 { 5 } else { 2 }] == 0 => {
                    let at = bold::at(cam, e.f(3), e.f(4), 0.05);
                    let big = e.f(6) > 1.4;
                    px::chips(
                        img,
                        at,
                        age,
                        0.3,
                        if big { 10 } else { 5 },
                        if big { 60.0 } else { 34.0 },
                        (e.t * 1000.0) as u64,
                        LACQUER,
                    );
                    if big {
                        let ring = world_ring(cam, e.f(3), e.f(4), 0.03, e.f(6) * bold::ease_out(age / 0.3));
                        px::ink_polyline(img, &ring, 3.5 * (1.0 - age / 0.3) + 0.5, bold::GOLD, 1.0 - age / 0.3);
                    }
                }
                "fx_air" => air = Some((e.i(3) == 1, e.t, e.f(4))),
                "shrug" if age < 0.25 => {
                    if let Some(d) = me {
                        let u = age / 0.25;
                        px::ink_ring(
                            img,
                            d.s,
                            d.rp * (1.1 + 0.5 * u),
                            3.0 * (1.0 - u) + 0.5,
                            bold::WHITE,
                            1.0 - u,
                        );
                        px::chips(img, d.s, age, 0.25, 5, 30.0, (e.t * 1000.0) as u64, KEYS);
                    }
                }
                "fx_hum" => hum_until = hum_until.max(e.t + e.f(3)),
                "hum_hit" if age < 0.3 && lk[3] == 0 => {
                    let at = bold::at(cam, e.f(3), e.f(4), 0.8);
                    px::ink_star(
                        img,
                        at,
                        12.0 + 50.0 * age,
                        5.0,
                        8,
                        e.t * 3.0,
                        bold::GOLD,
                        1.0 - age / 0.3,
                    );
                    px::chips(img, at, age, 0.3, 7, 34.0, (e.t * 1000.0) as u64, bold::GOLD);
                }
                "fx_octave" => {
                    // the cone of the octave drop: violet edges, and an 8 that sinks at its far end
                    let secs = e.f(3);
                    if age < secs {
                        let u = age / secs;
                        let half = 32.0_f64.to_radians();
                        for sg in [-1.0, 1.0] {
                            let d = dir(th + sg * half);
                            let q0 = bold::at(cam, mouth[0], mouth[1], 0.05);
                            let q1 = bold::at(cam, mouth[0] + d[0] * 4.6, mouth[1] + d[1] * 4.6, 0.05);
                            px::ink_line(img, q0, q1, 3.0, VIOLET, 0.4 + 0.6 * u);
                        }
                        let d = dir(th);
                        let q = bold::at(cam, mouth[0] + d[0] * 1.6, mouth[1] + d[1] * 1.6, 1.0 - 0.6 * u);
                        digits(img, q, "8", 26.0, 3.5, VIOLET, 1.0);
                    }
                }
                "octave" => {
                    if e.i(3) == 1 {
                        octave_on = Some(e.t + e.f(4));
                    }
                    if age < 0.35 {
                        let (ang, half, reach) = (e.f(5), e.f(6), e.f(7));
                        let r = 0.6 + (reach - 0.6) * bold::ease_out(age / 0.35);
                        let arc = world_arc(cam, pos[0], pos[1], 0.06, r, ang - half, ang + half, 16);
                        px::ink_polyline(img, &arc, 6.0, VIOLET, 1.0 - age / 0.35);
                    }
                }
                "far" if lk[4] == 0 => {
                    // the calm round the sax: a gold ring that pulses on the 8ths
                    let (secs, r0) = (e.f(3), e.f(4));
                    if age < secs {
                        let pulse = 1.0 - ((age / (0.5 * beat)).fract() / 0.5).min(1.0);
                        let ring = world_ring(cam, pos[0], pos[1], 0.03, r0);
                        px::ink_polyline(img, &ring, 2.5 + 2.5 * pulse, bold::GOLD, 1.0);
                        if let Some(o) = foe {
                            let q = f.fs[1 - k].p;
                            if dmath::hypot(q[0] - pos[0], q[1] - pos[1]) > r0 {
                                // out on the shaking floor: zigzags under the enemy
                                for i in 0..3 {
                                    let y = o.s.1 + o.rp * (0.9 + 0.3 * f64::from(i));
                                    let wob = 3.0 * dmath::sin(t * 40.0 + f64::from(i));
                                    let zig: Vec<(f64, f64)> = (0..=6)
                                        .map(|j| {
                                            let x = o.s.0 - o.rp + o.rp * 2.0 * f64::from(j) / 6.0 + wob;
                                            (x, y + if j % 2 == 0 { -3.0 } else { 3.0 })
                                        })
                                        .collect();
                                    px::ink_polyline(img, &zig, 2.0, LACQUER, 0.9);
                                }
                            }
                        }
                    }
                }
                "record" => record = Some((e.t, e.f(3))),
                "patent" => {
                    // one outline: a dashed circle that follows, inked in as its time runs out
                    let (i, r, secs) = (e.i(3), e.f(6), e.f(7));
                    if age < secs {
                        let at = self.patent_at(p, e, i, t);
                        let u = age / secs;
                        let locked =
                            recent(p, k, t, age + 1e-6).any(|x| x.kind == "patent_lock" && x.i(3) == i && x.t >= e.t);
                        let col = if locked { RED } else { CHALK };
                        for j in 0..12 {
                            let a0 = f64::from(j) * TAU / 12.0 + if locked { 0.0 } else { t * 1.5 };
                            let dash = world_arc(cam, at[0], at[1], 0.03, r, a0, a0 + TAU / 20.0, 4);
                            px::ink_polyline(img, &dash, 2.5, col, 1.0);
                        }
                        // the pen: a solid line round the rim, as far as the drawing has got
                        let inked = world_arc(cam, at[0], at[1], 0.03, r * 0.82, -PI / 2.0, -PI / 2.0 + TAU * u, 30);
                        px::ink_polyline(img, &inked, 3.0, BLUE, 1.0);
                        let inner = world_ring(cam, at[0], at[1], 0.03, r * 0.5);
                        px::polyline(img, &inner, 1.5, CHALK, 0.4 + 0.6 * u);
                        for (dx, dz) in [(1.0, 0.0), (0.0, 1.0)] {
                            let q0 = bold::at(cam, at[0] - dx * r * 1.15, at[1] - dz * r * 1.15, 0.03);
                            let q1 = bold::at(cam, at[0] + dx * r * 1.15, at[1] + dz * r * 1.15, 0.03);
                            px::line(img, q0, q1, 1.2, CHALK, 0.8);
                        }
                        if locked {
                            let mid = bold::at(cam, at[0], at[1], 0.03);
                            let half = r * bold::px_per_unit(cam, at[0], at[1], 0.03) * 0.62;
                            px::brackets(img, mid, half, 3.0, RED, 1.0);
                        }
                    }
                }
                "patent_built" if age < 0.4 => {
                    // built: a bell stands where the drawing was, for a moment
                    let (x, z) = (e.f(4), e.f(5));
                    let u = age / 0.4;
                    let at = bold::at(cam, x, z, 0.3);
                    let rp = bold::px_per_unit(cam, x, z, 0.3) * (0.7 + 0.3 * bold::ease_out(u));
                    px::ink_disc(img, at, rp, LACQUER, 1.0 - u * u);
                    px::ring(img, at, rp * 0.9, rp * 0.14, KEYS, 1.0 - u * u);
                    px::ink_star(
                        img,
                        at,
                        rp * (0.5 + 1.3 * u),
                        rp * 0.2,
                        10,
                        e.t * 3.0,
                        bold::WHITE,
                        (1.0 - u * 2.5).max(0.0),
                    );
                    px::chips(img, at, age, 0.4, 10, 60.0, (e.t * 1000.0) as u64, BLUE);
                }
                "years" => years = Some((e.t, e.f(3), false)),
                "years_lock" => {
                    if let Some(y) = &mut years {
                        y.2 = true;
                    }
                }
                "built" => {
                    years = None;
                    if age < 0.7 && lk[6] == 0 {
                        // 2010: the drawing is built all at once, the whole horn slamming down its lane
                        let (x, z, ang, hit, half) = (e.f(3), e.f(4), e.f(5), e.i(6) == 1, e.f(7));
                        let u = age / 0.7;
                        let d = dir(ang);
                        let n = [-d[1], d[0]];
                        let quad: Vec<(f64, f64)> = [(0.0, -1.0), (0.0, 1.0), (9.0, 1.0), (9.0, -1.0)]
                            .iter()
                            .map(|&(s, w)| {
                                let q = [
                                    x + d[0] * s + n[0] * w * half * 0.8,
                                    z + d[1] * s + n[1] * w * half * 0.8,
                                ];
                                let lim = A + 0.3;
                                bold::at(cam, q[0].clamp(-lim, lim), q[1].clamp(-lim, lim), 0.05)
                            })
                            .collect();
                        if u < 0.5 {
                            px::ink_poly(img, &quad, LACQUER, 1.0 - u * 2.0);
                        }
                        for i in 0..6 {
                            let s = 0.8 + 0.9 * f64::from(i);
                            let q = [x + d[0] * s, z + d[1] * s];
                            if q[0].abs() < A && q[1].abs() < A {
                                let at = bold::at(cam, q[0], q[1], 0.2);
                                px::chips(img, at, age, 0.7, 6, 60.0, (e.t * 1000.0) as u64 + i as u64, KEYS);
                            }
                        }
                        if let (true, Some(o)) = (hit, foe) {
                            px::ink_star(
                                img,
                                o.s,
                                30.0 + 90.0 * u,
                                14.0,
                                12,
                                e.t * 7.0,
                                bold::WHITE,
                                (1.0 - u * 2.0).max(0.0),
                            );
                        }
                        if let Some(dm) = me {
                            let c = plate_c(img, cam, [x, z], d, dm);
                            digits(
                                img,
                                c,
                                "2010",
                                40.0,
                                5.0,
                                bold::GOLD,
                                (1.0 - (u - 0.6).max(0.0) * 2.5).max(0.0),
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        // ---- 164 YEARS: the draughtsman's outline of the whole horn, and the years counting up
        if let Some((t0, secs, locked)) = years
            && lk[6] != 2
        {
            let age = t - t0;
            if age < secs + 0.05 {
                let col = if locked { RED } else { CHALK };
                let d = dir(th);
                let n = [-d[1], d[0]];
                let at =
                    |s: f64, w: f64| bold::at(cam, pos[0] + d[0] * s + n[0] * w, pos[1] + d[1] * s + n[1] * w, 0.04);
                // how far along the line `w` across the lane the ropes are
                let reach = |w: f64| {
                    let from = [pos[0] + n[0] * w, pos[1] + n[1] * w];
                    let mut far = 9.0_f64;
                    for ax in 0..2 {
                        if d[ax].abs() > 1e-6 {
                            let s = (A * d[ax].signum() - from[ax]) / d[ax];
                            far = far.min(s.max(0.0));
                        }
                    }
                    far
                };
                for w in [-1.0, 1.0] {
                    if lk[6] == 1 {
                        break;
                    }
                    px::ink_line(img, at(0.0, w), at(reach(w), w), 3.0, col, 1.0);
                    px::line(img, at(0.3, w * 0.45), at(reach(w * 0.45), w * 0.45), 1.5, col, 0.7);
                }
                // dimension ticks every unit, the way a drawing is measured
                for i in 1..9 {
                    if lk[6] == 1 {
                        break;
                    }
                    let s = f64::from(i);
                    let q = [pos[0] + d[0] * s, pos[1] + d[1] * s];
                    if q[0].abs() < A && q[1].abs() < A {
                        px::line(img, at(s, -1.0), at(s, -0.75), 2.0, col, 1.0);
                        px::line(img, at(s, 1.0), at(s, 0.75), 2.0, col, 1.0);
                    }
                }
                if let Some(dm) = me {
                    let year = 1846.0 + 164.0 * (age / secs).clamp(0.0, 1.0);
                    let c = plate_c(img, cam, pos, d, dm);
                    let plate = [
                        (c.0 - 74.0, c.1 - 30.0),
                        (c.0 + 74.0, c.1 - 30.0),
                        (c.0 + 74.0, c.1 + 30.0),
                        (c.0 - 74.0, c.1 + 30.0),
                    ];
                    px::ink_poly(img, &plate, BLUE, 0.95);
                    digits(
                        img,
                        c,
                        &format!("{}", year.floor() as i64),
                        36.0,
                        4.5,
                        if locked { bold::GOLD } else { CHALK },
                        1.0,
                    );
                }
            }
        }

        // ---- TIMBER: the tower, upright, falling, lying
        if lk[1] == 0
            && let Some(fl) = self.fall(p, t, pos, th)
        {
            let u = dir(fl.aim);
            let wide = if fl.big { 0.52 } else { 0.42 };
            if fl.landed.is_none() && fl.locked {
                // the locked lane: red corners where it will lie, closing in as it comes
                let n = [-u[1], u[0]];
                let at = |s: f64, w: f64| {
                    bold::at(
                        cam,
                        fl.foot[0] + u[0] * s + n[0] * w * fl.half,
                        fl.foot[1] + u[1] * s + n[1] * w * fl.half,
                        0.04,
                    )
                };
                let quad = [
                    at(0.2, -1.0),
                    at(fl.len, -1.0),
                    at(fl.len, 1.0),
                    at(0.2, 1.0),
                    at(0.2, -1.0),
                ];
                px::ink_polyline(img, &quad, 3.0, RED, 1.0);
                let blink = (fl.to_land * 14.0).sin() > 0.0;
                if blink {
                    px::ink_cross(img, at(fl.len * 0.6, 0.0), 9.0, 3.0, RED, 1.0);
                }
            }
            tower(img, cam, fl.base, u, fl.tilt, fl.show, R * 0.9, wide, 1.0);
        }

        // ---- long breath: the air it holds, a gauge round the ball
        if let (Some((filling, t0, secs)), Some(d)) = (air, me) {
            let u = ((t - t0) / secs.max(1e-6)).clamp(0.0, 1.0);
            let full = if filling { u } else { 1.0 - u };
            let r = d.rp * 1.32;
            px::arc(img, d.s, r, 5.0, -PI / 2.0, -PI / 2.0 + TAU, LACQUER, 0.55);
            if full > 0.01 {
                px::ink_arc(
                    img,
                    d.s,
                    r,
                    4.0,
                    -PI / 2.0,
                    -PI / 2.0 + TAU * full,
                    if filling { CHALK } else { bold::GOLD },
                    1.0,
                );
            }
        }

        // ---- the ropes hum: all four shake in a standing wave
        if t < hum_until && lk[3] == 0 {
            let a = ((hum_until - t) / 0.25).min(1.0);
            for (ax, sg) in [(0usize, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                let wave: Vec<(f64, f64)> = (0..=36)
                    .map(|i| {
                        let s = -A + 2.0 * A * f64::from(i) / 36.0;
                        let wob = 0.11 * dmath::sin(s * 3.4) * dmath::sin(t * 55.0);
                        let mut q = [0.0, 0.0];
                        q[ax] = sg * A;
                        q[1 - ax] = s;
                        bold::at(cam, q[0], q[1], 0.8 + wob)
                    })
                    .collect();
                px::ink_polyline(img, &wave, 2.5, bold::GOLD, a);
            }
        }

        // ---- OCTAVE DOWN on the enemy: the 8 with its dashed bracket under it, and notes that sink
        if let (Some(t_end), Some(o)) = (octave_on, foe)
            && t < t_end
        {
            let a = ((t_end - t) / 0.3).min(1.0);
            let y = o.s.1 + o.rp * 1.5;
            digits(img, (o.s.0 - o.rp * 1.15, y), "8", 20.0, 3.0, VIOLET, a);
            for i in 0..4 {
                let x0 = o.s.0 - o.rp * 0.6 + o.rp * 0.5 * f64::from(i);
                px::ink_line(img, (x0, y + 8.0), (x0 + o.rp * 0.28, y + 8.0), 2.5, VIOLET, a);
            }
            px::ink_line(
                img,
                (o.s.0 + o.rp * 1.3, y + 8.0),
                (o.s.0 + o.rp * 1.3, y - 6.0),
                2.5,
                VIOLET,
                a,
            );
            for i in 0..2 {
                let w = (t * 0.9 + 0.5 * f64::from(i)).fract();
                let q = (
                    o.s.0 + o.rp * (0.9 - 1.8 * f64::from(i)),
                    o.s.1 - o.rp * 1.4 + o.rp * 1.6 * w,
                );
                px::note(img, q, VIOLET, a * (1.0 - w));
            }
        }

        // ---- WORLD RECORD: the plaque over the record breaker (2.74 metres)
        if let (Some((t0, secs)), Some(d), 0) = (record, me, lk[5]) {
            let age = t - t0;
            if age < secs {
                let pop = bold::ease_out((age / 0.25).min(1.0)) * ((secs - age) / 0.2).min(1.0);
                let c = (d.s.0, d.s.1 - d.rp * 1.25 - 26.0);
                let (hw, hh) = (62.0 * pop, 22.0 * pop);
                let plate = [
                    (c.0 - hw, c.1 - hh),
                    (c.0 + hw, c.1 - hh),
                    (c.0 + hw, c.1 + hh),
                    (c.0 - hw, c.1 + hh),
                ];
                px::ink_poly(img, &plate, bold::GOLD, 1.0);
                if pop > 0.9 {
                    digits(img, (c.0 - 8.0, c.1), "2.74", 24.0, 3.0, LACQUER, 1.0);
                    let m = [
                        (c.0 + 38.0, c.1 + 12.0),
                        (c.0 + 38.0, c.1),
                        (c.0 + 44.0, c.1 + 6.0),
                        (c.0 + 50.0, c.1),
                        (c.0 + 50.0, c.1 + 12.0),
                    ];
                    px::polyline(img, &m, 2.5, LACQUER, 1.0);
                }
                for i in 0..4 {
                    let a0 = t * 2.0 + f64::from(i) * TAU / 4.0;
                    let q = (d.s.0 + d.rp * 1.3 * dmath::cos(a0), d.s.1 + d.rp * 1.1 * dmath::sin(a0));
                    px::glint(img, q, 6.0, bold::WHITE, 0.9);
                }
            }
        }
        self.vis_ink(p, img, f, drawn);
    }

    /// A crack's line: the share `w` of it (from the bell), hot when `heat` is above 0 (1 to 2 while it glows).
    fn crack_line(&self, img: &mut Pic, cam: &Cam, e: &Event, w: f64, heat: f64, t: f64) {
        let n = (e.fields.len() - 6) / 2;
        // its length so far, cut into short steps that zigzag across it
        let raw: Vec<[f64; 2]> = (0..n).map(|i| [e.f(7 + 2 * i), e.f(8 + 2 * i)]).collect();
        let total: f64 = raw
            .windows(2)
            .map(|q| dmath::hypot(q[1][0] - q[0][0], q[1][1] - q[0][1]))
            .sum();
        let upto = total * w.clamp(0.0, 1.0);
        let mut pts: Vec<(f64, f64)> = Vec::new();
        let (mut done, mut j) = (0.0, 0usize);
        for q in raw.windows(2) {
            let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
            let seg = dmath::hypot(dx, dz).max(1e-6);
            let steps = (seg / 0.16).ceil().max(1.0) as usize;
            for i in 0..steps {
                let along = seg * i as f64 / steps as f64;
                if done + along > upto {
                    break;
                }
                let side = if j == 0 {
                    0.0
                } else {
                    0.1 * if j % 2 == 0 { 1.0 } else { -1.0 }
                };
                let (x, z) = (
                    q[0][0] + dx / seg * along - dz / seg * side,
                    q[0][1] + dz / seg * along + dx / seg * side,
                );
                pts.push(bold::at(cam, x, z, 0.02));
                j += 1;
            }
            done += seg;
        }
        if w >= 1.0 {
            pts.push(bold::at(cam, raw[n - 1][0], raw[n - 1][1], 0.02));
        }
        if pts.len() < 2 {
            return;
        }
        px::ink_polyline(img, &pts, 5.0, LACQUER, 1.0);
        if heat > 0.0 {
            let pulse = if heat > 1.0 {
                0.6 + 0.4 * dmath::sin(t * 50.0).abs()
            } else {
                heat
            };
            px::polyline(img, &pts, 1.5 + 2.0 * (heat - 1.0).max(0.0), bold::GOLD, pulse);
        }
        if w < 1.0 {
            let head = pts[pts.len() - 1];
            px::ink_star(img, head, 9.0, 3.5, 6, t * 20.0, bold::WHITE, 1.0);
        }
    }
}
