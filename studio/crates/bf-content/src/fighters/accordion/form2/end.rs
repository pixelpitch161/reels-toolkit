//! The end. It has won: its arms close where he was, on nothing; it looks left, it looks right, it looks at us, comes
//! up to the glass and hugs the video with us in it. It has lost: it falls open, groans, pats the winner with one
//! limp board, and breathes out.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::super::when::{Bar, End, us};
use super::fold::Fold;
use super::kit::{P2, lerp, lerp_p, lerp2, px as place, rnd, ss};
use super::pose::{At, Hand, Scene};
use super::px::{self, INK, Layer, WHITE};

/// How far the boards are from the middle of the video: off it, holding on to its edges.
const OFF: f64 = 206.0;
const IN: f64 = 169.0;
/// And when they have clapped it shut.
const NARROW: f64 = 34.0;
/// How much bigger it is at the glass.
const NEAR: f64 = 1.25;

pub(super) fn clock(p: &PictureCtx) -> End {
    End::new(&p.show.grid, p.t_hs)
}

/// Whether the end is its own to show: it has won, or it has lost to somebody who doesn't show the K.O. in a way of
/// his own.
pub(super) fn own(p: &PictureCtx, k: usize) -> bool {
    p.t_ko.is_finite() && (p.win == k || !p.looks[p.win].takes_ko())
}

/// How far it has come up to the glass.
fn close(e: &End, t: f64) -> f64 {
    let (a, b) = e.comes();
    ss(a, b, t) * (1.0 - ss(e.leaves() + 0.2, e.away - 0.05, t))
}

/// Up and down again once, from `t0` on, for `d` seconds.
fn hop(t: f64, t0: f64, d: f64) -> f64 {
    let u = (t - t0) / d;
    if (0.0..1.0).contains(&u) {
        dmath::sin(PI * u)
    } else {
        0.0
    }
}

/// How much air is out of it after it has lost.
pub(super) fn sag(p: &PictureCtx, t: f64) -> f64 {
    let e = clock(p);
    let (a, b) = e.groans();
    let mut s = 0.3 * ss(p.t_hs + 0.2, a, t) + 0.7 * ss(a, b, t);
    for (t0, size) in e.breaths() {
        s -= 0.75 * size * ss(t0, t0 + 0.55, t) * (1.0 - ss(t0 + 0.6, t0 + 1.7, t));
    }
    for t0 in e.pats().into_iter().flatten() {
        s -= 0.12 * hop(t, t0 - 0.2, 0.5);
    }
    s * (1.0 - ss(e.away - 0.6, e.away, t))
}

/// The picture state of its own ball after it has won.
pub(super) fn state(p: &PictureCtx, st: &mut BallState, t: f64) {
    let e = clock(p);
    if t < e.away + 0.3 {
        // a step to the left, a step to the right
        if let Some([l, r]) = e.looks() {
            let x = 0.17
                * (r_ease(t, r) * 2.0 - r_ease(t, l) - r_ease(t, e.sees() - 0.1))
                * std::f64::consts::FRAC_1_SQRT_2;
            st.p = [st.p[0] + x, st.p[1] - x];
        }
        st.lift = st
            .lift
            .max(0.9 * hop(t, e.sees(), 0.34))
            .max(0.3 * hop(t, e.hugs_air() + 0.1, 0.25));
        let u = close(&e, t);
        st.scale *= 1.0 + NEAR * u;
        let to = 0.75 * u;
        st.p = [st.p[0] * (1.0 - u) + to, st.p[1] * (1.0 - u) + to];
        st.air_bias = st.air_bias.max(3.0 * u);
        // to one side, to the other, a bar each
        let sways = 0.13 * u * dmath::sin(PI * (t - e.grips()) / (4.0 * p.show.grid.beat));
        st.p = [st.p[0] + sways, st.p[1] - sways];
        // its cheek is on the glass when it hugs
        let h = hug(&e, p.show.grid.beat, t);
        if h > 0.0 {
            st.sx = Some(1.0 - 0.10 * h);
            st.sy = Some(1.0 + 0.09 * h);
        }
    }
}

/// The same after it has lost: it falls open where it stands, and is still there when everybody goes back to the
/// corners.
pub(super) fn beaten(p: &PictureCtx, k: usize, st: &mut BallState, t: f64) {
    let glide = p.show.grid.t_glide;
    st.vis = true;
    st.shattered = false;
    if t < glide + 0.15 {
        st.scale = 1.0;
        st.glow *= 0.3 * ss(glide - 0.12, glide + 0.15, t);
    }
    if t < glide {
        st.p = p.p_ko[k];
    }
}

