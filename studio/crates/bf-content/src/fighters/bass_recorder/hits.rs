//! GREATEST HITS, the BASS RECORDER's low special, in the picture (`bf_sim::brain::recorder::hits` fights it): the reel jams with a SQUEAK,
//! tape squirts out of every finger hole, over the enemy and the ropes; a giant yellow pencil drops into the enemy as into the hub
//! of a cassette and winds eight turns until it is a mummy; then the fight's three biggest hits play again, counted down like a chart,
//! and the enemy is let go like a top.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::Surface;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::playback::{Double, double, round_shadow, splash};
use super::tape::{
    self, CREAM, INK, Made, Rib, Shine, Sign, Sprites, U, W2, WHITE, Wound, add, back_out, lerp, lerp2, mix, ss, stamp,
};
use super::vfx::{self, P2};

// the engine's numbers (bf_sim::brain::recorder::hits)
const BURST: f64 = 1.0;
const WRAP: f64 = 2.0;
const PENCIL: f64 = 3.0;
const TURNS: f64 = 4.0;
const AT: [f64; 3] = [8.0, 9.0, 10.0];

/// How fat the mummy is, as a share of the ball.
const FAT: f64 = 1.34;
/// The pencil: its length and half its width in pixels.
const LONG: f64 = 128.0;
const HALF: f64 = 9.5;
const YELLOW: V3 = [255.0, 200.0, 36.0];

/// One hit of the chart, played again: when, its number, where the enemy is, which way it goes.
#[derive(Clone, Copy, Debug)]
struct Shot {
    t: f64,
    no: i64,
    at: W2,
    way: W2,
    /// Its damage as the picture counts it.
    dmg: i64,
}

/// One GREATEST HITS.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// Its first beat (the engine puts it off while the enemy is out of reach).
    t0: f64,
    beat: f64,
    burst: Option<f64>,
    from: W2,
    at: W2,
    pencil: Option<f64>,
    turns: Vec<f64>,
    shots: Vec<Shot>,
    /// The damage of the chart's hit that has just landed.
    landed: i64,
    yank: Option<(f64, W2, W2)>,
    broke: Option<f64>,
}

/// Reads one event into the runs; `hp_x` is how many points the picture shows for one of the engine's.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event, hp_x: f64) {
    if e.kind == "bg_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            burst: None,
            from: [e.f(5), e.f(6)],
            at: [e.f(7), e.f(8)],
            pencil: None,
            turns: Vec::new(),
            shots: Vec::new(),
            landed: 0,
            yank: None,
            broke: None,
        });
        return;
    }
    let Some(r) = runs.last_mut() else {
        return;
    };
    match e.kind.as_str() {
        "bg_burst" => {
            r.burst = Some(e.t);
            r.from = [e.f(3), e.f(4)];
            r.at = [e.f(5), e.f(6)];
            r.t0 = e.f(7);
        }
        "bg_pencil" => r.pencil = Some(e.t),
        "bg_turn" => r.turns.push(e.t),
        "bg_hit" => r.shots.push(Shot {
            t: e.t,
            no: e.i(3),
            at: [e.f(4), e.f(5)],
            way: [e.f(6), e.f(7)],
            dmg: r.landed,
        }),
        "hit" => r.landed = (e.f(4) * hp_x).round() as i64,
        "bg_yank" => r.yank = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)])),
        "bg_break" => r.broke = Some(e.t),
        _ => {}
    }
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// When the enemy is let go.
    fn lets_go(&self) -> Option<f64> {
        self.yank.map(|y| y.0).or(self.broke)
    }

    /// How many eighth turns it has been wound at `t`, each with a little too much and back.
    fn wound(&self, t: f64) -> f64 {
        self.turns
            .iter()
            .filter(|&&tt| tt <= t)
            .map(|&tt| back_out((t - tt) / (0.42 * self.beat)))
            .sum()
    }

    /// How much of the enemy is wrapped at `t` (0 to 1).
    fn wrap(&self, t: f64) -> f64 {
        if self.burst.is_none_or(|tb| t < tb) {
            return 0.0;
        }
        let up = 0.34 * ss(WRAP - 0.15, PENCIL - 0.1, self.b(t)) + 0.66 * (self.wound(t) / 8.0).min(1.0);
        match self.lets_go().filter(|&g| t >= g) {
            Some(g) => up * (1.0 - ss(0.1, 1.5, (t - g) / self.beat)),
            None => up,
        }
    }
}

