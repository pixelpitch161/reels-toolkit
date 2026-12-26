//! ROUND OF APPLAUSE: it runs down in the corner nearest to us; the crowd claps, on the wrong beat, and then on the right one; and behind the far corner somebody
//! much bigger wakes up. Two cymbals as tall as the ring come in from both sides of the picture, stop, and shut on the enemy, whose instrument is pressed
//! into the brass; a giant finger turns the small one's key.

use bf_core::dmath::{self, PI};
use bf_picture::camera::Cam;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{AP, R_BALL as R};

use super::act::{Scene, lerp, screen, taps};
use super::foe::{shadow, sprite};
use super::monkey::{self, CORD, Eyes, FACE, FUR, Hands, Mouth, Pen, Pose, RED, RP, SKIN, Tail};
use super::show::{LATER, Round, Show, W2, ramp, ss};
use crate::fighters::drums::sound::windup::{FOOT_TAPS, LAST_TOKS};
use crate::fighters::shared::lay::{INK, Lay, P2, Rgb, WHITE};

/// How tall a giant plate is from its middle, how wide it looks, and turned more to us with the print in it.
const TALL: f64 = 100.0;
const WIDE: f64 = 30.0;
const PRINT: f64 = 47.0;
/// Pixels from the middle to a plate: as they follow, before they shut, shut, open again.
const FOLLOWS: f64 = 78.0;
const DRAWS: f64 = 108.0;
const SHUT: f64 = 13.0;
const OPEN: f64 = 98.0;
/// Out of the picture.
const AWAY: f64 = 330.0;
/// Seconds everything takes to go when it is broken off.
const FLEES: f64 = 0.4;
/// The giant's head: how many times as big as in [`giant`], and how far above the far corner its middle is.
const BIG: f64 = 1.3;
const OVER: f64 = 34.0;
/// The print in the brass: its hollow, its floor, the instrument, the light on its edge.
const PRESSED: [Rgb; 4] = [[140, 84, 18], [200, 138, 48], [112, 62, 12], [255, 232, 160]];

/// The one whose traces are to be seen at `t`.
fn seen(show: &Show, t: f64) -> Option<&Round> {
    Show::last(&show.rounds, t, |q| q.t).filter(|q| t < q.end + FLEES)
}

/// What is left of something giant after the end: 1 until then, then down to 0.
fn left(e: &Round, t: f64) -> f64 {
    1.0 - ss(0.0, FLEES, t - e.end)
}

// ------------------------------------------------------------------ the small one

/// Beats from the start of it.
fn beats(q: &Scene<'_>, e: &Round) -> f64 {
    (q.t - e.t) / q.show.beat
}

