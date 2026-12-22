//! PLAYBACK, the BASS RECORDER's standard attack in the picture (`bf_sim::brain::recorder` fights it): the enemy's path as a ribbon of
//! tape between the two, the doubles of the enemy wound out of it that run along it and slam it on the tune's *do*, the curls they
//! burst into and that are reeled in, the words of the song they land on, and the red brackets of a camera that is recording.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::tape::{
    self, CREAM, D, GLINT, Made, REC, Rib, Shine, Sign, Sprites, U, W2, WHITE, Wound, add, dist, lerp, mix, rnd, ss,
    unit,
};
use super::vfx::{self, P2};

// the engine's numbers (bf_sim::brain::recorder)
const TAPE: f64 = 3.3;
const TAPE_MIN: f64 = 2.5;
const LAY: f64 = 0.06;

/// Seconds a burst's curls live, and how many there are.
/// How long the burst of a landing lasts.
const SPLASH: f64 = 0.36;
const CURL_LIFE: f64 = 0.52;
/// Seconds a word of the song stands.
const WORD_LIFE: f64 = 0.55;
/// The same of a line of the third bar.
const LINE_LIFE: f64 = 0.84;

/// The words of the third bar, one a slap.
const PENNY: [&str; 2] = ["ONE A PENNY", "TWO A PENNY"];

/// A take as the fight's events tell it.
#[derive(Clone, Debug, Default)]
struct Take {
    id: i64,
    size: f64,
    t_wind: f64,
    t_due: f64,
    t_go: Option<f64>,
    path: Vec<(f64, W2)>,
    /// How far it has rolled at each point of its path.
    rolled: Vec<f64>,
    /// Its hits: when, where, which way, whether it was a slap.
    hits: Vec<(f64, W2, W2, bool)>,
    miss: Option<f64>,
    burst: Option<(f64, W2, W2, i64)>,
}

/// A note of the tune.
#[derive(Clone, Copy, Debug)]
pub(super) struct Note {
    /// When it sounds.
    pub t: f64,
    pub beat: i64,
    pub half: i64,
    pub degree: i64,
    /// 0 its own, 1 landed, 2 missed.
    pub what: i64,
}

/// The tape at one recording frame: from and to which laid point.
#[derive(Clone, Copy, Debug, Default)]
struct Span {
    a: usize,
    b: usize,
    /// How far the reel has turned.
    reeled: f64,
}

/// What the picture reads off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Playback {
    takes: Vec<Take>,
    pub notes: Vec<Note>,
    /// Every point laid, with how far along the whole tape it is.
    laid: Vec<(W2, f64)>,
    /// Which of them stand, for each recording frame.
    spans: Vec<Span>,
}