/// The run at `t`.
fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter()
        .rev()
        .find(|r| r.t0 <= t)
        .filter(|r| r.lets_go().is_none_or(|g| t < g + 2.4 * r.beat))
}

/// How hard its own reel is jammed at `t`: 0 to 1.
pub(super) fn jammed(runs: &[Run], t: f64) -> f64 {
    at_t(runs, t).map_or(0.0, |r| {
        let b = r.b(t);
        ss(0.0, 0.2, b) * (1.0 - ss(BURST + 0.6, BURST + 1.2, b))
    })
}

/// Whether it is under way at `t` (its own lamp burns then, its standard attack rests).
pub(super) fn on(runs: &[Run], t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| r.lets_go().is_none_or(|g| t < g))
}

// ------------------------------------------------------------------ the tape in the air

/// The long tapes between the recorder and the enemy at `t`: one goes straight to it, two are thrown wide round its far side and hauled in;
/// from the first turn on only the straight one is left, taut.
fn tapes(r: &Run, p: &PictureCtx, k: usize, t: f64) -> Vec<Vec<Rib>> {
    let Some(tb) = r.burst.filter(|&tb| t >= tb) else {
        return Vec::new();
    };
    let me = p.run.p(p.sim_i(t), k);
    let foe = p.run.p(p.sim_i(t), 1 - k);
    let b = r.b(t);
    let out = (t - tb) / r.beat;
    let gone = r.lets_go().filter(|&g| t >= g).map(|g| (t - g) / r.beat);
    if gone.is_some_and(|a| a > 0.7) {
        return Vec::new();
    }
    let wound = r.wound(t);
    // a jerk with every turn
    let jerk = r
        .turns
        .iter()
        .filter(|&&tt| tt <= t)
        .map(|&tt| dmath::exp(-12.0 * (t - tt)))
        .fold(0.0, f64::max);
    let to = tape::unit([foe[0] - me[0], foe[1] - me[1]]);
    let nn = [-to[1], to[0]];
    let mut all = Vec::new();
    for j in 0..3 {
        let side = [0.0, 1.0, -1.0][j];
        let hauled = if j == 0 { 0.0 } else { ss(WRAP + 0.2, TURNS + 0.5, b) };
        if hauled >= 1.0 {
            continue;
        }
        // one after the other out of its holes
        let grown = ss(0.0, 0.85, out - 0.16 * j as f64);
        let shown = gone.map_or(1.0, |a| 1.0 - a / 0.7);
        if grown <= 0.0 {
            continue;
        }
        let wide = side * lerp(2.0, 0.75, hauled);
        // out to the side, round its back, and onto it from behind
        let at = [
            me,
            add(add(me, nn, 1.1 * wide), to, 0.9),
            add(add(foe, nn, 1.15 * wide), to, lerp(1.2, 0.5, hauled)),
            add(foe, to, if j == 0 { -0.35 } else { 0.35 }),
        ];
        let calm = ss(TURNS - 0.4, TURNS + 0.2, b);
        let count = 34;
        let pts: Vec<W2> = (0..=count)
            .map(|i| {
                let u = grown * shown * f64::from(i) / f64::from(count);
                let v = 1.0 - u;
                let q = if j == 0 {
                    lerp2(at[0], at[3], u)
                } else {
                    let w = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
                    let sum = |c: usize| (0..4).map(|n| w[n] * at[n][c]).sum::<f64>();
                    [sum(0), sum(1)]
                };
                let bow = dmath::sin(PI * u);
                let wave = bow * (0.26 * (1.0 - calm) + 0.05 * jerk) * dmath::sin(6.0 * u - 11.0 * t + 1.7 * j as f64);
                let whip = if gone.is_some() {
                    0.5 * u * dmath::sin(9.0 * u + 20.0 * t)
                } else {
                    0.0
                };
                add(q, nn, wave + whip)
            })
            .collect();
        let mut ribs = tape::ribs(
            &pts,
            0.30,
            -0.5 * wound - 2.0 * t,
            if j == 0 { 0.8 + 0.25 * jerk } else { 0.9 },
        );
        // it squirts up in arcs, and comes down on the enemy
        let fly = (1.0 - ss(0.75, 1.5, out)) * [1.0, 1.7, 1.4][j];
        for (i, q) in ribs.iter_mut().enumerate() {
            let u = i as f64 / f64::from(count);
            q.y += fly * dmath::sin(PI * (grown * u).min(1.0)) + 0.15 * u;
        }
        all.push(ribs);
    }
    all
}