/// How hard it squeezes the winner as it holds him, after it has lost (0 to 1).
pub(super) fn cuddle(p: &PictureCtx, t: f64) -> f64 {
    let e = clock(p);
    let beat = p.show.grid.beat;
    e.cuddles()
        .map(|t0| ss(t0, t0 + 0.5 * beat, t) * (1.0 - ss(t0 + us::SLIPS * beat, t0 + 2.4 * beat, t)))
        .fold(0.0, f64::max)
}

/// The winner in its arms: a squeeze goes through him too.
pub(super) fn cuddled(p: &PictureCtx, st: &mut BallState, t: f64) {
    let u = cuddle(p, t);
    if u > 0.0 {
        st.sx = Some(st.sx.unwrap_or(1.0) * (1.0 - 0.17 * u));
        st.sy = Some(st.sy.unwrap_or(1.0) * (1.0 + 0.13 * u));
    }
    // and like a piece of soap he slips up out of it, higher every time, and drops back into its arms
    let (e, beat) = (clock(p), p.show.grid.beat);
    let up = e
        .cuddles()
        .enumerate()
        .map(|(i, t0)| (0.8 + 0.5 * i as f64).min(2.0) * hop(t, t0 + us::SLIPS * beat, 1.5 * beat))
        .fold(0.0, f64::max);
    if up > 0.0 {
        st.lift = st.lift.max(up);
        st.air_bias = st.air_bias.max(0.6);
    }
}

fn r_ease(t: f64, t0: f64) -> f64 {
    ss(t0, t0 + 0.14, t)
}

/// How much it squeezes at `t` (0 to 1).
fn hug(e: &End, beat: f64, t: f64) -> f64 {
    e.bars()
        .find(|(t0, _)| (*t0..*t0 + 4.0 * beat).contains(&t))
        .map_or(0.0, |(t0, b)| match b {
            Bar::Hug(_) => in_out((t - t0) / beat),
            _ => 0.0,
        })
}

/// In for two beats, out for two.
fn in_out(b: f64) -> f64 {
    ss(0.0, 1.5, b) * (1.0 - ss(2.0, 3.6, b))
}

