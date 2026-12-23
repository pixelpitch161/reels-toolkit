//! MY KIDS! (`bf_sim::brain::tenor::kids`) in the picture: goslings march out from behind the goose, look up, see the
//! enemy and fall in love; they follow it in a line, on its very path. Then their mother has counted them: "!", and she
//! comes for them. From the second time on one of them stays with the enemy until the end, whatever else goes on.
//!
//! Every gosling's way through the fight is worked out once, sixty times a second ([`Kids::read`]); a frame looks it up.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::flock::{Chick, Mood, gosling};
use super::ink::{OUT, P2, add, dice, flat, lerp, smooth};
use super::scene::{Fluff, HZ, Path, Prop, W2, clock, depth, dust, gap, mid, mine, plus, scale, screen, shade};
use super::track::flat as flattened;
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb};
use crate::fighters::sarrusophone::props::word;
use crate::fighters::sarrusophone::track::{D, U, drawn};

/// The line: the first one's distance behind the enemy on its path, and from one to the next, ring units. (About the fight's own
/// numbers, `bf_sim::brain::tenor::kids`: it is there that the enemy bumps into one.)
const FIRST: f64 = 1.05;
const APART: f64 = 0.48;
/// How big a gosling is drawn: it must be seen in the thick of a fight.
pub(super) const KID: f64 = 1.5;
/// The light of a gosling on a black floor, and of the strokes on it.
const GLOW: Rgb = [255, 206, 70];
/// The fastest it runs, ring units a second, and how fast it falls.
const FAST: f64 = 5.6;
const FALL: f64 = 17.0;
/// How near a ball's middle its own comes.
const ROOM: f64 = 0.84;
/// Where behind the goose nobody sees it, toward the viewer.
const HID: f64 = -0.34;

/// A gosling at a moment.
#[derive(Clone, Copy, Debug)]
struct Shot {
    at: W2,
    lift: f64,
    yaw: f64,
    look: Chick,
    /// How big it is: 0 not there.
    s: f64,
}

/// Its way, from `from` on, [`HZ`] a second.
#[derive(Clone, Debug)]
struct Life {
    from: f64,
    shots: Vec<Shot>,
}

/// A charge of the goose: from when to when, and which way.
#[derive(Clone, Copy, Debug)]
struct Charge {
    t0: f64,
    t1: f64,
    way: W2,
}

/// One time they come.
#[derive(Clone, Debug)]
struct Brood {
    n: usize,
    t0: f64,
    /// The "!", and the charge after it.
    bang: Option<(f64, f64)>,
    peep: Option<(f64, W2)>,
    charges: Vec<Charge>,
    ram: Option<(f64, W2)>,
    /// They run home, are there, and how many stay.
    home: Option<(f64, f64, usize)>,
}

/// What a gosling is at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    /// Out from behind its mother at this time, to its own side of her.
    Out(f64),
    /// It looks up, and sees who is there.
    Look(f64),
    Follow,
    /// Bumped into.
    Peep(f64),
    /// "!": it stands and looks at its mother.
    Stare,
    /// Out of her way.
    Dive(f64),
    /// Back behind her by the second time.
    Home(f64, f64, W2),
    /// The enemy is gone: it looks for it.
    Miss(f64),
    /// Beside whoever has won.
    Cheer,
}

/// A gosling on its way.
#[derive(Clone, Debug)]
struct Body {
    slot: usize,
    what: Do,
    at: W2,
    v: W2,
    lift: f64,
    up: f64,
    yaw: f64,
    /// It is one of those that stay.
    stays: bool,
    /// When it fell in love.
    love: f64,
    life: Life,
}

/// All of them in the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Kids {
    k: usize,
    broods: Vec<Brood>,
    lives: Vec<Life>,
    fluffs: Vec<Fluff>,
    goose: Path,
}

fn wrap(a: f64) -> f64 {
    dmath::atan2(dmath::sin(a), dmath::cos(a))
}

fn unit(a: W2) -> W2 {
    let l = gap(a, [0.0; 2]);
    if l < 1e-6 { [0.0; 2] } else { [a[0] / l, a[1] / l] }
}