/// The tapes' shadows and the pencil's, on the lit canvas.
pub(super) fn overlay(runs: &[Run], p: &PictureCtx, k: usize, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
    let t = f.t.min(p.t_ko);
    let Some(r) = at_t(runs, t) else {
        return;
    };
    for ribs in tapes(r, p, k, t) {
        tape::ribbon_shadow(arr, f.cam, &ribs, 0.28);
    }
    let b = r.b(t);
    if (PENCIL - 2.2..PENCIL).contains(&b) && r.broke.is_none() {
        // something is coming down
        let u = ss(PENCIL - 2.2, PENCIL, b);
        round_shadow(arr, f, r.at, 0.0, 0.5 + 0.75 * u, 0.25 + 0.35 * u);
    }
}

/// The double of the chart's hit that is on its way or has just landed: its number in the chart (0 to 2), and the beats until it lands.
fn shot(r: &Run, b: f64) -> Option<(usize, f64)> {
    AT.iter()
        .enumerate()
        .find(|(_, at)| (*at - 0.46..*at + 0.22).contains(&b))
        .map(|(i, at)| (i, at - b))
        .filter(|_| r.broke.is_none())
}

/// Which way the chart's hit `i` goes (its event tells; until then the picture looks ahead).
fn way_of(r: &Run, i: usize) -> W2 {
    r.shots.get(i).map_or(U, |s| s.way)
}

/// The depth of the double on its way.
pub(super) fn item(runs: &[Run], p: &PictureCtx, f: &FrameCtx<'_>) -> Option<f64> {
    let r = at_t(runs, f.t).filter(|_| f.t < p.t_ko)?;
    let (i, left) = shot(r, r.b(f.t)).filter(|(i, _)| r.shots.len() > *i)?;
    let q = path(r, i, left);
    Some(vfx::at(f.cam, q[0], q[1], R).z - 0.2)
}

fn size(i: usize) -> f64 {
    [1.05, 1.25, 1.6][i]
}

/// Where the double is, `left` beats before it lands.
fn path(r: &Run, i: usize, left: f64) -> W2 {
    let way = way_of(r, i);
    let touch = R * (FAT + size(i)) * 0.90;
    let run = (left / 0.46).clamp(0.0, 1.0);
    let back = (-left / 0.22).clamp(0.0, 1.0);
    let far = touch + 1.9 * (1.0 - (1.0 - run) * (1.0 - run)) + 0.5 * back;
    let at = r.shots.get(i).map_or(r.at, |s| s.at);
    add(at, way, -far)
}