/// Where its hands are, and how it faces on the picture; and how far its arms sag.
pub(super) fn hands(s: &Scene<'_>, k: f64) -> ([Hand; 2], f64) {
    let (p, t) = (s.p, s.f.t);
    let e = clock(p);
    let th = PI / 4.0;
    let breath = dmath::sin(PI * t / (2.0 * s.beat));
    let hang = |wide: f64, ahead: f64, high: f64| super::body::hang(s, s.me, th, wide, ahead, high, k);
    let idle = hang(0.98 + 0.09 * breath, 0.34 + 0.05 * breath, 0.12);
    let was = s.pose.hands;
    if p.win == s.k {
        let beat = s.beat;
        let air = e.hugs_air();
        // open, shut on nothing, a rock to either side, open; open wide when it sees us
        let mut wide = lerp(1.4, 0.42, ss(air, air + 0.12, t));
        let again = e.looks().map_or(e.sees() - 0.3, |l| l[0] - 0.2);
        wide = lerp(wide, 1.05, ss(again, again + 0.25, t));
        wide = lerp(wide, 1.5, ss(e.sees(), e.sees() + 0.16, t));
        let high = 0.12 + 0.65 * ss(e.sees(), e.sees() + 0.16, t) * (1.0 - ss(e.comes().0, e.comes().1, t));
        let mut h = hang(wide, 0.62, high);
        let u = ss(p.t_hs - 0.05, air, t);
        h = std::array::from_fn(|i| glide(was[i], h[i], u));
        // out, over the edges of the picture
        let out = ss(e.comes().1 - 0.35, e.comes().1 + 0.05, t) * (1.0 - ss(e.leaves(), e.leaves() + 0.4, t));
        if out > 0.0 {
            let x = std::f64::consts::FRAC_1_SQRT_2 * 7.0;
            for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
                let far = Hand {
                    at: At {
                        p: [s.me[0] + side * x, s.me[1] - side * x],
                        z: 0.5,
                    },
                    a: 0.0,
                };
                h[i] = glide(h[i], far, out);
            }
        }
        let back = ss(e.leaves() + 0.4, e.away, t);
        let rock = 0.05 * dmath::sin(TAU * t / (2.0 * beat));
        for x in &mut h {
            x.a += rock * (1.0 - out);
        }
        return (std::array::from_fn(|i| glide(h[i], idle[i], back)), 3.0);
    }
    if t > e.away {
        return (idle, 6.0);
    }
    // its boards drop, one, two, flat on their backs, and its bellows lie open between them
    let u2 = |x: f64, y: f64| {
        let r = std::f64::consts::FRAC_1_SQRT_2;
        [s.me[0] + r * (x + y), s.me[1] + r * (y - x)]
    };
    let gasp: f64 = e
        .breaths()
        .map(|(t0, size)| size * ss(t0, t0 + 0.5, t) * (1.0 - ss(t0 + 0.6, t0 + 1.7, t)))
        .sum();
    let pats = e.pats();
    // (the hand on the winner's side)
    let him = place(s.cam(), s.foe, R);
    let me = place(s.cam(), s.me, R);
    let one = usize::from(him.0 > me.0);
    // it still wants to be held: with the second breath its arms creep round the winner, and stay there
    let creeps: Vec<f64> = e.breaths().map(|b| b.0).collect();
    let holds = match creeps[..] {
        [_, a, _, ..] => ss(a - 0.9, a + 0.3, t) * (1.0 - ss(e.away - 0.9, e.away - 0.3, t)),
        _ => 0.0,
    };
    let to = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
    let far = dmath::hypot(to[0], to[1]).max(0.05);
    let round = super::body::hang(
        s,
        s.me,
        dmath::atan2(to[1], to[0]),
        0.92 - 0.2 * gasp - 0.22 * cuddle(p, t),
        far + 0.05,
        0.15 + 0.2 * gasp,
        k,
    );
    let h: [Hand; 2] = std::array::from_fn(|i| {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let lies = Hand {
            at: At {
                p: u2(side * (1.75 + 0.2 * gasp), 0.45),
                z: -0.1,
            },
            a: side * 1.28,
        };
        let fell = e.drops()[i];
        let u = ((t - fell + 0.28) / 0.28).clamp(0.0, 1.0);
        let mut h = glide(was[i], lies, u * u);
        h.at.z += 0.35 * hop(t, fell, 0.16);
        if holds > 0.0 {
            h = glide(h, round[i], holds);
            h.at.z += 0.5 * dmath::sin(PI * holds);
        }
        if let (true, Some(p)) = (i == one, pats) {
            // up it comes, there, there, and down again
            let up = ss(p[0] - 0.75, p[0] - 0.1, t) * (1.0 - ss(p[1] + 0.25, p[1] + 0.9, t));
            let tap = p.iter().map(|q| hop(t, *q, 0.34)).fold(0.0, f64::max);
            let on = Hand {
                at: At {
                    p: [s.foe[0] - 0.1, s.foe[1] - 0.1],
                    z: 1.8 + 0.6 * tap,
                },
                a: side * 1.35,
            };
            h = glide(h, on, up);
            h.at.z += 0.8 * dmath::sin(PI * up);
        }
        h
    });
    let back = ss(e.away - 0.55, e.away, t);
    (
        std::array::from_fn(|i| glide(h[i], idle[i], back)),
        9.0 * (1.0 - back) + 4.0,
    )
}

pub(super) fn glide(a: Hand, b: Hand, u: f64) -> Hand {
    Hand {
        at: At {
            p: lerp2(a.at.p, b.at.p, u),
            z: lerp(a.at.z, b.at.z, u),
        },
        a: a.a + bf_core::py::wrap_pi(b.a - a.a) * u,
    }
}