pub(super) fn pose(q: &Scene<'_>, e: &Round, pose: &mut Pose) {
    let (t, beat) = (q.t, q.show.beat);
    let b = beats(q, e);
    let awake = t >= e.wake;
    // its key: slower and slower, and it stands still; the finger turns it a click
    let long = e.down - e.t;
    let u = ramp(e.t, e.down, t);
    let turned = q.show.turned(e.t + long * (u - 0.5 * u * u));
    let click = 0.25 * ramp(e.finger.1 - 0.12, e.finger.1, t);
    pose.key = dmath::cos(2.0 * PI * (turned + click)).abs();
    pose.blur = false;
    let toward = ss(0.0, 0.6, u);
    let w = lerp(pose.way, (0.0, 1.0), toward);
    let n = dmath::hypot(w.0, w.1).max(1e-6);
    pose.way = if n < 0.1 { (0.0, 1.0) } else { (w.0 / n, w.1 / n) };
    if awake {
        // it is wide awake
        let v = t - e.wake;
        pose.eyes = Eyes::Big;
        pose.mouth = Mouth::Grin;
        pose.hat = Some(14.0 * dmath::sin(PI * ramp(0.0, 0.3, v)));
        let up = ss(0.0, 0.16, v);
        pose.hands = Hands::Apart {
            spread: 34.0 + 14.0 * dmath::sin(PI * ramp(0.0, 0.4, v)),
            reach: 4.0 - 6.0 * (1.0 - up),
        };
        pose.tail = taps(q.show.beats(t));
        return;
    }
    if u < 1.0 {
        // a clap that it does not finish
        let shut = ss(0.0, 0.35, u);
        let gap = 40.0 - 22.0 * shut + 10.0 * ss(0.5, 1.0, u);
        pose.hands = Hands::At {
            to: (pose.way.0 * 14.0, 8.0 * pose.way.1 - 4.0 + 20.0 * ss(0.55, 1.0, u)),
            gap,
            r: monkey::CYMBAL,
        };
        pose.eyes = if u < 0.5 { Eyes::Open } else { Eyes::Half };
        pose.mouth = Mouth::Flat;
        pose.tilt = 13.0 * ss(0.6, 1.0, u);
    } else {
        pose.hands = Hands::Down;
        pose.eyes = Eyes::Shut;
        pose.mouth = Mouth::Flat;
        pose.tilt = 13.0;
        pose.feet = [0.0; 2];
        pose.sits = 0.6;
    }
    // its tail taps on alone, and stops
    pose.tail = if b > LAST_TOKS[1] + 0.35 {
        Tail::Lies
    } else if b > LAST_TOKS[0] - 0.4 {
        let near = LAST_TOKS
            .iter()
            .map(|c| b - c)
            .filter(|u| *u >= 0.0)
            .fold(9.0, f64::min);
        let next = LAST_TOKS.iter().map(|c| c - b).filter(|u| *u > 0.0).fold(9.0, f64::min);
        let high = if b > LAST_TOKS[0] { 0.45 } else { 0.8 };
        Tail::Plays(if near < 0.14 {
            0.0
        } else {
            high * ramp(0.0, 0.25, next).min(ramp(0.14, 0.4, near))
        })
    } else {
        pose.tail
    };
    let (up, down) = e.eye;
    if t >= up && t < down {
        // one eye; no, no; like this: and, two, and
        pose.eyes = Eyes::One;
        let sits = 1.0 - ss(up, up + 0.12, t) * (1.0 - ss(down - 0.15, down, t));
        pose.tilt = 13.0 * sits;
        let no = ramp(6.9, 7.42, b);
        if no > 0.0 && no < 1.0 {
            let x = 0.85 * dmath::sin(4.0 * PI * no);
            pose.looks = Some((x, (1.0 - x * x).sqrt()));
        }
        let lifted = FOOT_TAPS
            .iter()
            .map(|c| c - b)
            .filter(|u| *u > 0.0 && *u < 0.42)
            .fold(9.0, f64::min);
        if lifted < 9.0 {
            pose.feet[1] = 9.0 * ramp(0.0, 0.1, lifted);
        }
    } else if t >= e.open && t < e.finger.0 + 0.3 * beat {
        // is it over?
        pose.eyes = Eyes::One;
    }
    if e.crash.is_some_and(|c| (0.0..0.5).contains(&(t - c.0))) {
        // the crash goes right through it
        let v = t - e.crash.map_or(t, |c| c.0);
        pose.hat = Some(16.0 * dmath::sin(PI * ramp(0.0, 0.4, v)));
        pose.eyes = Eyes::Big;
    }
}

// ------------------------------------------------------------------ the crowd

/// How the crowd's hands are at `t`: how far up, how far apart.
fn crowd(e: &Round, beat: f64, t: f64) -> Option<(f64, f64)> {
    if t >= e.end {
        return None;
    }
    let (mut up, mut near) = (0.0_f64, (9.0_f64, 9.0_f64));
    for &(c, _) in &e.crowd {
        up = up.max(ss(c - 0.9 * beat, c - 0.4 * beat, t) * (1.0 - ss(c + 0.7 * beat, c + 1.1 * beat, t)));
        if t >= c {
            near.0 = near.0.min(t - c);
        } else {
            near.1 = near.1.min(c - t);
        }
    }
    (up > 0.02).then(|| (up, ramp(0.05, 0.16, near.0).min(ramp(0.0, 0.09, near.1))))
}

