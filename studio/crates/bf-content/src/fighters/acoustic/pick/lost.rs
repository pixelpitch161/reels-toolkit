//! LOST PICK on the picture: his biggest guitar slides in under the enemy, who falls into its hole; he shakes it out like a salt cellar: a coin,
//! the other sock, a blue pick (`NOPE.`), then hundreds of picks, and the red one slides off his own head. `OH.` One real strum, and all of
//! them point at the enemy.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene, turn};
use super::guitar::{HOLE, Lie, SUNBURST};
use super::kit::{
    CREAM, Lay, OUT, P2, PICKS, W2, arc, bubble, deep, dist, hp_number, lerp, lerp_p, line, pick_px, polar, put, px,
    rnd, shadow, spring, sprite, ss, star,
};
use super::man::Man;

/// Beats, as the fight has them.
const TIP: f64 = 1.0;
const PLOP: f64 = 2.0;
const SHAKES: [f64; 3] = [3.0, 4.0, 5.0];
const DOWN: f64 = 6.0;
const SLAP: f64 = 6.5;
const LAND: f64 = 7.0;
const SAG: f64 = 8.5;
const SLIDE: f64 = 9.0;
const TOCK: f64 = 9.5;
const OH: f64 = 10.5;
const STRUM: f64 = 12.0;
const WAVES: f64 = 14.0;
const NEXT: f64 = 0.125;
/// How long the heap stays when it is over.
const STAYS: f64 = 5.0;
/// The guitar: its size against the others', and its hole's radius (its own pixels).
const BIG: f64 = 1.6;
const WIDE: f64 = 17.5;
/// How high (ring units) the hole is lifted, and what a ring unit of height is on the picture (pixels, about).
const LIFTED: f64 = 0.62;
const TALL: f64 = 19.0;
/// How many picks: in the heap, thrown about, in the two rings (how many, how far out).
const HEAP: u64 = 400;
const WILD: u64 = 46;
const RINGS: [(usize, f64); 2] = [(12, 66.0), (18, 95.0)];
/// What comes out before them, and where it comes to lie: to the right and towards us, from the ring's middle.
const JUNK: [(&str, f64, f64); 3] = [("coin", -1.9, 0.9), ("sock", 1.75, 0.35), ("", -0.75, 2.1)];

/// One go at it.
#[derive(Clone, Debug)]
struct Go {
    start: f64,
    at0: W2,
    /// Once the enemy is on it: when its beats began, the hole, the heap.
    go: Option<(f64, W2, W2)>,
    /// The six strings' picks go in.
    waves: Vec<(f64, bool)>,
    red: Option<f64>,
    strum: Option<f64>,
    end: f64,
    found: bool,
}

/// What the picture knows of LOST PICK.
#[derive(Clone, Debug, Default)]
pub(super) struct Lost {
    all: Vec<Go>,
    beat: f64,
}

/// The place `right` and `down` the picture from the ring's middle.
fn place(right: f64, down: f64) -> W2 {
    const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [(right + down) * S, (down - right) * S]
}

/// How the guitar jerks at beat `b` of the shaking: down the picture (pixels), and turned.
fn jerk(b: f64) -> P2 {
    let mut out = (0.0, 0.0);
    for (i, s) in SHAKES.into_iter().enumerate() {
        let r = b - s;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        if (-0.5..0.0).contains(&r) {
            let u = ss(-0.5, -0.08, r);
            out = (-20.0 * u, 0.1 * side * u);
        } else if (0.0..0.5).contains(&r) {
            out = (
                12.0 * dmath::exp(-7.0 * r) * dmath::cos(20.0 * r),
                -0.1 * side * dmath::exp(-6.0 * r) * dmath::cos(14.0 * r),
            );
        }
    }
    out
}

