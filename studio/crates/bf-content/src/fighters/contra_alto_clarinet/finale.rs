//! The end of its fights. When it wins, a gold frame drops round it in the middle of the ring: EMPLOYEE OF THE MONTH, a
//! portrait at its desk with its mug and its plant. The plate under it says BASS CLARINET; a red pen strikes that out,
//! and somebody slaps a note on: CONTRA-WHAT? Then another, and another ([`NOTES`]): nobody at the office knows what it
//! is. When it loses, its silver tubes and bent paperclips fly, and a pink slip rocks down out of the air after them.
//!
//! And its note on the VS card, which says what players call it.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::draw::{
    Clip, INK, P2, PAPER_LIGHT, PAPER_SHADE, STAMP, STEEL, Sheet, W2, WHITE, edge, glint, lerp, line, mix, oval, px,
    rnd, shadow, ss, text_w,
};

/// Seconds from the end of the hit-stop to the frame's landing: the ring has just brought the winner to the middle.
pub(super) const LANDS: f64 = 1.75;
/// ... of which it falls this long.
pub(super) const FALLS: f64 = 0.32;
/// Seconds after the landing: the pen strikes out, the first note is slapped on, and the beats from one to the next.
pub(super) const STRIKE: f64 = 1.05;
const WRITE: f64 = 1.85;
const NEXT: f64 = 8.0;
/// Seconds a note must have before the frame goes up again.
const READ: f64 = 1.5;
/// What the notes say, one over the other.
const NOTES: [&str; 4] = ["CONTRA-WHAT?", "BARI SAX?", "NICE PLUMBING", "THE PAPERCLIP"];
/// Seconds the pink slip takes to come down, and how high it starts.
const DOWN: f64 = 2.4;
const HIGH: f64 = 4.4;

const GOLD: [V3; 4] = [
    [255.0, 240.0, 170.0],
    [240.0, 190.0, 74.0],
    [190.0, 128.0, 38.0],
    [116.0, 70.0, 24.0],
];
const WALL: V3 = [64.0, 86.0, 122.0];
const SLIP: V3 = [255.0, 176.0, 212.0];

/// The frame: its size, how far over its middle the winner sits, and the top of its desk (from the frame's top).
const WIDE: i64 = 184;
const TALL: i64 = 190;
const DROP: f64 = -6.0;
const DESK: i64 = 124;
/// The plate's middle over the frame's foot.
const PLATE: f64 = 24.0;
/// Where the slip comes down: in front of the winner, this far from the middle, this far to the side it burst on.
const FRONT: f64 = 1.72;
const ASIDE: f64 = 0.62;

/// The frame's picture, without the pen: a gold moulding, the title, the portrait's wall, the plate.
fn frame() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(WIDE as usize, TALL as usize, INK, 1.0);
        // the moulding: four steps of gold, lit from above
        for (i, t) in [
            (1, GOLD[2]),
            (2, GOLD[0]),
            (3, GOLD[1]),
            (5, GOLD[1]),
            (6, GOLD[2]),
            (7, GOLD[3]),
        ] {
            s.frame(i, i, WIDE - i, TALL - i, 2, t, 1.0);
        }
        // carved: a notch every few pixels
        for i in (10..WIDE - 9).step_by(6) {
            for y in [4, TALL - 6] {
                s.rect(i, y, i + 2, y + 2, GOLD[2], 1.0);
            }
        }
        for i in (10..TALL - 9).step_by(6) {
            for x in [4, WIDE - 6] {
                s.rect(x, i, x + 2, i + 2, GOLD[2], 1.0);
            }
        }
        // the title on its own board
        s.rect(9, 9, WIDE - 9, 47, [44.0, 30.0, 46.0], 1.0);
        s.text_mid("EMPLOYEE OF", 13, 2, GOLD[0], 1.0);
        s.text_mid("THE MONTH", 31, 2, GOLD[0], 1.0);
        // the wall behind the winner, a studio's backdrop: lighter in the middle, in steps
        let foot = TALL - 40;
        for y in 48..foot {
            for x in 9..WIDE - 9 {
                let d = dmath::hypot((x - WIDE / 2) as f64 / 84.0, (y - 96) as f64 / 56.0);
                let u = ((d * 5.0 + 0.5 * ((x + y) % 2) as f64).floor() / 5.0).min(1.0);
                s.set(x, y, mix([150.0, 178.0, 214.0], WALL, u), 1.0);
            }
        }
        desk(&mut s, foot);
        s.frame(9, 48, WIDE - 9, foot, 1, INK, 1.0);
        // the brass plate
        s.rect(9, foot, WIDE - 9, TALL - 9, [44.0, 30.0, 46.0], 1.0);
        s.rect(11, TALL - 36, WIDE - 11, TALL - 12, GOLD[1], 1.0);
        s.rect(11, TALL - 36, WIDE - 11, TALL - 34, GOLD[0], 1.0);
        s.rect(11, TALL - 14, WIDE - 11, TALL - 12, GOLD[2], 1.0);
        s.text_mid("BASS CLARINET", TALL - 31, 2, INK, 1.0);
        s
    })
}