/// Over the finished picture: it hugs us.
pub(super) fn over(s: &Scene<'_>, img: &mut Img<u8>, drawn: &[DrawnBall]) {
    let (p, t, beat) = (s.p, s.f.t, s.beat);
    if p.win != s.k || !own(p, s.k) {
        return;
    }
    let e = clock(p);
    let (a, z) = (e.grips(), e.leaves());
    if t < a - 0.35 || t > z + 0.4 {
        return;
    }
    let mut half = lerp(OFF, IN, ss(a - 0.3, a, t));
    let now = e.bars().find(|(t0, _)| (*t0..*t0 + 4.0 * beat).contains(&t));
    let mut mid = 0.5 * W as f64;
    let mut stroke = None;
    let mut pat = None;
    let mut dolls = None;
    match now {
        Some((t0, Bar::Hug(w))) => half = lerp(IN, 0.5 * W as f64 * w, in_out((t - t0) / beat)),
        Some((t0, Bar::Stroke)) => {
            let b = (t - t0) / beat;
            half = lerp(IN, OFF, ss(0.0, 0.5, b) * (1.0 - ss(3.4, 4.0, b)));
            stroke = Some(b);
        }
        Some((t0, Bar::Rock)) => {
            // from side to side, two beats each way and back
            let b = (t - t0) / beat;
            let u = ss(0.0, 0.6, b) * (1.0 - ss(3.4, 4.0, b));
            half = lerp(IN, 152.0, u);
            mid += 15.0 * u * dmath::sin(PI * b);
        }
        Some((t0, Bar::Pat)) => {
            let b = (t - t0) / beat;
            // (the whole video gives a little)
            let jolt: f64 = us::PATS
                .iter()
                .map(|x| if b < *x { 0.0 } else { dmath::exp(-(b - x) / 0.22) })
                .sum();
            half = IN - 9.0 * jolt;
            mid -= 8.0 * jolt;
            pat = Some(b);
        }
        Some((t0, Bar::Dolls)) => {
            let b = (t - t0) / beat;
            let shut = |a: f64, z: f64| {
                let u = ((b - a) / (z - a)).clamp(0.0, 1.0);
                u * u
            };
            half = lerp(IN, NARROW, shut(0.45, us::SHUT));
            if b >= us::SHUT {
                half = lerp(NARROW, IN, ss(us::SHUT, us::SHUT + 0.5, b));
                half = lerp(half, NARROW, shut(us::BACK - 0.45, us::BACK));
                half = lerp(half, IN, ss(us::BACK, 3.98, b));
            }
            if (us::SHUT..us::BACK).contains(&b) {
                dolls = Some(b);
            }
        }
        None => {}
    }
    half = lerp(half, OFF, ss(z, z + 0.35, t));
    if let Some(b) = dolls {
        row_of_us(img, b, s.me_px().1);
    }
    let src = img.data.clone();
    if half < OFF - 1.0 {
        let fold = Fold::new(half, mid);
        // the keys that its solo plays
        let last = p.solo_t.iter().rposition(|&x| x <= t);
        let age = last.map_or(9.0, |i| t - p.solo_t[i]);
        let note = last.unwrap_or(0) as u64;
        let on = 1.0 - ss(0.2, 0.42, age);
        fold.lay(img, |side, i| {
            let i = if side == 0 { i / 3 } else { i };
            let hit = 8 + (rnd(77 + side as u64, note) * 11.0) as i64;
            if i == hit { on } else { 0.0 }
        });
        // it is on this side of the glass
        let c = img.c;
        for d in drawn.iter().filter(|d| d.k == s.k && dolls.is_none()) {
            let r = 1.04 * d.rp;
            let dx = (fold.x(d.s.0) - d.s.0).round() as i64;
            let n = r.ceil() as i64;
            for y in -n..=n {
                for x in -n..=n {
                    let (px, py) = (d.s.0.round() as i64 + x, d.s.1.round() as i64 + y);
                    if dmath::hypot(x as f64, y as f64) > r || px < 0 || py < 0 || px >= W as i64 || py >= H as i64 {
                        continue;
                    }
                    let to = px + dx;
                    if to < 0 || to >= W as i64 {
                        continue;
                    }
                    let (i, j) = ((py as usize * W + px as usize) * c, (py as usize * W + to as usize) * c);
                    img.data[j..j + 3].copy_from_slice(&src[i..i + 3]);
                }
            }
        }
    }
    if let Some(b) = stroke {
        smooths(img, b);
    }
    if let Some(b) = pat {
        pats_us(img, b);
    }
}