/// Everybody's hands over the rows, above the ring and under it.
fn hands(cam: &Cam, e: &Round, beat: f64, t: f64) -> Option<Lay> {
    crowd(e, beat, t)?;
    const HANDS: [Rgb; 4] = [[232, 188, 144], [196, 142, 100], [146, 98, 68], [220, 176, 124]];
    let mid = screen(cam, [0.0, 0.0], 0.0);
    let mut l = Lay::frame();
    for (i, (x, y)) in (0..W as i32 / 28)
        .flat_map(|i| (0..H as i32 / 23).map(move |j| (i, j)))
        .enumerate()
    {
        // (a place of its own for everybody, the same on every frame)
        let r = |n: usize| ((i * 7919 + n * 104_729) % 9973) as f64 / 9973.0;
        let c = (28.0 * f64::from(x) + 22.0 * r(1), 23.0 * f64::from(y) + 13.0 * r(2));
        let (dx, dy) = ((c.0 - mid.0) / 192.0, (c.1 - mid.1) / 186.0);
        // not over the ring, not where the giant comes up, not over the names
        if dx * dx + dy * dy < 1.0 || (c.0 - mid.0).abs() < 96.0 && c.1 < mid.1 || c.1 > mid.1 && c.1 < 508.0 {
            continue;
        }
        let Some((up, apart)) = crowd(e, beat, t + 0.03 * (r(3) - 0.5)) else {
            continue;
        };
        let y = c.1 + 16.0 * (1.0 - up);
        let col = HANDS[(4.0 * r(4)) as usize % 4];
        let gap = 3.4 + 6.5 * apart;
        l.part(|l| {
            for sg in [-1.0, 1.0] {
                let lean = sg * (0.15 + 0.4 * apart);
                l.oval((c.0 + sg * gap, y), 3.6, 6.2 * up.max(0.3), lean, col);
            }
        });
        if apart < 0.15 && up > 0.6 {
            l.part(|l| {
                for sg in [-1.0, 0.0, 1.0] {
                    let (x, y) = (c.0 + sg * 5.0, y - 10.0 + 1.5 * f64::abs(sg));
                    l.line(&[(x, y), (x + 1.5 * sg, y - 3.0)], 1.0, WHITE);
                }
            });
        }
    }
    Some(l)
}

// ------------------------------------------------------------------ the giant

/// Its head, round `c`: `s` times 92 pixels wide; what its eyes look at, how they are, how far its hat is up.
pub(super) fn giant(l: &mut Lay, c: P2, s: f64, look: P2, eyes: Eyes, wide: f64, hat: f64) {
    let b = monkey::board(c, s, 0.0);
    monkey::part(l, b, s, |g: &mut Pen<'_>| {
        for sg in [-1.0, 1.0] {
            let x = sg * 52.0;
            g.oval(x, 0.0, 21.0, 21.0, 0.0, FUR[1]);
            g.oval(x, -1.0, 18.5, 18.5, 0.0, FUR[0]);
            g.oval(x + sg, 2.0, 10.5, 11.5, 0.0, FACE);
        }
    });
    monkey::part(l, b, s, |g| {
        g.oval(0.0, 0.0, 46.0, 40.0, 0.0, FUR[1]);
        g.oval(0.0, -2.0, 44.5, 37.5, 0.0, FUR[0]);
        g.oval(-14.0, -20.0, 18.0, 9.0, 0.0, FUR[2]);
        g.oval(0.0, 16.0, 36.0, 23.0, 0.0, FACE);
        for sg in [-1.0, 1.0] {
            let x = sg * 17.0;
            g.oval(x, -9.0, 18.0, 18.0, 0.0, FACE);
            if eyes == Eyes::Shut {
                g.oval(x, -9.0, 15.0, 15.0, 0.0, FUR[1]);
                g.line(&monkey::bez((x - 11.0, -8.0), (x, -1.0), (x + 11.0, -8.0), 8), 2.0, INK);
                continue;
            }
            g.oval(x, -9.0, 15.5, 15.5, 0.0, INK);
            g.oval(x, -9.0, 14.5, 14.5, 0.0, WHITE);
            let (px, py) = (x + 7.5 * look.0, -9.0 + 7.5 * look.1);
            let r = if eyes == Eyes::Big { 3.4 } else { 5.0 };
            g.oval(px, py, r, r, 0.0, INK);
            g.oval(px - 1.6, py - 1.8, 1.4, 1.4, 0.0, WHITE);
        }
        g.oval(-3.0, 6.0, 1.6, 1.2, 0.0, FUR[1]);
        g.oval(3.0, 6.0, 1.6, 1.2, 0.0, FUR[1]);
        // its teeth
        let h = 8.0 + 3.0 * wide;
        let (y0, y1) = (10.0 - 1.5 * wide, 10.0 - 1.5 * wide + 2.0 * h + 1.0 + 4.0 * wide);
        g.rect(-26.0, y0 - 1.0, 26.0, y1 + 1.0, INK);
        for (a, z) in [(y0, y0 + h), (y1 - h, y1)] {
            for i in 0..6 {
                let x = -24.0 + 8.0 * f64::from(i);
                g.rect(x + 0.5, a, x + 7.5, z, WHITE);
            }
        }
    });
    monkey::part(l, b, s, |g| {
        let (y, w, h) = (-31.0 - hat, 40.0, 30.0);
        g.rect(-w, y - h, w, y, RED[0]);
        g.oval(0.0, y, w, 9.0, 0.0, RED[0]);
        g.rect(0.45 * w, y - h, w, y + 2.0, RED[1]);
        let zig: Vec<P2> = (0..=8)
            .map(|i| {
                (
                    -w + 0.25 * w * f64::from(i),
                    y + if i % 2 == 1 { 4.0 } else { 10.0 - h },
                )
            })
            .collect();
        g.line(&zig, 3.0, CORD);
        g.line(&monkey::round((0.0, y), w, 9.0, 0.0, 0.0, 180.0, 20), 4.0, CORD);
        g.oval(0.0, y - h, w + 2.0, 11.0, 0.0, CORD);
        g.oval(0.0, y - h - 1.0, w - 2.0, 8.5, 0.0, SKIN);
    });
}

