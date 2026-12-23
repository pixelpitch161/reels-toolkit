//! BLESS YOU. All fight long somebody has been asleep behind the top corner: a dog as big as the ring's own corner is wide.
//! The flea leaves the ring for its fur. A head comes up, a chin lands on the canvas, and something pink sits on its nose. AH.
//! AAAH. And nothing: it has forgotten it. Then the enemy plays a note.

use bf_core::dmath::{self, TAU};
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::scene::{AP, R_BALL as R};

use super::acts::World;
use super::finale::End;
use super::hop::{self, Hop};
use super::hound::{self, Alive, Face, between};
use super::ink::{
    CREAM, Fit, GOLD, Mask, P2, PINK, Pen, WHITE, dust_ring, lerp, mix, pop, puff, rnd, spring, ss, still, word,
};
use super::mutt::{Ears, Mutt};
use super::scene::{Ball, D2, Scene, from_screen, mul, sub};
use super::story::{Sneeze, Story};

/// The ring's point its nose is over (as the brain has it), and how high the flea sits on it (ring units).
const NOSE_AT: f64 = -2.05;
pub(super) const SEAT: f64 = 0.2;
/// How far under the middle of the flea the nose is, in pixels.
const UNDER: f64 = 19.0;
/// Asleep behind the ring it lies this much lower (minus: higher, so that its shut eyes look over the edge).
const LOW: f64 = -17.0;
/// How much light there is behind the ring.
const DIM: f64 = 0.5;
/// When things happen, in beats from the start (the brain's `sneeze`).
const TICK: f64 = 1.0;
const RISE: f64 = 2.0;
const OVER: f64 = 2.55;
const CHIN: f64 = 3.0;
const NOSE: f64 = 4.0;
const AH: f64 = 6.0;
const AAH: f64 = 8.0;
const LULL: f64 = 10.0;
const TOOT: f64 = 11.5;
const CHOO: f64 = 12.0;
const WHO: f64 = 13.0;
const LEAVE: f64 = 14.9;
const END: f64 = 16.0;
/// Its spray, and its shade.
const SPRAY: [f64; 3] = [236.0, 248.0, 255.0];
const SPRAY_D: [f64; 3] = [170.0, 208.0, 232.0];

/// The dog at one moment.
struct Dog {
    face: Face,
    live: Alive,
    /// How much lower than at its place, how big, how much light there is on it; in front of the ropes.
    down: f64,
    big: f64,
    light: f64,
    front: bool,
}

/// How many beats into it, and whether it got as far as the sneeze.
fn beats(s: &Scene<'_>, d: &Sneeze) -> f64 {
    (s.t - d.t0) / d.beat
}

/// If it was broken off before the sneeze: since when.
fn cut(s: &Scene<'_>, d: &Sneeze) -> Option<f64> {
    if d.choo.is_some() {
        return None;
    }
    let t = d.end.unwrap_or(f64::MAX).min(s.p.t_ko);
    (s.t > t).then_some(s.t - t)
}

/// What wakes it a little: every paw that lands, a stick that is thrown, a shot.
fn stirred(st: &Story, t: f64) -> (f64, f64) {
    let bump = |t0: f64| ss(0.0, 0.05, t - t0) * (1.0 - ss(0.3, 0.55, t - t0));
    let ear = st
        .kicks
        .iter()
        .map(|k| k.t)
        .chain(st.perches.iter().map(|p| p.t))
        .map(bump)
        .fold(0.0, f64::max);
    let mut eye = 0.0_f64;
    for d in &st.fetches {
        let from = d.fakes.first().map_or(d.t0, |f| f.0);
        let to = d.bonk.map_or(d.end, |b| b.0 + 0.5);
        eye = eye.max(ss(from, from + 0.12, t) * (1.0 - ss(to, to + 0.3, t)));
    }
    for d in &st.circuses {
        for b in [d.boom.map(|b| b.0), d.fire.map(|f| f.0)].into_iter().flatten() {
            eye = eye.max(ss(b, b + 0.06, t) * (1.0 - ss(b + 0.8, b + 1.1, t)));
        }
    }
    (ear, eye)
}