/// The video as a row of paper dolls: three of its middle, the one in the middle turned round, cut out from the top
/// and from the bottom down to their arms (at `y`), so that they hold hands. They kick.
fn row_of_us(img: &mut Img<u8>, b: f64, y: f64) {
    const N: usize = 3;
    let src = img.data.clone();
    let (c, wide) = (img.c, W / N);
    // one or the other jumps
    let kick = us::KICKS
        .iter()
        .enumerate()
        .map(|(i, x)| (i, (b - x) / 0.48))
        .find(|(_, u)| (0.0..1.0).contains(u))
        .map_or((0, 0.0), |(i, u)| (i % 2, 11.0 * dmath::sin(PI * u)));
    for x in 0..W {
        let (doll, u) = (x / wide, x % wide);
        let from = (N / 2) * wide + if doll % 2 == 1 { wide - 1 - u } else { u };
        let up = if doll % 2 == kick.0 { kick.1 } else { 0.0 };
        let edge = u.min(wide - 1 - u) as f64;
        // (the first and the last one are cut on their inner side only)
        let edge = if x < wide / 2 || x >= W - wide / 2 { 99.0 } else { edge };
        for yy in 0..H {
            let sy = yy as f64 + up;
            let arms = (sy - y).abs() - 30.0;
            let gap = if arms > 0.0 { (3.0 + 0.09 * arms).min(13.0) } else { 0.0 };
            let i = (yy * W + x) * c;
            let p: [u8; 3] = if edge < gap || sy >= H as f64 {
                INK.map(|v| v as u8)
            } else if edge < gap + 2.0 && gap > 0.0 {
                [255, 253, 244]
            } else {
                let j = (sy as usize * W + from) * c;
                [src[j], src[j + 1], src[j + 2]]
            };
            img.data[i..i + 3].copy_from_slice(&p);
        }
    }
}

/// Its other hand comes over the edge of the video and pats it on the back: there, there.
fn pats_us(img: &mut Img<u8>, b: f64) {
    let come = ss(0.0, 0.5, b) * (1.0 - ss(2.7, 3.5, b));
    if come <= 0.0 {
        return;
    }
    // how far it is off the video: it swings back before each
    let off = us::PATS
        .iter()
        .map(|x| ((b - x).abs() / 0.5).min(1.0))
        .fold(1.0, f64::min);
    let off = off * (2.0 - off);
    let hand: P2 = lerp_p((W as f64 + 70.0, 380.0), (268.0 + 26.0 * off, 352.0 - 16.0 * off), come);
    let far = (W as f64 + 50.0, hand.1 + 90.0);
    let mut l = Layer::new();
    px::bellows(
        &mut l,
        &px::bezier(
            far,
            (far.0 - 16.0, far.1 - 40.0),
            (hand.0 + 66.0, hand.1 + 16.0),
            (hand.0 + 18.0, hand.1),
        ),
        7,
        19.0,
    );
    px::board(&mut l, px::Side::Buttons, hand, -0.10 + 0.16 * off, 2.1 + 0.25 * off);
    for (i, x) in us::PATS.iter().enumerate() {
        let u = (b - x) / 0.4;
        if (0.0..1.0).contains(&u) {
            super::hug::burst(&mut l, hand, 58.0, 1.2, u, 9, WHITE, 0.3 + i as f64);
        }
    }
    l.outline(INK);
    l.shade(img, 4 + (8.0 * off) as i64, 8 + (16.0 * off) as i64, 0.35);
    l.lay(img, 1.0);
}

/// One crease has stayed: a hand comes over the edge and strokes it flat, from the top to the bottom.
fn smooths(img: &mut Img<u8>, b: f64) {
    let x = 262.0;
    let (top, low) = (70.0, 560.0);
    let u = ss(0.7, 3.2, b);
    let y = lerp(top, low, u);
    // the crease, as far as it is still there
    let left = 1.0 - ss(3.1, 3.4, b);
    if left > 0.0 {
        let c = img.c;
        for yy in 0..H {
            if (yy as f64) < y && b > 0.7 {
                continue;
            }
            for (dx, k) in [
                (-3, 1.12),
                (-2, 1.2),
                (-1, 1.35),
                (0, 0.45),
                (1, 0.6),
                (2, 0.8),
                (3, 0.9),
            ] {
                let i = (yy * W + (x as i64 + dx) as usize) * c;
                for v in &mut img.data[i..i + 3] {
                    *v = lerp(f64::from(*v), (f64::from(*v) * k).min(255.0), left) as u8;
                }
            }
        }
    }
    let come = ss(0.1, 0.65, b) * (1.0 - ss(3.4, 3.95, b));
    let hand: P2 = lerp_p((W as f64 + 60.0, y + 30.0), (x + 8.0, y), come);
    let mut l = Layer::new();
    let far = (W as f64 + 40.0, hand.1 + 120.0);
    px::bellows(
        &mut l,
        &px::bezier(
            far,
            (far.0 - 20.0, far.1 - 50.0),
            (hand.0 + 70.0, hand.1 + 14.0),
            (hand.0 + 20.0, hand.1),
        ),
        7,
        19.0,
    );
    px::board(&mut l, px::Side::Buttons, hand, 0.06 * dmath::sin(PI * b), 2.2);
    l.outline(INK);
    l.shade(img, 6, 14, 0.35);
    l.lay(img, 1.0);
}