/// How far the giant is up behind the far corner (0 out of sight, 1).
fn risen(e: &Round, beat: f64, t: f64) -> f64 {
    let (a, b) = (e.rise.0, e.rise.1);
    if t < a {
        return 0.0;
    }
    let u = ramp(a, b, t);
    // it comes by jerks, as a toy does
    let n = 4.0;
    let step = (u * n).floor();
    let up = (step + ss(0.0, 0.55, u * n - step)) / n;
    up * (1.0 - ss(e.wake + 0.1 * beat, e.wake + 1.2 * beat, t)) * left(e, t)
}

/// The giant's head behind the ring.
fn behind(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let e = seen(show, t)?;
    let up = risen(e, show.beat, t);
    if up <= 0.0 {
        return None;
    }
    let cam = f.cam;
    let back = screen(cam, [-AP, -AP], 0.0);
    let mut c = (back.0, back.1 - OVER * BIG + 175.0 * (1.0 - up));
    let mid = plates(show, cam, e, t).map_or(screen(cam, f.fs[1 - show.k].p, R), |q| q.c);
    let (dx, dy) = (mid.0 - c.0, mid.1 - c.1);
    let n = dmath::hypot(dx, dy).max(1.0);
    let mut look = (0.9 * dx / n, 0.9 * dy / n);
    let (mut eyes, mut wide, mut hat) = (Eyes::Open, 0.0, 0.0);
    if t < e.rise.1 - 0.4 * show.beat {
        eyes = Eyes::Big;
        look = (0.0, 0.2);
    }
    if t >= e.lock {
        eyes = Eyes::Big;
    }
    if let Some((at, ..)) = e.crash.filter(|c| t >= c.0 - 0.06) {
        let u = t - at;
        eyes = if u < 0.45 { Eyes::Shut } else { Eyes::Open };
        wide = 1.0 - ss(0.3, 0.7, u);
        hat = 24.0 * dmath::sin(PI * ramp(0.0, 0.42, u));
        c.1 += 9.0 * dmath::exp(-u.max(0.0) / 0.09);
    }
    if t >= e.open {
        // it looks at what is in the brass; then at the small one, and what its finger does there
        look = if t < e.finger.0 { (-0.95, 0.35) } else { (0.0, 1.0) };
    }
    let mut l = Lay::round((c.0, c.1 - 10.0), 125.0, 125.0);
    giant(&mut l, c, BIG, look, eyes, wide, hat);
    // the ring stands in front of it
    let at = |x: f64, z: f64| screen(cam, [x, z], 0.0);
    let (a, b) = (at(-AP, AP), at(AP, -AP));
    l.hole(&[
        (a.0 - 60.0, a.1 + 47.0),
        a,
        back,
        b,
        (b.0 + 60.0, b.1 + 47.0),
        (b.0, 700.0),
        (a.0, 700.0),
    ]);
    Some(l)
}

/// The giant behind the ring, and the plates' shadows on the canvas.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    if let Some(l) = behind(show, f, t) {
        l.on(arr, 1.0);
    }
    if let Some(q) = seen(show, t).and_then(|e| plates(show, f.cam, e, t)) {
        for (sg, gap) in [(-1.0, q.gap[0]), (1.0, q.gap[1])] {
            shadow(arr, (q.c.0 + sg * gap, q.floor), 26.0, 8.0);
        }
    }
}