fn less(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn turned(a: W2, by: f64) -> W2 {
    let (s, c) = (dmath::sin(by), dmath::cos(by));
    [a[0] * c - a[1] * s, a[0] * s + a[1] * c]
}

/// Reads the broods from the fight's events.
fn broods(p: &PictureCtx, k: usize) -> Vec<Brood> {
    let mut out: Vec<Brood> = Vec::new();
    for e in p
        .rec
        .events
        .iter()
        .filter(|e| e.who() == Some(k) && e.t <= p.t_ko + 1e-6)
    {
        if e.kind == "tn_kids" {
            out.push(Brood {
                n: e.i(3).clamp(0, 12) as usize,
                t0: e.t,
                bang: None,
                peep: None,
                charges: Vec::new(),
                ram: None,
                home: None,
            });
            continue;
        }
        let Some(b) = out.last_mut() else { continue };
        match e.kind.as_str() {
            "tn_peep" => b.peep = Some((e.t, [e.f(3), e.f(4)])),
            "tn_bang" => b.bang = Some((e.t, e.f(3))),
            "tn_charge" => {
                let (from, to) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                b.charges.push(Charge {
                    t0: e.t,
                    t1: e.f(7),
                    way: unit(less(to, from)),
                });
            }
            "tn_ram" => b.ram = Some((e.t, [e.f(3), e.f(4)])),
            "tn_home" => b.home = Some((e.t, e.f(3), e.i(4).max(0) as usize)),
            _ => {}
        }
        // a charge ends where it hits
        let done = b.ram.map(|r| r.0).or(b.home.map(|h| h.0));
        if let (Some(t), Some(c)) = (done, b.charges.last_mut()) {
            c.t1 = c.t1.min(t);
        }
    }
    out
}

/// What all of them see.
struct World<'a> {
    foe: &'a Path,
    goose: &'a Path,
    beat: f64,
    /// The K.O., its caption, the end; and whether their mother has won.
    t_ko: f64,
    t_hs: f64,
    t_glide: f64,
    won: bool,
    /// When the enemy is under the flock.
    heaps: Vec<(f64, f64)>,
}

impl World<'_> {
    fn heaped(&self, t: f64) -> bool {
        self.heaps
            .iter()
            .any(|h| t > h.0 - 0.4 * self.beat && t < h.1 + 0.5 * self.beat)
    }
}

impl Body {
    /// One of a brood of `n`, that comes out at `t`.
    fn new(slot: usize, t: f64, at: W2) -> Body {
        Body {
            slot,
            what: Do::Out(t),
            at,
            v: [0.0; 2],
            lift: 0.0,
            up: 0.0,
            yaw: -PI / 2.0,
            stays: false,
            love: f64::INFINITY,
            life: Life {
                from: t,
                shots: Vec::new(),
            },
        }
    }

    /// Whether it is behind its mother, on its way out or in.
    fn tucked(&self) -> bool {
        matches!(self.what, Do::Out(_) | Do::Home(..))
    }

