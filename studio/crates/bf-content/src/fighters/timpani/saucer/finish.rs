//! How a fight ends. It wins: at last the light takes the cow, a step up for each note, mooing; the hatch shuts, the
//! saucer plays its solo, and after one still beat her face is squashed against the inside of the dome. She chews. It
//! loses: the dome bursts, and the kettledrum comes down and spins like a dropped coin, faster and faster, its lamps
//! dying, until it lies. Silence. The cow comes and eats an antenna. The other one falls over: tik.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::beats::finish::{self as at, Loss};
use super::cow::{Cow, Pose as Stance};
use super::craft::{Drum, Way, mallet, star, tipped};
use super::flight::{CLODS, Craft, beam, bits, dint, shade, swing};
use super::kit::{
    EDGE, INK, Layer, P2, Sheet, W2, across, arch, at as place, between, ease, ease_out, lerp, lerp2, part, spot,
};
use super::scene::Scene;
use super::track::{Pose, Track};

/// How high the saucer hangs when it has won.
const HANGS: f64 = 3.3;

/// How far everything has gone back to the start of the video, 0 to 1.
fn home(p: &PictureCtx, t: f64) -> f64 {
    ease(part(t, p.show.grid.t_glide, p.show.grid.t_rev))
}

/// How high the balls are after the K.O.
pub(super) fn shape(p: &PictureCtx, tr: &Track, own: bool, k: usize, st: &mut BallState, t: f64) {
    let end = tr.pose(p.t_ko);
    let first = tr.pose(f64::NEG_INFINITY);
    let x = t - p.t_hs;
    let gl = home(p, t);
    if own {
        st.air_bias = 0.4;
        st.lift = if p.win == k {
            // it swoops right up to us before the last picture
            let (t0, beat) = at::win(p.t_hs, p.show.grid.t_glide, p.show.grid.beat);
            let near = ease(part((t - t0) / beat, at::SOLO[8].0 + 0.35, at::SOLO[8].0 + 1.3)) * (1.0 - gl);
            st.scale *= 1.0 + 1.2 * near;
            lerp(lerp(end.h.min(8.5), HANGS, ease(x / 0.9)), first.h, gl) - 1.6 * near
        } else {
            first.h
        };
    } else if p.win != k {
        // the enemy won, wherever it was
        let v = (x / 0.30).clamp(0.0, 1.0);
        st.lift = end.foe_h.min(8.5) * (1.0 - v * v) + first.foe_h * gl;
    } else {
        st.lift = first.foe_h * gl;
    }
}

// ------------------------------------------------------------------ it wins

/// How many of the scene's beats have gone by.
fn won(s: &Scene) -> f64 {
    let (t0, beat) = at::win(s.p.t_hs, s.p.show.grid.t_glide, s.beat());
    (s.t - t0) / beat
}

fn beat_of(s: &Scene) -> f64 {
    at::win(s.p.t_hs, s.p.show.grid.t_glide, s.beat()).1
}

/// The saucer after a fight it won.
pub(super) fn craft(s: &Scene, c: &mut Craft) {
    let u = won(s);
    let beat = beat_of(s);
    let rear = ease(part(u, 2.5, 3.0)) * (1.0 - ease(part(u, at::SHUT + 0.1, at::SHUT + 0.6)));
    let mut roll = 0.0;
    c.arms.down = [0.0; 2];
    c.drum.dints.clear();
    if u < at::SHUT {
        // a roll, louder with every step
        let a = (s.t * 13.0).floor() as i64 % 2;
        if u > 0.0 && u < 3.2 {
            for (i, d) in c.arms.down.iter_mut().enumerate() {
                *d = if i as i64 == a { 1.0 } else { 0.80 };
            }
        }
    }
    let steps = at::STEPS.iter().map(|&b| (b, true));
    for (n, (b, both)) in steps.chain(at::SOLO).enumerate() {
        let x = (u - b) * beat;
        if !(-0.30..0.5).contains(&x) {
            continue;
        }
        for i in 0..2 {
            if !both && i != n % 2 {
                continue;
            }
            let w = swing(x);
            if w != 0.0 {
                c.arms.down[i] = w;
            }
            if x >= 0.0 {
                c.drum
                    .dints
                    .extend(dint(super::flight::HITS[i], x, if both { 1.0 } else { 0.7 }));
            }
        }
        if x >= 0.0 {
            // it dances to its own beat
            let side = if both {
                0.0
            } else if n % 2 == 0 {
                -1.0
            } else {
                1.0
            };
            roll = side * 0.34 * dmath::exp(-x * 5.0);
            if both {
                c.drum.jump = 0.13 * arch(x / 0.13);
            }
        }
    }
    if u >= at::FACE {
        // she leans on the glass
        let x = (u - at::FACE) * beat;
        roll = 0.20 * dmath::exp(-x * 5.0) * dmath::sin(x * 22.0);
        c.arms.look = 0.5 * dmath::sin(s.beats() * PI * 0.5);
    }
    c.steer(s.mine(), tipped(22.0 - 52.0 * rear, roll), 1.0);
    c.drum.hatch = ease_out(part(u, 2.7, 3.0)) * (1.0 - part(u, at::SHUT - 0.08, at::SHUT));
    let x = (u - at::SHUT) * beat;
    if (0.0..0.3).contains(&x) {
        // shut: it swells as she goes by
        c.drum.r *= 1.0 + 0.09 * dmath::exp(-x * 9.0) * dmath::cos(x * 26.0);
    }
}