impl Playback {
    /// Reads fighter `k`'s takes and tune, and lays its tape by the engine's rule.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Playback {
        let mut out = Playback::default();
        let mut lays: Vec<(f64, Option<Vec<W2>>)> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "br_tape" => {
                    let pts = (e.i(3) == 1).then(|| {
                        (0..(e.fields.len().saturating_sub(4)) / 2)
                            .map(|j| [e.f(4 + 2 * j), e.f(5 + 2 * j)])
                            .collect()
                    });
                    lays.push((e.t, pts));
                }
                "br_note" => out.notes.push(Note {
                    t: e.f(7),
                    beat: e.i(3),
                    half: e.i(4),
                    degree: e.i(5),
                    what: e.i(6),
                }),
                kind if kind.starts_with("br_") => out.take(e),
                _ => {}
            }
        }
        for tk in &mut out.takes {
            let mut far = 0.0;
            for i in 0..tk.path.len() {
                if i > 0 {
                    far += dist(tk.path[i - 1].1, tk.path[i].1);
                }
                tk.rolled.push(far);
            }
        }
        out.lay(p, k, &lays);
        out
    }

    fn take(&mut self, e: &Event) {
        let id = e.i(3);
        if e.kind == "br_wind" {
            self.takes.push(Take {
                id,
                size: e.f(4),
                t_wind: e.t,
                t_due: e.f(5),
                ..Take::default()
            });
            return;
        }
        let Some(tk) = self.takes.iter_mut().rev().find(|x| x.id == id) else {
            return;
        };
        match e.kind.as_str() {
            "br_go" => {
                tk.t_go = Some(e.t);
                tk.path.push((e.t, [e.f(4), e.f(5)]));
            }
            "br_at" => tk.path.push((e.t, [e.f(4), e.f(5)])),
            "br_hit" => tk.hits.push((e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)], e.i(9) == 4)),
            "br_miss" => tk.miss = Some(e.t),
            "br_burst" => {
                let at = [e.f(4), e.f(5)];
                tk.path.push((e.t, at));
                tk.burst = Some((e.t, at, [e.f(6), e.f(7)], e.i(8)));
            }
            _ => {}
        }
    }

    /// Lays the tape frame by frame, as the engine does.
    fn lay(&mut self, p: &PictureCtx, k: usize, lays: &[(f64, Option<Vec<W2>>)]) {
        let t0 = p.show.grid.t_fight;
        let mut next = 0;
        let (mut on, mut a, mut far, mut reeled) = (false, 0usize, 0.0, 0.0);
        for i in 0..p.run.nsim {
            let t = t0 + i as f64 / p.rec_fps();
            while next < lays.len() && lays[next].0 <= t + 1e-6 {
                match &lays[next].1 {
                    Some(pts) => {
                        on = true;
                        a = self.laid.len();
                        for (j, q) in pts.iter().enumerate() {
                            if j > 0 {
                                far += dist(pts[j - 1], *q);
                            }
                            self.laid.push((*q, far));
                        }
                    }
                    None => {
                        on = false;
                        a = self.laid.len();
                    }
                }
                next += 1;
            }
            if on {
                let (me, foe) = (p.run.p(i, k), p.run.p(i, 1 - k));
                let last = self.laid[self.laid.len() - 1].0;
                let gap = dist(last, foe);
                if gap > LAY {
                    far += gap;
                    self.laid.push((foe, far));
                }
                while self.laid.len() - a > 2 {
                    let long = far - self.laid[a].1;
                    let near = dist(self.laid[a].0, me) < 0.35;
                    if long > TAPE || (near && long > TAPE_MIN) {
                        reeled += self.laid[a + 1].1 - self.laid[a].1;
                        a += 1;
                    } else {
                        break;
                    }
                }
            }
            self.spans.push(Span {
                a,
                b: if on { self.laid.len() } else { a },
                reeled,
            });
        }
    }

    fn span(&self, p: &PictureCtx, t: f64) -> Span {
        self.spans.get(p.sim_i(t)).copied().unwrap_or_default()
    }

    /// Whether it is recording at `t` (the tape is laid and the fight is on).
    pub(super) fn recording(&self, p: &PictureCtx, t: f64) -> bool {
        let s = self.span(p, t);
        t >= p.show.grid.t_fight && t < p.t_ko && s.b > s.a
    }

    /// How far the reel on its shoulder has turned, in radians.
    pub(super) fn turned(&self, p: &PictureCtx, t: f64) -> f64 {
        self.span(p, t).reeled * 2.4
    }

    /// The ribbon at `t`, from the recorder's window at `me` to under the enemy at `foe`.
    fn ribs(&self, p: &PictureCtx, t: f64, me: W2, foe: W2) -> Vec<Rib> {
        let sp = self.span(p, t);
        if sp.b <= sp.a + 1 {
            return Vec::new();
        }
        let pts = &self.laid[sp.a..sp.b];
        let mut out: Vec<Rib> = Vec::with_capacity(pts.len() + 14);
        // the lead: off the floor and up into its window
        let (first, s0) = pts[0];
        let gap = dist(me, first);
        let n = (gap / 0.08).ceil().clamp(1.0, 40.0) as usize;
        for j in 0..n {
            let u = j as f64 / n as f64;
            out.push(Rib {
                p: tape::lerp2(me, first, u),
                y: 0.5 * (1.0 - ss(0.0, 1.0, u)),
                s: s0 - gap * (1.0 - u),
                tall: 0.75 + 0.25 * u,
            });
        }
        // it lies loose: a lazy wave across it, taut near the enemy that pulls it
        let end = pts[pts.len() - 1].1;
        for (j, &(p, s)) in pts.iter().enumerate() {
            let (q0, q1) = (pts[j.saturating_sub(1)].0, pts[(j + 1).min(pts.len() - 1)].0);
            let way = unit([q1[0] - q0[0], q1[1] - q0[1]]);
            let loose = 0.10 * ss(0.3, 1.2, end - s) * ss(0.0, 0.5, s - s0);
            out.push(Rib {
                p: add(p, [-way[1], way[0]], loose * dmath::sin(6.3 * s)),
                y: 0.0,
                s,
                tall: 1.0,
            });
        }
        let (last, s) = pts[pts.len() - 1];
        if dist(last, foe) > 0.02 {
            out.push(Rib {
                p: foe,
                y: 0.0,
                s: s + dist(last, foe),
                tall: 1.0,
            });
        }
        out
    }

    // -------------------------------------------------------------- on the canvas

    /// The ribbon with its shadow, before the balls.
    pub(super) fn overlay(&self, p: &PictureCtx, k: usize, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let t = f.t;
        if t >= p.t_ko {
            return;
        }
        let (me, foe) = (f.fs[k].p, f.fs[1 - k].p);
        for x in self.out(p, t) {
            let (at, far, _) = x.place(t, me, foe);
            let q = x.now(1 - k, at, far, t, me, foe);
            round_shadow(arr, f, at, q.y, 0.9 * R * q.size * q.grown, 0.42);
        }
        let ribs = self.ribs(p, t, me, foe);
        if ribs.is_empty() {
            return;
        }
        tape::ribbon_shadow(arr, f.cam, &ribs, 0.42);
        let depth = Img {
            w: arr.w,
            h: arr.h,
            c: 1,
            data: vec![f32::MAX; arr.w * arr.h],
        };
        tape::ribbon(arr, &depth, f.cam, &ribs, t, &Shine::default(), 0.0);
    }

    // -------------------------------------------------------------- the doubles

    /// The takes to draw at `t`, with where each is.
    fn out(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = &Take> {
        let ko = p.t_ko;
        self.takes
            .iter()
            .filter(move |x| t >= x.t_wind && t < ko && x.burst.is_none_or(|b| t < b.0))
    }

    /// The doubles as painter items: which, and how deep.
    pub(super) fn items(&self, p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> Vec<(f64, i64)> {
        self.out(p, f.t)
            .map(|x| {
                let (at, ..) = x.place(f.t, f.fs[k].p, f.fs[1 - k].p);
                let z = vfx::at(f.cam, at[0], at[1], R).z;
                (z + bias(at, f.fs[k].p), x.id)
            })
            .collect()
    }

    /// Draws the double `id`.
    pub(super) fn draw(&self, p: &PictureCtx, k: usize, cache: &Sprites, f: &FrameCtx<'_>, fr: &mut Frame, id: i64) {
        let Some(x) = self.takes.iter().find(|x| x.id == id) else {
            return;
        };
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        let (me, foe) = (f.fs[k].p, f.fs[1 - k].p);
        // two echoes of itself behind it while it runs
        if x.t_go.is_some_and(|g| f.t > g + 0.05) && x.since_hit(f.t).is_none() {
            for (lag, a) in [(0.085, 0.22), (0.045, 0.4)] {
                let (at, far, _) = x.place(f.t - lag, me, foe);
                let q = Double {
                    a,
                    sign: false,
                    ..x.now(1 - k, at, far, f.t, me, foe)
                };
                double(p, cache, f, &mut arr, &mut depth, &q);
            }
        }
        let (at, far, _) = x.place(f.t, me, foe);
        double(p, cache, f, &mut arr, &mut depth, &x.now(1 - k, at, far, f.t, me, foe));
        fr.set_array(&arr, Some(&depth));
    }

    // -------------------------------------------------------------- over the ring

    /// The bursts of tape and the curls that skitter home, the slaps' stars, the song's words.
    pub(super) fn over(&self, k: usize, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &Img<f32>) {
        let t = f.t;
        let me = f.fs[k].p;
        for x in &self.takes {
            for (j, &(th, at, way, slap)) in x.hits.iter().enumerate() {
                let age = t - th;
                if (0.0..SPLASH).contains(&age) {
                    splash(
                        arr,
                        depth,
                        f,
                        fr,
                        at,
                        way,
                        age / SPLASH,
                        if slap { 0.5 } else { x.size },
                        x.id * 31 + j as i64,
                    );
                }
            }
            if let Some((tb, at, v, why)) = x.burst {
                let age = t - tb;
                if (0.0..CURL_LIFE).contains(&age) {
                    curls(arr, depth, f, at, v, me, age, x.size, x.id as u64, why);
                }
            }
        }
    }

    /// The song's words, on strips of tape, and the squeak of a miss; the brackets of the camera. After the post.
    pub(super) fn after(&self, p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let t = f.t;
        let foe = drawn.iter().find(|d| d.k != k);
        let me = drawn.iter().find(|d| d.k == k);
        if let Some(b) = foe
            && self.recording(p, t)
        {
            // the brackets close in on it at the bell and tick on the beat
            let u = (t - p.show.grid.t_fight) / 0.35;
            let r = b.rp
                + 7.0
                + 22.0 * (1.0 - tape::back_out(u.clamp(0.0, 1.0)))
                + 1.5 * p.show.grid.beat_pulse(t, 0.05, 0.1);
            brackets(img, b.s, r, REC);
        }
        for n in &self.notes {
            let age = t - n.t;
            if !(0.0..LINE_LIFE).contains(&age) {
                continue;
            }
            if let Some(b) = me
                && n.beat / 4 != 2
            {
                // it tongues the note: a breath out of the window, a big one on the *do*
                let big = if n.degree == 0 { 7.0 } else { 4.5 };
                tape::puff(img, (b.s.0 + 0.26 * b.rp, b.s.1 - 0.44 * b.rp), big, age / 0.34);
            }
            self.word(img, n, age, foe, me);
        }
    }

    fn word(&self, img: &mut Img<u8>, n: &Note, age: f64, foe: Option<&DrawnBall>, me: Option<&DrawnBall>) {
        let bar = n.beat / 4;
        let miss = n.what == 2;
        // (a line of the third bar stands while its four slaps land)
        let (text, scale, holes) = match (bar, n.degree) {
            (2, _) if 2 * (n.beat - 8) + n.half == 0 => (PENNY[0], 1, None),
            (2, _) if 2 * (n.beat - 8) + n.half == 4 => (PENNY[1], 1, None),
            (2, _) => return,
            (_, 2) => ("HOT", 1, Some(1)),
            (_, 1) => ("CROSS", 1, Some(2)),
            _ if miss => ("SQUEAK!", 1, None),
            _ => ("BUNS!", 2, Some(3)),
        };
        // under the enemy when something landed on it, over the recorder when it is its own
        let on_foe = !miss && (bar == 2 || n.degree == 0);
        let Some(b) = (if on_foe { foe } else { me }) else {
            return;
        };
        let u = age / if bar == 2 { LINE_LIFE } else { WORD_LIFE };
        if u >= 1.0 {
            return;
        }
        let pop = tape::back_out((age / 0.12).min(1.0));
        let side = if n.degree == 1 { 1.0 } else { -1.0 };
        let c = (
            b.s.0 + if on_foe { 0.0 } else { side * 6.0 - 6.0 },
            b.s.1 + if on_foe { b.rp + 28.0 } else { -b.rp - 18.0 } - 8.0 * pop - 5.0 * u,
        );
        let rock = if miss {
            3.0 * dmath::sin(age * 60.0) * (1.0 - u)
        } else {
            2.0 * side
        };
        let made = if miss { Made::Gold } else { Made::Pear };
        tape::sign(
            img,
            &Sign {
                text,
                c,
                scale,
                rock,
                made,
                holes,
                a: 1.0 - ss(0.78, 1.0, u),
            },
        );
    }
}

impl Take {
    /// How long ago it last hit, if it has by `t`.
    fn since_hit(&self, t: f64) -> Option<f64> {
        self.hits.iter().rev().find(|h| h.0 <= t).map(|h| t - h.0)
    }

    /// It at `t` as the double to draw.
    fn now(&self, who: usize, at: W2, far: f64, t: f64, me: W2, foe: W2) -> Double {
        let gone = self.t_go.is_some_and(|g| t >= g);
        // wound up at the window it grows turn by turn
        let end = self.t_go.unwrap_or(self.t_due);
        let grown = if gone {
            1.0
        } else {
            0.25 + 0.75 * ((t - self.t_wind) / (end - self.t_wind).max(0.05)).clamp(0.0, 1.0)
        };
        let hit = self.since_hit(t);
        let landed = hit.unwrap_or(9.0);
        Double {
            at,
            y: 0.05 * dmath::sin(far * 3.0).abs(),
            size: self.size,
            grown,
            far,
            way: self.place(t, me, foe).2,
            a: 1.0,
            squash: (1.0 - landed / 0.12).max(0.0),
            lit: if landed < 0.05 { 0.8 } else { 0.0 },
            sign: gone && hit.is_none(),
            who,
            bias: bias(at, me),
        }
    }

    /// Where it is at `t`, how far it has rolled, and which way it goes: at the recorder's window until it leaves.
    fn place(&self, t: f64, me: W2, foe: W2) -> (W2, f64, W2) {
        let to = unit([foe[0] - me[0], foe[1] - me[1]]);
        let hand = add(me, to, 0.72 + 0.34 * self.size);
        let Some(tg) = self.t_go.filter(|g| t >= *g) else {
            return (hand, 9.0 * (t - self.t_wind), to);
        };
        let i = self.path.partition_point(|q| q.0 <= t).clamp(1, self.path.len().max(1));
        if self.path.len() < 2 || i >= self.path.len() {
            let q = self.path.last().map_or(hand, |q| q.1);
            return (q, self.rolled.last().copied().unwrap_or(0.0), to);
        }
        let ((ta, a), (tb, b)) = (self.path[i - 1], self.path[i]);
        let u = ((t - ta) / (tb - ta).max(1e-6)).clamp(0.0, 1.0);
        let at = tape::lerp2(a, b, u);
        // out of its hand onto the tape
        let e = ss(0.0, 0.16, t - tg);
        let far = lerp(self.rolled[i - 1], self.rolled[i], u) + 9.0 * (tg - self.t_wind);
        (tape::lerp2(hand, at, e), far, unit([b[0] - a[0], b[1] - a[1]]))
    }
}

/// A double of the enemy to draw: wound of tape, its instrument on it in sepia, a PLAY sign over it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Double {
    pub at: W2,
    /// Off the floor.
    pub y: f64,
    /// As a share of the enemy's own size, and how much of it is wound (0 to 1).
    pub size: f64,
    pub grown: f64,
    /// How far it has rolled, and which way it runs.
    pub far: f64,
    pub way: W2,
    pub a: f64,
    /// 0 to 1: squashed by a landing, lit up.
    pub squash: f64,
    pub lit: f64,
    pub sign: bool,
    /// The fighter it is a copy of.
    pub who: usize,
    /// How much nearer than it is (negative) or farther it is drawn.
    pub bias: f64,
}