impl Go {
    fn b(&self, t: f64, beat: f64) -> f64 {
        match self.go {
            Some((t0, ..)) if t >= t0 + TIP * beat - 1e-6 => (t - t0) / beat,
            // (it waits until there is somebody on it)
            _ => ((t - self.start) / beat).min(TIP),
        }
    }

    fn on(&self, t: f64) -> bool {
        t >= self.start && t < self.end
    }

    /// Whether the enemy sits in the hole.
    fn holds(&self, b: f64) -> bool {
        (PLOP..SLAP).contains(&b)
    }

    fn hole(&self, t: f64, beat: f64) -> W2 {
        let to = self.go.map_or(self.at0, |g| g.1);
        super::kit::lerp2(self.at0, to, ((t - self.start) / beat).clamp(0.0, 1.0))
    }

    /// How the guitar lies or stands; `None` when it is not there.
    fn lie(&self, s: &Scene<'_>, beat: f64) -> Option<Lie> {
        let b = self.b(s.t, beat);
        if !(0.0..8.4).contains(&b) {
            return None;
        }
        let k = BIG * s.size([0.0, 0.0]);
        let lean = 0.2;
        if b < PLOP {
            // it slides in from behind on its back
            let q = self.hole(s.t, beat);
            let c = px(s.cam(), q, lerp(0.1, R, ss(1.5, 2.0, b)));
            let far = 1.0 - ss(0.0, 0.7, (s.t - self.start) / beat);
            let tip = ss(TIP, PLOP, b);
            return Some(Lie {
                at: (c.0, c.1 - 340.0 * far),
                u0: HOLE,
                ang: -PI / 2.0 + 0.1 + 0.05 * dmath::sin(8.0 * tip) * (1.0 - tip),
                k,
                sq: 0.84,
            });
        }
        let up = ss(PLOP + 0.1, PLOP + 0.75, b);
        let (dy, th) = jerk(b);
        let c = if b < SLAP {
            let q = s.foe;
            px(s.cam(), q, R + LIFTED * up)
        } else {
            px(s.cam(), [0.0, 0.0], R + LIFTED)
        };
        // its neck down to the floor, and up with a slap
        let dip = ss(DOWN - 0.05, DOWN + 0.3, b) * (1.0 - ss(DOWN + 0.34, SLAP, b));
        let slap = if b >= SLAP {
            spring((b - SLAP) * beat, 5.0, 7.0)
        } else {
            0.0
        };
        // and off it goes, over the ropes behind it
        let away = ((b - 7.2) / 1.1).clamp(0.0, 1.0);
        let away = away * away;
        Some(Lie {
            at: (c.0 + 30.0 * away, c.1 + dy + 12.0 * slap - 430.0 * away),
            u0: HOLE,
            ang: -PI / 2.0 + lerp(0.1, lean, up) + th + 1.0 * dip - 0.14 * slap + 0.9 * away,
            k: k * (1.0 - 0.25 * away),
            sq: lerp(0.84, 1.0, up),
        })
    }
}

/// A pick of the heap: where in it (pixels of the drawing, from the enemy's middle), how it lies, its colour, and when it left the hole (beats).
struct Bit {
    at: P2,
    ang: f64,
    col: V3,
    from: f64,
    front: bool,
}

fn bit(i: u64) -> Bit {
    let front = i.is_multiple_of(4);
    let a = if front { PI * rnd(i, 1) } else { TAU * rnd(i, 1) };
    let r = if front {
        0.35 + 0.65 * rnd(i, 2)
    } else {
        dmath::exp(0.6 * dmath::ln(rnd(i, 2).max(1e-3)))
    };
    let (rx, ry) = if front { (46.0, 17.0) } else { (56.0, 20.0) };
    Bit {
        at: (
            rx * r * dmath::cos(a),
            23.0 + ry * r * dmath::sin(a) - if front { 0.0 } else { 6.0 * (1.0 - r) },
        ),
        ang: TAU * rnd(i, 3),
        col: PICKS[(rnd(i, 4) * 8.0) as usize % 8],
        from: SLAP + 0.04 + 0.75 * rnd(i, 5),
        front,
    }
}