/// Where the cow stood when it was over (or she is on her way down from the sky).
fn cow_then(s: &Scene) -> (W2, f64) {
    let q = s.tr.pose(s.p.t_ko);
    if q.doing == 4 {
        (place(-0.9, 1.3), 9.0)
    } else {
        (q.cow, q.cow_h.min(9.0))
    }
}

/// Her fall to the floor after the K.O.
fn falls(s: &Scene, h: f64) -> f64 {
    let x = (s.t - s.p.t_hs).max(0.0);
    (h - 13.0 * x * x).max(0.0)
}

/// The light, the cow, and her face, after a fight it won.
pub(super) fn win_layers(s: &Scene, c: &Craft, out: &mut Vec<Layer>) {
    let u = won(s);
    let beat = beat_of(s);
    let me = s.mine();
    let (from, h0) = cow_then(s);
    let under = {
        let o = place(0.0, 0.55);
        [s.me.p[0] + o[0], s.me.p[1] + o[1]]
    };
    if u < at::IN {
        // dragged under it, then up: a step for each note
        let w = lerp2(from, under, ease(part(u, 0.25, 1.0)));
        let mut h = falls(s, h0);
        for b in at::STEPS {
            h += (HANGS / 3.0 - 0.25) * ease_out(part(u, b, b + 0.4));
        }
        let v = part(u, 3.1, at::IN);
        h += 0.9 * v * v;
        let (feet, ppu, z) = spot(s.cam, w, h);
        let k = ppu / 35.5 * (1.0 - 0.6 * v * v);
        let mut q = Cow::new((feet.0, feet.1 + 4.0 * k));
        q.size = (k, k);
        q.left = across([under[0] - from[0], under[1] - from[1]]).0 < 0.0;
        q.bell = dmath::sin(s.t * 9.0) * part(u, 0.2, 0.4);
        q.mouth = u8::from(s.beats().rem_euclid(1.0) > 0.5);
        if u > 0.3 {
            q.wide = true;
            q.pose = Stance::Up((s.t * 6.0) as i64 % 2 == 0);
            q.turn = 0.18 * dmath::sin(s.t * 4.3);
            for b in at::STEPS {
                if (b..b + 0.75).contains(&u) {
                    q.mouth = 2;
                }
            }
        }
        if u > 0.0 {
            let b = beam(s, c.belly(), c.r / 22.0, w, (u * beat).max(0.0), 1.0);
            let mut sh = Sheet::new();
            b.draw(&mut sh, false);
            out.push(Layer::new(me.z + 0.5, sh));
            let mut sh = Sheet::new();
            q.draw(&mut sh);
            b.draw(&mut sh, true);
            out.push(Layer::new(me.z - 0.4, sh));
        } else {
            let mut sh = Sheet::new();
            q.draw(&mut sh);
            out.push(Layer::new(z, sh));
        }
    } else if u >= at::FACE {
        let x = (u - at::FACE) * beat;
        let mut sh = Sheet::new();
        face(s, me.s, me.rp, x, &mut sh);
        out.push(Layer::new(me.z - 0.01, sh));
    }
}