    fn step(&mut self, w: &World<'_>, t: f64, dt: f64) {
        let ((foe, _), (mum, _)) = (w.foe.at(t), w.goose.at(t));
        let beat = w.beat;
        let hid = plus(mum, D, HID);
        // ---- what it wants
        let mut goal = self.at;
        let mut lead = [0.0; 2];
        let mut fast = FAST;
        let mut eyes = foe;
        let mut mood = Mood::Love;
        let mut heart = 0.75 + 0.25 * dmath::cos(TAU * t / beat);
        let mut size = 1.0;
        match self.what {
            Do::Out(t0) => {
                let u = (t - t0) / (0.45 * beat);
                // left and right of her in turn, on the side where the enemy is
                let side = if self.slot.is_multiple_of(2) { 1.0 } else { -1.0 };
                let a = side * (0.42 + 0.38 * (self.slot / 2) as f64);
                goal = plus(mum, turned(unit(less(foe, mum)), a), 1.08);
                fast = lerp(3.0, 6.5, u.clamp(0.0, 1.0));
                mood = Mood::Run;
                size = smooth(-0.1, 0.3, u);
                if u >= 1.0 {
                    self.what = Do::Look(t);
                }
            }
            Do::Look(t0) => {
                let u = (t - t0) / beat;
                goal = self.at;
                if u < 0.16 {
                    // at us, a little lost
                    eyes = plus(self.at, D, 5.0);
                    mood = Mood::Run;
                } else if self.love > t {
                    self.love = t;
                    self.up = 2.4;
                }
                if u > 0.62 {
                    self.what = Do::Follow;
                }
            }
            Do::Follow => {
                let far = FIRST + APART * self.slot as f64;
                goal = w.foe.behind(t, far);
                lead = less(w.foe.behind(t + dt, far), goal);
                lead = [lead[0] / dt, lead[1] / dt];
                // it hops when the enemy hops, one after the other
                let up = w.foe.at(t - 0.07 * (self.slot + 1) as f64).1;
                if up > 0.12 && self.lift <= 0.0 {
                    self.up = 3.0;
                }
                if w.heaped(t) {
                    // not into that
                    let off = less(self.at, foe);
                    if gap(self.at, foe) < 2.05 {
                        goal = plus(foe, unit(off), 2.15);
                    } else {
                        goal = self.at;
                    }
                    lead = [0.0; 2];
                    mood = Mood::Peep;
                }
            }
            Do::Peep(t0) => {
                mood = Mood::Peep;
                goal = plus(self.at, self.v, 0.1);
                if t - t0 > 0.42 {
                    self.what = Do::Stare;
                }
            }
            Do::Stare => {
                goal = self.at;
                mood = Mood::Run;
                eyes = mum;
            }
            Do::Dive(t0) => {
                mood = Mood::Peep;
                goal = plus(self.at, self.v, 0.12);
                eyes = mum;
                if t - t0 > 0.5 {
                    self.what = Do::Stare;
                }
            }
            Do::Home(..) => {
                mood = Mood::Run;
                eyes = mum;
            }
            Do::Miss(t0) => {
                let (was, _) = w.foe.at(w.t_ko);
                // (beside the winner, if that stands there now)
                let (won, _) = w.goose.at(w.t_glide);
                let d = less(was, won);
                let (across, near) = (d[0] * U[0] + d[1] * U[1], d[0] * D[0] + d[1] * D[1]);
                goal = if across.abs() < 1.4 && (-3.4..1.4).contains(&near) {
                    let side = if across >= 0.0 { 1.5 } else { -1.5 };
                    plus(plus(won, U, side), D, 0.25)
                } else {
                    plus(was, D, 0.12)
                };
                let a = t - t0;
                if gap(self.at, goal) > 0.12 {
                    mood = Mood::Run;
                    fast = 2.4;
                } else {
                    // left, right, at us
                    let (turn, sad) = ((a / 0.62) as usize % 4, a > 2.3);
                    let to = [U, D, U.map(|x| -x), D][turn];
                    eyes = plus(self.at, to, 4.0);
                    mood = if sad { Mood::Sad } else { Mood::Sit };
                }
            }
            Do::Cheer => {
                let (who, love) = if w.won { (mum, false) } else { (foe, true) };
                let i = self.slot as f64;
                let side = if self.slot.is_multiple_of(2) { 1.0 } else { -1.0 };
                let a = side * (1.25 - 0.32 * ((i / 2.0).floor()));
                goal = plus(plus(who, U, 1.35 * dmath::sin(a)), D, 1.45 * dmath::cos(a) - 0.1);
                eyes = who;
                fast = 4.0;
                mood = if love { Mood::Love } else { Mood::Run };
                if self.lift <= 0.0 && gap(self.at, goal) < 0.25 {
                    // they jump for joy, not all at once
                    let x = t / beat + 0.5 * i;
                    if (x - x.floor()) < 0.12 {
                        self.up = 2.3;
                    }
                }
            }
        }
        // ---- there it goes
        let was = self.at;
        if let Do::Home(t0, t1, from) = self.what {
            let u = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
            self.at = mid(from, hid, u * u * (3.0 - 2.0 * u) * 0.35 + u * 0.65);
            size = if u >= 1.0 { 0.0 } else { 1.0 };
            let hop = dmath::sin(u * PI * ((t1 - t0) / 0.16).round().max(1.0)).abs();
            self.lift = 0.14 * hop * (1.0 - u);
        } else {
            let flies = matches!(self.what, Do::Peep(_) | Do::Dive(_));
            if flies {
                let slow = dmath::exp(-dt * if self.lift > 0.0 { 1.5 } else { 11.0 });
                self.v = self.v.map(|x| x * slow);
            } else {
                let d = less(goal, self.at);
                let mut want = [lead[0] + 7.0 * d[0], lead[1] + 7.0 * d[1]];
                let l = gap(want, [0.0; 2]);
                if l > fast {
                    want = want.map(|x| x * fast / l);
                }
                if matches!(self.what, Do::Stare) {
                    want = [0.0; 2];
                }
                let u = 1.0 - dmath::exp(-dt * 18.0);
                self.v = mid(self.v, want, u);
            }
            self.at = plus(self.at, self.v, dt);
            // nobody stands in a ball
            for (ball, on) in [(foe, !w.won || t < w.t_ko), (mum, w.won || t < w.t_ko)] {
                let d = gap(self.at, ball);
                let own = ball == mum && matches!(self.what, Do::Out(t0) if t - t0 < 0.3 * beat);
                if on && !own && d < ROOM {
                    let out = if d < 1e-3 { D } else { unit(less(self.at, ball)) };
                    self.at = plus(self.at, out, (ROOM - d).min(9.0 * dt));
                }
            }
            self.at = self.at.map(|x| x.clamp(-2.86, 2.86));
            self.up -= FALL * dt;
            self.lift += self.up * dt;
            if self.lift <= 0.0 {
                (self.lift, self.up) = (0.0, 0.0);
            }
        }
        // ---- how it looks
        let v = less(self.at, was).map(|x| x / dt);
        let speed = gap(v, [0.0; 2]);
        let walks = speed > 0.45 || matches!(mood, Mood::Peep);
        let to = if speed > 0.8 && !matches!(self.what, Do::Peep(_)) {
            v
        } else {
            less(eyes, self.at)
        };
        if gap(to, [0.0; 2]) > 0.05 {
            let to = flattened(drawn(dmath::atan2(to[1], to[0])));
            self.yaw += wrap(to - self.yaw) * (1.0 - dmath::exp(-dt * 20.0));
        }
        let rate = if speed > 3.2 { 3.0 } else { 2.0 };
        let mut lift = self.lift;
        if mood == Mood::Love {
            // it swells when it falls in love
            let a = t - self.love;
            heart *= 1.0 - dmath::exp(-a.max(0.0) * 16.0) * dmath::cos(a * 24.0);
            if !walks {
                lift += 0.035 * dmath::sin(PI * t / beat + self.slot as f64).abs();
            }
        }
        // the last of them
        let end = w.t_glide - 0.12;
        size *= 1.0 - smooth(end - 0.22, end, t);
        self.life.shots.push(Shot {
            at: self.at,
            lift,
            yaw: self.yaw,
            look: Chick {
                step: rate * t / beat + 0.5 * self.slot as f64 + 0.1,
                walks,
                mood,
                heart: heart.max(0.0),
            },
            s: size,
        });
    }
}

