//! What the goose leaves behind: numbers that fell off the screen and lie on the floor, what breaks on the enemy, what it
//! throws, the letters it has used (they go over its shoulder onto the heap in its corner), feathers, prints, honks.
//! Read once from the fight's events and from its own performance (`track.rs`); a frame only asks for its time.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::board::{Board, FLY, HOME, NEXT};
use super::goose::{P2, feather};
use super::ink::{OUT, add, dice, dir, flat as fill, lerp, mul, smooth, turned};
use super::loot::{Cut, Thing, chips};
use super::scene::{Prop, W2, depth, mine, scale, screen};
use super::track::{GOLD, HOLD, Track, flat};
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};
use crate::fighters::sarrusophone::props::word;
use crate::fighters::sarrusophone::track::{D, U, drawn};

/// A number that fell off its ball and lies on the floor.
#[derive(Clone, Copy, Debug)]
struct Lie {
    thing: Thing,
    from: W2,
    to: W2,
    t0: f64,
    lands: f64,
    /// When it is picked up, or crumbles.
    end: f64,
    crumbles: bool,
    tilt: f64,
    seed: u64,
    /// When the first hit of the pop-up it was landed (0: it fell out of the beak).
    first: f64,
}

/// Where the pop-up of a number stood when it fell: from there to the place a number falls from without one, px, and how
/// big it was then, in its own size as a solid thing.
#[derive(Clone, Copy, Debug)]
struct Off {
    by: P2,
    s: f64,
}

/// Something that broke: when, on whom, and as it was then (from that ball's middle, px).
#[derive(Clone, Copy, Debug)]
struct Break {
    t: f64,
    thing: Thing,
    at: W2,
    high: f64,
    grip: P2,
    ang: f64,
    blow: P2,
    s: f64,
    seed: u64,
}

/// Something it threw.
#[derive(Clone, Copy, Debug)]
struct Flight {
    thing: Thing,
    from: W2,
    to: W2,
    t0: f64,
    t1: f64,
    end: f64,
}

/// A letter on its way to the heap, and on it.
#[derive(Clone, Copy, Debug)]
struct Used {
    ch: char,
    rim: Rgb,
    from: W2,
    t0: f64,
    lands: f64,
    n: usize,
    /// Its place in the enemy's name, on the screen: `None` for the F of FIGHT!, which has none there.
    slot: Option<P2>,
}

/// A few feathers knocked out of it.
#[derive(Clone, Copy, Debug)]
struct Puff {
    t: f64,
    at: W2,
    n: u64,
    seed: u64,
}

/// Something said out loud.
#[derive(Clone, Copy, Debug)]
struct Word {
    t: f64,
    life: f64,
    text: &'static str,
    /// Its middle on the screen, for a goose on the left.
    at: P2,
}

/// Everything that lies and flies about.
#[derive(Clone, Debug, Default)]
pub(super) struct Things {
    k: usize,
    /// The enemy's colour.
    col: Rgb,
    lies: Vec<Lie>,
    /// Where each of them came off ([`Things::off`]).
    offs: OnceLock<Vec<Option<Off>>>,
    breaks: Vec<Break>,
    flights: Vec<Flight>,
    used: Vec<Used>,
    puffs: Vec<Puff>,
    words: Vec<Word>,
    /// When everything is tidied up.
    end: f64,
    /// When the letters fly home (it lost).
    home: f64,
}

/// How long pieces lie about, and feathers fall (seconds).
const PIECES: f64 = 0.75;
const FEATHERS: f64 = 1.5;
/// How long a print stays.
const PRINT: f64 = 2.4;
/// The height a number falls from if it had no pop-up, ring units.
const HIGH: f64 = 1.75;

/// Where letter `n` (from 0) lies in the heap: px from its foot, and how it is turned.
fn nest(n: usize) -> (P2, f64) {
    const LAID: [(P2, f64); 12] = [
        ((1.0, 0.0), -0.25),
        ((-15.0, 3.0), 0.45),
        ((16.0, 4.0), 0.20),
        ((-7.0, 11.0), 1.45),
        ((8.5, 13.0), -0.9),
        ((-8.0, -9.0), -0.5),
        ((9.0, -8.0), 0.7),
        ((-20.0, 12.0), -1.3),
        ((22.0, 13.0), 1.2),
        ((0.0, -18.0), 0.15),
        ((0.0, 17.0), 0.3),
        ((-13.0, -18.0), 0.9),
    ];
    LAID[n % LAID.len()]
}