/// The desk it sits at in the portrait, down to `foot`: its mug on the left, its plant on the right.
fn desk(s: &mut Sheet, foot: i64) {
    let wood: [V3; 4] = [
        [226.0, 168.0, 108.0],
        [186.0, 126.0, 78.0],
        [140.0, 88.0, 58.0],
        [96.0, 56.0, 44.0],
    ];
    s.rect(10, DESK, WIDE - 10, DESK + 1, INK, 1.0);
    s.rect(10, DESK + 1, WIDE - 10, DESK + 3, wood[0], 1.0);
    s.rect(10, DESK + 3, WIDE - 10, DESK + 9, wood[1], 1.0);
    s.rect(10, DESK + 9, WIDE - 10, DESK + 10, INK, 1.0);
    s.rect(10, DESK + 10, WIDE - 10, foot, wood[2], 1.0);
    for x in (22..WIDE - 12).step_by(27) {
        s.rect(x, DESK + 10, x + 1, foot, wood[3], 1.0);
    }
    // the mug: No. 1, of course
    let (x, y) = (24, DESK - 19);
    s.rect(x + 17, y + 4, x + 24, y + 15, INK, 1.0);
    s.rect(x + 18, y + 7, x + 21, y + 12, WALL, 1.0);
    s.rect(x - 1, y - 1, x + 19, y + 20, INK, 1.0);
    s.rect(x, y, x + 18, y + 19, PAPER_LIGHT, 1.0);
    s.rect(x + 14, y, x + 18, y + 19, PAPER_SHADE, 1.0);
    s.rect(x, y, x + 18, y + 2, [92.0, 58.0, 48.0], 1.0);
    s.text("#1", x + 3, y + 7, 1, STAMP, 1.0);
    // the plant: a pot, and leaves in three greens
    let (x, y) = (WIDE - 30, DESK - 13);
    let green: [V3; 3] = [[52.0, 128.0, 92.0], [84.0, 172.0, 104.0], [150.0, 220.0, 128.0]];
    for pass in 0..2 {
        for (i, (g, far)) in [(-2.5, 17.0), (-2.05, 24.0), (-1.57, 28.0), (-1.1, 24.0), (-0.65, 17.0)]
            .into_iter()
            .enumerate()
        {
            for j in 0..=(2 * far as i64) {
                let u = j as f64 / (2.0 * far);
                let c = (
                    x as f64 + far * u * dmath::cos(g),
                    y as f64 + far * u * dmath::sin(g) + 6.0 * u * u,
                );
                let w = 3.4 * dmath::sin(PI * (0.12 + 0.88 * u)) + if pass == 0 { 1.3 } else { 0.0 };
                let r = w.ceil() as i64;
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dmath::hypot(dx as f64, dy as f64) <= w {
                            let col = if pass == 0 {
                                INK
                            } else {
                                green[(i + usize::from(dx + dy < 0)) % 3]
                            };
                            s.set(c.0 as i64 + dx, c.1 as i64 + dy, col, 1.0);
                        }
                    }
                }
            }
        }
    }
    s.rect(x - 9, y - 1, x + 10, y + 5, INK, 1.0);
    s.rect(x - 7, y + 5, x + 8, y + 14, INK, 1.0);
    s.rect(x - 8, y, x + 9, y + 4, [232.0, 122.0, 82.0], 1.0);
    s.rect(x - 6, y + 5, x + 7, y + 13, [198.0, 92.0, 66.0], 1.0);
    s.rect(x + 3, y + 5, x + 7, y + 13, [150.0, 62.0, 56.0], 1.0);
}