/// Its nose, for whoever wants to sit there.
pub(super) fn nose() -> [f64; 2] {
    mul(D2, NOSE_AT)
}

fn dog(s: &Scene<'_>) -> Dog {
    let mut out = in_fight(s);
    let Some(end) = End::of(s.p, s.k, s.f.t) else {
        return out;
    };
    let t = s.f.t;
    if end.won() {
        if !out.front {
            // it comes up to see who is playing; it is too much for it
            let b = RISE + (t - end.dog_comes()) / s.beat;
            if b >= RISE {
                out = coming(s, b);
                if b > CHIN {
                    let face = between(&hound::ASLEEP, &hound::AWAKE, ss(CHIN + 0.3, CHIN + 0.5, b));
                    out.face = between(&face, &hound::AGAIN, ss(CHIN + 1.7, CHIN + 2.4, b));
                }
            }
        }
        let (up, age) = end.paw();
        out.live.thump = up;
        out.down += super::finale::jump(age) + end.low();
        if age < 0.5 * s.beat {
            out.live.twitch = 1.0 - age / (0.5 * s.beat);
        }
    }
    // back to where it slept: a video begins as it ends
    let u = (t - end.dog_goes()) / 0.75;
    if u > 0.0 && out.front {
        let mut back = asleep(s);
        if u < 0.45 {
            back.front = true;
            back.light = 1.0;
            back.face = between(&out.face, &hound::ASLEEP, u / 0.3);
            back.down = lerp(out.down, -98.0, ss(0.0, 0.45, u));
        } else {
            let v = ss(0.45, 1.0, u);
            back.face = hound::ASLEEP;
            back.down = lerp(-98.0, back.down, v);
            back.light = lerp(1.0, DIM, v);
        }
        return back;
    }
    out
}

/// Behind the ring.
fn asleep(s: &Scene<'_>) -> Dog {
    let breath = dmath::sin(TAU * s.f.t / (4.0 * s.beat));
    let (ear, eye) = stirred(s.st, s.t);
    Dog {
        face: between(&hound::ASLEEP, &hound::AWAKE, eye),
        live: Alive {
            twitch: ear,
            ..Alive::default()
        },
        down: LOW + 1.5 * breath,
        big: 1.0,
        light: DIM,
        front: false,
    }
}

/// On its way: down for a run-up, up behind the ropes, and its chin on the canvas. `b` counts as the brain's beats do.
fn coming(s: &Scene<'_>, b: f64) -> Dog {
    let mut out = asleep(s);
    out.live = Alive::default();
    out.face = hound::ASLEEP;
    if b < OVER {
        let sink = ss(RISE, RISE + 0.18, b);
        let rise = ss(RISE + 0.18, OVER, b);
        out.down = lerp(LOW + 20.0 * sink, -98.0, rise);
        out.light = lerp(DIM, 1.0, rise);
        return out;
    }
    out.front = true;
    out.light = 1.0;
    let fall = ((b - OVER) / (CHIN - OVER)).clamp(0.0, 1.0);
    out.down = -98.0 * (1.0 - fall * fall);
    out.live.paws = ss(CHIN - 0.12, CHIN, b);
    if b >= CHIN {
        let age = (b - CHIN) * s.beat;
        out.down = 9.0 * spring(age, 5.0, 9.0);
        out.live.slide = 0.5 * dmath::exp(-age / 0.15);
    }
    out
}