/// Draws that double.
pub(super) fn draw(runs: &[Run], p: &PictureCtx, k: usize, cache: &Sprites, f: &FrameCtx<'_>, fr: &mut Frame) {
    let Some(r) = at_t(runs, f.t) else {
        return;
    };
    let Some((i, left)) = shot(r, r.b(f.t)) else {
        return;
    };
    let way = way_of(r, i);
    let (mut arr, mut depth) = (fr.array(), fr.depth());
    let one = Double {
        at: path(r, i, left),
        y: 0.0,
        size: size(i),
        grown: ss(0.46, 0.24, left).max(0.3),
        far: -7.0 * left,
        way,
        a: 1.0 - ss(0.08, 0.22, -left),
        squash: (1.0 - (left / 0.10).abs()).max(0.0),
        lit: if (-0.10..=0.0).contains(&left) { 0.8 } else { 0.0 },
        sign: left > 0.05,
        who: 1 - k,
        bias: -0.12,
    };
    if left > 0.0 {
        for (lag, a) in [(0.16, 0.25), (0.08, 0.45)] {
            if left + lag < 0.46 {
                let q = Double {
                    at: path(r, i, left + lag),
                    a,
                    sign: false,
                    ..one
                };
                double(p, cache, f, &mut arr, &mut depth, &q);
            }
        }
    }
    double(p, cache, f, &mut arr, &mut depth, &one);
    fr.set_array(&arr, Some(&depth));
}

/// The tapes, the stars of the hits, the string the top is let go from.
pub(super) fn over(
    runs: &[Run],
    p: &PictureCtx,
    k: usize,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    arr: &mut Img<f32>,
    depth: &Img<f32>,
) {
    let t = f.t.min(p.t_ko);
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let tight = ss(TURNS, TURNS + 1.0, r.b(t));
    let sh = Shine {
        speed: -3.0 - 3.0 * tight,
        gap: 0.9,
        flutter: 1.0 - 0.7 * tight,
        lit: 0.0,
    };
    for ribs in tapes(r, p, k, t) {
        tape::ribbon(arr, depth, f.cam, &ribs, t, &sh, 0.0);
    }
    for (i, s) in r.shots.iter().enumerate() {
        let age = f.t - s.t;
        let long = 0.26 + 0.06 * i as f64;
        if (0.0..long).contains(&age) {
            let q = add(s.at, s.way, -R * 1.1);
            splash(
                arr,
                depth,
                f,
                fr,
                q,
                s.way,
                age / long,
                [0.95, 1.2, 1.75][i.min(2)],
                60 + i as i64,
            );
        }
    }
    if let Some((ty, from, _)) = r.yank {
        let a = (t - ty) / r.beat;
        if (0.0..1.9).contains(&a) {
            // the string comes off it in a spiral, along the way it goes
            let n = 60;
            let (ta, tb) = (ty + (0.55 * (t - ty)).min(t - ty) * ss(0.5, 1.9, a), t);
            let pts: Vec<W2> = (0..=n)
                .map(|j| {
                    let u = f64::from(j) / f64::from(n);
                    let tt = lerp(ta, tb, u);
                    let q = if tt <= ty { from } else { p.run.p(p.sim_i(tt), 1 - k) };
                    let w = R * (1.25 - 0.35 * a) * (1.0 - 0.45 * (1.0 - u));
                    let ang = 26.0 * tt + 2.2 * TAU * u;
                    [q[0] + w * dmath::cos(ang), q[1] + w * dmath::sin(ang)]
                })
                .collect();
            let mut ribs = tape::ribs(&pts, 0.08, 0.0, 0.8 * (1.0 - ss(1.4, 1.9, a)));
            for (j, q) in ribs.iter_mut().enumerate() {
                q.y += 0.30 * (j as f64 / f64::from(n)) + 0.4 * tape::arc(a / 1.9);
            }
            tape::ribbon(
                arr,
                depth,
                f.cam,
                &ribs,
                t,
                &Shine {
                    speed: 7.0,
                    ..Shine::default()
                },
                0.0,
            );
        }
    }
}

// ------------------------------------------------------------------ on the finished picture