/// A hop: 1 in the middle of `a` 0 to 1, 0 outside.
fn hop(a: f64) -> f64 {
    if (0.0..1.0).contains(&a) {
        4.0 * a * (1.0 - a)
    } else {
        0.0
    }
}

impl Lie {
    /// Where it is at `t`, how high (ring units), how it is turned.
    fn place(&self, t: f64) -> (W2, f64, f64) {
        let u = ((t - self.t0) / (self.lands - self.t0)).clamp(0.0, 1.0);
        let q = [lerp(self.from[0], self.to[0], u), lerp(self.from[1], self.to[1], u)];
        let a = t - self.lands;
        let h = if a < 0.0 {
            // a small jump off the ball, then down
            HIGH * (1.0 - u * u) + 0.25 * hop(u / 0.6)
        } else {
            0.42 * hop(a / 0.24) + 0.12 * hop((a - 0.24) / 0.15)
        };
        let rock = if a < 0.0 {
            self.tilt * u + 0.5 * dmath::sin(u * 7.0) * (1.0 - u)
        } else {
            self.tilt + 0.30 * dmath::exp(-a * 9.0) * dmath::sin(a * 40.0)
        };
        (q, h, rock)
    }
}

/// A webbed print at `at`, the toes toward `yaw`.
fn print(cv: &mut Canvas, at: P2, yaw: f64, s: f64, col: Rgb) {
    let p = |u: f64, v: f64| {
        let q = turned((u * s, v * s), yaw);
        (at.0 + q.0, at.1 + 0.6 * q.1)
    };
    let web = [
        p(-3.0, 0.0),
        p(6.5, -5.4),
        p(5.6, -2.6),
        p(9.0, 0.0),
        p(5.6, 2.6),
        p(6.5, 5.4),
    ];
    fill(cv, &web, col, None);
}

/// The sound of a honk: three arcs that run out of the beak at `at` along `a`, `u` (0 to 1) of the way.
pub(super) fn rings(cv: &mut Canvas, at: P2, a: f64, u: f64, loud: f64, s: f64) {
    for i in 0..3 {
        let v = u * 1.5 - 0.22 * f64::from(i);
        if !(0.05..1.0).contains(&v) {
            continue;
        }
        let r = (9.0 + (20.0 + 14.0 * loud) * v) * s;
        let open = 0.52 - 0.12 * v;
        let thick = (2.6 * (1.0 - v) + 0.7) * s;
        let mut line = |w: f64, col: Rgb| {
            let edge = |r: f64, back: bool| {
                (0..=8).map(move |j| {
                    let j = if back { 8 - j } else { j };
                    let b = a + open * (f64::from(j) / 4.0 - 1.0);
                    add(at, mul(dir(b), r))
                })
            };
            let p: Vec<P2> = edge(r - w, false).chain(edge(r + w, true)).collect();
            fill(cv, &p, col, None);
        };
        line(0.5 * thick + 1.0, OUT);
        line(0.5 * thick, [255, 250, 232]);
    }
}

/// The shape on `cv`, a little wider, as light of the colour `col` on the floor `arr`.
fn pool(cv: &Canvas, arr: &mut Img<f32>, col: Rgb, a: f64) {
    const WIDE: i32 = 3;
    let has = |x: i32, y: i32| cv.get(x, y).is_some();
    for y in (cv.y0 - WIDE).max(0)..(cv.y0 + cv.h + WIDE).min(H as i32) {
        for x in (cv.x0 - WIDE).max(0)..(cv.x0 + cv.w + WIDE).min(W as i32) {
            let near = (-WIDE..=WIDE).any(|j| {
                let r = WIDE - j.abs();
                (-r..=r).any(|i| has(x + i, y + j))
            });
            if near {
                for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip(col) {
                    *v = lerp(f64::from(*v), f64::from(c), a) as f32;
                }
            }
        }
    }
}