fn in_fight(s: &Scene<'_>) -> Dog {
    let bar = 4.0 * s.beat;
    let breath = dmath::sin(TAU * s.f.t / bar);
    let (ear, _) = stirred(s.st, s.t);
    let mut out = asleep(s);
    let Some(d) = s.st.sneeze.as_ref().filter(|d| s.t >= d.t0) else {
        return out;
    };
    let broken = cut(s, d);
    let b = broken.map_or(beats(s, d), |c| beats(s, d) - c / d.beat);
    if b < RISE {
        if b > TICK - 0.05 {
            // tick
            out.live.twitch = 1.8 * ss(TICK - 0.05, TICK + 0.12, b);
        }
        return out;
    }
    out = coming(s, b);
    if b < OVER {
        return out;
    }
    // from one face to the next: when, how long it takes, which
    let q = 1.0 / d.beat;
    let faces = [
        (CHIN + 0.35, 0.12, hound::AWAKE),
        (NOSE + 0.35, 0.10, hound::ONE_CROSSED),
        (NOSE + 0.75, 0.12, hound::CROSSED),
        (AH - 0.05, 0.10, hound::AH),
        (AAH - 0.05, 0.12, hound::AAH),
        (LULL, 0.22, hound::FORGOT),
        (TOOT, 0.05, hound::HEARD),
        (CHOO - 0.03, 0.03, hound::CHOO),
        (WHO, 0.07, hound::who(-12.0)),
        (WHO + 0.6, 0.12, hound::who(12.0)),
        (WHO + 1.15, 0.12, hound::who(0.0)),
        (LEAVE + 0.35, 0.3, hound::AGAIN),
    ];
    let mut face = hound::ASLEEP;
    for (at, long, next) in &faces {
        if b >= *at {
            face = between(&face, next, ss(*at, at + long * q, b));
        }
    }
    if (LULL + 0.75..LULL + 0.95).contains(&b) {
        // it blinks
        face = between(&hound::FORGOT, &hound::ASLEEP, 0.49);
    }
    if (AH..AAH).contains(&b) {
        let k = 0.6 + 0.9 * (b - AH) / (AAH - AH);
        out.live.shiver = (k * dmath::sin(s.t * 97.0), 0.6 * k * dmath::sin(s.t * 71.0));
    }
    if b >= NOSE {
        // something has landed on its nose; something has left it
        out.down += 5.0 * spring((b - NOSE) * d.beat, 4.0, 8.0);
    }
    if b >= CHOO {
        let age = (b - CHOO) * d.beat;
        let blow = 1.0 - ss(0.07, 0.16, age);
        out.down += 14.0 * blow;
        out.big = 1.0 + 0.15 * blow;
        out.live.slide = 1.0 - ss(0.2, 0.5, age);
    }
    if b >= LEAVE {
        out.down += -4.0 * spring((b - LEAVE) * d.beat, 4.0, 8.0);
        let doze = ss(LEAVE + 1.0, LEAVE + 3.0, b);
        out.down += 1.5 * doze * breath;
        out.live.bubble = doze * (9.0 + 7.0 * dmath::sin(TAU * s.f.t / bar - 0.6));
        out.live.twitch = ear * doze;
    }
    if let Some(age) = broken {
        // whatever it was: it is gone, and so is the dog
        face = between(&face, &hound::AGAIN, ss(0.1, 0.5, age));
        out.live.shiver = (0.0, 0.0);
    }
    out.face = face;
    out
}

/// Where its nose is on the picture when its chin is on the canvas, and pixels a pixel.
fn place(s: &Scene<'_>) -> (P2, f64) {
    let n = mul(D2, NOSE_AT);
    let z = s.size(n);
    let c = s.px(n, R + SEAT);
    ((c.0, c.1 + UNDER * z), z)
}

/// The paw it thumps with, on the picture, and pixels a pixel.
pub(super) fn paw_at(s: &Scene<'_>) -> (P2, f64) {
    let (c, z) = place(s);
    ((c.0 + 66.0 * z, c.1 + 30.0 * z), z)
}