impl Lost {
    fn now(&self, t: f64) -> Option<&Go> {
        let i = self.all.partition_point(|g| g.start <= t + 1e-9);
        i.checked_sub(1)
            .map(|i| &self.all[i])
            .filter(|g| t < g.end + STAYS * self.beat)
    }

    /// The heap's front or back picks at beat `b`, pixel by pixel.
    fn heap(&self, s: &Scene<'_>, g: &Go, front: bool, mut each: impl FnMut(i64, i64, V3)) {
        let Some((_, _, heap)) = g.go else { return };
        let b = g.b(s.t, self.beat);
        let k = s.size(heap);
        let c = px(s.cam(), heap, R);
        let hole = px(s.cam(), [0.0, 0.0], R + LIFTED);
        let after = if s.t > g.end {
            (s.t - g.end) / (STAYS * self.beat)
        } else {
            0.0
        };
        // the strum shakes it
        let hop = g.strum.map_or(0.0, |q| spring(s.t - q, 5.0, 6.0));
        for i in 0..HEAP + WILD {
            let q = bit(i);
            let wild = i >= HEAP;
            if q.front != front && !wild || wild && front || rnd(i, 7) < 1.3 * after - 0.3 {
                continue;
            }
            let u = (b - q.from) / 0.5;
            if u < 0.0 {
                continue;
            }
            let to = if wild {
                let p = polar(c, TAU * rnd(i, 8), 1.0);
                let far = (70.0 + 60.0 * rnd(i, 9)) * k;
                (c.0 + (p.0 - c.0) * far, c.1 + 20.0 * k + (p.1 - c.1) * 0.6 * far)
            } else {
                let more = 1.0 + 0.5 * after;
                (c.0 + q.at.0 * k * more, c.1 + q.at.1 * k)
            };
            let (at, ang) = if u < 1.0 {
                (arc(hole, to, 30.0 + 60.0 * rnd(i, 6), u), q.ang + 9.0 * (1.0 - u))
            } else {
                (to, q.ang)
            };
            let up = 5.0 * hop.max(0.0) * rnd(i, 11);
            pick_px((at.0, at.1 - up), ang, 8.5 * k.max(0.85), q.col, false, &mut each);
        }
    }

    /// Where the lost pick is once it has left his head, and how it is turned; and whether it stands in the heap.
    fn red_one(&self, s: &Scene<'_>, g: &Go) -> Option<(P2, f64, bool)> {
        let t0 = g.red.filter(|r| s.t >= *r)?;
        let (_, _, heap) = g.go?;
        let b = SLIDE + (s.t - t0) / self.beat;
        if b >= OH + 1.0 {
            return None;
        }
        let me = s.me_px();
        let r = s.ball_r(s.me) - super::kit::RING;
        let seat = Man::seat(me, r, super::kit::RING, 1.0, 1.0);
        let c = px(s.cam(), heap, R);
        let side = if me.0 >= c.0 { 1.0 } else { -1.0 };
        let stands = (c.0 + side * 34.0, c.1 + 24.0);
        // down his face, slowly at first, then off him
        let chin = (me.0 - side * 0.4 * r, me.1 + 0.2 * r);
        if b < SLIDE + 0.3 {
            let u = (b - SLIDE) / 0.3;
            return Some((lerp_p(seat, chin, u * u), 0.3 - side * 0.5 * u, false));
        }
        if b < TOCK {
            let u = (b - SLIDE - 0.3) / 0.2;
            return Some((
                arc(chin, stands, 14.0, u),
                -side * 0.5 - side * 1.5 * PI * u * 0.0 + 0.12 * u,
                false,
            ));
        }
        if b < OH + 0.35 {
            let w = 0.35 * spring(s.t - t0 - (TOCK - SLIDE) * self.beat, 9.0, 9.0);
            return Some((stands, 0.12 + w, true));
        }
        let u = ss(OH + 0.35, OH + 1.0, b);
        let hand = Man::hand(s);
        Some((arc(stands, hand, 46.0, u), lerp(0.12, 0.12 + TAU + PI, u), false))
    }