/// Whether there is time for the frame between the end of the hit-stop and the glide home.
pub(super) fn has_time(t_hs: f64, t_glide: f64) -> bool {
    t_hs + LANDS + WRITE + READ <= t_glide - 0.45
}

/// When each note is slapped on.
pub(super) fn notes(t_hs: f64, t_glide: f64, beat: f64) -> impl Iterator<Item = f64> {
    (0..NOTES.len())
        .map(move |i| t_hs + LANDS + WRITE + NEXT * beat * i as f64)
        .take_while(move |t| t + READ <= t_glide - 0.45)
}

/// When the clips that were left on the floor have been swept up.
pub(super) fn swept(p: &PictureCtx) -> f64 {
    p.show.grid.t_glide - 0.5
}

/// Whether a splinter at `at` lies on the winner's portrait at `t`.
pub(super) fn on_portrait(p: &PictureCtx, cam: &Cam, k: usize, at: V3, t: f64) -> bool {
    let a = t - p.t_hs - LANDS;
    if a < 0.0 || hangs(p, t).is_none_or(|h| h.0 > 60.0) {
        return false;
    }
    let me = px(cam, p.fighter(k, t).p, R);
    let c: P2 = cam.wp(&[at])[0];
    dmath::hypot(c.0 - me.0, c.1 - me.1) < 42.0
}

/// How far up the frame hangs at `t`, in pixels, and how squashed it is; `None` while it is not there.
fn hangs(p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
    let a = t - p.t_hs - LANDS;
    let up = p.show.grid.t_glide - 0.45;
    if a < -FALLS || !has_time(p.t_hs, p.show.grid.t_glide) || t > up + 0.4 {
        return None;
    }
    if t > up {
        // it is pulled up again
        let u = (t - up) / 0.4;
        return Some((520.0 * u * u, 1.0 + 0.06 * u));
    }
    if a < 0.0 {
        let u = -a / FALLS;
        return Some((460.0 * u, 1.05));
    }
    // it lands, and hops once
    let hop = if a < 0.26 { 9.0 * dmath::sin(PI * a / 0.26) } else { 0.0 };
    let squash = if a < 0.1 { 1.0 - 0.1 * (1.0 - a / 0.1) } else { 1.0 };
    Some((hop, squash))
}

/// The gold frame behind the winner, and what the red pen does to its plate. Drawn when the ring is done, over ropes and
/// splinters, round the winner's own ball (`me`: its middle and radius).
pub(super) fn award(p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, me: Option<(P2, f64)>) {
    // the ball stays in front: its pixels are laid back
    let kept: Vec<(i64, i64, [f32; 3])> = me
        .map(|(c, r)| {
            let n = r.ceil() as i64 + 1;
            (-n..=n)
                .flat_map(|dy| (-n..=n).map(move |dx| (dx, dy)))
                .filter(|&(dx, dy)| dmath::hypot(dx as f64, dy as f64) <= r + 1.3)
                .map(|(dx, dy)| (c.0.round() as i64 + dx, c.1.round() as i64 + dy))
                .filter(|&(x, y)| x >= 0 && y >= 0 && x < arr.w as i64 && y < arr.h as i64)
                .map(|(x, y)| {
                    let q = arr.px(x as usize, y as usize);
                    (x, y, [q[0], q[1], q[2]])
                })
                .collect()
        })
        .unwrap_or_default();
    hang(p, arr, f, k);
    pen(p, arr, f, k);
    for (x, y, c) in kept {
        arr.px_mut(x as usize, y as usize)[..3].copy_from_slice(&c);
    }
}