fn paint(s: &Scene<'_>, d: &Dog, pen: &mut Pen<'_>) {
    let (c, z) = place(s);
    if d.front {
        let lift = (-d.down).max(0.0);
        pen.shadow(
            (c.0, c.1 + 34.0 * z),
            92.0 * z,
            17.0 * z,
            0.4 * (1.0 - lift / 130.0).max(0.0),
        );
    }
    pen.light = d.light;
    let at = Fit::at((c.0, c.1 + d.down * z)).scaled(z * d.big);
    hound::draw(pen, &at, &d.face, &d.live);
    pen.light = 1.0;
}

/// Behind the ring: asleep, all fight long, and on its way up. `arr` has everything up to the canvas on it.
pub(super) fn behind(s: &Scene<'_>, arr: &mut Img<f32>) {
    let d = dog(s);
    if d.front {
        return;
    }
    // the ring stands before it: all that is under the canvas's two far edges
    let edge = |q: [f64; 2]| s.px(q, 0.0);
    let (top, left, right) = (edge([-AP, -AP]), edge([-AP, AP]), edge([AP, -AP]));
    let ring = move |x: i64, y: i64| {
        let (x, y) = (x as f64 + 0.5, y as f64 + 0.5);
        let side = if x < top.0 { left } else { right };
        let u = (x - top.0) / (side.0 - top.0);
        y >= top.1 + u * (side.1 - top.1)
    };
    paint(s, &d, &mut Pen::on(arr).clipped(move |x, y| !ring(x, y)));
}

/// In front of the ropes, its chin on the canvas.
pub(super) fn head(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let d = dog(s);
    if !d.front {
        return;
    }
    paint(s, &d, pen);
    let Some(q) = &s.st.sneeze else { return };
    if let Some((t0, ..)) = q.choo.filter(|c| s.t >= c.0) {
        let (c, z) = place(s);
        hound::snort(
            pen,
            &Fit::at((c.0, c.1 + d.down * z)).scaled(z * d.big),
            (s.t - t0) / 0.4,
        );
    }
}

/// Whether the head is in the ring, and how deep it is painted: behind everybody in there.
pub(super) fn deep(s: &Scene<'_>) -> Option<f64> {
    dog(s).front.then(|| s.deep(mul(D2, -4.4), 0.0))
}

// ------------------------------------------------------------------ the two of them

/// The flea's ball: into the fur, out of it on to the nose, off it again.
pub(super) fn ball(d: &Sneeze, t: f64, h: &Hop, z: f64) -> Ball {
    let b = (t - d.t0) / d.beat;
    let mut out = Ball {
        off: h.off,
        sx: h.sx,
        sy: h.sy,
        turn: h.turn,
        ..Ball::up(z)
    };
    if b < TICK {
        // (smaller and smaller, until it is a flea in a fur)
        out.scale = 1.0 - 0.72 * ss(0.5, 1.0, b);
        out.hidden = b > 0.96;
        out.near = 3.0;
    } else if b < NOSE - 0.6 {
        out.hidden = true;
    } else if b < NOSE {
        let u = (b - NOSE + 0.6) / 0.6;
        out.lift = SEAT * u + 2.4 * 4.0 * u * (1.0 - u);
        out.scale = 0.28 + 0.72 * ss(0.0, 0.5, u);
        out.near = 0.6;
    } else if b < LEAVE {
        out.lift = SEAT;
        out.near = 0.6;
    } else {
        let u = ((b - LEAVE) / (END - LEAVE)).clamp(0.0, 1.0);
        out.lift = SEAT * (1.0 - u) + 3.0 * 4.0 * u * (1.0 - u);
    }
    out
}