    /// The picks that hang in the air: where, which way they point, their colour, how far they are from the floor (0 to 1), their string.
    fn hanging(&self, s: &Scene<'_>, g: &Go) -> Vec<(P2, f64, V3, f64)> {
        let (Some(ts), Some((_, _, heap))) = (g.strum.filter(|q| s.t >= *q), g.go) else {
            return Vec::new();
        };
        let b = STRUM + (s.t - ts) / self.beat;
        let k = s.size(heap);
        let c = px(s.cam(), heap, R);
        let me = s.me_px();
        let mut out = Vec::new();
        for (j, &(n, far)) in RINGS.iter().enumerate() {
            for i in 0..n {
                let id = (i * 3 + j) as u64;
                let a = (i as f64 + 0.5 * (j % 2) as f64) / n as f64 * TAU - PI / 2.0;
                let string = (i * 6 / n) as f64;
                let from = 0.22 * string + 0.12 * rnd(id, 21);
                let up = ss(STRUM + from, STRUM + from + 0.55, b);
                if up <= 0.0 {
                    continue;
                }
                let goes = WAVES + NEXT * string;
                let into = ((b - goes + 0.17) / 0.17).clamp(0.0, 1.0);
                if into >= 1.0 {
                    continue;
                }
                // (they draw back a little before they go)
                let back = 7.0 * ss(goes - 0.8, goes - 0.2, b);
                let r = lerp(far * k + back, 22.0 * k, into * into);
                let r = lerp(24.0, r, up);
                let bob = 2.0 * dmath::sin(3.0 * s.t + 2.0 * id as f64) * up * (1.0 - into);
                let at = (
                    c.0 + r * dmath::cos(a),
                    c.1 + 0.86 * r * dmath::sin(a) + 14.0 * (1.0 - up) + bob,
                );
                if dist(at, me) < s.ball_r(s.me) + 9.0 {
                    continue;
                }
                let ang = lerp(
                    TAU * rnd(id, 22),
                    dmath::atan2((c.1 - at.1) / 0.9, c.0 - at.0),
                    ss(0.2, 1.0, up),
                );
                out.push((at, ang, PICKS[id as usize % 8], up));
            }
        }
        out.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
        out
    }

    /// Whether the giant guitar is out or he hangs on it.
    fn high(&self, g: &Go, t: f64) -> bool {
        (PLOP..SLAP + 1.0).contains(&g.b(t, self.beat))
    }
}

/// The layers.
const FLAT: u32 = 0;
const DARK: u32 = 1;
const WOOD: u32 = 2;
const BACK: u32 = 3;
const FRONT: u32 = 4;
const AIR: u32 = 5;
const UNDER: u32 = 6;
const ITEM: u32 = 8;