/// Whether a splinter at `q` on the picture lies behind the saucer that has come right up to us: its dome and its hull
/// round a ball at `c`, `r` pixels in radius.
pub(super) fn covers(p: &PictureCtx, t: f64, (c, r): (P2, f64), q: P2) -> bool {
    let (t0, beat) = at::win(p.t_hs, p.show.grid.t_glide, p.show.grid.beat);
    if !(t0 + at::SOLO[8].0 * beat..p.show.grid.t_glide + 0.3).contains(&t) {
        return false;
    }
    let (x, y) = ((q.0 - c.0) / r, (q.1 - c.1) / r);
    let hull = if y < 0.7 { 1.0 } else { 1.95 };
    dmath::hypot(x, y) < 1.05 || dmath::hypot(x / 2.4, (y - 0.7) / hull) < 1.0
}

/// Whether her face is in the dome, not a number.
pub(super) fn faces(p: &PictureCtx, k: usize, t: f64) -> bool {
    let (t0, beat) = at::win(p.t_hs, p.show.grid.t_glide, p.show.grid.beat);
    p.win == k && (t0 + at::FACE * beat..p.show.grid.t_glide + 0.1).contains(&t)
}

/// Her face, flat against the inside of the glass, `x` seconds after it got there.
fn face(s: &Scene, c: P2, r: f64, x: f64, out: &mut Sheet) {
    const WHITE: V3 = [250.0, 248.0, 244.0];
    const BLACK: V3 = [36.0, 30.0, 44.0];
    const PINK: V3 = [250.0, 170.0, 186.0];
    const FLAT: V3 = [255.0, 202.0, 212.0];
    const ROSE: V3 = [206.0, 104.0, 128.0];
    let k = r / 22.0;
    // she arrives with a smack and then chews, her nose rubbing over the glass
    let w = 1.0 + 0.30 * dmath::exp(-x * 13.0) * dmath::cos(x * 34.0);
    let chew = dmath::sin(s.beats() * TAU);
    let rub = 2.4 * chew;
    let q = |x: f64, y: f64| (c.0 + x * k, c.1 + y * k);
    let mut sh = Sheet::new();
    let oval = |sh: &mut Sheet, x: f64, y: f64, rx: f64, ry: f64, col: V3| sh.oval(q(x, y), rx * k, ry * k, col);
    oval(&mut sh, 0.0, 0.0, 21.0, 21.0, WHITE);
    oval(&mut sh, -13.0, -9.0, 12.0, 14.0, BLACK);
    oval(&mut sh, 15.0, -15.0, 6.0, 6.0, BLACK);
    // the eyes: two different ways
    for (side, look) in [(-1.0, 1.6), (1.0, -1.2)] {
        oval(&mut sh, side * 7.5, -8.0, 6.4, 6.8 * w, INK);
        oval(&mut sh, side * 7.5, -8.0, 5.4, 5.8 * w, [255.0; 3]);
        let blink = s.beats().rem_euclid(4.0) < 0.22 && x > 0.4;
        if blink {
            oval(
                &mut sh,
                side * 7.5,
                -8.0,
                5.4,
                5.8,
                if side < 0.0 { BLACK } else { WHITE },
            );
        } else {
            oval(&mut sh, side * 7.5 + look, -7.0 + 0.8 * side, 2.2, 2.2, INK);
        }
    }
    // the muzzle, pressed as flat as a plate
    oval(&mut sh, rub, 9.5, 19.0 * w, 9.4 / w, INK);
    oval(&mut sh, rub, 9.5, 18.0 * w, 8.5 / w, PINK);
    oval(&mut sh, rub, 8.8, 14.5 * w, 6.2 / w, FLAT);
    for side in [-1.0, 1.0] {
        oval(&mut sh, rub + side * 7.0, 6.8, 2.8, 2.2, ROSE);
    }
    sh.seg(
        q(rub - 9.0, 13.6 + 0.8 * chew),
        q(rub + 9.0, 13.6 - 0.8 * chew),
        1.6,
        ROSE,
    );
    // a straw
    sh.seg(
        q(rub + 8.0, 14.0),
        q(rub + 17.0, 11.0 + 2.5 * chew),
        2.0,
        [240.0, 200.0, 96.0],
    );
    // the glass is before all that: its light, and her breath on it
    sh.bow(q(0.0, 0.0), (17.0 * k, 17.0 * k), PI * 1.08, PI * 1.36, 2.2, [255.0; 3]);
    let mut cut = Sheet::new();
    let edge = (20.0 * k) * (20.0 * k);
    sh.set_ones(|x, y, col| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        if dx * dx + dy * dy < edge {
            cut.set(x, y, col);
        }
    });
    out.put(&cut);
}