/// The mummy, the pencil and the words.
pub(super) fn after(runs: &[Run], p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else {
        return;
    };
    // the chart stands through a K.O. of its own
    chart(img, r, t);
    if t >= p.t_ko {
        return;
    }
    let b = r.b(t);
    let me = drawn.iter().find(|d| d.k == k && d.rp > 6.0);
    let foe = drawn.iter().find(|d| d.k != k && d.rp > 6.0);
    if let Some(d) = me
        && (0.1..2.1).contains(&b)
    {
        let pop = back_out(((b - 0.1) / 0.3).min(1.0));
        let shake = 1.5 * dmath::sin(70.0 * t) * (1.0 - ss(1.2, 1.8, b));
        let a = 1.0 - ss(1.75, 2.1, b);
        tape::sign(
            img,
            &Sign {
                text: "SQUEAK!",
                c: (d.s.0 + shake, d.s.1 - d.rp - 28.0 - 8.0 * pop),
                scale: 2,
                rock: 5.0,
                made: Made::Gold,
                holes: None,
                a,
            },
        );
        for j in 0..3 {
            tape::puff(
                img,
                (d.s.0 - 10.0, d.s.1 - 16.0),
                9.0,
                (b - 0.1 - 0.3 * f64::from(j)) / 0.6,
            );
        }
    }
    let Some(d) = foe else {
        return;
    };
    let full = r.wrap(t);
    if full > 0.02 {
        let turn = r.wound(t) * PI / 4.0;
        let since = r.shots.iter().rev().find(|s| s.t <= t).map_or(9.0, |s| t - s.t);
        let hop = r.turns.iter().rev().find(|&&x| x <= t).map_or(9.0, |&x| t - x);
        let squash = 0.20 * (1.0 - since / 0.14).max(0.0) + 0.05 * (1.0 - hop / 0.12).max(0.0);
        let free = r.lets_go().filter(|&g| t >= g).map_or(0.0, |g| 24.0 * (t - g));
        // it must cover the dial round the ball
        let rr = lerp(d.rp + 8.5, FAT * (d.rp + 4.0), ss(0.34, 1.0, full));
        let w = Wound {
            c: d.s,
            r: rr,
            z: 0.0,
            sx: 1.0 + squash,
            sy: 1.0 - squash,
            turn: tape::turn([0.12, 0.96, 0.25], turn + free),
            full: full * 1.02,
            a: 1.0,
            lit: if since < 0.05 { 0.7 } else { 0.0 },
        };
        tape::wrapped(img, &w);
        rim(img, &w, p.col[1 - k], full);
        if b > PENCIL - 1.0 && r.broke.is_none() {
            pencil(img, r, t, (d.s.0, d.s.1 - 0.34 * rr), rr);
        }
    } else if b > PENCIL - 1.0 && r.lets_go().is_none() {
        pencil(img, r, t, (d.s.0, d.s.1 - 0.34 * d.rp), d.rp);
    }
    words(img, r, t, d);
}