impl Act for Lost {
    fn read(&mut self, e: &Event) {
        let v = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "agl_start" {
            self.all.push(Go {
                start: e.t,
                at0: v(3),
                go: None,
                waves: Vec::new(),
                red: None,
                strum: None,
                end: f64::INFINITY,
                found: false,
            });
            return;
        }
        let Some(g) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "agl_go" => g.go = Some((e.f(11), v(3), v(7))),
            "agl_red" => g.red = Some(e.t),
            "agl_strum" => g.strum = Some(e.t),
            "agl_wave" => g.waves.push((e.t, e.i(4) != 0)),
            "agl_end" => {
                g.end = e.t;
                g.found = e.i(3) != 0;
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let g = self.now(t).filter(|g| g.on(t))?;
        let b = g.b(t, self.beat);
        if b < TIP {
            return None;
        }
        let (dy, _) = jerk(b);
        if own {
            let mut q = Ball::up(pose.me_z);
            if self.high(g, t) {
                // on the neck, in front of it
                q.near = 5.0;
                if b < SLAP {
                    q.lift += (0.25 - dy / TALL) * ss(PLOP, PLOP + 0.7, b);
                }
            }
            if (SAG..OH).contains(&b) {
                let u = ss(SAG, SAG + 0.4, b);
                q = q.squash(1.0 + 0.16 * u, 1.0 - 0.16 * u);
            } else if (OH..OH + 1.0).contains(&b) {
                // he sees it
                let w = spring((b - OH) * self.beat, 4.0, 7.0);
                q = q.squash(1.0 - 0.14 * w, 1.0 + 0.16 * w);
                q.lift += 0.5 * dmath::sin(PI * ((b - OH) / 0.5).min(1.0));
            } else if (STRUM..STRUM + 1.0).contains(&b) {
                let w = spring((b - STRUM) * self.beat, 3.0, 7.0);
                q = q.squash(1.0 + 0.16 * w, 1.0 - 0.18 * w);
            }
            return Some(q);
        }
        if g.holds(b) {
            let up = ss(PLOP + 0.1, PLOP + 0.75, b);
            let mut q = Ball::up(LIFTED * up - dy / TALL);
            // it rattles about in there
            let rattle: f64 = SHAKES
                .iter()
                .map(|s| if b >= *s { dmath::exp(-5.0 * (b - s)) } else { 0.0 })
                .sum();
            q.lift += 0.22 * rattle * dmath::sin(41.0 * t);
            q.turn = 0.9 * rattle * dmath::sin(23.0 * t) + 0.25 * dmath::sin(5.0 * t);
            q.scale = 0.94;
            q.near = 0.0;
            let plop = spring((b - PLOP) * self.beat, 5.0, 8.0);
            return Some(q.squash(1.0 - 0.14 * plop, 1.0 + 0.1 * plop));
        }
        if (SLAP..LAND).contains(&b) {
            let u = (b - SLAP) / (LAND - SLAP);
            let mut q = Ball::up(pose.foe_z + LIFTED * (1.0 - u));
            q.turn = TAU * u;
            return Some(q);
        }
        if b >= LAND {
            let w = spring((b - LAND) * self.beat, 5.0, 7.0);
            let mut q = Ball::up(0.0).squash(1.0 + 0.12 * w, 1.0 - 0.14 * w);
            if let Some(&(tw, _)) = g.waves.iter().rfind(|w| w.0 <= t) {
                let h = spring(t - tw, 9.0, 12.0);
                q = q.squash(1.0 - 0.12 * h, 1.0 + 0.1 * h);
            }
            return Some(q);
        }
        None
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(g) = self.now(s.t) else { return Vec::new() };
        let b = g.b(s.t, self.beat);
        let mut out = Vec::new();
        let foe = deep(s.cam(), s.foe, R);
        if g.on(s.t) && b < PLOP {
            out.push((f64::MAX, FLAT));
        }
        if g.on(s.t) && (PLOP..8.4).contains(&b) {
            out.push((f64::MAX, UNDER));
            if g.holds(b) {
                out.push((foe + 0.02, DARK));
                out.push((foe - 0.02, WOOD));
            } else {
                let d = deep(s.cam(), place(0.0, -1.2), 0.0);
                out.push((d, DARK));
                out.push((d, WOOD));
            }
        }
        let Some((_, _, heap)) = g.go else { return out };
        if b >= SLAP {
            let d = deep(s.cam(), heap, R);
            out.push((d + 0.04, BACK));
            // (over the enemy while it sits in it, on the floor once it is out)
            out.push((if g.on(s.t) { d - 0.04 } else { d + 0.03 }, FRONT));
        }
        if g.strum.is_some_and(|q| s.t >= q) && g.on(s.t) {
            out.push((f64::MIN, AIR));
        }
        for (i, (_, x, y)) in JUNK.into_iter().enumerate() {
            if b >= SHAKES[i] {
                out.push((deep(s.cam(), place(x, y), 0.1), ITEM + i as u32));
            }
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t) else { return };
        let b = g.b(s.t, self.beat);
        match layer {
            FLAT | DARK | WOOD => {
                let Some(l) = g.lie(s, self.beat) else { return };
                let shake = SHAKES
                    .into_iter()
                    .chain([PLOP, SLAP])
                    .map(|q| {
                        if b >= q {
                            3.0 * spring((b - q) * self.beat, 14.0, 6.0)
                        } else {
                            0.0
                        }
                    })
                    .sum();
                let (dark, wood) = SUNBURST.giant(&l, WIDE, 11, shake);
                if layer != WOOD {
                    dark.lay(arr, 1.0);
                }
                if layer != DARK {
                    wood.lay(arr, 1.0);
                }
            }
            UNDER => {
                let u = ss(PLOP, PLOP + 0.7, b) * (1.0 - ss(7.2, 8.0, b));
                let c = px(s.cam(), [0.0, 0.0], 0.0);
                shadow(arr, (c.0 - 6.0, c.1 + 74.0), 74.0 * u, 26.0 * u, 0.42);
            }
            BACK | FRONT => self.heap(s, g, layer == FRONT, |x, y, col| put(arr, x, y, col, 1.0)),
            AIR => {
                let all = self.hanging(s, g);
                for &(c, _, _, up) in &all {
                    shadow(arr, (c.0, c.1 + 24.0 * up), 6.5, 3.0, 0.45 * up);
                }
                let k = s.size(s.foe);
                for (c, ang, col, _) in all {
                    pick_px(c, ang, 18.0 * k, col, true, |x, y, col| put(arr, x, y, col, 1.0));
                }
            }
            i => {
                let i = (i - ITEM) as usize;
                let Some(&(name, x, y)) = JUNK.get(i) else { return };
                let u = ((b - SHAKES[i]) / 0.8).clamp(0.0, 1.0);
                let gone = if s.t > g.end {
                    1.0 - ss(g.end + 0.6 * self.beat, g.end + STAYS * self.beat, s.t)
                } else {
                    1.0
                };
                let from = px(s.cam(), [0.0, 0.0], R + LIFTED - 1.0);
                let to = px(s.cam(), place(x, y), 0.15);
                let c = arc(from, to, 40.0, u);
                let bounce = if u >= 1.0 {
                    7.0 * (dmath::sin(PI * ((b - SHAKES[i] - 0.8) / 0.3).clamp(0.0, 1.0)))
                } else {
                    0.0
                };
                shadow(arr, (to.0, to.1 + 5.0), 9.0, 3.5, 0.35 * u * gone);
                let th = 3.0 * TAU * (1.0 - u);
                let c = (c.0, c.1 - bounce);
                if name.is_empty() {
                    // a pick! a blue one
                    pick_px(c, PI / 2.0 + th, 21.0, PICKS[2], false, |x, y, col| {
                        put(arr, x, y, col, gone)
                    });
                } else {
                    sprite(name).draw(
                        arr,
                        c,
                        &Lay {
                            th,
                            a: gone,
                            k: (1.2, 1.2),
                            ..Lay::default()
                        },
                    );
                }
            }
        }
    }

    fn over_rings(&self, s: &Scene<'_>) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(g) = self.now(s.t).filter(|g| g.on(s.t))
            && g.b(s.t, self.beat) >= LAND
        {
            self.heap(s, g, true, |x, y, _| {
                if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < bf_picture::config::H {
                    out.push(y as usize * W + x as usize);
                }
            });
        }
        out
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t).filter(|g| g.on(s.t)) else {
            return;
        };
        let b = g.b(s.t, self.beat);
        let (me, foe) = (s.me_px(), s.foe_px());
        let r = s.ball_r(s.me);
        if g.holds(b) {
            hp_number(arr, s.p, 1 - s.k, s.f.t, (foe.0, foe.1 + 13.0));
        }
        // everything that lands with a bang
        for (q, far) in [(PLOP, 46.0), (SLAP, 70.0)] {
            let u = (b - q) * self.beat / 0.25;
            if (0.0..1.0).contains(&u) {
                let c = if q == SLAP { px(s.cam(), [0.0, 0.0], R) } else { foe };
                star(arr, c, 0.5 * far, far, 9, u, 41, [255.0, 244.0, 200.0]);
            }
        }
        if (SHAKES[2] + 0.45..SHAKES[2] + 1.35).contains(&b) {
            let side = if me.0 > 180.0 { -1.0 } else { 1.0 };
            let u = ((b - SHAKES[2] - 0.45) / 0.2).min(1.0);
            bubble(
                arr,
                &["NOPE."],
                (me.0 + side * 74.0, me.1 - 8.0),
                (me.0 + side * 0.5 * r, me.1),
                2.0,
                u,
                1.0 - ss(SHAKES[2] + 1.25, SHAKES[2] + 1.35, b),
            );
        }
        if let Some((c, th, stands)) = self.red_one(s, g) {
            if stands {
                shadow(arr, (c.0 + 2.0, c.1 + 12.0), 8.0, 3.0, 0.4);
            }
            sprite("pick_up").draw(
                arr,
                c,
                &Lay {
                    k: if stands { (1.15, 1.15) } else { (1.0, 1.0) },
                    th,
                    ..Lay::default()
                },
            );
            let u = (b - TOCK) * self.beat / 0.3;
            if (0.0..1.0).contains(&u) {
                star(arr, c, 16.0, 32.0, 6, u, 3, [255.0, 240.0, 220.0]);
            }
        }
        if (OH..OH + 1.3).contains(&b) {
            let c = (me.0, me.1 - r - 44.0);
            bubble(
                arr,
                &["OH."],
                c,
                (me.0, me.1 - 0.4 * r),
                4.0,
                ((b - OH) / 0.2).min(1.0),
                1.0 - ss(OH + 1.2, OH + 1.3, b),
            );
        }
        if let Some(ts) = g.strum {
            // one real chord goes out over the ring
            let age = s.t - ts;
            for j in 0..4 {
                let u = (age - 0.07 * f64::from(j)) / 0.6;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let far = r + 8.0 + 190.0 * u;
                let mid = dmath::atan2(foe.1 - me.1, foe.0 - me.0);
                let mut was: Option<P2> = None;
                for i in -9..=9 {
                    let a = mid + 0.075 * f64::from(i);
                    let q = (me.0 + far * dmath::cos(a), me.1 + 0.9 * far * dmath::sin(a));
                    if let Some(p) = was {
                        line(arr, p, q, 4.0, OUT, 0.5 * (1.0 - u));
                        line(arr, p, q, 2.2, CREAM, 1.0 - u);
                    }
                    was = Some(q);
                }
            }
        }
        for (i, &(tw, hit)) in g.waves.iter().enumerate() {
            let u = (s.t - tw) / 0.2;
            if hit && (0.0..1.0).contains(&u) {
                let a = (i as f64 + 0.5) / 6.0 * TAU - PI / 2.0;
                let c = (foe.0 + 20.0 * dmath::cos(a), foe.1 + 18.0 * dmath::sin(a));
                star(arr, c, 12.0, if i == 5 { 70.0 } else { 38.0 }, 7, u, i as u64, CREAM);
            }
        }
        let _ = turn;
    }

    fn lasts(&self) -> f64 {
        2.5
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "agl_in" => Some(3.0),
            "agl_shake" => Some(2.5),
            "agl_slap" => Some(6.0),
            "agl_strum" => Some(3.0),
            "agl_wave" => Some(2.0),
            _ => None,
        }
    }
}