// ------------------------------------------------------------------ it loses

/// Which side of the ring the wreck lies on.
fn side(s: &Scene) -> f64 {
    if across(s.p.p_ko[s.k]).0 < 0.0 { -1.0 } else { 1.0 }
}

fn plan(s: &Scene) -> Loss {
    let g = &s.p.show.grid;
    at::loss(s.p.t_hs, g.t_reassemble, g.beat)
}

/// Straight up from the floor as we see it; and toward us along the floor.
const UP: Way = [0.0, 0.515, 0.857];
const NEAR: Way = [0.0, -0.857, 0.515];

/// The wreck and the cow after a fight it lost.
pub(super) fn loss_layers(s: &Scene, out: &mut Vec<Layer>) {
    let (p, t) = (s.p, s.t);
    let g = &p.show.grid;
    let q = plan(s);
    let d = side(s);
    let lies = place(d * 1.7, 1.15);
    let t_up = g.t_glide - 1.2 * g.beat;
    // back into the air, and whole again
    let up = ease(part(t, t_up, g.t_glide - 0.12));
    if t < g.t_glide - 0.12 {
        let x = t - p.t_hs;
        let y = t - q.land;
        let first = s.tr.pose(f64::NEG_INFINITY).h;
        let (mut at_, mut h, mut top);
        if y < 0.0 {
            let v = part(x, 0.0, 0.45);
            let h0 = s.tr.pose(p.t_ko).h.min(6.0);
            at_ = lerp2(p.p_ko[s.k], lies, v);
            h = h0 * (1.0 - v) + 5.0 * v * (1.0 - v);
            top = tipped(22.0 + 397.0 * v, 0.5 * d * arch(v));
        } else {
            at_ = lies;
            h = 0.0;
            // like a dropped coin
            let v = (y / q.spin).min(1.0);
            let lean = 0.95 * dmath::pow((1.0 - v).max(1e-6), 0.7);
            let a = TAU * q.turns(y);
            let (cl, sl, ca, sa) = (dmath::cos(lean), dmath::sin(lean), dmath::cos(a), dmath::sin(a));
            top = std::array::from_fn(|i| {
                let right = if i == 0 { 1.0 } else { 0.0 };
                UP[i] * cl + (right * ca + NEAR[i] * sa) * sl
            });
        }
        if up > 0.0 {
            at_ = lerp2(lies, p.p_ko[s.k], up);
            h = first * up;
            let rest = tipped(22.0, 0.0);
            top = std::array::from_fn(|i| lerp(UP[i], rest[i], up));
        }
        let (c, ppu, z) = spot(s.cam, at_, h);
        let r = 1.41 * ppu;
        let foot = 0.74 * r;
        let mut drum = Drum::new((c.0 + top[0] * foot, c.1 - top[1] * foot), r, top);
        drum.turn = 0.4 * q.turns(y.max(0.0)) + x.min(0.45) * 4.0;
        // its lamps die, one by one
        let left = if up > 0.0 {
            (8.0 * up).ceil()
        } else {
            (8.0 * (1.0 - 1.15 * y / q.spin)).clamp(0.0, 8.0).ceil()
        };
        const ORDER: [usize; 8] = [2, 5, 0, 6, 3, 7, 1, 4];
        for (n, &i) in ORDER.iter().enumerate() {
            drum.lamps[i] = (n as f64) < left;
        }
        let tik = t - q.tik;
        if (0.0..0.5).contains(&tik) && up <= 0.0 {
            drum.dints.extend(dint((0.40 * d, 0.42), tik, 0.45));
        }
        let mut sh = Sheet::new();
        drum.draw(&mut sh);
        sh.outline(1, INK);
        drum.lamps(&mut sh, false);
        drum.lamps(&mut sh, true);
        if up < 0.8 {
            shell(&drum, &mut sh);
        }
        // its two antennae; the cow takes the one on her side
        let k = r / 50.0;
        for m in [-d, d] {
            if m == -d && t >= q.bite && up <= 0.0 {
                continue;
            }
            let root = drum.on(0.20 * m, -0.05, 0.02).0;
            let sag = 0.10 * dmath::sin(x * 19.0 + m) * (1.0 - part(y, q.spin, q.spin + 0.3))
                + 0.20 * part(y, q.spin, q.spin + 0.4);
            let stands = drum.on((0.42 + sag) * m, -0.10, 1.02 - 0.5 * sag).0;
            let mut head = stands;
            if m == d && up <= 0.0 {
                // this one falls over at last
                let down = drum.on(0.40 * m, 0.42, 0.12).0;
                let v = part(t, q.tik - 0.34, q.tik);
                head = between(stands, down, v * v * v);
                if tik > 0.0 {
                    let up = 7.0 * arch(tik / 0.16) + 2.5 * arch((tik - 0.16) / 0.10);
                    head = (down.0, down.1 - up);
                }
            }
            let mid = between(root, head, 0.55);
            mallet(
                &mut sh,
                root,
                (mid.0 + 3.0 * m * k, mid.1 - 5.0 * k),
                head,
                (3.0 * k).max(2.0),
                6.4 * k,
            );
        }
        out.push(Layer::new(z - 0.25, sh));
    }
    cow_eats(s, &q, d, out);
}