/// Lets them live through the fight.
fn live(w: &World<'_>, broods: &[Brood]) -> Vec<Life> {
    let Some(first) = broods.first() else {
        return Vec::new();
    };
    let (foe, goose) = (w.foe, w.goose);
    let dt = 1.0 / HZ;
    let mut out: Vec<Life> = Vec::new();
    let mut all: Vec<Body> = Vec::new();
    let mut over = false;
    let (a, b) = ((first.t0 * HZ).floor() as usize, (w.t_glide * HZ).ceil() as usize);
    for i in a..=b {
        let t = i as f64 * dt;
        if t > w.t_ko + dt && t < w.t_hs {
            // the K.O. stands still
            for q in &mut all {
                if let Some(&s) = q.life.shots.last() {
                    q.life.shots.push(s);
                }
            }
            continue;
        }
        let now = |x: f64| x <= t && x > t - dt;
        for b in broods {
            // one that stayed is one of them
            let here = usize::from(all.iter().any(|q| q.stays));
            for j in here..b.n {
                let born = b.t0 + b_wait(b.n, j - here) * w.beat;
                if now(born) && t < w.t_ko && b.bang.is_none_or(|x| t < x.0) {
                    all.push(Body::new(j, t, plus(goose.at(t).0, D, HID)));
                }
            }
            if b.bang.is_some_and(|x| now(x.0)) {
                for q in all.iter_mut().filter(|q| !q.tucked()) {
                    q.what = Do::Stare;
                    q.up = 1.5;
                }
                let hit = b.peep.and_then(|(_, at)| {
                    all.iter_mut()
                        .min_by(|a, b| gap(a.at, at).total_cmp(&gap(b.at, at)))
                        .map(|q| (q, at))
                });
                if let Some((q, at)) = hit {
                    // out of the way of who bumped into it
                    let away = unit(less(at, foe.at(t).0));
                    q.at = mid(q.at, at, 0.5);
                    q.v = away.map(|x| 2.2 * x);
                    (q.up, q.what) = (4.4, Do::Peep(t));
                }
            }
            if b.charges.iter().any(|c| t >= c.t0 && t < c.t1 + 0.1) {
                let me = goose.at(t).0;
                for q in all.iter_mut().filter(|q| matches!(q.what, Do::Stare)) {
                    let way = b.charges.iter().rev().find(|c| t >= c.t0).map_or(U, |c| c.way);
                    let d = less(q.at, me);
                    let along = d[0] * way[0] + d[1] * way[1];
                    if gap(q.at, me) < 1.7 && along > -0.3 {
                        // to the side it is on
                        let side = [-way[1], way[0]];
                        let on = if d[0] * side[0] + d[1] * side[1] >= 0.0 {
                            1.0
                        } else {
                            -1.0
                        };
                        q.v = [3.6 * on * side[0] + 0.8 * way[0], 3.6 * on * side[1] + 0.8 * way[1]];
                        (q.up, q.what) = (4.2, Do::Dive(t));
                    }
                }
            }
            if let Some((t0, t1, left)) = b.home
                && now(t0)
            {
                let n = all.len();
                let won = w.won && t1 > w.t_ko;
                for q in &mut all {
                    if q.slot < left {
                        q.stays = true;
                        q.what = Do::Follow;
                    } else if won {
                        q.what = Do::Cheer;
                    } else {
                        let wait = 0.04 * (n - 1 - q.slot.min(n - 1)) as f64;
                        q.what = Do::Home(t, (t1 - wait).max(t + 0.2), q.at);
                    }
                }
            }
        }
        if !over && t >= w.t_hs {
            over = true;
            for q in &mut all {
                q.what = match q.what {
                    Do::Home(..) if !w.won => Do::Cheer,
                    h @ Do::Home(..) => h,
                    _ if !w.won => Do::Cheer,
                    _ if q.stays => Do::Miss(t),
                    _ => Do::Cheer,
                };
                // so that they stand round the winner evenly
                q.love = q.love.min(t);
            }
        }
        for q in &mut all {
            q.step(w, t, dt);
        }
        // they do not stand in each other
        for i in 0..all.len() {
            for j in 0..i {
                let d = less(all[i].at, all[j].at);
                let l = gap(all[i].at, all[j].at);
                if l < 0.42 && !all[i].tucked() && !all[j].tucked() {
                    let off = if l < 1e-3 { U } else { unit(d) };
                    let push = 0.5 * (0.42 - l) * (1.0 - dmath::exp(-dt * 14.0));
                    all[i].at = plus(all[i].at, off, push);
                    all[j].at = plus(all[j].at, off, -push);
                }
            }
        }
        let gone = |q: &Body| matches!(q.what, Do::Home(_, t1, _) if t >= t1);
        for i in (0..all.len()).rev() {
            if gone(&all[i]) {
                out.push(all.remove(i).life);
            }
        }
    }
    out.extend(all.into_iter().map(|q| q.life));
    out
}