/// The pencil: down into the hub at `hub`, round with every turn, out again at the last hit.
fn pencil(img: &mut Img<u8>, r: &Run, t: f64, hub: P2, ball: f64) {
    let b = r.b(t);
    let out = r.yank.filter(|y| t >= y.0).map(|y| (t - y.0) / r.beat);
    let fall = ss(PENCIL - 0.55, PENCIL, b);
    let since = r.pencil.filter(|&tp| tp <= t).map_or(9.0, |tp| t - tp);
    // it hangs in the air first, turning over nothing
    let above = 210.0 * (1.0 - fall * fall);
    let wound = r.wound(t);
    let lean = match out {
        Some(a) => 5.0 * a,
        None => 0.10 * dmath::sin(0.8 * wound * PI) + 0.10 * dmath::sin(40.0 * since) * dmath::exp(-7.0 * since),
    };
    let up = out.map_or(above, |a| 230.0 * a - 60.0 * a * a);
    if up > 420.0 {
        return;
    }
    let deep = 14.0 * ss(0.0, 0.06, since.min(1.0)) * f64::from(u8::from(out.is_none() && since < 9.0));
    // the hub it stands in
    if out.is_none_or(|a| a < 0.3) && since < 9.0 {
        let (hx, hy) = (0.42 * ball, 0.24 * ball);
        for y in -(hy as i64) - 2..=hy as i64 + 2 {
            for x in -(hx as i64) - 2..=hx as i64 + 2 {
                let e = dmath::hypot(x as f64 / hx, y as f64 / hy);
                if e > 1.12 {
                    continue;
                }
                // the hub's six teeth
                let a = dmath::atan2(y as f64 / hy, x as f64 / hx) - wound * PI / 4.0;
                let tooth = e > 0.62 && dmath::cos(6.0 * a) > 0.55;
                let col = if e > 1.0 {
                    INK
                } else if e > 0.86 || tooth {
                    CREAM
                } else {
                    INK
                };
                img.mix((hub.0 + x as f64) as i32, (hub.1 + y as f64) as i32, col, 1.0);
            }
        }
    }
    let foot = (hub.0 + if out.is_some() { 0.45 * up } else { 0.0 }, hub.1 - up + deep);
    let cut = if since < 9.0 && out.is_none() { deep } else { -1.0 };
    let spin = wound * PI / 4.0 + out.unwrap_or(0.0) * 9.0;
    stamp(
        img,
        foot,
        -PI / 2.0 + lean,
        (-1.0, LONG + 24.0),
        (-HALF - 2.0, HALF + 2.0),
        &|x, y| {
            // `x` up the pencil from its point
            if x < cut {
                return None;
            }
            let wide = if x < 22.0 {
                HALF * (0.10 + 0.90 * x / 22.0)
            } else {
                HALF
            };
            let v = y / HALF;
            if y.abs() > wide + 1.4 || x > LONG + 21.4 {
                return None;
            }
            if y.abs() > wide || x < 0.0 || x > LONG + 20.0 {
                return Some(INK);
            }
            // which of the six faces is here, and how it is lit
            let a = dmath::asin(v.clamp(-1.0, 1.0)) + spin;
            let face = (a / (PI / 3.0)).floor();
            let mid = (face + 0.5) * PI / 3.0 - spin;
            let lit = 0.5 - 0.5 * dmath::sin(mid);
            let ridge = (a / (PI / 3.0)).rem_euclid(1.0);
            Some(if x < 7.0 {
                [58.0, 58.0, 70.0]
            } else if x < 22.0 + 3.0 * (dmath::cos(6.0 * a)).abs() {
                // the cut wood
                mix([255.0, 224.0, 172.0], [206.0, 150.0, 98.0], (v + 1.0) / 2.0)
            } else if x < LONG {
                if !(0.09..0.91).contains(&ridge) {
                    mix(YELLOW, WHITE, 0.55 * lit)
                } else {
                    mix([206.0, 126.0, 10.0], [255.0, 220.0, 70.0], lit)
                }
            } else if x < LONG + 9.0 {
                // the tin band
                let band = (x - LONG).rem_euclid(3.0) < 1.0;
                mix(
                    [150.0, 160.0, 178.0],
                    if band { [96.0, 104.0, 124.0] } else { WHITE },
                    if band { 0.8 } else { 0.7 * lit },
                )
            } else {
                mix(
                    [255.0, 150.0, 160.0],
                    if v < -0.3 { WHITE } else { [196.0, 84.0, 104.0] },
                    if v.abs() > 0.35 { 0.45 } else { 0.0 },
                )
            })
        },
    );
    if since < 0.45 {
        // THOK
        for j in 0..9 {
            let a = PI * (f64::from(j) + 0.5) / 9.0 + PI;
            let e = ss(0.0, 0.3, since);
            let (ra, rb) = (ball * (0.55 + 0.7 * e), ball * (0.75 + 0.95 * ss(0.0, 0.16, since)));
            if rb > ra + 1.0 {
                let c = |r: f64| (hub.0 + r * dmath::cos(a), hub.1 + 0.7 * r * dmath::sin(a));
                let (qa, qb) = (c(ra), c(rb));
                let n = (rb - ra).ceil() as i32;
                for i in 0..=n {
                    let u = f64::from(i) / f64::from(n);
                    let q = (lerp(qa.0, qb.0, u), lerp(qa.1, qb.1, u));
                    img.mix(q.0 as i32, q.1 as i32, WHITE, 1.0);
                    img.mix(q.0 as i32 + 1, q.1 as i32, WHITE, 1.0);
                }
            }
        }
    }
}