impl Things {
    /// Reads them from the events of side `k`'s goose and from its performance; `col` is the enemy's colour.
    pub fn read(p: &PictureCtx, k: usize, track: &Track, board: &Board, col: Rgb) -> Things {
        let end = p.show.grid.t_glide - 0.15;
        let mut s = Things {
            k,
            col,
            end,
            home: if p.win == k { f64::INFINITY } else { p.t_hs + HOME },
            ..Things::default()
        };
        let last = p.t_ko + 1e-6;
        let number = |value: i64| Thing::Number {
            value,
            rim: col,
            turn: 0.0,
        };
        // when each number is picked up, or falls to dust
        for (n, e) in mine(p, k, "tn_drop").filter(|e| e.t <= last).enumerate() {
            let id = e.i(3);
            let of = |kind: &'static str| {
                mine(p, k, kind)
                    .find(|q| q.i(3) == id && q.t >= e.t && q.t <= last)
                    .map(|q| q.t)
            };
            let (taken, gone) = (of("tn_snap"), of("tn_gone"));
            let end = taken.or(gone).unwrap_or(p.t_hs + 0.5 + 0.1 * n as f64);
            s.lies.push(Lie {
                thing: number(e.i(4)),
                from: [e.f(5), e.f(6)],
                to: [e.f(7), e.f(8)],
                t0: e.t,
                lands: e.f(9),
                end,
                crumbles: taken.is_none(),
                tilt: 0.62 * (dice(31, n as u64) - 0.5),
                seed: 100 + n as u64,
                first: if e.f(12) < e.t - 1e-3 { e.f(12) } else { 0.0 },
            });
        }
        // what it hits with breaks on them
        for (n, e) in mine(p, k, "tn_whack").filter(|e| e.t <= last).enumerate() {
            let (how, hit, what) = (e.i(3), e.i(4), e.i(7));
            let at = [e.f(5), e.f(6)];
            let seed = 300 + n as u64;
            if hit != 0 {
                s.puffs.push(Puff {
                    t: e.t,
                    at: p.fighter(k, e.t).p,
                    n: if how == 1 || how == 3 { 5 } else { 2 },
                    seed,
                });
            }
            let stuck = hit == 0 && mine(p, k, "tn_stuck").any(|q| (q.t - e.t).abs() < 1e-6);
            if what != 0 || stuck {
                continue;
            }
            let me = p.fighter(k, e.t).p;
            let v = [at[0] - me[0], at[1] - me[1]];
            let a = flat(drawn(dmath::atan2(v[1], v[0])) - 0.5 * e.f(9));
            s.breaks.push(Break {
                t: e.t + HOLD,
                thing: number(e.i(8)),
                at,
                high: if hit == 0 { 0.1 } else { R + 0.1 },
                grip: mul(dir(a), -30.0),
                ang: if dmath::cos(a) >= 0.0 { a } else { a + PI },
                blow: mul(dir(a), 46.0),
                s: 1.0,
                seed,
            });
        }
        // the lit end of the bar flies off
        for (n, e) in mine(p, k, "tn_piece").filter(|e| e.t <= last).enumerate() {
            let at = [e.f(5), e.f(6)];
            let me = p.fighter(k, e.t).p;
            let a = flat(drawn(dmath::atan2(at[1] - me[1], at[0] - me[0])));
            s.breaks.push(Break {
                t: e.t,
                thing: Thing::Bar {
                    lit: 1.0,
                    col,
                    cut: Cut::Outer,
                    bend: 0.0,
                    stretch: 0.7,
                },
                at,
                high: R + 0.1,
                grip: mul(dir(a), 20.0),
                ang: a + PI,
                blow: mul(dir(a), 40.0),
                s: 0.9,
                seed: 500 + n as u64,
            });
        }
        for e in mine(p, k, "tn_fly").filter(|e| e.t <= last) {
            let Some(thing) = track.threw(e.t) else { continue };
            let t1 = e.f(9);
            let end = mine(p, k, "tn_whack")
                .find(|q| q.t >= e.t && q.i(3) == 2)
                .map_or(t1, |q| q.t.min(t1))
                .min(p.t_hs);
            s.flights.push(Flight {
                thing,
                from: [e.f(5), e.f(6)],
                to: [e.f(7), e.f(8)],
                t0: e.t,
                t1,
                end,
            });
        }
        for (n, e) in mine(p, k, "tn_heap").filter(|e| e.t <= last).enumerate() {
            let ch = e.s(3).chars().next().unwrap_or('?');
            // (from where it broke, if it was thrown)
            let hit = mine(p, k, "tn_whack").find(|q| (q.t - e.t).abs() < 1e-6);
            let wait = if hit.is_some() { HOLD } else { 0.0 };
            s.used.push(Used {
                ch,
                rim: if n == 0 && ch == 'F' { GOLD } else { col },
                from: hit.map_or(p.fighter(k, e.t).p, |q| [q.f(5), q.f(6)]),
                t0: e.t + wait,
                lands: e.f(5),
                n,
                slot: board.slot(p.t_hs + HOME + NEXT * n as f64 + FLY),
            });
        }
        for (n, h) in track.hurts.iter().enumerate() {
            if h.hp >= 2.5 {
                s.puffs.push(Puff {
                    t: h.t,
                    at: p.fighter(k, h.t).p,
                    n: (1.0 + h.hp / 2.6).min(7.0) as u64,
                    seed: 700 + n as u64,
                });
            }
        }
        // (beside the ropes, where nothing else is)
        for e in mine(p, k, "tn_rip").filter(|e| e.t <= last) {
            s.words.push(Word {
                t: e.t,
                life: 0.42,
                text: "SPROING!",
                at: (76.0, 398.0),
            });
        }
        for e in mine(p, k, "tn_bonk").filter(|e| e.t <= last) {
            s.words.push(Word {
                t: e.t,
                life: 0.32,
                text: "BONK!",
                at: if e.i(3) == 1 { (292.0, 398.0) } else { (76.0, 398.0) },
            });
        }
        if let Some(thing) = track.last {
            let me = p.fighter(k, p.t_hs).p;
            s.breaks.push(Break {
                t: p.t_hs,
                thing,
                at: me,
                high: 2.0,
                grip: (0.0, 0.0),
                ang: if track.at(p.t_hs).is_some_and(|m| m.side > 0.5) {
                    PI
                } else {
                    0.0
                },
                blow: (0.0, 60.0),
                s: 1.0,
                seed: 900,
            });
        }
        s
    }

    /// Where the pop-up of number `i` stood when it came off.
    fn off(&self, p: &PictureCtx, i: usize) -> Option<Off> {
        self.offs.get_or_init(|| {
            (self.lies.iter())
                .map(|l| {
                    if l.first <= 0.0 {
                        return None;
                    }
                    let t = l.t0 - 1e-4;
                    let cam = p.camera(t);
                    let (at, cell) = p.number_spot(&cam, self.k, l.first, t)?;
                    let from = screen(&cam, l.from, HIGH);
                    Some(Off {
                        by: (at.0 - from.0, at.1 - from.1),
                        s: cell * 7.0 / l.thing.size().1,
                    })
                })
                .collect()
        })[i]
    }

    /// The foot of the heap: in its own corner, inside the ropes.
    fn corner(&self) -> W2 {
        if self.k == 0 { [-2.36, 2.36] } else { [2.36, -2.36] }
    }

    /// What lies flat on the floor: prints, shadows.
    pub fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, track: &Track, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, f.t);
        let mid = screen(cam, [0.0; 2], 0.0);
        // prints, in four ages; dark on a bright floor, bright on a dark one
        let dark = p.dark_floor();
        let ink: Rgb = if dark > 0.3 { [150, 140, 170] } else { [34, 26, 48] };
        for age in 0..4 {
            let (a, b) = (f64::from(age) / 4.0 * PRINT, f64::from(age + 1) / 4.0 * PRINT);
            let mut some = track
                .prints
                .iter()
                .filter(|q| t - q.0 >= a && t - q.0 < b && t < self.end)
                .peekable();
            if some.peek().is_some() {
                let mut cv = Canvas::round(mid, 185, 150);
                for &(_, q, yaw, _) in some {
                    print(&mut cv, screen(cam, q, 0.0), flat(yaw), scale(cam, q, 0.0), ink);
                }
                cv.lay_over(arr, lerp(0.34, 0.60, dark) * (1.0 - f64::from(age) / 4.0));
            }
        }
        // a black floor swallows a shadow, and the dark edge of what lies there: a pool of its own light instead
        let shade = |cv: Canvas, arr: &mut Img<f32>| {
            if dark > 0.3 {
                pool(&cv, arr, self.col, 0.34 * dark);
            } else {
                cv.lay_over(arr, 0.42);
            }
        };
        for l in self.lies.iter().filter(|l| t >= l.t0 && t < l.end) {
            let (q, h, tilt) = l.place(t);
            let at = screen(cam, q, 0.0);
            let mut cv = Canvas::round(at, 60, 50);
            l.thing.shadow(&mut cv, at, tilt, scale(cam, q, 0.0), 4.0 * h);
            shade(cv, arr);
        }
        for u in self.used.iter().filter(|u| t >= u.lands && t < self.end.min(self.home)) {
            let at = self.nest_at(cam, u.n);
            let mut cv = Canvas::round(at, 30, 30);
            letter(u).shadow(&mut cv, at, nest(u.n).1, 0.9 * scale(cam, self.corner(), 0.0), 0.0);
            shade(cv, arr);
        }
    }

    fn nest_at(&self, cam: &Cam, n: usize) -> P2 {
        let s = scale(cam, self.corner(), 0.0);
        add(screen(cam, self.corner(), 0.0), mul(nest(n).0, 0.9 * s))
    }

    /// What stands and flies among the balls.
    pub fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>, track: &Track) -> Vec<Prop> {
        let (cam, t) = (f.cam, f.t);
        let mut out = Vec::new();
        if t < p.show.grid.t_fight || t >= p.show.grid.t_glide {
            return out;
        }
        for (i, l) in (self.lies.iter().enumerate()).filter(|(_, l)| t >= l.t0 && t < l.end + PIECES) {
            let (q, h, mut tilt) = l.place(t.min(l.end));
            let (mut at, mut s) = (screen(cam, q, h), scale(cam, q, h));
            if t < l.lands
                && let Some(off) = self.off(p, i)
            {
                // it comes off where its pop-up stood
                let u = 1.0 - (t - l.t0) / (l.lands - l.t0);
                at = add(at, mul(off.by, u));
                s = lerp(s, off.s, u * u);
            }
            if t < l.end {
                // it shakes when somebody runs past
                for b in f.fs {
                    let d = [b.p[0] - q[0], b.p[1] - q[1]];
                    let near = 1.0 - smooth(0.5, 1.0, (d[0] * d[0] + d[1] * d[1]).sqrt());
                    tilt += 0.10 * near * dmath::sin(t * 50.0);
                }
                let mut cv = Canvas::round(at, 60, 40);
                l.thing.lying(&mut cv, at, tilt, s);
                out.push(Prop::new(cv, depth(cam, q, 0.0)));
            } else if l.crumbles {
                let mut cv = Canvas::round(at, 80, 60);
                let back = mul(dir(tilt), -0.5 * l.thing.size().0 * s);
                let u = (t - l.end) / PIECES;
                chips(&mut cv, &l.thing, add(at, back), tilt, s, (0.0, 0.0), u, l.seed);
                out.push(Prop::new(cv, depth(cam, q, 0.0)));
            }
        }
        for b in self.breaks.iter().filter(|b| t >= b.t && t < b.t + PIECES) {
            let at = screen(cam, b.at, b.high);
            let s = scale(cam, b.at, b.high);
            let mut cv = Canvas::round(at, 130, 100);
            let grip = add(at, mul(b.grip, s));
            let u = (t - b.t) / PIECES;
            chips(&mut cv, &b.thing, grip, b.ang, b.s * s, mul(b.blow, s), u, b.seed);
            out.push(Prop::new(cv, depth(cam, b.at, b.high) - 0.7));
        }
        for q in self.flights.iter().filter(|q| t >= q.t0 && t < q.end) {
            let u = (t - q.t0) / (q.t1 - q.t0).max(1e-3);
            let at = [lerp(q.from[0], q.to[0], u), lerp(q.from[1], q.to[1], u)];
            let h = R + 0.35 + 0.5 * hop(u);
            let c = screen(cam, at, h);
            let s = scale(cam, at, h);
            let a = flat(drawn(dmath::atan2(q.to[1] - q.from[1], q.to[0] - q.from[0])));
            let mut cv = Canvas::round(c, 80, 80);
            // three ghosts of where it was
            for i in (1..4).rev() {
                let w = add(c, mul(dir(a), -9.0 * f64::from(i) * s));
                cv.disc(w, (7.0 - 1.6 * f64::from(i)) * s, [255, 250, 236]);
            }
            let spin = -(t - q.t0) * 19.0 * if dmath::cos(a) >= 0.0 { 1.0 } else { -1.0 };
            let half = match q.thing {
                Thing::Letter { .. } => 0.0,
                _ => 0.5 * q.thing.size().0 * s,
            };
            q.thing.draw(&mut cv, add(c, mul(dir(spin), -half)), spin, s, 1.0);
            out.push(Prop::new(cv, depth(cam, at, h)));
        }
        self.heap(cam, t, &mut out);
        self.feathers(cam, t, &mut out);
        // dust where it scrapes along
        for &(t0, q, v) in track.skids.iter().filter(|s| t >= s.0 && t < s.0 + 0.7) {
            let speed = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
            for i in 0..6 {
                let born = t0 + 0.035 * f64::from(i);
                let a = (t - born) / 0.42;
                if !(0.0..1.0).contains(&a) {
                    continue;
                }
                let r = |n: u64| dice(t0.to_bits(), 10 * i as u64 + n);
                let along = 0.18 * f64::from(i);
                let w = [
                    q[0] + v[0] / speed * along + D[0] * 0.4 + 0.5 * (r(1) - 0.5),
                    q[1] + v[1] / speed * along + D[1] * 0.4 + 0.5 * (r(2) - 0.5),
                ];
                let c = screen(cam, w, 0.05 + 0.35 * a);
                let mut cv = Canvas::round(c, 12, 12);
                cv.disc(c, 1.5 + 3.0 * a.sqrt(), [226, 220, 232]);
                out.push(Prop {
                    cv,
                    z: depth(cam, w, 0.0),
                    a: 0.55 * (1.0 - a),
                });
            }
        }
        out
    }

    /// The letters it has used: on their way, in the heap, and home again if it lost.
    fn heap(&self, cam: &Cam, t: f64, out: &mut Vec<Prop>) {
        let foot = self.corner();
        let s = 0.9 * scale(cam, foot, 0.0);
        for u in self.used.iter().filter(|u| t >= u.t0) {
            let (_, tilt) = nest(u.n);
            let rest = self.nest_at(cam, u.n);
            let thing = letter(u);
            let z = depth(cam, foot, 0.0) - 0.004 * u.n as f64;
            let away = t - self.home - NEXT * u.n as f64;
            if t < u.lands {
                // over its shoulder, turning
                let v = (t - u.t0) / (u.lands - u.t0);
                let q = [lerp(u.from[0], foot[0], v), lerp(u.from[1], foot[1], v)];
                let h = lerp(R + 0.5, 0.1, v) + 2.1 * hop(v);
                let at = screen(cam, q, h);
                let mut cv = Canvas::round(at, 40, 40);
                let turn = lerp(TAU * 1.5 * if self.k == 0 { 1.0 } else { -1.0 }, tilt, v);
                thing.lying(&mut cv, at, turn, lerp(1.15, 0.9, v) * scale(cam, q, h));
                out.push(Prop::new(cv, depth(cam, q, h)));
            } else if away > 0.0 {
                // home to the score board
                let v = away / FLY;
                if v < 1.0 {
                    // (the F leaves by the top: its word comes back with the next fight)
                    let to = u.slot.unwrap_or((180.0, -40.0));
                    let e = v * v;
                    let at = (lerp(rest.0, to.0, e), lerp(rest.1, to.1, e) - 120.0 * hop(v));
                    let mut cv = Canvas::round(at, 40, 40);
                    thing.lying(&mut cv, at, tilt * (1.0 - v) + TAU * v, s * lerp(1.1, 0.5, v));
                    out.push(Prop::new(cv, 0.5));
                }
            } else if t < self.end {
                let a = t - u.lands;
                let bounce = 7.0 * hop(a / 0.2) + 2.0 * hop((a - 0.2) / 0.12);
                let tidy = 1.0 - smooth(self.end - 0.3, self.end, t);
                let at = (rest.0, rest.1 - bounce);
                let mut cv = Canvas::round(at, 30, 30);
                thing.lying(&mut cv, at, tilt, s * tidy.max(0.05));
                // it has done its work: a little in the shade
                let dim = 0.26 * smooth(0.0, 0.5, a);
                cv.recolour(|_, _, c| mix(c, [46, 38, 70], dim));
                out.push(Prop::new(cv, z));
            }
        }
    }

    /// Loose feathers: thrown up, then rocking down to the floor.
    fn feathers(&self, cam: &Cam, t: f64, out: &mut Vec<Prop>) {
        for q in self.puffs.iter().filter(|q| t >= q.t && t < q.t + FEATHERS) {
            let a = t - q.t;
            for i in 0..q.n {
                let r = |n: u64| dice(q.seed, 13 * i + n);
                let go = (1.0 - dmath::exp(-a * 6.0)) * (0.45 + 0.75 * r(0));
                let w = TAU * r(1);
                let sway = 0.13 * dmath::sin(a * (5.0 + 2.0 * r(2)) + 6.0 * r(3));
                let at = [
                    q.at[0] + go * dmath::cos(w) + U[0] * sway,
                    q.at[1] + go * dmath::sin(w) + U[1] * sway,
                ];
                let up = R + 0.3 + (1.0 - dmath::exp(-a * 7.0)) * (0.5 + 0.7 * r(4));
                let h = (up - (0.85 + 0.4 * r(5)) * (a - 0.12).max(0.0)).max(0.02);
                let c = screen(cam, at, h);
                let mut cv = Canvas::round(c, 16, 16);
                let rot = PI * (r(6) - 0.5) + 1.1 * dmath::cos(a * (5.0 + 2.0 * r(2)) + 6.0 * r(3));
                feather(&mut cv, c, rot, 0.85 * scale(cam, at, h), [255, 253, 246]);
                out.push(Prop {
                    cv,
                    z: depth(cam, at, h),
                    a: 1.0 - smooth(FEATHERS - 0.35, FEATHERS, a),
                });
            }
        }
    }

    /// What goes over everything in the ring: words.
    pub fn over(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        for w in self.words.iter().filter(|w| f.t >= w.t && f.t < w.t + w.life) {
            let a = f.t - w.t;
            let x = if self.k == 0 { w.at.0 } else { 360.0 - w.at.0 };
            let size = if a < 0.05 { 3 } else { 2 };
            let cv = word(
                (x, w.at.1 - 10.0 * a / w.life),
                w.text,
                size,
                [255, 250, 220],
                GOLD,
                0.2,
            );
            cv.lay_over(arr, 1.0 - smooth(0.75 * w.life, w.life, a));
        }
    }
}