/// A double in the recorder's own hands stands behind it, one on its way before everything near it.
fn bias(at: W2, me: W2) -> f64 {
    if tape::dist(at, me) < 1.5 { 0.9 } else { -0.12 }
}

/// Draws a double.
pub(super) fn double(
    p: &PictureCtx,
    cache: &Sprites,
    f: &FrameCtx<'_>,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    q: &Double,
) {
    let o = q.who;
    let size = q.size * q.grown;
    let c = vfx::at(f.cam, q.at[0], q.at[1], R * size + q.y);
    if c.ppu <= 0.0 {
        return;
    }
    let r = R * size * c.ppu;
    // it rolls the way it runs
    let (wx, wy) = (q.way[0] * U[0] + q.way[1] * U[1], q.way[0] * D[0] + q.way[1] * D[1]);
    let n = dmath::hypot(wx, wy).max(1e-6);
    let w = Wound {
        c: c.s,
        r,
        z: c.z + q.bias,
        sx: 1.0 + 0.22 * q.squash,
        sy: 1.0 - 0.22 * q.squash,
        turn: tape::turn([-wy / n, wx / n, 0.0], -q.far / (R * q.size)),
        full: q.grown,
        a: q.a,
        lit: q.lit,
    };
    tape::tape_ball(arr, depth, &w);
    if q.a > 0.3 && r > 6.0 {
        // the enemy's own picture on it, and its colour round it
        let (yc, sw, roll) = p.view[o];
        let yaw = yc + sw * dmath::sin(1.25 * q.at[0] + 0.45 * q.at[1]);
        let spr = tape::portrait(p, cache, o, r * 0.74, yaw, roll);
        tape::print(arr, depth, &w, &spr, p.col[o], ss(0.55, 0.9, q.grown));
    }
    if q.sign {
        tape::play_sign(arr, (c.s.0 + 0.5, c.s.1 - r - 11.0), 7.0, 1, false, tape::AQUA, 1.0);
    }
}