/// Beats from the start until the `i`th of `n` comes out.
fn b_wait(n: usize, i: usize) -> f64 {
    0.1 + i as f64 * (1.2 / n as f64).min(0.32)
}

/// A big "!" with its foot at `at`, `s` its size.
fn bang(cv: &mut Canvas, at: P2, s: f64, lean: f64) {
    let q = |x: f64, y: f64| (at.0 + (x - y * lean) * s, at.1 + y * s);
    let bar = |m: f64| {
        [
            q(-5.0 - m, -34.0 - m),
            q(5.0 + m, -34.0 - m),
            q(2.2 + m, -11.5 + m),
            q(-2.2 - m, -11.5 + m),
        ]
    };
    for (m, c) in [(3.2, OUT), (1.8, [255, 255, 250]), (0.0, [255, 74, 52])] {
        flat(cv, &bar(m), c, None);
        cv.disc(q(0.0, -4.4), (3.4 + m) * s, c);
    }
    flat(
        cv,
        &[q(-3.4, -32.5), q(-0.6, -32.5), q(-1.0, -16.0), q(-2.0, -16.0)],
        [255, 150, 110],
        None,
    );
}

impl Kids {
    /// Reads them from the fight's events; `k` is the goose's side.
    pub fn read(p: &PictureCtx, k: usize) -> Kids {
        let broods = broods(p, k);
        if broods.is_empty() {
            return Kids::default();
        }
        let (goose, foe) = (Path::new(p, k), Path::new(p, 1 - k));
        let mut fluffs = Vec::new();
        for (n, b) in broods.iter().enumerate() {
            for (i, c) in b.charges.iter().enumerate() {
                // a few on the way
                for j in 0..4 {
                    let t = lerp(c.t0, c.t1, f64::from(j) / 4.0);
                    fluffs.push(Fluff {
                        t,
                        at: goose.at(t).0,
                        h: R,
                        n: 2,
                        wide: 0.7,
                        seed: 3000 + 100 * n as u64 + 10 * i as u64 + j as u64,
                    });
                }
            }
            if let Some((t, at)) = b.ram {
                fluffs.push(Fluff {
                    t,
                    at,
                    h: R,
                    n: 16,
                    wide: 1.9,
                    seed: 4000 + n as u64,
                });
            }
        }
        let lives = live(
            &World {
                foe: &foe,
                goose: &goose,
                beat: p.show.grid.beat,
                t_ko: p.t_ko,
                t_hs: p.t_hs,
                t_glide: p.show.grid.t_glide,
                won: p.win == k,
                heaps: mine(p, k, "tn_flood").map(|e| (e.t, e.f(3).min(p.t_hs))).collect(),
            },
            &broods,
        );
        Kids {
            k,
            lives,
            broods,
            fluffs,
            goose,
        }
    }