pub(super) fn hop(d: &Sneeze, t: f64) -> Hop {
    let b = (t - d.t0) / d.beat;
    if b < NOSE {
        return Hop::with(if b < 0.5 { hop::TRAIL } else { hop::TUCK });
    }
    let mut h = Hop::with(hop::NOSE);
    // it goes where the nose goes
    let dy = |f: &Face| -f.nose_dy();
    let beat = d.beat;
    let up = |at: f64, long: f64| ss(at, at + long / beat, b);
    let ride = lerp(
        lerp(
            dy(&hound::AH) * up(AH - 0.05, 0.1),
            dy(&hound::AAH),
            up(AAH - 0.05, 0.12),
        ),
        0.0,
        up(LULL, 0.22),
    );
    h.off.1 = ride - 5.0 * spring((b - NOSE) * beat, 4.0, 8.0);
    if b < NOSE + 0.35 {
        let q = 1.0 - ss(NOSE, NOSE + 0.35, b);
        h = Hop {
            off: h.off,
            ..h.squash(1.0 + 0.18 * q, 1.0 - 0.2 * q)
        };
    }
    if (AH..AAH).contains(&b) {
        h.off.0 = 0.8 * dmath::sin(t * 97.0);
        h.head = 0.25 * dmath::sin(t * 11.0);
    } else if (AAH..LULL).contains(&b) {
        // it leans back, away from what is coming
        h.lean = -0.14;
        h.neck = 1.2;
    } else if (LULL..TOOT).contains(&b) {
        // well?
        h.head = 0.45 * ss(LULL + 0.4, LULL + 0.6, b) * (1.0 - ss(LULL + 1.2, LULL + 1.4, b));
    } else if (TOOT..CHOO).contains(&b) {
        h = Hop {
            off: (0.0, -3.0),
            ..Hop::with(hop::FOLD).squash(1.12, 0.86)
        };
        h.neck = 0.6;
    } else if (CHOO..WHO).contains(&b) {
        // off, and on to the nose again
        let u = (b - CHOO) / (WHO - CHOO);
        h = Hop::with(hop::TUCK);
        h.off = (0.0, 74.0 * 4.0 * u * (1.0 - u));
        h.turn = TAU * ss(0.1, 0.9, u);
    } else if b >= LEAVE {
        h = Hop::with(if b < LEAVE + 0.4 { hop::TRAIL } else { hop::REACH });
    } else if b >= WHO {
        h.head = 0.12 * dmath::sin(TAU * t * 1.1);
    }
    h
}

/// The enemy: drawn to the nose by its ears; then blown the other way by them.
pub(super) fn mutt(d: &Sneeze, w: &World<'_>, t: f64, idle: &Mutt, wind: P2) -> Mutt {
    if let Some((t0, _, _, t1, _)) = d.choo.filter(|c| t >= c.0) {
        let u = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        let mut m = idle
            .ears(Ears::Half, Ears::Half)
            .blown((1.6 * wind.0, 1.6 * wind.1 - 6.0));
        m.turn = TAU * u;
        (m.sx, m.sy) = (0.88, 1.14);
        m.runs = 0.6;
        m.wag = 0.0;
        return m;
    }
    let foe = super::scene::was(w.p, 1 - w.k, t);
    let way = sub(mul(D2, NOSE_AT), foe);
    let far = super::scene::norm(way).max(0.2);
    let (x, y) = super::scene::on_screen(way);
    let hard = if d.aah.is_some_and(|a| t >= a) { 1.0 } else { 0.55 };
    let flap = 2.0 * dmath::sin(t * 41.0);
    let mut m = idle
        .ears(Ears::Alert, Ears::Alert)
        .blown((hard * 13.0 * x / far + flap, hard * 13.0 * y / far));
    m.runs = 1.0;
    m.wag = 0.0;
    m.tail = 0.0;
    (m.sx, m.sy) = (1.0 - 0.05 * hard, 1.0 + 0.09 * hard);
    m.off = (1.2 * hard * dmath::sin(t * 77.0), 0.0);
    m
}

// ------------------------------------------------------------------ the air

/// A point of the sneeze's way: `far` ring units down the ring from the nose, `side` from -1 to 1 across it.
fn lane(s: &Scene<'_>, far: f64, side: f64, h: f64) -> P2 {
    s.px(from_screen(side * (0.35 + 0.62 * far), NOSE_AT + 0.35 + far), h)
}