/// The shadow of something round at `at`, `y` off the floor and `r` units in radius, on the lit canvas.
pub(super) fn round_shadow(arr: &mut Img<f32>, f: &FrameCtx<'_>, at: W2, y: f64, r: f64, k: f64) {
    let off = 0.18 + 0.7 * y;
    let c = add(add(at, U, off), D, 0.35 * off);
    let q: Vec<P2> = (0..20)
        .map(|j| {
            let a = 2.0 * PI * f64::from(j) / 20.0;
            vfx::at(f.cam, c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a), 0.0).s
        })
        .collect();
    bf_picture::ring::layer_blend(arr, &[q], [8.0, 4.0, 16.0], k, None);
}

/// The splash of a landing: a white pop, short dashes, and strips of tape sprung out of it, curling at their ends.
#[allow(clippy::too_many_arguments)]
pub(super) fn splash(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    at: W2,
    way: W2,
    u: f64,
    size: f64,
    seed: i64,
) {
    let c = vfx::at(f.cam, at[0], at[1], R);
    if c.ppu <= 0.0 {
        return;
    }
    let z = c.z - 0.9;
    let e = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let big = c.ppu * size;
    let turn = dmath::atan2((way[0] * D[0] + way[1] * D[1]) * 0.8, way[0] * U[0] + way[1] * U[1]);
    let polar = |r: f64, a: f64| (c.s.0 + r * dmath::cos(a), c.s.1 + r * dmath::sin(a) * 0.92);
    // the strips, under the pop
    let n = if size > 0.7 { 6 } else { 4 };
    let wide = 10.0 * size.min(1.4).sqrt() * (1.0 - ss(0.6, 1.0, u));
    for j in 0..n {
        let r = |q: u64| rnd(seed as u64 * 29 + 7 + j, q);
        let a = turn + 2.0 * PI * (j as f64 + 0.35 * r(1)) / n as f64 + 0.3;
        let bend = if j % 2 == 0 { 1.0 } else { -1.0 } * (0.5 + 1.1 * e);
        let long = big * (1.35 + 0.35 * r(2));
        let (from, to) = (long * 0.9 * e * u, long * e + 0.3 * big);
        strip(
            arr,
            depth,
            &|v| polar(lerp(from, to, v), a + bend * v * v * v),
            z,
            wide,
            3.0 * u + 1.3 * j as f64,
        );
    }
    // the dashes between them, thrown straight out
    if u < 0.55 {
        for j in 0..n {
            let r = |q: u64| rnd(seed as u64 * 13 + j, q);
            let a = turn + 2.0 * PI * (j as f64 + 0.5 + 0.3 * r(1)) / n as f64 + 0.3;
            let ra = big * (0.75 + 0.85 * e);
            let rb = ra + big * 0.42 * (1.0 - u / 0.55);
            for (w, col) in [(5.0, tape::INK), (3.0, CREAM)] {
                vfx::seg(arr, depth, polar(ra, a), polar(rb, a), z - 0.01, w, col, 1.0);
            }
        }
    }
    // the pop: a round white hit that opens into a hoop and is gone
    if u < 0.34 {
        let hoop = |r: f64| -> Vec<P2> { (0..28).map(|j| polar(r, 2.0 * PI * f64::from(j) / 28.0)).collect() };
        let r = c.ppu * size.min(1.3) * (0.42 + 0.42 * tape::back_out((u / 0.20).min(1.0)));
        if u < 0.17 {
            for (k, col) in [(1.0, tape::INK), (0.93, GLINT), (0.80, WHITE)] {
                vfx::poly(arr, depth, &hoop(r * k), z - 0.02, col, 1.0);
            }
        } else {
            let q = hoop(r * (1.0 + 0.5 * (u - 0.17)));
            let w = 5.0 * (1.0 - (u - 0.17) / 0.17);
            for j in 0..q.len() {
                vfx::seg(arr, depth, q[j], q[(j + 1) % q.len()], z - 0.02, w, WHITE, 1.0);
            }
        }
    }
    if u < 0.4 {
        fr.glow(c.s.0, c.s.1, 30.0 * size, GLINT, 0.8 * (1.0 - u / 0.4));
    }
}