/// The frame itself, its cords, its shadow and its dust.
fn hang(p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some((up, squash)) = hangs(p, t) else { return };
    let a = t - p.t_hs - LANDS;
    let me = px(f.cam, f.fs[k].p, R);
    let foot = me.1 + DROP + TALL as f64 / 2.0;
    let c = (me.0, foot - TALL as f64 * squash / 2.0 - up);
    // the shadow it throws on the canvas behind it
    if up < 120.0 {
        let k = 0.4 * (1.0 - up / 120.0);
        let half = WIDE as f64 / 2.0;
        shadow(arr, (c.0 + 3.0, foot + 1.0), half, 7.0, k);
    }
    // two cords it came down on
    if up > 0.5 {
        for s in [-1.0, 1.0] {
            let x = c.0 + s * 60.0;
            line(arr, (x, 0.0), (x, c.1 - TALL as f64 / 2.0), 3.0, INK, 1.0);
            line(arr, (x, 0.0), (x, c.1 - TALL as f64 / 2.0), 1.4, GOLD[1], 1.0);
        }
    }
    frame().draw(arr, c, (1.0, squash), 0.0, 1.0);
    if a >= 0.0 {
        // dust out from under it
        if a < 0.45 {
            let u = a / 0.45;
            for i in 0..12u64 {
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                let x = c.0 + s * (46.0 + 50.0 * rnd(i, 1) + 34.0 * u * rnd(i, 2));
                let r = 5.0 * (1.0 - u) + 1.0;
                oval(arr, (x, foot - 10.0 * u * rnd(i, 3)), r + 1.0, r, INK, 0.35 * (1.0 - u));
                oval(
                    arr,
                    (x, foot - 10.0 * u * rnd(i, 3)),
                    r,
                    r - 1.0,
                    [240.0, 232.0, 224.0],
                    1.0 - u,
                );
            }
        }
        // a glint runs over the gold now and then
        let g = (a / (4.0 * p.show.grid.beat)).fract() * 5.0;
        if g < 1.0 {
            let at = (c.0 - 82.0 + 164.0 * g, c.1 - TALL as f64 / 2.0 + 6.0);
            glint(arr, at, 9.0 * dmath::sin(PI * g), 1.0);
        }
    }
}

/// The red pen on the plate, and the note somebody clips under it.
fn pen(p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some((up, _)) = hangs(p, t) else { return };
    let a = t - p.t_hs - LANDS;
    if a < STRIKE {
        return;
    }
    let me = px(f.cam, f.fs[k].p, R);
    let plate = (me.0.round(), (me.1 + DROP + TALL as f64 / 2.0 - PLATE - up).round());
    // struck out, there and back
    let u = ((a - STRIKE) / 0.2).min(1.0);
    let (l, r) = (plate.0 - 80.0, plate.0 + 80.0);
    line(
        arr,
        (l, plate.1 + 2.0),
        (lerp(l, r, (u * 2.0).min(1.0)), plate.1 - 2.0),
        3.4,
        STAMP,
        1.0,
    );
    if u > 0.5 {
        line(
            arr,
            (r, plate.1 - 2.0),
            (lerp(r, l, u * 2.0 - 1.0), plate.1 + 3.0),
            2.6,
            STAMP,
            1.0,
        );
    }
    let g = &p.show.grid;
    let shown = notes(p.t_hs, g.t_glide, g.beat).take_while(|&tn| t >= tn);
    for (i, tn) in shown.enumerate() {
        note(arr, i, (plate.0 + 1.0, plate.1 + 27.0), t - tn);
    }
}