/// On the floor: what is drawn in; what comes out; what is left of it.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.sneeze.as_ref().filter(|d| s.t >= d.t0) else {
        return;
    };
    if let Some(ah) = d.ah {
        let to = d.lull.unwrap_or(d.end.unwrap_or(f64::MAX)).min(s.p.t_ko);
        let hard = d.aah.map_or(0.0, |a| ss(a, a + 0.1, s.t));
        let k = ss(ah, ah + 0.15, s.t) * (1.0 - ss(to - 0.05, to + 0.12, s.t));
        if k > 0.02 {
            for i in 0..(14 + (12.0 * hard) as u64) {
                let speed = lerp(0.9, 1.7, hard) * (0.8 + 0.4 * rnd(i, 1));
                let u = (s.t * speed + rnd(i, 2)).rem_euclid(1.0);
                let far = 5.6 * (1.0 - u) * (1.0 - u) + 0.35;
                let side = 1.7 * (rnd(i, 3) - 0.5);
                let long = 0.28 + 0.7 * u * (1.0 + 0.5 * hard);
                let h = 0.25 + 0.35 * u;
                let (a, b) = (lane(s, far, side, h), lane(s, far + long, side, h));
                pen.glaze(
                    &Mask::line(&[a, b], 2.0 + hard),
                    WHITE,
                    0.75 * k * ss(0.0, 0.2, u) * (1.0 - ss(0.93, 1.0, u)),
                );
                if i % 4 == 0 {
                    pen.obj(&Mask::ell(a, 2.4, 2.0, 0.0), CREAM, None, (0, 0), 1);
                }
            }
        }
    }
    let Some((t0, ..)) = d.choo else { return };
    let age = s.t - t0;
    if !(0.0..7.0).contains(&age) {
        return;
    }
    // where the drops came down it stays wet for a while
    let dry = 1.0 - ss(3.2, 5.0, age);
    for i in 0..22_u64 {
        let (far, side, air) = drop_of(i);
        if age > air && dry > 0.0 {
            let c = lane(s, far, side, 0.0);
            let z = s.size(s.foe) * (0.7 + 0.8 * rnd(i, 13)) * dry * pop(((age - air) / 0.12).min(1.0));
            let m = Mask::ell(c, 9.0 * z, 4.4 * z, 0.0).or(&Mask::ell(
                (c.0 + 7.0 * z, c.1 + 2.5 * z),
                4.0 * z,
                2.2 * z,
                0.0,
            ));
            pen.obj(&m, SPRAY_D, None, (0, 0), 1);
            pen.put(&Mask::ell((c.0 - 2.0 * z, c.1 - z), 4.0 * z, 1.6 * z, 0.0), SPRAY);
        }
    }
    // the blast itself: a white wall that runs down the ring and tears into clouds
    if age < 0.62 {
        let (front, tail) = (6.4 * ss(0.0, 0.17, age), 4.2 * ss(0.1, 0.34, age));
        let mut m = Mask::default();
        if tail < 3.6 {
            m = Mask::poly(&[
                lane(s, tail, -1.0, 0.15),
                lane(s, front, -1.0, 0.15),
                lane(s, front, 1.0, 0.15),
                lane(s, tail, 1.0, 0.15),
            ]);
        }
        for j in 0..30_u64 {
            // clouds: along its front and its sides, then all over it, each smaller and smaller
            let (row, col) = (j / 6, j % 6);
            let side = (col as f64 - 2.5) / 2.5 + 0.25 * (rnd(j, 22) - 0.5);
            let at = front * (1.0 - 0.17 * row as f64);
            if at < 0.6 {
                continue;
            }
            let gone = ss(0.16 + 0.05 * row as f64, 0.36 + 0.24 * rnd(j, 23), age);
            let r = (10.0 + 10.0 * rnd(j, 21)) * (0.45 + 0.14 * at) * (1.0 - gone);
            if r > 1.5 {
                m = m.or(&Mask::ell(lane(s, at, side, 0.15), r, 0.82 * r, 0.0));
            }
        }
        pen.obj(&m, SPRAY, Some(SPRAY_D), (0, -5), 2);
        for j in 0..7 {
            let side = (f64::from(j) - 3.0) / 3.6;
            let (a, b) = (lerp(tail, front, 0.1), lerp(tail, front, 0.8));
            if tail < 3.6 {
                pen.put(
                    &Mask::line(&[lane(s, a, side, 0.15), lane(s, b, side, 0.15)], 2.0).and(&m),
                    SPRAY_D,
                );
            }
        }
    }
}

