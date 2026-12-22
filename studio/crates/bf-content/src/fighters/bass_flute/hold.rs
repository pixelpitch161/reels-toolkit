//! How the umbrella is held at a time: the flute's place and turn, the canopy, and which of them is drawn over the
//! enemy. The hook and the pop are here; each special has its own (`cloud.rs`, `flight.rs`, `storm.rs`).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::kit::{
    Canopy, Flute, HALF, LIGHT, LONG, P2, Sheet, W2, add, ahead, ease, ease_out, lerp, mul, rnd, see, way3,
};
use super::scene::{Body, F, Scene, arch};
use super::track::{Cast, Mode, OUT};
use super::{cloud, flight, storm};

/// The canopy's radius when it bursts open (a pop's, the BIG POP's) and as a shield, in units.
pub(super) const POP: f64 = 1.75;
pub(super) const BIG: f64 = 2.6;
pub(super) const GUARD: f64 = 1.3;
/// Seconds the canopy stays that big, and it takes to shrink to a shield.
pub(super) const STAYS: f64 = 0.26;
pub(super) const SHRINKS: f64 = 0.2;
/// Seconds before a pop that the flute whirls round, foot first, and that the cloth starts to show.
const WHIRL: f64 = 0.15;
const PEEK: f64 = 0.045;
/// How far inside the enemy's rim the J's end lies.
const BITE: f64 = 0.24;

/// Where the flute is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lies {
    /// Just behind its own ball: only what sticks out is seen, and the rest through the glass.
    Behind,
    /// Under the canopy, behind both balls.
    Under,
    /// Over the enemy and everything (but its own ball).
    Over,
}

/// The umbrella at a time.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub(super) flute: Option<Flute>,
    pub(super) lies: Lies,
    pub(super) canopy: Option<Canopy>,
    /// How deep the canopy lies, where that is not behind both balls.
    pub(super) canopy_z: Option<f64>,
    /// Whether the canopy lies over the flute and everything else.
    pub(super) covers: bool,
}

impl Held {
    pub(super) fn new(flute: Flute, lies: Lies) -> Held {
        Held {
            flute: Some(flute),
            lies,
            canopy: None,
            canopy_z: None,
            covers: false,
        }
    }

    pub(super) fn with(mut self, canopy: Canopy) -> Held {
        self.canopy = Some(canopy);
        self
    }
}

/// How much less steeply than after it the canopy is raised while it bursts open in the enemy's face, for how many
/// frames, and how many more it takes to go up where we see all of it.
const FACES: f64 = 0.86;
const FACED: f64 = 4.0;
/// How much further from its ball the canopy is while it opens, in units: under the enemy.
const THRUST: f64 = 0.7;
const RISES: f64 = 4.0;

/// How steeply the open canopy is raised, by which way on the picture it faces: so that we always see its outside.
pub(super) fn raised(dir: V3) -> f64 {
    let deg = if dir[2] < 0.0 {
        50.0 - 20.0 * dir[2]
    } else {
        50.0 - 16.0 * dir[2]
    };
    deg * PI / 180.0
}

/// How steeply it is raised `age` seconds after a pop.
fn popped(dir: V3, age: f64) -> f64 {
    raised(dir) * lerp(FACES, 1.0, ease((age / F - FACED) / RISES))
}

/// The open canopy in front of the ball, `far` units along `dir` from its middle, `r` wide.
pub(super) fn shield(b: &Body, dir: V3, far: f64, r: f64) -> Canopy {
    shield_at(b, dir, raised(dir), far, r)
}

/// The same, raised by the angle `e`.
fn shield_at(b: &Body, dir: V3, e: f64, far: f64, r: f64) -> Canopy {
    let axis = add(mul(dir, dmath::cos(e)), [0.0, dmath::sin(e), 0.0]);
    // its rim's middle hangs in front of the ball, so its top is as much further as the cone is deep
    let apex = add(add(b.w, mul(dir, far)), [0.0, 0.30 * r, 0.0]);
    Canopy::new(apex, axis, r)
}