/// The pose the video starts with, on the way back to it: she comes out of the hatch again, or is taken from beside the
/// wreck.
pub(super) fn start_pose(p: &PictureCtx, k: usize, me: &BallState, first: Pose, t: f64) -> Pose {
    let gl = home(p, t);
    let mut q = first;
    if p.win == k {
        let start = p.run.p(0, k);
        q.cow = [first.cow[0] + me.p[0] - start[0], first.cow[1] + me.p[1] - start[1]];
        let v = ease(part(t, p.show.grid.t_glide - 0.1, p.show.grid.t_glide + 0.45));
        q.cow_h = lerp((me.lift - 0.6).max(first.cow_h), first.cow_h, v);
    } else {
        let d = if across(p.p_ko[k]).0 < 0.0 { -1.0 } else { 1.0 };
        q.cow = lerp2(beside(d), first.cow, gl);
        q.cow_h = first.cow_h * gl;
    }
    q
}

/// Where the cow eats.
fn beside(d: f64) -> W2 {
    place(-0.12 * d, 1.92)
}

/// What is left of the dome: a ring of glass teeth.
fn shell(d: &Drum, sh: &mut Sheet) {
    const GLASS: [V3; 2] = [[206.0, 220.0, 236.0], [150.0, 168.0, 194.0]];
    let n = 11;
    for i in 0..n {
        let a = TAU * i as f64 / n as f64;
        let b = TAU * (i as f64 + 1.0) / n as f64;
        let m = 0.5 * (a + b);
        let r = 0.42;
        let high = 0.10 + 0.14 * super::kit::rnd(i, 21);
        let e = |a: f64, r: f64, h: f64| d.on(r * dmath::cos(a), r * dmath::sin(a), h).0;
        let mut one = Sheet::new();
        one.poly(&[e(a, r, 0.0), e(b, r, 0.0), e(m, r * 1.04, high)], GLASS[i % 2]);
        one.outline(1, INK);
        sh.put(&one);
    }
}