/// The enemy's colour round the mummy: it is still it in there.
fn rim(img: &mut Img<u8>, w: &Wound, col: V3, full: f64) {
    let (rx, ry) = (w.r * w.sx, w.r * w.sy);
    let show = ss(0.30, 0.45, full);
    for y in (w.c.1 - ry - 7.0) as i32..=(w.c.1 + ry + 7.0) as i32 {
        for x in (w.c.0 - rx - 7.0) as i32..=(w.c.0 + rx + 7.0) as i32 {
            let (dx, dy) = ((f64::from(x) + 0.5 - w.c.0) / rx, (f64::from(y) + 0.5 - w.c.1) / ry);
            let d = (dmath::hypot(dx, dy) - 1.0) * w.r;
            let c = if (-0.5..3.0).contains(&d) {
                if dx + dy < -0.3 { mix(col, WHITE, 0.35) } else { col }
            } else if (3.0..4.4).contains(&d) {
                INK
            } else {
                continue;
            };
            img.mix(x, y, c, show);
        }
    }
}

/// The word of the pencil.
fn words(img: &mut Img<u8>, r: &Run, t: f64, d: &DrawnBall) {
    if let Some(tp) = r.pencil.filter(|&tp| (0.0..0.4).contains(&(t - tp))) {
        let a = t - tp;
        let pop = back_out((a / 0.12).min(1.0));
        tape::sign(
            img,
            &Sign {
                text: "THOK!",
                c: (d.s.0, d.s.1 + 68.0 - 12.0 * pop),
                scale: 2,
                rock: -4.0,
                made: Made::Pear,
                holes: None,
                a: 1.0 - ss(0.3, 0.4, a),
            },
        );
    }
}

/// The chart over the fight's last picture, when its last hit was the K.O.
pub(super) fn after_ko(runs: &[Run], img: &mut Img<u8>, t: f64) {
    if let Some(r) = runs.last() {
        chart(img, r, t);
    }
}

/// The chart in the lower half of the ring, counted down as its hits land.
fn chart(img: &mut Img<u8>, r: &Run, t: f64) {
    let Some(first) = r.shots.first() else {
        return;
    };
    let end = first.t + 5.2 * r.beat;
    if !(first.t..end).contains(&t) {
        return;
    }
    let a = 1.0 - ss(end - 0.25, end, t);
    // (it stands in the lower half of the ring, not where the enemy is thrown)
    let mut y = 366.0;
    for (i, s) in r.shots.iter().enumerate() {
        let age = t - s.t;
        if age < 0.0 {
            break;
        }
        let top = i == 2;
        let pop = back_out((age / 0.12).min(1.0));
        let text = if top {
            format!("NO.{} BUNS!", s.no)
        } else {
            format!("NO.{} -{}", s.no, s.dmg)
        };
        tape::sign(
            img,
            &Sign {
                text: &text,
                c: (180.0, y + 14.0 * (1.0 - pop)),
                scale: if top { 3 } else { 2 },
                rock: if i == 1 { 2.0 } else { -2.0 },
                made: if top { Made::Gold } else { Made::Pear },
                holes: None,
                a,
            },
        );
        y += if i == 1 { 31.0 } else { 25.0 };
    }
}