/// A drop of it: how far down the ring it comes down, how far to a side, after how long.
fn drop_of(i: u64) -> (f64, f64, f64) {
    let far = 1.2 + 5.2 * rnd(i, 11);
    (far, 2.0 * rnd(i, 12) - 1.0, 0.2 + 0.09 * far)
}

/// In the air over everybody.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.sneeze.as_ref().filter(|d| s.t >= d.t0) else {
        return;
    };
    let b = beats(s, d);
    if cut(s, d).is_none() {
        dust_ring(
            pen,
            s.cam(),
            from_screen(0.0, NOSE_AT + 0.4),
            (b - CHIN) * d.beat,
            0.55,
            14,
            2.4,
            91,
        );
    }
    if let Some((t0, _)) = d.toot {
        // one note
        let age = s.t - t0;
        if (0.0..0.45).contains(&age) {
            let c = s.foe_px();
            let k = 2.6 * pop((age / 0.09).min(1.0)) * (1.0 - ss(0.36, 0.45, age));
            let f = Fit::at((c.0 + 26.0, c.1 - 34.0 - 26.0 * age))
                .scaled(k.max(0.01))
                .turned(0.2 * dmath::sin(30.0 * age));
            if k > 0.3 {
                pen.obj(&super::scratch::quaver(&f), GOLD, None, (0, 0), 2);
            }
        }
    }
    let Some((t0, ..)) = d.choo else { return };
    let age = s.t - t0;
    for i in 0..22_u64 {
        let (far, side, air) = drop_of(i);
        if (0.0..air).contains(&age) {
            let u = age / air;
            let at = |u: f64| {
                lane(
                    s,
                    far * u,
                    side,
                    0.7 * (1.0 - u) + (0.8 + rnd(i, 14)) * 4.0 * u * (1.0 - u),
                )
            };
            let (c, q) = (at(u), at((u - 0.12).max(0.0)));
            let r = 3.0 + 3.5 * rnd(i, 13);
            pen.obj(
                &Mask::ell(c, r, r, 0.0).or(&Mask::line(&[q, c], r)),
                SPRAY,
                Some(SPRAY_D),
                (-1, -2),
                1,
            );
        }
    }
    if (0.0..1.3).contains(&age) {
        for i in 0..12_u64 {
            let u = age / (0.7 + 0.6 * rnd(i, 41));
            if u < 1.0 {
                let c = lane(s, 0.5 + 5.5 * rnd(i, 42), 2.0 * rnd(i, 43) - 1.0, 0.3 + 0.7 * u);
                puff(
                    pen,
                    c,
                    (7.0 + 9.0 * rnd(i, 44)) * (0.7 + 0.5 * u),
                    SPRAY,
                    (1.0 - u) * ss(0.1, 0.22, age),
                );
            }
        }
    }
}