    /// Those that are there at `t`.
    fn now(&self, t: f64) -> impl Iterator<Item = &Shot> {
        self.lives.iter().filter_map(move |l| {
            let i = ((t - l.from) * HZ).round();
            let s = (i >= 0.0).then(|| l.shots.get(i as usize)).flatten()?;
            (s.s > 0.05).then_some(s)
        })
    }

    /// What lies flat on the floor: shadows, prints.
    pub fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let t = clock(p, f.t);
        for c in self.broods.iter().flat_map(|b| &b.charges) {
            self.strokes(p, f.cam, c, t, arr);
        }
        for s in self.now(t) {
            shade(p, f.cam, s.at, 0.22 * s.s / (1.0 + s.lift), 0.36, GLOW, arr);
        }
    }

    /// The speed lines of a charge on the floor.
    fn strokes(&self, p: &PictureCtx, cam: &Cam, c: &Charge, t: f64, arr: &mut Img<f32>) {
        const FADE: f64 = 0.35;
        if t < c.t0 || t > c.t1 + FADE {
            return;
        }
        let from = self.goose.at(c.t0).0;
        let me = self.goose.at(t.min(c.t1)).0;
        let long = gap(from, me);
        let way = unit(less(me, from));
        let side = [-way[1], way[0]];
        let mid_ring = screen(cam, [0.0; 2], 0.0);
        let mut cv = Canvas::round(mid_ring, 185, 150);
        for i in 0..7 {
            let r = |n: u64| dice(c.t0.to_bits(), 7 * i + n);
            let off = 0.62 * (i as f64 / 3.0 - 1.0) + 0.1 * (r(0) - 0.5);
            let head = long - 0.35 - 0.7 * r(1);
            let tail = (head - 1.2 - 1.6 * r(2)).max(0.0);
            if head - tail < 0.2 {
                continue;
            }
            let w = 0.045 + 0.03 * r(3);
            let q = |a: f64, b: f64| screen(cam, plus(plus(from, way, a), side, off + b), 0.0);
            flat(
                &mut cv,
                &[q(tail, 0.0), q(head, -w), q(head + 0.1, 0.0), q(head, w)],
                [255, 248, 232],
                None,
            );
        }
        if p.pale_floor() {
            cv.recolour(|_, _, _| [58, 44, 84]);
        }
        cv.lay_over(arr, 0.62 * (1.0 - ((t - c.t1) / FADE).clamp(0.0, 1.0)));
    }

    /// What stands among the balls.
    pub fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<Prop> {
        let (cam, t) = (f.cam, clock(p, f.t));
        let mut out: Vec<Prop> = self.now(t).map(|s| child(cam, s)).collect();
        for c in self.broods.iter().flat_map(|b| &b.charges) {
            for i in 0..14 {
                let born = c.t0 + 0.05 * f64::from(i);
                let u = (t - born) / 0.42;
                if born < c.t1 && (0.0..1.0).contains(&u) {
                    let r = |n: u64| dice(born.to_bits(), n) - 0.5;
                    let q = plus(plus(self.goose.at(born).0, D, 0.3 + 0.5 * r(1)), U, 0.7 * r(2));
                    out.push(dust(cam, q, 0.05, u, 6.0 + 4.0 * r(3)));
                }
            }
        }
        for q in &self.fluffs {
            q.items(cam, f.t, &mut out);
        }
        out
    }

    /// Those that stand before a ball: before its HP ring too.
    pub fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, over: &Img<f32>) -> Vec<usize> {
        let near = |s: &&Shot| {
            f.fs.iter()
                .any(|b| b.vis && gap(b.p, s.at) < 1.4 && depth(f.cam, s.at, R) < depth(f.cam, b.p, R))
        };
        self.now(clock(p, f.t))
            .filter(near)
            .flat_map(|s| child(f.cam, s).shown(over))
            .collect()
    }

    /// What goes over everything in the ring: words, what flies in front of the ropes.
    pub fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, clock(p, f.t));
        for b in &self.broods {
            if let Some((t0, t1)) = b.bang {
                let (a, left) = (t - t0, t1 - t);
                if a >= 0.0 && left > 0.0 && t < p.t_hs {
                    let (me, up) = self.goose.at(t);
                    let c = screen(cam, me, R + up);
                    let s = scale(cam, me, R);
                    let pop = 1.0 - dmath::exp(-a * 20.0) * dmath::cos(a * 34.0);
                    let shake = 1.2 * dmath::sin(a * 70.0) * dmath::exp(-a * 5.0);
                    let foe = screen(cam, f.fs[1 - self.k].p, R);
                    // over the back of its head, where the neck does not go
                    let x = c.0 + if foe.0 >= c.0 { -8.0 } else { 8.0 };
                    let at = (x.clamp(16.0, 344.0) + shake, (c.1 - 104.0 * s).max(60.0));
                    let mut cv = Canvas::round((at.0, at.1 - 20.0), 40, 60);
                    bang(&mut cv, at, 1.05 * pop, 0.1);
                    cv.lay_over(arr, smooth(0.0, 0.05, left));
                }
            }
            if let Some((t0, at)) = b.peep {
                let a = t - t0;
                if (0.0..0.55).contains(&a) {
                    let c = screen(cam, at, 0.9 + 0.5 * a);
                    let foe = screen(cam, f.fs[1 - self.k].p, 0.9);
                    // clear of the enemy's ball
                    let off = if c.0 >= foe.0 { 62.0 } else { -62.0 };
                    let size = if a < 0.07 { 3 } else { 2 };
                    let cv = word(
                        (foe.0 + off, c.1 - 24.0),
                        "PEEP!",
                        size,
                        [255, 250, 190],
                        [255, 196, 52],
                        0.15,
                    );
                    cv.lay_over(arr, 1.0 - smooth(0.42, 0.55, a));
                }
            }
            if let Some((t0, at)) = b.ram {
                honk(cam, t - t0, at, arr);
            }
        }
    }
}