/// What of the giant is still to be seen once the posts and the ropes are drawn. The arena's light leaves it as dark as the rows it stands in: this is laid
/// on once more after that.
pub(super) fn before_all(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &Img<f32>) -> Option<Lay> {
    let mut l = behind(show, f, t)?;
    l.only_where(|x, y, c| {
        let q = arr.px(x, y);
        (0..3).all(|i| (f64::from(q[i]) - f64::from(c[i])).abs() < 1.5)
    });
    Some(l)
}

/// The two plates at a time: their middle on the screen, where the floor is under them, how far each is from the middle, how wide it looks (the left one,
/// the right one), how it leans.
struct Plates {
    c: P2,
    floor: f64,
    gap: [f64; 2],
    wide: [f64; 2],
    deg: f64,
    print: bool,
}

fn plates(show: &Show, cam: &Cam, e: &Round, t: f64) -> Option<Plates> {
    let beat = show.beat;
    if t < e.plates.0 || e.at.is_empty() {
        return None;
    }
    // where they mean to meet, from one report to the next
    let n = e.at.partition_point(|m| m.t <= t).max(1);
    let (a, b) = (e.at[n - 1], e.at.get(n).copied());
    let q: W2 = b.map_or(a.at, |b| {
        let u = ramp(a.t, b.t, t);
        [a.at[0] + (b.at[0] - a.at[0]) * u, a.at[1] + (b.at[1] - a.at[1]) * u]
    });
    let c = screen(cam, q, R);
    let floor = screen(cam, q, 0.0).1 + 4.0;
    let mut wide = [WIDE; 2];
    let (mut deg, mut print) = (6.0, false);
    let mut gap = AWAY + (FOLLOWS - AWAY) * ss(0.0, 1.0, ramp(e.plates.0, e.plates.1, t));
    gap += 3.0 * dmath::sin(2.0 * PI * show.beats(t)) * ramp(e.plates.1, e.plates.1 + beat, t);
    if t >= e.lock {
        // still; they draw apart a little; and
        let due = e.crash.map_or(e.lock + beat, |c| c.0);
        let sweep = ramp(due - 0.3 * beat, due, t);
        let draw = FOLLOWS + (DRAWS - FOLLOWS) * ss(0.35, 0.7, ramp(e.lock, due, t));
        gap = draw + (SHUT - draw) * sweep * sweep;
        wide = [WIDE - 12.0 * sweep * sweep; 2];
        deg = 6.0 * (1.0 - sweep);
    }
    let mut gap = [gap; 2];
    if let Some((at, _, full)) = e.crash.filter(|c| t >= c.0) {
        let u = t - at;
        gap = [SHUT + 4.0 * dmath::exp(-u / 0.25) * dmath::sin(60.0 * u).abs(); 2];
        if t >= e.open {
            // the right one goes, its hand has something to do; the left one shows what is in it
            let v = ramp(0.0, 0.45 * beat, t - e.open);
            let v2 = 1.0 - (1.0 - v) * (1.0 - v);
            let far = [OPEN.min(c.0 - 54.0).max(50.0), OPEN];
            let go = [
                ss(0.9, 1.9, (t - e.finger.0) / beat),
                ss(0.3, 0.75, (t - e.open) / beat),
            ];
            gap = [0, 1].map(|i| SHUT + (far[i] - SHUT) * v2 + (AWAY - far[i]) * go[i]);
            wide = [18.0 + (PRINT - 18.0) * ss(0.2, 1.0, v), 18.0 + (WIDE - 18.0) * v];
            deg = 6.0 * v;
            print = full;
        }
    }
    let gone = 1.0 - left(e, t);
    let gap = gap.map(|g| g + (AWAY - g) * gone);
    (gap[0].min(gap[1]) < AWAY - 1.0).then_some(Plates {
        c,
        floor,
        gap,
        wide,
        deg,
        print,
    })
}