/// Over the finished picture: what it says, what the crowd says, and what hit the camera.
pub(super) fn words(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.sneeze.as_ref().filter(|d| s.t >= d.t0) else {
        return;
    };
    let b = beats(s, d);
    let broken = cut(s, d).is_some();
    let y = 58.0;
    let show = |from: f64, to: f64| {
        if b < from || b >= to {
            return 0.0;
        }
        pop(((b - from) * d.beat / 0.12).min(1.0)) * (1.0 - ss(to - 0.2, to, b))
    };
    let mid = W as f64 / 2.0;
    if !broken {
        let k = show(AH, AAH - 0.1);
        if k > 0.0 {
            word(pen, "AH...", (mid, y), 5.0 * k, [WHITE, CREAM], still);
        }
        let k = show(AAH, LULL + 0.1);
        if k > 0.0 {
            let grow = 6.0 + 1.6 * (b - AAH) / (LULL - AAH);
            word(pen, "AAAH...", (mid, y), grow * k, [WHITE, PINK], |n| {
                (0.0, 1.5 * dmath::sin(40.0 * s.t + 2.0 * n as f64))
            });
        }
        let k = show(LULL + 0.75, TOOT);
        if k > 0.0 {
            word(pen, "?", (mid + 104.0, 104.0), 6.0 * k, [WHITE, CREAM], still);
        }
    }
    let Some((t0, ..)) = d.choo else { return };
    let age = s.t - t0;
    let k = show(CHOO, WHO + 0.3);
    if k > 0.0 {
        word(pen, "CHOO!", (mid, y), 10.0 * k, [WHITE, PINK], |n| {
            (
                0.0,
                7.0 * dmath::sin(46.0 * age + 1.7 * n as f64) * dmath::exp(-5.0 * age),
            )
        });
    }
    // the crowd, politely: two words, one after the other
    let last = END + 0.9;
    let (bless, you) = (show(WHO + 1.0, last), show(WHO + 1.5, last));
    let sway = |n: usize| (0.0, 2.5 * dmath::sin(TAU * (s.t / d.beat) + 0.7 * n as f64));
    if bless > 0.0 {
        word(pen, "BLESS", (mid - 66.0, y), 5.6 * bless, [WHITE, GOLD], sway);
    }
    if you > 0.0 {
        word(pen, "YOU", (mid + 98.0, y), 5.6 * you, [WHITE, GOLD], sway);
    }
    // it hit us too
    let long = 3.6;
    if (0.1..long).contains(&age) {
        for i in 0..9_u64 {
            let x = 18.0 + 40.5 * i as f64 + 18.0 * (rnd(i, 51) - 0.5);
            let r = 3.5 + 8.5 * rnd(i, 52) * rnd(i, 57);
            let from = 512.0 + 104.0 * rnd(i, 53);
            // the big ones run down the glass
            let run = ss(0.35 + 0.8 * rnd(i, 54), long, age) * (r / 12.0);
            let down = 120.0 * run * run;
            let k = pop(((age - 0.1) / 0.08).min(1.0)) * (1.0 - ss(long - 0.3, long, age));
            let c = (x + 2.0 * dmath::sin(9.0 * run), from + down);
            let mut m = Mask::ell(c, r * k, 1.08 * r * k, 0.0);
            if r > 5.0 {
                // it hit the glass: splashes round it; and a tail where it has run
                for j in 0..3_u64 {
                    let g = TAU * rnd(10 * i + j, 58);
                    let far = r * (1.35 + 0.5 * rnd(10 * i + j, 59));
                    let q = (x + far * dmath::cos(g), from + far * dmath::sin(g));
                    m = m.or(&Mask::ell(q, 0.24 * r * k, 0.24 * r * k, 0.0));
                }
                m = m.or(&Mask::poly(&[
                    (c.0 - 0.8 * r * k, c.1 - 0.4 * r),
                    (x, c.1 - r - down.min(26.0)),
                    (c.0 + 0.8 * r * k, c.1 - 0.4 * r),
                ]));
            }
            pen.obj(&m, mix(SPRAY_D, SPRAY, 0.35), Some(SPRAY_D), (-2, -3), 1);
            pen.put(
                &Mask::ell((c.0 - 0.35 * r * k, c.1 - 0.35 * r * k), 0.25 * r, 0.3 * r, 0.0),
                WHITE,
            );
        }
    }
}