/// A gosling among the balls.
fn child(cam: &Cam, s: &Shot) -> Prop {
    let at = screen(cam, s.at, s.lift);
    let mut cv = Canvas::round(add(at, (0.0, -14.0)), 32, 36);
    gosling(&mut cv, at, s.yaw, s.look, KID * scale(cam, s.at, 0.0) * s.s);
    Prop::new(cv, depth(cam, s.at, R))
}

/// "HONK!" in the free corner below the ropes, on the side that is further from `at`.
pub(super) fn honk(cam: &Cam, a: f64, at: W2, arr: &mut Img<f32>) {
    const LIFE: f64 = 0.8;
    if !(0.0..LIFE).contains(&a) {
        return;
    }
    let x = if screen(cam, at, R).0 >= 180.0 { 74.0 } else { 286.0 };
    let size = if a < 0.06 { 5 } else { 4 };
    let shake = 2.0 * dmath::sin(a * 80.0) * dmath::exp(-a * 9.0);
    let cv = word((x + shake, 404.0), "HONK!", size, [255, 252, 236], [255, 150, 50], 0.15);
    cv.lay_over(arr, 1.0 - smooth(0.8 * LIFE, LIFE, a));
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEAT: f64 = 0.43;

    /// The goose stands; the enemy runs round it. Five come at 2 s, one is bumped into at `peep`, they are called home,
    /// and one stays. The K.O. is at 14 s.
    fn fight(won: bool) -> (Vec<Life>, Brood, Path) {
        let n = (20.0 * HZ) as usize;
        let foe = Path::of(
            (0..n)
                .map(|i| {
                    let a = (i as f64 / HZ).min(14.0) * 1.3;
                    ([1.8 * dmath::cos(a), 1.8 * dmath::sin(a)], 0.0)
                })
                .collect(),
        );
        let goose = Path::of(vec![([0.0; 2], 0.0); n]);
        let bang = 2.0 + 4.0 * BEAT;
        let q = Brood {
            n: 5,
            t0: 2.0,
            bang: Some((bang, bang + BEAT)),
            peep: Some((bang, foe.behind(bang, FIRST + 0.42))),
            charges: vec![Charge {
                t0: bang + BEAT,
                t1: bang + 1.6 * BEAT,
                way: [1.0, 0.0],
            }],
            ram: Some((bang + 1.6 * BEAT, [1.0, 0.0])),
            home: Some((bang + 1.6 * BEAT, bang + 3.1 * BEAT, 1)),
        };
        let w = World {
            foe: &foe,
            goose: &goose,
            beat: BEAT,
            t_ko: 14.0,
            t_hs: 14.5,
            t_glide: 19.0,
            won,
            heaps: vec![(9.0, 10.0)],
        };
        let lives = live(&w, std::slice::from_ref(&q));
        (lives, q, foe)
    }

    fn there(l: &Life, t: f64) -> Option<Shot> {
        let i = ((t - l.from) * HZ).round();
        let s = (i >= 0.0).then(|| l.shots.get(i as usize).copied()).flatten()?;
        (s.s > 0.05).then_some(s)
    }

    /// They run in a line on the enemy's own path, and one is where the enemy bumps into it.
    #[test]
    fn they_follow_it() {
        let (lives, q, foe) = fight(true);
        let (bang, at) = q.peep.unwrap();
        let t = bang - 2.0 / HZ;
        let line: Vec<Shot> = lives.iter().filter_map(|l| there(l, t)).collect();
        assert_eq!(line.len(), 5);
        for (i, s) in line.iter().enumerate() {
            let on = (0..60)
                .map(|j| gap(foe.behind(t, 0.08 * f64::from(j)), s.at))
                .fold(9.0, f64::min);
            assert!(on < 0.3, "gosling {i} is {on} off the path");
            assert!(s.look.mood == Mood::Love);
        }
        assert!(line.iter().any(|s| gap(s.at, at) < 0.3));
    }

    /// All go home in time but the one that stays; it follows the enemy to the end, and keeps out of the heap.
    #[test]
    fn one_stays() {
        let (lives, q, foe) = fight(true);
        let (_, home, _) = q.home.unwrap();
        assert_eq!(lives.iter().filter(|l| there(l, home - 0.3).is_some()).count(), 5);
        for t in [home + 0.05, 8.0, 12.0, 13.9, 16.0] {
            assert_eq!(lives.iter().filter(|l| there(l, t).is_some()).count(), 1, "at {t}");
        }
        let one = |t: f64| lives.iter().find_map(|l| there(l, t)).unwrap();
        assert!(gap(one(8.0).at, foe.at(8.0).0) < 1.4);
        assert!(gap(one(9.8).at, foe.at(9.8).0) > 1.6);
        assert!(matches!(one(17.5).look.mood, Mood::Sad | Mood::Sit));
    }

    /// Nobody jumps from one place to another, leaves the ring or is left when the video starts again.
    #[test]
    fn nothing_pops() {
        for won in [true, false] {
            let (lives, q, _) = fight(won);
            let bump = q.peep.unwrap().0;
            for l in &lives {
                for (i, w) in l.shots.windows(2).enumerate() {
                    let t = l.from + i as f64 / HZ;
                    if (t - bump).abs() > 2.0 / HZ {
                        let d = gap(w[0].at, w[1].at) * HZ;
                        assert!(d < 16.0, "{d} units a second at {t}");
                    }
                    assert!(w[1].at.iter().all(|x| x.abs() < 3.0));
                }
                assert!(there(l, 18.95).is_none());
            }
        }
    }
}