/// A giant's arm from the side `sg` of the picture, its hand round what is at `c`.
fn arm(l: &mut Lay, c: P2, sg: f64) {
    let (x, y) = c;
    let out = 420.0;
    l.part(|l| {
        let p = |v: &[P2]| v.iter().map(|q| (x + sg * q.0, y + q.1)).collect::<Vec<P2>>();
        l.poly(
            &p(&[
                (out, -30.0),
                (30.0, -29.0),
                (7.0, -13.0),
                (7.0, 16.0),
                (30.0, 31.0),
                (out, 40.0),
            ]),
            FUR[1],
        );
        l.poly(
            &p(&[
                (out, -27.0),
                (30.0, -26.0),
                (9.0, -11.0),
                (9.0, 10.0),
                (30.0, 23.0),
                (out, 29.0),
            ]),
            FUR[0],
        );
        l.poly(&p(&[(out, -25.0), (34.0, -24.0), (34.0, -19.0), (out, -18.0)]), FUR[2]);
    });
    for i in 0..3 {
        let y = y - 14.0 + 14.0 * f64::from(i);
        l.part(|l| {
            l.oval((x + sg * 9.0, y), 12.0, 7.5, 0.0, [214, 164, 104]);
            l.oval((x + sg * 9.0, y - 1.0), 11.0, 6.3, 0.0, FACE);
        });
    }
}

/// The enemy's instrument, pressed into the brass round `c`.
fn print(l: &mut Lay, c: P2, rx: f64, ry: f64, spr: &Img<u8>) {
    l.oval(c, rx, ry, 0.0, PRESSED[0]);
    l.oval((c.0 + 1.5, c.1 + 2.0), rx - 2.0, ry - 2.5, 0.0, PRESSED[1]);
    let half = 0.5 * spr.w as f64;
    let on = |x: f64, y: f64| {
        let (u, v) = ((x - c.0) / (rx - 3.0), (y - c.1) / (ry - 4.0));
        let (sx, sy) = ((half + 0.94 * u * half).floor(), (half + 0.94 * v * half).floor());
        u * u + v * v < 1.0
            && sx >= 0.0
            && sy >= 0.0
            && sx < spr.w as f64
            && sy < spr.h as f64
            && spr.px(sx as usize, sy as usize)[3] > 0
    };
    for y in (c.1 - ry) as i32..=(c.1 + ry) as i32 {
        for x in (c.0 - rx) as i32..=(c.0 + rx) as i32 {
            let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            if on(fx, fy) {
                l.put(x, y, PRESSED[2]);
            } else if on(fx - 1.0, fy - 1.0) {
                l.put(x, y, PRESSED[3]);
            }
        }
    }
}

/// The plates with the arms that hold them.
fn brass(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, e: &Round, t: f64) -> Option<Lay> {
    let q = plates(show, f.cam, e, t)?;
    let mut l = Lay::frame();
    for (i, sg) in [-1.0, 1.0].into_iter().enumerate() {
        let c = (q.c.0 + sg * q.gap[i], q.c.1);
        let b = monkey::board(c, 1.0, 0.0);
        monkey::part(&mut l, b, 1.0, |g| {
            monkey::brass(g, (0.0, 0.0), q.wide[i], TALL, sg * q.deg)
        });
        if i == 0 && q.print {
            let foe = &f.fs[1 - show.k];
            let spr = sprite(p, 1 - show.k, foe, t, RP);
            let k = q.wide[0] / PRINT;
            print(&mut l, (c.0 + 8.0 * k, c.1), 27.0 * k, 35.0, &spr);
        }
        arm(&mut l, (c.0 + sg * 0.5 * q.wide[i], c.1 + 2.0), sg);
    }
    Some(l)
}