/// The flute along the floor way `dir` from the ball, its foot ahead for a `turn` of 0, its J for one of half a
/// circle, its middle `shift` units ahead of the ball's.
pub(super) fn along(cam: &Cam, b: &Body, dir: V3, turn: f64, shift: f64) -> Flute {
    let q = ahead(cam, b.w, dir, 1.0);
    let o = see(cam, b.w).0;
    let (dx, dy) = (q.0 - o.0, -(q.1 - o.1));
    let f = dmath::hypot(dx, dy) / b.ppu.max(1.0);
    let a = dmath::atan2(dy, dx);
    let left = dmath::cos(a) < 0.0;
    let turn = if left { -turn } else { turn };
    let c = (b.s.0 + dx * shift, b.s.1 - dy * shift);
    Flute {
        c,
        r: LONG * b.ppu * f.clamp(0.8, 1.0),
        foot: a + turn,
        mirror: left,
        cloth: 1.0,
        red: 0,
        pole: None,
    }
    .through(c, 0.0)
}

/// The size of a canopy bursting open, `age` seconds after the beat it opens on (it starts a little before).
pub(super) fn burst(age: f64) -> f64 {
    const KEYS: [(f64, f64); 7] = [
        (-1.4, 0.0),
        (-1.0, 0.4),
        (0.0, 0.85),
        (1.0, 1.18),
        (2.0, 1.04),
        (3.2, 0.97),
        (4.4, 1.0),
    ];
    let f = age / F;
    if f <= KEYS[0].0 {
        return 0.0;
    }
    for w in KEYS.windows(2) {
        if f < w[1].0 {
            return lerp(w[0].1, w[1].1, (f - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    1.0
}

/// The canopy's radius `age` seconds after a pop of radius `r`.
fn pop_size(age: f64, r: f64) -> f64 {
    let big = r * burst(age);
    if age < STAYS {
        big
    } else {
        lerp(r, GUARD, ease((age - STAYS) / SHRINKS))
    }
}

/// Its turn round the shaft: an eighth a beat, quick on the beat and then still.
pub(super) fn turned(age: f64, beat: f64) -> f64 {
    let b = age.max(0.0) / beat;
    (b.floor() + ease((b - b.floor()) / 0.45)) * TAU / 8.0
}

/// The way the ball's instrument points.
pub(super) fn facing(st: &BallState) -> V3 {
    way3([dmath::cos(st.th), dmath::sin(st.th)])
}

/// The way from one point of the floor to another, in the world, and how far.
pub(super) fn toward(a: W2, b: W2, or: V3) -> (V3, f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = dmath::hypot(d[0], d[1]);
    if n < 1e-6 { (or, 0.0) } else { (way3(d), n) }
}

/// Before the fight: held sideways, as a flute, the lip plate towards the middle of the ring; it rocks a little.
fn sideways(s: &Scene, b: &Body) -> Flute {
    let rock = 0.05 * dmath::sin(s.t / s.beat() * PI);
    let (foot, mirror, sg) = if s.k == 0 { (PI, true, -1.0) } else { (0.0, false, 1.0) };
    Flute {
        c: b.s,
        r: LONG * b.ppu,
        foot: foot + sg * (0.16 + rock),
        mirror,
        cloth: 0.0,
        red: 0,
        pole: None,
    }
    .through((b.s.0, b.s.1 - 1.0), -0.1)
}

/// The furled umbrella as a walking stick, the J at the top on the side `side` (1 right), leaning by `lean`, lifted
/// `up` pixels off the floor.
pub(super) fn stick(b: &Body, side: f64, lean: f64, up: f64) -> Flute {
    Flute {
        c: b.s,
        r: LONG * b.ppu,
        foot: -PI / 2.0 - side * (0.34 + lean),
        mirror: side > 0.0,
        cloth: 1.0,
        red: 0,
        pole: None,
    }
    .through((b.s.0, b.s.1 - 0.1 * b.rp - up), -0.1)
}

/// The canopy open in front of its ball, the way `dir`: a shield.
pub(super) fn guard(s: &Scene, b: &Body, dir: V3, r: f64, push: f64, spin: f64) -> Held {
    guard_at(s, b, dir, raised(dir), r, push, spin)
}

/// The same, raised by the angle `e`.
fn guard_at(s: &Scene, b: &Body, dir: V3, e: f64, r: f64, push: f64, spin: f64) -> Held {
    let mut c = shield_at(b, dir, e, 0.62 + push, r.max(0.1));
    c.spin = spin;
    if let Some(q) = s.tr.tok(s.t, 0.14) {
        let hit = way3([q.at[0] - b.p[0], q.at[1] - b.p[1]]);
        let side = hit[0] * dir[2] - hit[2] * dir[0];
        c.dent = Some((PI / 2.0 + side, 0.34 * (1.0 - (s.t - q.t) / 0.14)));
    }
    let mut f = along(s.cam, b, dir, 0.0, 0.16 + push);
    f.cloth = 0.0;
    Held::new(f, Lies::Under).with(c)
}

/// How far from the ball's middle the J's end is while it is out, and the way.
fn out_there(c: &Cast, b: &Body, foe: W2, t: f64, beat: f64, dir: V3) -> (V3, f64) {
    let start = HALF * LONG - 0.34;
    let lost = c.lost.filter(|&l| t >= l);
    let out = OUT * beat;
    let to = |d: f64| lerp(start, d, ease_out((t - c.t) / out));
    // where it was when it lost what it had
    let back = |d: f64, tl: f64| lerp(d, start, ease((t - tl) / 0.16));
    if let Some(z) = c.zip {
        let (w, far) = toward(b.p, z.rope, dir);
        if let Some(tl) = lost {
            return (w, back(far.min(c.reach), tl));
        }
        return (w, if t < z.t { to(far) } else { far.max(start) });
    }
    if let Some(q) = c.caught {
        if let Some(tl) = lost {
            let (w, far) = toward(c.at, q.foe, dir);
            return (w, back(far - BITE, tl));
        }
        if t >= q.t {
            let (w, far) = toward(b.p, foe, dir);
            return (w, (far - BITE).max(start * 0.8));
        }
        let (w, far) = toward(b.p, q.foe, dir);
        return (w, to((far - BITE).max(start)));
    }
    let w = way3(c.dir);
    let tl = lost.unwrap_or(c.t + out);
    if t < tl {
        (w, to(c.reach))
    } else {
        (w, back(c.reach, tl))
    }
}

/// Its turn after the K.O. it won, in beats, eight and then again (none before it has come out from behind the umbrella
/// and after it has gone home): it shakes the umbrella dry ([`SHAKES`]), shuts it and leans on it, lifts its hat and
/// bows ([`LIFTS`]), throws the hat up and catches it ([`TOSSES`]), and opens the umbrella again ([`OPENS`]).
pub(super) fn turn(p: &PictureCtx, t: f64) -> Option<f64> {
    let g = &p.show.grid;
    let t0 = p.t_hs + 1.0;
    if t < t0 || t >= g.t_glide - 0.1 {
        return None;
    }
    let q = t / g.beat - (t0 / g.beat).ceil();
    (q >= 0.0).then(|| q.rem_euclid(8.0))
}

/// The beats of [`turn`]: until when it shakes the umbrella; its hat's lift; the hat's flight; the umbrella open again.
const SHAKES: f64 = 1.5;
pub(super) const LIFTS: (f64, f64) = (2.0, 3.75);
pub(super) const TOSSES: (f64, f64) = (4.5, 5.5);
const OPENS: f64 = 6.0;

/// The umbrella after the K.O. it won: first open between it and what flies off the enemy, then over its shoulder, and
/// what [`turn`] says.
fn won(s: &Scene, b: &Body) -> Held {
    // the flower first, where that did it
    let flower =
        s.tr.storms
            .last()
            .is_some_and(|q| q.bloom.is_some_and(|b| (b.0 - s.p.t_ko).abs() < 0.1));
    let age = s.t - s.p.t_ko - if flower { 0.4 } else { 0.0 };
    let (way, _) = toward(b.p, s.p.p_ko[1 - s.k], facing(s.me));
    if age < 0.0 {
        // the baton, down
        return Held::new(along(s.cam, b, way, 0.0, 0.2), Lies::Behind);
    }
    let home = ease((s.t - s.p.show.grid.t_glide) / 0.5);
    if home >= 1.0 {
        return Held::new(sideways(s, b), Lies::Behind);
    }
    let over = ease((age - 1.0) / 0.5);
    let up = way3([-0.5, -1.0]);
    let dir = [lerp(way[0], up[0], over), 0.0, lerp(way[2], up[2], over)];
    let dir = super::kit::unit(dir);
    let mut spin = turned(age, s.beat()) + 0.25 * age;
    let (mut open, mut push) = (1.0, 0.0);
    let mut size = lerp(1.9, 1.7, over) * burst(age);
    match turn(s.p, s.t) {
        Some(q) if q < SHAKES => {
            // three quick jerks: half shut, and out again
            let u = q / SHAKES * 3.0;
            open = 1.0 - 0.55 * arch(u.fract() / 0.8);
            push = 0.3 * arch((u.fract() - 0.35) / 0.5);
            spin += 0.5 * dmath::sin(u * TAU);
        }
        Some(q) if q < OPENS => {
            open = 1.0 - ease((q - SHAKES) / 0.3);
            if open < 0.25 {
                // it leans on it
                return Held::new(stick(b, -1.0, 0.0, 0.0), Lies::Behind);
            }
        }
        Some(q) => size *= burst((q - OPENS) * s.beat() + F),
        None => {}
    }
    let mut h = guard(s, b, dir, size, push, spin);
    if let Some(c) = h.canopy.as_mut() {
        c.open = (1.0 - home) * open;
    }
    h
}

/// The drops that fly off the umbrella as it is shaken.
pub(super) fn shaken(s: &Scene, sh: &mut Sheet) {
    let Some(q) = turn(s.p, s.t).filter(|&q| q < 2.5) else {
        return;
    };
    let b = s.mine();
    for jerk in 0..3usize {
        let age = (q - SHAKES * (jerk as f64 + 0.45) / 3.0) * s.beat();
        if !(0.0..0.4).contains(&age) {
            continue;
        }
        for i in 0..14 {
            let k = i + 20 * jerk;
            let a = PI * (0.04 + 0.92 * (i as f64 + rnd(k, 95)) / 14.0);
            let r = 46.0 + (150.0 + 110.0 * rnd(k, 96)) * age;
            let p = (
                b.s.0 + r * dmath::cos(a),
                b.s.1 - 30.0 - 0.8 * r * dmath::sin(a) + 420.0 * age * age,
            );
            let col = if i % 3 == 0 { LIGHT } else { [0.0, 96.0, 240.0] };
            sh.tear(p, if age < 0.22 { 5 } else { 3 }, col);
        }
    }
}

/// How it is held now.
pub(super) fn at(s: &Scene) -> Held {
    let (t, b, beat, tr) = (s.t, s.mine(), s.beat(), s.tr);
    if t >= s.p.t_ko {
        return won(s, &b);
    }
    let dir = facing(s.me);
    let red = tr.red(t);
    let (t0, mode) = tr.mode(t);
    // a special that starts with a pop shows the pop first
    let (t0, mode) = match (mode, tr.pops.iter().rposition(|q| q.t <= t)) {
        (Mode::Cloud(_) | Mode::Storm(_), Some(i))
            if t - tr.pops[i].t < STAYS + SHRINKS && tr.pops[i].t > t0 - 0.05 =>
        {
            (tr.pops[i].t, Mode::Guard(Some(i)))
        }
        m => (t0, m.0),
    };
    let age = t - t0;
    let u = age / beat;
    let mut h = match mode {
        Mode::Guard(from) => {
            let r = match from {
                Some(i) => pop_size(age, if tr.pops[i].big { BIG } else { POP }),
                None => GUARD * burst(age),
            };
            // it is thrust out with the pop, and comes back to a shield
            let push = if from.is_some() {
                THRUST * (1.0 - ease((age - 3.0 * F) / 0.22))
            } else {
                0.0
            };
            let way = match from {
                Some(i) if age < STAYS => way3(tr.pops[i].dir),
                _ => dir,
            };
            let e = if from.is_some() { popped(way, age) } else { raised(way) };
            guard_at(s, &b, way, e, r, push, turned(age, beat))
        }
        Mode::Open => guard(s, &b, dir, GUARD, 0.0, turned(age, beat)),
        Mode::Broken => {
            // knocked aside, shaft and all; it shrugs, and has it on its shoulder
            let f = age / F;
            let side = side(s, &b, dir);
            if f < 4.0 {
                let knock = 1.05 * (f / 2.0).min(1.0);
                Held::new(along(s.cam, &b, dir, PI + knock, 0.1), Lies::Over)
            } else {
                Held::new(
                    stick(&b, side, -0.1 - 0.5 * (1.0 - ease((f - 4.0) / 3.0)), 0.0),
                    Lies::Behind,
                )
            }
        }
        Mode::Furl => {
            let q = ease(u / 0.2);
            let turn = PI * ease((u - 0.16) / 0.3);
            let mut f = along(s.cam, &b, dir, turn, 0.12);
            if q < 0.75 {
                f.cloth = 0.0;
                let mut c = shield(&b, dir, 0.62, GUARD);
                c.open = 1.0 - q;
                Held::new(f, Lies::Under).with(c)
            } else {
                Held::new(f, Lies::Over)
            }
        }
        Mode::Aim => {
            // drawn back, and it trembles before it goes
            let q = ease(u / 0.9);
            let shake = if u > 0.7 { 0.02 * dmath::sin(t * 90.0) } else { 0.0 };
            Held::new(along(s.cam, &b, dir, PI, -0.34 * q + shake), Lies::Over)
        }
        Mode::Cast(i) => {
            let (way, far) = out_there(&tr.casts[i], &b, s.foe.p, t, beat, dir);
            let mut f = along(s.cam, &b, way, PI, far - HALF * LONG);
            if far > 2.0 * HALF * LONG {
                f.pole = Some(b.s);
            }
            Held::new(f, Lies::Over)
        }
        Mode::Cloud(i) => cloud::held(s, &tr.clouds[i], &b, dir),
        Mode::Flight(i) => flight::held(s, &tr.flights[i], &b, dir),
        Mode::Storm(i) => storm::held(s, &tr.storms[i], &b, dir),
        Mode::Shut => Held::new(sideways(s, &b), Lies::Behind),
    };
    // the pop to come: the flute whirls round just before it, and the cloth is out on the beat itself
    if let Some(q) = tr.next_pop(t).filter(|q| q.t - t < WHIRL)
        && (h.canopy.is_none() || q.t - t < PEEK)
    {
        let left = q.t - t;
        let way = way3(q.dir);
        let from = if matches!(mode, Mode::Cast(_) | Mode::Aim | Mode::Furl) {
            PI
        } else {
            0.0
        };
        let turn = from * (1.0 - ease((WHIRL - left) / (WHIRL - 0.03)));
        let mut f = along(s.cam, &b, way, turn, lerp(0.0, 0.3, 1.0 - left / WHIRL));
        h = if left < PEEK {
            f.cloth = 0.0;
            let c = shield_at(
                &b,
                way,
                popped(way, 0.0),
                0.62 + 0.8 * THRUST,
                (if q.big { BIG } else { POP }) * burst(-left).max(0.12),
            );
            Held::new(f, Lies::Under).with(c)
        } else {
            Held::new(f, Lies::Over)
        };
    }
    if let Some(f) = h.flute.as_mut() {
        f.red = f.red.max(red);
    }
    // (in the air it is its plain cobalt and white: the turn inside out is what is crimson)
    if let Some(c) = h.canopy.as_mut()
        && !matches!(mode, Mode::Flight(_))
    {
        c.red = c.red.max(red);
    }
    h
}

/// Which side of its ball on the picture the floor way `dir` points to: 1 the right, -1 the left.
pub(super) fn side(s: &Scene, b: &Body, dir: V3) -> f64 {
    if see(s.cam, add(b.w, dir)).0.0 < b.s.0 {
        -1.0
    } else {
        1.0
    }
}

/// Where the top of its ball is on the picture, ring and all.
pub(super) fn crown(s: &Scene, b: &Body) -> P2 {
    (b.s.0, b.s.1 - b.rp * b.sy - s.ring())
}