/// Note `i`, `a` seconds after it was slapped on at `c`: big, then as big as it is, held by a red clip.
fn note(arr: &mut Img<f32>, i: usize, c: P2, a: f64) {
    static S: OnceLock<[Sheet; NOTES.len()]> = OnceLock::new();
    let s = &S.get_or_init(|| {
        NOTES.map(|say| {
            let w = text_w(say, 2) + 28;
            let mut s = Sheet::new(w as usize, 26, PAPER_LIGHT, 1.0);
            s.frame(0, 0, w, 26, 1, INK, 1.0);
            s.rect(1, 23, w - 1, 25, PAPER_SHADE, 1.0);
            s.text(say, 21, 6, 2, STAMP, 1.0);
            s
        })
    })[i];
    // each a little askew, so the ones under it show
    let tilt = [-0.05, 0.045, -0.03, 0.025][i];
    let c = (c.0 + [0.0, 6.0, -3.0, 2.0][i], c.1 + [0.0, 3.0, 1.0, 4.0][i]);
    if a < 0.1 {
        let k = lerp(1.6, 1.0, a / 0.1);
        s.draw(arr, c, (k, k), tilt, 1.0);
        return;
    }
    s.lean(arr, c, tilt, 1.0);
    let half = s.size().0 as f64 / 2.0;
    let mut clip = Clip::new((c.0 - half + 11.0, c.1 - 7.0), 1.75, true);
    clip.len = 26.0;
    clip.wide = 12.0;
    clip.wire = 1.1;
    clip.draw(arr);
}

// ------------------------------------------------------------------ the pink slip

fn slip() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(78, 48, SLIP, 1.0);
        s.frame(0, 0, 78, 48, 1, INK, 1.0);
        s.rect(1, 1, 77, 12, [226.0, 96.0, 156.0], 1.0);
        s.text_mid("PINK SLIP", 3, 1, WHITE, 1.0);
        s.text_mid("FIRED", 17, 2, INK, 1.0);
        s.rect(8, 36, 40, 37, [170.0, 90.0, 130.0], 1.0);
        // somebody signed it
        for i in 0..26i64 {
            let y = 41 - (2.6 * dmath::sin(i as f64 * 1.3)).round() as i64;
            s.set(44 + i, y - 3, [70.0, 70.0, 160.0], 1.0);
        }
        s.rect(8, 41, 34, 42, [170.0, 90.0, 130.0], 1.0);
        s
    })
}

/// Where the slip is at `t`: its place on the floor, how high over it, how it leans, and whether it lies.
fn floats(p: &PictureCtx, k: usize, t: f64) -> Option<(W2, f64, f64, bool)> {
    let a = t - p.t_hs - 0.25;
    if a < 0.0 || t > p.show.grid.t_reassemble + 0.35 {
        return None;
    }
    let d = std::f64::consts::FRAC_1_SQRT_2;
    // out of the air over the burst ball, down to the front, where nothing hides it
    let ko = p.p_ko[k];
    let side = ((ko[0] - ko[1]) * d).clamp(-1.0, 1.0) * ASIDE;
    let to = [(FRONT + side) * d, (FRONT - side) * d];
    let u = (a / DOWN).min(1.0);
    let v = ss(0.0, 1.0, u);
    // it rocks from side to side, wide at first, and stalls at the ends
    let rock = dmath::sin(a * 4.4) * (1.0 - u) * 1.1;
    let q = [lerp(ko[0], to[0], v) + rock * d, lerp(ko[1], to[1], v) - rock * d];
    let h = HIGH * (1.0 - u) * (1.0 - 0.12 * dmath::cos(a * 8.8) * (1.0 - u));
    let lean = 0.42 * dmath::cos(a * 4.4) * (1.0 - u) - 0.12 * u;
    Some((q, h.max(0.0), lean, u >= 1.0))
}

/// The pink slip, coming down and lying there.
pub(super) fn draw_slip(p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let Some((q, h, lean, lies)) = floats(p, k, f.t) else {
        return;
    };
    let g = px(f.cam, q, 0.0);
    let c = px(f.cam, q, h);
    let a = 1.0 - ss(0.0, 0.35, f.t - p.show.grid.t_reassemble);
    let near = 1.0 - (h / HIGH).min(1.0);
    shadow(
        arr,
        (g.0 + 2.0, g.1 + 3.0),
        20.0 + 18.0 * near,
        9.0 + 8.0 * near,
        0.4 * near * a,
    );
    let flat = if lies {
        0.84
    } else {
        0.78 + 0.22 * dmath::cos(f.t * 8.8).abs()
    };
    let k = (1.0, flat);
    let s = slip();
    let (w, hh) = s.size();
    let back = super::draw::corners(c, w as f64, hh as f64 * flat, lean);
    edge(arr, &back, 1.6, INK, 0.5 * a);
    s.draw(arr, c, k, lean, a);
}