fn letter(u: &Used) -> Thing {
    Thing::Letter { ch: u.ch, rim: u.rim }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lie() -> Lie {
        Lie {
            thing: Thing::Bread,
            from: [0.0, 0.0],
            to: [1.0, -1.0],
            t0: 5.0,
            lands: 5.36,
            end: 9.0,
            crumbles: true,
            tilt: 0.2,
            seed: 1,
            first: 0.0,
        }
    }

    /// A number falls from over the ball, bounces, and then lies still where the engine says it is.
    #[test]
    fn a_number_comes_to_rest_where_it_should() {
        let l = lie();
        assert!(l.place(5.0).1 > 1.7);
        let mut was = l.place(5.0).1;
        for i in 1..=200 {
            let h = l.place(5.0 + 0.36 * f64::from(i) / 200.0).1;
            assert!((h - was).abs() < 0.05, "no jump on the way");
            was = h;
        }
        assert!(was < 1e-9, "down on time");
        assert!(l.place(5.48).1 > 0.3, "it bounces");
        let (q, h, tilt) = l.place(7.0);
        assert_eq!((q, h), ([1.0, -1.0], 0.0));
        assert!((tilt - 0.2).abs() < 1e-3);
    }

    /// The first letters of the heap lie side by side, not on each other.
    #[test]
    fn the_heap_can_be_read() {
        for i in 0..5 {
            for j in 0..i {
                let (a, b) = (nest(i).0, nest(j).0);
                let d = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
                assert!(d.0 > 7.0 || d.1 > 7.0, "{i} on {j}");
            }
        }
    }
}