/// A flat strip of tape along `path` (0 to 1), `wide` pixels, twisting as it flies: its brown face, its shining back, a cream edge, ink
/// round it. `twist` turns it.
fn strip(arr: &mut Img<f32>, depth: &Img<f32>, path: &dyn Fn(f64) -> P2, z: f64, wide: f64, twist: f64) {
    if wide < 1.5 {
        return;
    }
    let m = 16;
    // the middle of it, the way across it, and how it is turned there
    let at = |i: i32| {
        let v = f64::from(i) / f64::from(m);
        let (q, a, b) = (path(v), path((v - 0.03).max(0.0)), path((v + 0.03).min(1.0)));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dmath::hypot(dx, dy).max(1e-6);
        let c = dmath::cos(twist + 5.2 * v);
        let half = 0.5 * wide * if c.abs() < 0.22 { 0.22 } else { c.abs() } * if c < 0.0 { -1.0 } else { 1.0 };
        (q, (dy / l, -dx / l), half, (dx / l, dy / l))
    };
    let side = |i: i32, off: f64, out: f64| {
        let (q, n, h, _) = at(i);
        let w = off * h + out * if off * h < 0.0 { -1.0 } else { 1.0 };
        (q.0 + w * n.0, q.1 + w * n.1)
    };
    // the ink round it, its two ends cut square
    for i in 0..m {
        let (mut a, mut b) = (
            (side(i, 1.0, 1.4), side(i, -1.0, 1.4)),
            (side(i + 1, 1.0, 1.4), side(i + 1, -1.0, 1.4)),
        );
        if i == 0 {
            let w = at(0).3;
            for q in [&mut a.0, &mut a.1] {
                *q = (q.0 - 1.4 * w.0, q.1 - 1.4 * w.1);
            }
        }
        if i == m - 1 {
            let w = at(m).3;
            for q in [&mut b.0, &mut b.1] {
                *q = (q.0 + 1.4 * w.0, q.1 + 1.4 * w.1);
            }
        }
        vfx::poly(arr, depth, &[a.0, b.0, b.1, a.1], z, tape::INK, 1.0);
        // (two quads that share an edge leave no gap between them)
        vfx::seg(arr, depth, a.0, a.1, z, 1.0, tape::INK, 1.0);
    }
    for i in 0..m {
        let v = (f64::from(i) + 0.5) / f64::from(m);
        let c = dmath::cos(twist + 5.2 * v);
        let quad = [
            side(i, 1.0, 0.0),
            side(i + 1, 1.0, 0.0),
            side(i + 1, -1.0, 0.0),
            side(i, -1.0, 0.0),
        ];
        // edge on it is dark, face on it is brown, its back catches the light
        let col = if c > 0.0 {
            mix(tape::SHADE, tape::FACE, 0.35 + 0.85 * c)
        } else {
            mix(tape::FACE, GLINT, c * c * 0.9)
        };
        vfx::poly(arr, depth, &quad, z, col, 1.0);
        vfx::seg(arr, depth, quad[0], quad[3], z, 1.0, col, 1.0);
    }
    for i in 0..m {
        vfx::seg(
            arr,
            depth,
            side(i, 0.88, 0.0),
            side(i + 1, 0.88, 0.0),
            z,
            1.0,
            CREAM,
            1.0,
        );
    }
}