// ------------------------------------------------------------------ what it breaks into

/// Its parts, by kind: lengths of folded silver tube, bent paperclips, keys.
pub(super) const PARTS: [(&str, usize); 3] = [("tube", 5), ("clip", 7), ("key", 3)];

/// One of its parts, flying or lying: `pos` in the world, turned by `rot`.
pub(super) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) {
    let c: P2 = cam.wp(&[pos])[0];
    let k = (size / 0.1).clamp(0.7, 1.5);
    match kind {
        "clip" => {
            let mut clip = Clip::new(c, rot, (rot * 7.0).abs() % 2.0 < 0.9);
            clip.len = 25.0 * k.min(1.15);
            clip.wide = 11.0 * k.min(1.15);
            clip.wire = 1.05;
            clip.four = false;
            clip.mirror = rot > 0.0;
            clip.draw(arr);
        }
        "key" => {
            oval(arr, c, 4.4 * k, 3.6 * k, INK, 1.0);
            oval(arr, c, 3.2 * k, 2.5 * k, STEEL[1], 1.0);
            oval(arr, (c.0 - 1.0, c.1 - 1.0), 1.0, 0.8, WHITE, 1.0);
        }
        _ => {
            // a length of tube with its bow, end open
            let (dx, dy) = (9.0 * k * dmath::cos(rot), 6.0 * k * dmath::sin(rot));
            let (p, q) = ((c.0 - dx, c.1 - dy), (c.0 + dx, c.1 + dy));
            line(arr, p, q, 7.2, INK, 1.0);
            line(arr, p, q, 5.0, STEEL[2], 1.0);
            line(arr, (p.0 - 0.6, p.1 - 1.0), (q.0 - 0.6, q.1 - 1.0), 2.2, STEEL[0], 1.0);
            oval(arr, q, 2.4, 2.4, INK, 1.0);
        }
    }
}

// ------------------------------------------------------------------ the VS card

/// The note clipped to its panel of the VS card: what players call it. `side`: its panel (0 the top left one). The
/// picture and how solid each pixel of it is.
pub(super) fn aka(side: usize) -> (RgbF, Img<f64>) {
    let (w, h) = (bf_picture::config::W, bf_picture::config::H);
    let note = {
        let n = text_w("THE PAPERCLIP", 2) + 34;
        let mut s = Sheet::new(n as usize, 40, PAPER_LIGHT, 1.0);
        s.frame(0, 0, n, 40, 1, INK, 1.0);
        s.rect(1, 37, n - 1, 39, PAPER_SHADE, 1.0);
        s.text("AKA", 25, 6, 1, STAMP, 1.0);
        s.text("THE PAPERCLIP", 25, 17, 2, INK, 1.0);
        s
    };
    let (c, slope) = if side == 0 {
        ((214.0, 86.0), -0.06)
    } else {
        ((146.0, 533.0), -0.06)
    };
    let draw = |ground: f32| {
        let mut arr = Img::<f32>::new(w, h, 3);
        arr.data.fill(ground);
        note.lean(&mut arr, c, slope, 1.0);
        let mut clip = Clip::new((c.0 - note.size().0 as f64 / 2.0 + 13.0, c.1 - 4.0), 1.72, false);
        clip.len = 38.0;
        clip.wide = 17.0;
        clip.draw(&mut arr);
        arr
    };
    // drawn on black and on white: where the two are the same it is solid
    let (black, white) = (draw(0.0), draw(255.0));
    let mut pic: RgbF = Img::new(w, h, 3);
    let mut alpha: Img<f64> = Img::new(w, h, 1);
    for (i, a) in alpha.data.iter_mut().enumerate() {
        *a = 1.0 - f64::from(white.data[3 * i] - black.data[3 * i]) / 255.0;
        if *a > 0.0 {
            for ch in 0..3 {
                pic.data[3 * i + ch] = f64::from(black.data[3 * i + ch]) / *a;
            }
        }
    }
    (pic, alpha)
}