/// The cow: she waits until it is quiet, comes, takes an antenna, and eats it.
fn cow_eats(s: &Scene, q: &Loss, d: f64, out: &mut Vec<Layer>) {
    let (t, g) = (s.t, &s.p.show.grid);
    let (from, h0) = cow_then(s);
    let to = beside(d);
    let (a, b) = (q.land + 0.55 * q.spin, q.bite - 0.6 * q.beat);
    let v = ease(part(t, a, b));
    let w = lerp2(from, to, v);
    let far = dmath::hypot(to[0] - from[0], to[1] - from[1]);
    let walks = (0.02..0.98).contains(&v) && far > 0.2;
    let h = falls(s, h0);
    let (feet, ppu, z) = spot(s.cam, w, h);
    let k = ppu / 35.5;
    let mut c = Cow::new((feet.0, feet.1 + 4.0 * k));
    c.size = (k, k);
    c.left = if walks {
        across([to[0] - from[0], to[1] - from[1]]).0 < 0.0
    } else {
        d < 0.0
    };
    if v <= 0.02 {
        c.left = across([s.p.p_ko[s.k][0] - w[0], s.p.p_ko[s.k][1] - w[1]]).0 < 0.0;
    }
    c.mouth = u8::from(s.beats().rem_euclid(1.0) > 0.5);
    c.bell = 0.3 * dmath::sin(s.beats() * PI);
    let eats = t - q.bite;
    if walks {
        c.pose = Stance::Walk((t * 7.0) as i64 % 2 == 0);
        c.bell = dmath::sin(t * 9.0);
    } else if (-0.35..0.0).contains(&eats) {
        // she stretches her neck
        c.mouth = 2;
        c.turn = -0.10;
    } else if eats >= 0.0 && t < g.t_glide - 1.2 * g.beat {
        c.mouth = u8::from((eats / q.beat * 2.0).fract() > 0.5);
    } else if t < q.land + 0.2 {
        c.wide = true;
    }
    let mut sh = Sheet::new();
    c.draw(&mut sh);
    // the antenna in her mouth: shorter with every bite
    let bites = (eats / q.beat / 1.1).floor().clamp(0.0, 4.0);
    if eats >= 0.0 && bites < 4.0 && t < g.t_glide - 1.2 * g.beat {
        let f = if c.left { -1.0 } else { 1.0 };
        let m = (c.feet.0 + f * 24.0 * k, c.feet.1 - 31.0 * k);
        let long = (34.0 - 9.0 * bites) * k;
        let nod = 3.0 * dmath::sin(eats / q.beat * TAU * 2.0) * k;
        let e = (m.0 + f * long * 0.85, m.1 - long * 0.42 + nod);
        if bites < 1.0 {
            mallet(&mut sh, m, between(m, e, 0.5), e, (3.0 * k).max(2.0), 6.4 * k);
        } else {
            sh.seg(m, e, 5.0, INK);
            sh.seg(m, e, 3.0, [186.0, 124.0, 66.0]);
        }
    }
    out.push(Layer::new(z - 0.05, sh));
}

/// The shadows of the two of them.
pub(super) fn floor(s: &Scene, sh: &mut Sheet) {
    let g = &s.p.show.grid;
    if s.t >= g.t_glide {
        return;
    }
    let (from, h0) = cow_then(s);
    if s.p.win == s.k {
        let u = won(s);
        if u < 0.0 {
            shade(sh, s, from, 0.62, falls(s, h0));
        }
        return;
    }
    let q = plan(s);
    let d = side(s);
    let v = ease(part(s.t, q.land + 0.55 * q.spin, q.bite - 0.6 * q.beat));
    shade(sh, s, lerp2(from, beside(d), v), 0.62, falls(s, h0));
    let down = part(s.t, s.p.t_hs, q.land);
    let up = ease(part(s.t, g.t_glide - 1.2 * g.beat, g.t_glide - 0.12));
    let w = lerp2(lerp2(s.p.p_ko[s.k], place(d * 1.7, 1.15), down), s.p.p_ko[s.k], up);
    shade(sh, s, w, 1.25, 3.0 * (1.0 - down + up));
}

/// Dust where it comes down and where its rim taps; notes of light where she got in.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    let mut top = Sheet::new();
    if s.p.win == s.k {
        let u = won(s);
        let x = (u - at::SHUT) * beat_of(s);
        if (0.0..0.16).contains(&x) {
            let b = s.mine();
            star(&mut top, (b.s.0, b.s.1 + 1.6 * b.rp), b.rp * (1.3 - 6.0 * x), EDGE);
        }
    } else {
        let q = plan(s);
        let d = side(s);
        let w = place(d * 1.7, 1.15);
        bits(&mut top, s, w, s.t - q.land, 22, 1.1, 4.6, &CLODS, 1800);
        for (n, t) in q.taps().into_iter().enumerate().skip(1).step_by(2).take(5) {
            bits(&mut top, s, w, s.t - t, 5, 1.2, 1.8, &CLODS, 1830 + n as u64);
        }
        // crumbs
        for n in 0..4 {
            let x = s.t - q.bite - 1.1 * q.beat * f64::from(n);
            let o = place(-0.12 * d + 0.55 * d, 2.0);
            bits(
                &mut top,
                s,
                o,
                x,
                5,
                0.12,
                2.6,
                &[[222.0, 172.0, 108.0], [250.0, 244.0, 230.0]],
                1860 + n as u64,
            );
        }
    }
    if !top.empty() {
        top.outline(1, INK);
        sh.put(&top);
    }
}