/// The giant's finger, that comes from the right and turns the small one's key.
fn finger(show: &Show, f: &FrameCtx<'_>, e: &Round, t: f64) -> Option<Lay> {
    let (a, b) = e.finger;
    let back = b + 1.0 * show.beat;
    if b >= LATER || t < a || t >= back {
        return None;
    }
    let me = &f.fs[show.k];
    let c = screen(f.cam, me.p, R);
    let far = (c.0 + 230.0, c.1 - 120.0);
    let over = (c.0 + 46.0, c.1 - 50.0);
    let on = (c.0 + 38.0, c.1 - 24.0);
    let mid = a + 0.62 * (b - a);
    let tip = if t < mid {
        lerp(far, over, ss(a, mid, t))
    } else if t < b {
        let u = ramp(mid, b, t);
        lerp(over, on, u * u)
    } else {
        lerp(on, far, ss(b + 0.15 * show.beat, back, t))
    };
    let tip = lerp(far, tip, left(e, t));
    let hand = (tip.0 + 62.0, tip.1 - 26.0);
    let mut l = Lay::frame();
    l.part(|l| {
        let end = (hand.0 + 230.0, hand.1 - 70.0);
        l.rod(end, hand, 38.0, 27.0, FUR[1]);
        l.rod((end.0, end.1 - 4.0), (hand.0, hand.1 - 3.0), 33.0, 23.0, FUR[0]);
        l.rod((end.0, end.1 - 24.0), (hand.0 + 6.0, hand.1 - 18.0), 5.0, 3.0, FUR[2]);
    });
    // three fingers rolled in, and the one that does it
    for (dx, dy) in [(8.0, 24.0), (-4.0, 18.0), (-13.0, 9.0)] {
        l.part(|l| {
            l.oval((hand.0 + dx, hand.1 + dy), 12.0, 9.5, 0.3, [214, 164, 104]);
            l.oval((hand.0 + dx - 1.0, hand.1 + dy - 1.5), 10.5, 8.0, 0.3, FACE);
        });
    }
    l.part(|l| {
        l.rod((hand.0 - 8.0, hand.1 - 6.0), tip, 12.0, 8.5, [214, 164, 104]);
        l.rod((hand.0 - 9.0, hand.1 - 8.0), (tip.0, tip.1 - 1.0), 10.0, 7.0, FACE);
        l.oval((tip.0 - 1.0, tip.1 - 4.0), 5.0, 2.6, -0.4, [255, 240, 214]);
    });
    Some(l)
}

/// Over everything: the crowd's hands, the star, the plates, the finger.
pub(super) fn over(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<Lay> {
    let mut out = Vec::new();
    let Some(e) = seen(show, t) else { return out };
    out.extend(hands(f.cam, e, show.beat, t));
    if let Some((at, q, _)) = e.crash.filter(|c| (0.0..0.4).contains(&(t - c.0))) {
        let u = t - at;
        let c = screen(f.cam, q, R);
        let mut l = Lay::frame();
        let k = 0.8 + 0.2 * ramp(0.0, 0.05, u);
        if u < 0.2 {
            let s = monkey::crash(c, 172.0 * k, 104.0 * k, 17, 0.05);
            l.part(|l| l.poly(&s, [255, 250, 214]));
            let s = monkey::crash(c, 128.0 * k, 78.0 * k, 17, 0.2);
            l.poly(&s, [255, 214, 80]);
        }
        let r = 158.0 * k + 170.0 * u;
        monkey::rays(&mut l, c, r, r + 44.0 * (1.0 - u / 0.4), 22, 0.1, 5.0, WHITE);
        out.push(l);
    }
    if e.crash.is_none_or(|c| t < c.0) && t >= e.lock && t < e.end {
        // they stop: three short lines to either side of the enemy
        if let Some(q) = plates(show, f.cam, e, t).filter(|_| t < e.lock + 0.6 * show.beat) {
            let mut l = Lay::round(q.c, 100.0, 80.0);
            l.part(|l| {
                for sg in [-1.0, 1.0] {
                    for y in [-46.0, 0.0, 46.0] {
                        let x = q.c.0 + sg * (q.gap[0] - WIDE - 5.0);
                        l.line(&[(x, q.c.1 + y), (x - sg * 11.0, q.c.1 + y)], 2.0, WHITE);
                    }
                }
            });
            out.push(l);
        }
    }
    out.extend(brass(p, show, f, e, t));
    out.extend(finger(show, f, e, t));
    out
}

/// The pixels of what is giant: in front of the HP rings.
pub(super) fn covers(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<usize> {
    let Some(e) = seen(show, t) else { return Vec::new() };
    let mut out = brass(p, show, f, e, t).map_or_else(Vec::new, |l| l.covers());
    if let Some(l) = finger(show, f, e, t) {
        out.extend(l.covers());
    }
    out
}

/// Whether a fighter's number is out of sight: the enemy's between the plates, its own behind them.
pub(super) fn hides(show: &Show, mine: bool, t: f64) -> bool {
    let Some(e) = show.round_at(t) else { return false };
    let Some((at, _, full)) = e.crash else { return false };
    let to = if mine { e.open } else { e.round.min(LATER) };
    (mine || full) && t >= at - 0.1 && t < to
}