/// A burst double: curls of tape thrown up, falling, and skittering home into the recorder.
#[allow(clippy::too_many_arguments)]
fn curls(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    f: &FrameCtx<'_>,
    at: W2,
    v: W2,
    me: W2,
    age: f64,
    size: f64,
    seed: u64,
    why: i64,
) {
    let n = if why == 2 {
        4
    } else {
        (3.0 + 3.0 * size.min(1.0)) as u64
    };
    let push = unit(v);
    for j in 0..n {
        let r = |q: u64| rnd(seed * 97 + j, q);
        let ang = 2.0 * PI * (j as f64 + r(1)) / n as f64;
        let sp = 1.1 + 1.4 * r(2);
        let out = [
            dmath::cos(ang) * sp - 0.7 * push[0],
            dmath::sin(ang) * sp - 0.7 * push[1],
        ];
        // out and up, then home along the floor, faster and faster
        let ta = age.min(0.24);
        let far = add(at, out, ta * (1.6 - 1.4 * ta));
        let hop = 0.25 + (2.4 + 1.6 * r(3)) * age - 7.5 * age * age;
        let start = 0.14 + 0.10 * r(4);
        let h = ((age - start) / (CURL_LIFE - start - 0.05 * r(5))).clamp(0.0, 1.0);
        let q = tape::lerp2(far, me, h * h);
        let y = hop.max(0.0) + 0.45 * h * h * h + 0.10 * dmath::sin(age * 30.0 + j as f64).abs() * (1.0 - h);
        let c = vfx::at(f.cam, q[0], q[1], y + 0.12);
        if c.ppu <= 0.0 || h >= 1.0 {
            continue;
        }
        let rr = (6.0 + 2.2 * r(6)) * (0.75 + 0.35 * size) * (1.0 - 0.45 * h);
        tape::curl(
            arr,
            depth,
            c.s,
            c.z - 0.05,
            rr,
            14.0 * age * if j % 2 == 0 { 1.0 } else { -1.0 } + 6.0 * r(7),
            0.85,
        );
    }
}

/// The recording camera's corner brackets round `c`.
fn brackets(img: &mut Img<u8>, c: P2, r: f64, col: V3) {
    use bf_picture::bold::px::Surface;
    let (cx, cy, r) = (c.0.round() as i32, c.1.round() as i32, r.round() as i32);
    let arm = (r as f64 * 0.36).round() as i32;
    for (sx, sy) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        for (e, ink) in [(1, tape::INK), (0, col)] {
            for j in -e..=arm + e {
                for w in -e..2 + e {
                    let a = if e == 1 { 0.75 } else { 1.0 };
                    img.mix(cx + sx * (r - j), cy + sy * (r - w), ink, a);
                    img.mix(cx + sx * (r - w), cy + sy * (r - j), ink, a);
                }
            }
        }
    }
    let _ = (W, mix(col, col, 0.0));
}
