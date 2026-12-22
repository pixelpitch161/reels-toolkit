//! RICOCHET (`bf_sim::brain::glockenspiel`) in the picture. On the cue steel bars rise out of slots in the floor and tip up
//! on their pins, and a line of light dots runs along the way the ball will take, bar to bar to the enemy, as a pool
//! player sees it. The ball eats the dots. On each ting the struck bar bends (its middle one way, its ends the other, its
//! pins still), a star bursts at the spot, sparks fly off both its ends, and its sound runs out over the floor as a line of
//! light in the bar's own shape. Then it falls flat and lies there ringing, blue, fading for four beats with a smaller
//! echo on each; an enemy that touches it ends the note: the echo runs back in, and the bar goes grey. When it sails past
//! them the word DODGE comes up as it does for any dodge, and the hit in their back breaks the word in two.
//!
//! Everything is read off the fight's events, so any frame can be drawn on its own.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{ease_out, light};
use bf_picture::camera::V3;
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::steel::{
    self, BLUE, CREAM, DEEP_BLUE, INK, P2, Plate, SKY, W2, WHITE, add, bayer, brightness, dot, echo, echo_paint,
    floor_colour, lerp, mix, mul, norm, on_screen, oval, perp, ramp, rnd, spring, ss, sub, to_ud, unit,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// Beats a struck bar rings; centre to centre where it hits them.
const RING: f64 = 4.0;
const TOUCH: f64 = 1.26;

// ------------------------------------------------------------------ the picture's

/// From the ball's middle at its bounce to the bar's middle, and how much more straight up the screen (so the ball does not
/// hide the spot it strikes).
const OUT: f64 = 1.0;
const OUT_UP: f64 = 0.14;
/// How far a bar tips up (radians): across the screen, straight up it, straight down it.
const TIP_SIDE: f64 = 0.6;
const TIP_UP: f64 = 0.7;
const TIP_DOWN: f64 = 0.2;
/// Seconds: a bar tips up; it waits up after the strike; it falls flat; it rises from or sinks into its slot.
const RISE: f64 = 0.17;
const HOLD: f64 = 0.13;
const FALL: f64 = 0.12;
const SLOT: f64 = 0.16;
const SINK: f64 = 0.3;
/// How far a struck bar's ends whip back, in ring units, and how fast it settles.
const BEND: f64 = 0.25;
const SETTLE: f64 = 0.1;
/// Seconds: a ting's star, its sparks, its outline running over the floor; how far that runs.
const STAR: f64 = 0.14;
const SPARKS: f64 = 0.36;
const ECHO: f64 = 0.42;
const FAR: f64 = 0.95;
/// The aim dots: one every so far along the way, and how far ahead of the ball they start.
const DOTS: f64 = 0.36;
const AHEAD: f64 = 0.78;
/// How much of the way they show: this leg and the next.
const SHOWN: f64 = 4.4;
/// Seconds of the ball's trail.
const TRAIL: f64 = 0.17;
/// A strike's star: warm, so it shows on the pale steel.
const STAR_GOLD: V3 = [255.0, 214.0, 92.0];
/// The target's radius on the floor.
const TARGET: f64 = 0.86;

/// A bar's life, from its events.
#[derive(Clone, Debug)]
struct BarLife {
    no: i64,
    /// Where the ball's middle is when it bounces off it.
    at: W2,
    len: f64,
    /// When it came out of the floor, and when it sank.
    born: f64,
    sink: f64,
    /// The way into it, each time it turned.
    ways: Vec<(f64, W2)>,
    /// When it tipped up, was struck, fell flat without being struck, and was silenced by the enemy.
    ups: Vec<f64>,
    struck: Vec<f64>,
    flat: Vec<f64>,
    hushed: Vec<f64>,
    /// It landed there already ringing (the tower's).
    laid: bool,
    /// Dead already, it makes room for a new bar: from when to when it is down in its slot.
    away: Vec<(f64, f64)>,
}

impl BarLife {
    /// A bar that comes out of the floor at `t`.
    fn new(no: i64, at: W2, m: W2, len: f64, t: f64, sink: f64) -> BarLife {
        BarLife {
            no,
            at,
            len,
            born: t,
            sink,
            ways: vec![(t, m)],
            ups: vec![t],
            struck: vec![],
            flat: vec![],
            hushed: vec![],
            laid: false,
            away: vec![],
        }
    }

    /// Its middle as it was last turned.
    fn mid(&self) -> W2 {
        middle(self.at, self.ways.last().map_or(steel::D, |w| w.1))
    }
}

/// One phrase's way: the nodes the ball flies through, first where it stood, last where it should hit.
#[derive(Clone, Debug)]
struct Phrase {
    t0: f64,
    kind: i64,
    nodes: Vec<W2>,
    /// When it is at each node.
    at: Vec<f64>,
    /// When it was called off or done.
    end: f64,
}

/// A straight flight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Leg {
    pub from: W2,
    pub to: W2,
    pub t0: f64,
    pub t1: f64,
    /// 0 to a bar, 1 to the enemy, 2 back to rest.
    pub what: i64,
}

/// A ting: when, on which bar, where, the way into the bar, how many it is of the phrase and of how many.
#[derive(Clone, Copy, Debug)]
struct Ting {
    t: f64,
    bar: i64,
    at: W2,
    m: W2,
    i: i64,
    of: i64,
}

/// A hit on the enemy.
#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f64,
    at: W2,
    way: W2,
    last: bool,
    kind: i64,
}

/// The ricochets of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Ricochet {
    beat: f64,
    bars: Vec<BarLife>,
    phrases: Vec<Phrase>,
    pub legs: Vec<Leg>,
    tings: Vec<Ting>,
    hits: Vec<Hit>,
    /// It sailed past them: when, where they stood, when the word goes and whether a hit breaks it.
    dodges: Vec<(f64, W2, f64, bool)>,
    /// The enemy played a bar: when, where.
    touches: Vec<(f64, W2, i64)>,
}

/// The way out of a mirror: `a` came in, `m` is the way into the bar.
fn bounce(a: W2, m: W2) -> W2 {
    sub(a, mul(m, 2.0 * dot(a, m)))
}

/// How far a bar that faces away along `m` tips up.
fn tip_of(m: W2) -> f64 {
    let up = -to_ud(m)[1];
    if up >= 0.0 {
        TIP_SIDE + (TIP_UP - TIP_SIDE) * up
    } else {
        TIP_SIDE + (TIP_DOWN - TIP_SIDE) * ss(0.0, 0.75, -up)
    }
}

/// The middle of a bar that a ball bounces off at `at`.
fn middle(at: W2, m: W2) -> W2 {
    let up = -to_ud(m)[1];
    add(at, mul(m, OUT + OUT_UP * up.max(0.0)))
}

impl Ricochet {
    /// The events of fighter `k`.
    pub fn read(p: &PictureCtx, k: usize) -> Ricochet {
        let beat = p.show.grid.beat;
        let mut r = Ricochet {
            beat,
            ..Ricochet::default()
        };
        let last = p.t_ko + 0.55;
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            let w = |i: usize| -> W2 { [e.f(i), e.f(i + 1)] };
            match e.kind.as_str() {
                "gr_plan" => {
                    let i = p.sim_i(t);
                    if let Some(q) = r.phrases.last_mut() {
                        q.end = q.end.min(t);
                    }
                    let n = e.i(9).max(0) as usize;
                    let foe = w(7);
                    let mut nodes = vec![p.run.p(i, k)];
                    let mut at = vec![t];
                    for j in 0..n {
                        let b = 10 + 7 * j;
                        let (no, q, m, len, when) = (e.i(b), w(b + 1), w(b + 3), e.f(b + 5), e.f(b + 6));
                        // the bars come up one after another
                        let up = t + 0.035 * j as f64;
                        match r.bars.iter_mut().find(|b| b.no == no) {
                            Some(bar) => {
                                bar.ways.push((up, m));
                                bar.ups.push(up);
                                if let Some(a) = bar.away.last_mut() {
                                    a.1 = a.1.min(up);
                                }
                            }
                            None => {
                                let new = BarLife::new(no, q, m, len, up, last);
                                r.make_room(&new, t);
                                r.bars.push(new);
                            }
                        }
                        nodes.push(q);
                        at.push(when);
                    }
                    nodes.push(foe);
                    at.push(e.f(6));
                    r.phrases.push(Phrase {
                        t0: t,
                        kind: e.i(4),
                        nodes,
                        at,
                        end: f64::INFINITY,
                    });
                }
                "gr_again" => {
                    let (no, q, m, len) = (e.i(3), w(4), w(6), e.f(8));
                    let new = BarLife::new(no, q, m, len, t, last);
                    r.make_room(&new, t);
                    r.bars.push(new);
                    if let Some(q) = r.phrases.last_mut() {
                        q.end = q.end.min(t);
                    }
                }
                "gr_lay" => r.bars.push(BarLife {
                    ups: vec![],
                    struck: vec![t],
                    laid: true,
                    ..BarLife::new(e.i(3), w(4), w(6), e.f(8), t, last)
                }),
                "gr_swivel" => {
                    if let Some(b) = r.bars.iter_mut().find(|b| b.no == e.i(3)) {
                        b.ways.push((t, w(4)));
                    }
                }
                "gr_fly" => {
                    if let Some(l) = r.legs.last_mut() {
                        l.t1 = l.t1.min(t.max(l.t0));
                    }
                    r.legs.push(Leg {
                        from: w(3),
                        to: w(5),
                        t0: e.f(7),
                        t1: e.f(8),
                        what: e.i(9),
                    });
                    if e.i(9) == 2
                        && let Some(q) = r.phrases.last_mut()
                    {
                        q.end = q.end.min(t);
                    }
                }
                "gr_ting" => {
                    let no = e.i(3);
                    if let Some(b) = r.bars.iter_mut().find(|b| b.no == no) {
                        b.struck.push(t);
                        r.tings.push(Ting {
                            t,
                            bar: no,
                            at: w(4),
                            m: b.ways.last().map_or([1.0, 0.0], |x| x.1),
                            i: e.i(6),
                            of: e.i(7),
                        });
                    }
                }
                "gr_drop" => {
                    if let Some(b) = r.bars.iter_mut().find(|b| b.no == e.i(3)) {
                        b.flat.push(t);
                    }
                }
                "gr_touch" => {
                    if let Some(b) = r.bars.iter_mut().find(|b| b.no == e.i(3)) {
                        b.hushed.push(t);
                    }
                    r.touches.push((t, w(4), e.i(3)));
                }
                "gr_sink" => {
                    if let Some(b) = r.bars.iter_mut().find(|b| b.no == e.i(3)) {
                        b.sink = t;
                    }
                }
                "gr_break" => {
                    for b in &mut r.bars {
                        if b.ups.last().is_some_and(|&u| b.struck.last().is_none_or(|&s| s < u)) {
                            b.flat.push(t);
                        }
                    }
                    if let Some(q) = r.phrases.last_mut() {
                        q.end = q.end.min(t);
                    }
                    if let Some(l) = r.legs.last_mut() {
                        l.t1 = l.t1.min(t);
                    }
                }
                // the tower grows: what still lies there makes room
                "gh_start" => {
                    for b in &mut r.bars {
                        b.sink = b.sink.min(t);
                    }
                }
                "gr_dodge" => r.dodges.push((t, w(3), t + 2.0 * beat, false)),
                "gr_hit" => {
                    let last = e.i(7) == 1;
                    r.hits.push(Hit {
                        t,
                        at: w(3),
                        way: w(5),
                        last,
                        kind: e.i(8),
                    });
                    if let Some(d) = r.dodges.last_mut()
                        && last
                        && t < d.2
                    {
                        (d.2, d.3) = (t, true);
                    }
                }
                "gr_miss" => {
                    if let Some(d) = r.dodges.last_mut() {
                        d.2 = d.2.min(t);
                    }
                    if let Some(q) = r.phrases.last_mut() {
                        q.end = q.end.min(t);
                    }
                }
                _ => {}
            }
        }
        r
    }

    // -------------------------------------------------------------- the bars

    /// A bar whose note is over sinks where the new one `b` comes up over it, so that they never lie crossed.
    fn make_room(&mut self, b: &BarLife, t: f64) {
        let ring = RING * self.beat;
        for o in &mut self.bars {
            let done = (o.hushed.iter().chain(&o.flat).copied()).reduce(f64::max);
            let over = o.struck.last().is_some_and(|&s| t > s + ring)
                || done.is_some_and(|h| o.ups.last().is_none_or(|&u| h >= u));
            let here = o.away.last().is_none_or(|a| a.1 < t);
            if over && here && t < o.sink && norm(sub(o.mid(), b.mid())) < 1.5 {
                o.away.push((t, f64::INFINITY));
            }
        }
    }

    /// The way into bar `b` at `t`: it turns quickly and overshoots a little.
    fn way(b: &BarLife, t: f64) -> W2 {
        let i = b.ways.iter().rposition(|w| w.0 <= t).unwrap_or(0);
        let (tw, m) = b.ways[i];
        if i == 0 {
            return m;
        }
        let was = b.ways[i - 1].1;
        let u = spring((t - tw) / 0.13, 0.12);
        // (a bar has no front and back: it turns the short way)
        let was = if dot(was, m) < 0.0 { mul(was, -1.0) } else { was };
        unit(lerp(was, m, u))
    }

    /// Bar `b` as it stands at `t`, if it is there.
    fn plate(&self, b: &BarLife, t: f64) -> Option<Plate> {
        if t < b.born || t > b.sink + SINK {
            return None;
        }
        let m = Self::way(b, t);
        let mut q = Plate::new(middle(b.at, m), m, b.len);
        q.up = if t > b.sink {
            1.0 - ramp(b.sink, b.sink + SINK, t)
        } else if b.laid {
            1.0
        } else {
            ramp(b.born, b.born + SLOT, t)
        };
        if let Some(&(a, z)) = b.away.iter().rev().find(|a| a.0 <= t) {
            q.up = if t < z {
                1.0 - ramp(a, a + SINK, t)
            } else {
                q.up.min(ramp(z, z + SLOT, t))
            };
            if q.up <= 0.0 {
                return None;
            }
        }
        let up = b.ups.iter().rev().find(|&&u| u <= t).copied();
        let struck = b.struck.iter().rev().find(|&&s| s <= t).copied();
        let flat = b.flat.iter().rev().find(|&&s| s <= t).copied();
        let full = tip_of(m);
        // tipped up since the cue, until it was struck or is not needed
        if let Some(u) = up {
            let down = [struck.map(|s| s + HOLD), flat]
                .into_iter()
                .flatten()
                .filter(|&d| d >= u)
                .fold(f64::INFINITY, f64::min);
            let risen = spring((t - u - 0.04) / RISE, 0.2);
            q.tip = full * risen;
            if t > down {
                let v = (t - down) / FALL;
                q.tip = if v < 1.0 {
                    full * (1.0 - v * v)
                } else {
                    // it slaps down and bounces once
                    let w = (v - 1.0) / 1.1;
                    if w < 1.0 {
                        0.1 * full.min(0.5) * 4.0 * w * (1.0 - w)
                    } else {
                        0.0
                    }
                };
            }
        }
        if let Some(s) = struck {
            let age = t - s;
            let hush = b.hushed.iter().rev().find(|&&h| h >= s && h <= t).copied();
            q.dent = 0.85;
            if b.laid {
                // (the tower's: it landed there, no mallet struck it)
                q.dent = 0.0;
                q.y = 0.22 * (1.0 - ramp(0.0, 0.1, age)) + 0.06 * dmath::sin(PI * ramp(0.1, 0.24, age));
            }
            // the bend: held while the ball presses into it, then it swings, less and less
            let swing = if age < 0.055 {
                ss(-0.01, 0.03, age)
            } else {
                dmath::cos(TAU * 15.0 * (age - 0.055)) * dmath::exp(-(age - 0.055) / SETTLE)
            };
            let long = RING * self.beat;
            let left = 1.0 - ramp(0.0, long, age);
            // as long as it sounds its ends shimmer
            let hum = 0.022 * left * dmath::cos(TAU * 15.0 * age) * ss(0.2, 0.4, age);
            q.bend = BEND * swing + hum;
            q.flash = 1.0 - ss(0.05, 0.2, age);
            q.ring = 0.35 * ss(0.0, 0.03, age) * f64::from(left > 0.0) + 0.65 * dmath::pow(left, 0.6);
            q.dead = ss(long, long + 0.25, age);
            // the light runs along it on each beat, less far as the note dies
            let beats = age / self.beat;
            if beats < RING && beats > 0.25 {
                let u = beats.fract() * self.beat / 0.3;
                if u < 1.0 && q.tip < 0.3 {
                    q.glint = Some(u);
                }
            }
            if let Some(h) = hush {
                let a = t - h;
                q.bend = 0.12 * dmath::cos(TAU * 15.0 * a) * dmath::exp(-a / 0.05);
                q.ring = 1.0 - ss(0.0, 0.12, a);
                q.flash = 0.7 * (1.0 - ss(0.0, 0.1, a));
                q.dead = ss(0.02, 0.16, a);
                q.glint = None;
            }
        } else if let Some(d) = flat {
            q.dead = ss(0.0, 0.25, t - d);
        }
        // before its ting a light runs along it, once: here it is
        if let Some(u) = up
            && struck.is_none_or(|s| s < u)
            && flat.is_none_or(|s| s < u)
        {
            let g = (t - u - 0.12) / 0.26;
            q.ring *= 1.0 - ss(u, u + 0.12, t);
            q.dead *= 1.0 - ss(u, u + 0.12, t);
            q.glint = (0.0..1.0).contains(&g).then_some(g);
        }
        Some(q)
    }

    /// The bars at `t`: their place in the list, and how each stands.
    pub fn plates(&self, t: f64) -> Vec<(usize, Plate)> {
        (self.bars.iter().enumerate())
            .filter_map(|(i, b)| self.plate(b, t).map(|q| (i, q)))
            .collect()
    }

    // -------------------------------------------------------------- the ball

    /// The leg it flies at `t`.
    pub fn leg(&self, t: f64) -> Option<&Leg> {
        self.legs.iter().rev().find(|l| l.t0 <= t && t < l.t1)
    }

    /// The ball's height over the floor and its squash (across, up) at `t`.
    pub fn pose(&self, t: f64) -> (f64, f64, f64) {
        // pressed against the bar it struck, along the way it struck it
        if let Some(g) = self.tings.iter().rev().find(|g| g.t <= t && t < g.t + 0.2) {
            let age = t - g.t;
            let k = if age < 0.1 {
                1.0 - 0.25 * age / 0.1
            } else {
                0.75 * (1.0 - ramp(0.1, 0.16, age))
            };
            let w = to_ud(g.m);
            let (a, d) = (w[0].abs(), w[1].abs());
            if k > 0.0 && self.leg(t).is_none_or(|l| l.t0 > t || l.t0 + 0.05 > t) {
                return (0.05, 1.0 + 0.16 * k * (0.8 * d - a), 1.0 + 0.16 * k * (0.8 * a - d));
            }
        }
        if let Some(h) = self.hits.iter().rev().find(|h| h.t <= t && t < h.t + 0.1) {
            let k = 1.0 - (t - h.t) / 0.1;
            let w = to_ud(h.way);
            let (a, d) = (w[0].abs(), w[1].abs());
            return (0.05, 1.0 + 0.14 * k * (0.8 * d - a), 1.0 + 0.14 * k * (0.8 * a - d));
        }
        if let Some(l) = self.leg(t) {
            let u = ramp(l.t0, l.t1, t);
            let w = to_ud(unit(sub(l.to, l.from)));
            let (a, d) = (w[0].abs(), w[1].abs());
            if l.what == 2 {
                // sprung back: a hop, stretched up, squashed as it lands
                let h = 4.0 * u * (1.0 - u);
                let v = (1.0 - 2.0 * u).abs();
                return (0.42 * h, 1.0 - 0.05 * v, 1.0 + 0.08 * v);
            }
            let k = 0.13 * ss(0.0, 0.12, u);
            return (0.05, 1.0 + k * (a - 0.55 * d), 1.0 + k * (d - 0.55 * a));
        }
        // it lands from its hop
        if let Some(l) = self.legs.iter().rev().find(|l| l.what == 2 && l.t1 <= t)
            && t < l.t1 + 0.16
        {
            let k = 1.0 - (t - l.t1) / 0.16;
            return (0.0, 1.0 + 0.13 * k, 1.0 - 0.15 * k);
        }
        // the cue: it crouches as it draws back, and trembles before it goes
        if let Some(q) = self.phrases.iter().rev().find(|q| q.t0 <= t)
            && t < q.end
            && self.legs.iter().rev().find(|l| l.t0 <= t).is_none_or(|l| l.t0 < q.t0)
        {
            let u = ramp(q.t0, q.t0 + 0.45 * self.beat, t);
            return (0.0, 1.0 + 0.09 * u, 1.0 - 0.1 * u);
        }
        (0.0, 1.0, 1.0)
    }

    /// The way it is about to be shot off, while it draws back.
    pub fn cue(&self, t: f64) -> Option<W2> {
        let q = self.phrases.iter().rev().find(|q| q.t0 <= t)?;
        let shot = self.legs.iter().find(|l| l.t0 >= q.t0 - 1e-6).map_or(q.at[1], |l| l.t0);
        (t < shot.min(q.end)).then(|| unit(sub(q.nodes[1], q.nodes[0])))
    }

    // -------------------------------------------------------------- the floor

    /// Where the phrase at `t` is going: its nodes as they stand now (a turning bar moves the last), and how far along it is.
    fn line(&self, t: f64) -> Option<(&Phrase, Vec<W2>, f64)> {
        let q = self.phrases.iter().rev().find(|q| q.t0 <= t)?;
        if t >= q.end || q.kind == 2 {
            return None;
        }
        let mut nodes = q.nodes.clone();
        let n = nodes.len();
        // the last leg goes where the last bar sends it
        let last = nodes[n - 2];
        let far = (norm(sub(q.nodes[n - 1], last)) - 0.0).max(0.8);
        if let Some(b) = self.bars.iter().find(|b| norm(sub(b.at, last)) < 1e-6 && t >= b.born) {
            let came = unit(sub(last, nodes[n - 3]));
            nodes[n - 1] = add(last, mul(bounce(came, Self::way(b, t)), far));
        }
        // once it is on its last leg the leg itself says where
        if let Some(l) = self.legs.iter().rev().find(|l| l.t0 <= t + 0.2 && l.t0 >= q.t0)
            && l.what == 1
        {
            let w = unit(sub(l.to, l.from));
            nodes[n - 1] = add(l.to, mul(w, TOUCH - 0.06));
        }
        // how far it has come: from the time it is due at each node
        let mut done = 0.0;
        for j in 1..n {
            let len = norm(sub(nodes[j], nodes[j - 1]));
            let leg = self.legs.iter().find(|l| {
                l.t0 >= q.t0 - 1e-6
                    && norm(sub(l.to, nodes[j])) < if j + 1 == n { 2.0 } else { 0.05 }
                    && l.t0 < q.at[j] + 0.01
            });
            let u = leg.map_or(0.0, |l| ramp(l.t0, l.t1, t));
            if t >= q.at[j] {
                done += len;
            } else {
                done += len * u;
                break;
            }
        }
        Some((q, nodes, done))
    }

    /// Light on the floor.
    pub fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        let sky = light(SKY);
        for b in &self.bars {
            let Some(bar) = self.plate(b, t) else {
                continue;
            };
            let Some(s) = b.struck.iter().rev().find(|&&s| s <= t).copied() else {
                continue;
            };
            let age = t - s;
            let hush = b.hushed.iter().rev().find(|&&h| h >= s && h <= t).copied();
            let flat = Plate { bend: 0.0, ..bar };
            if let Some(h) = hush {
                // touched: the sound runs back in and is gone
                let u = (t - h) / 0.15;
                if u < 1.0 {
                    echo(ic, c, &flat, 0.5 * (1.0 - u), 0.09, sky, 1.0 - 0.4 * u);
                }
                continue;
            }
            // one outline on the ting, and a smaller one on each beat it still rings
            for (j, k) in [1.0, 0.55, 0.36, 0.22].iter().enumerate() {
                let a = age - j as f64 * self.beat;
                if (0.0..ECHO).contains(&a) {
                    let u = a / ECHO;
                    let far = FAR * (0.45 + 0.55 * k);
                    let r = 0.06 + far * ease_out(u);
                    let k = 1.25 * k * (1.0 - u) * if b.laid && j == 0 { 0.6 } else { 1.0 };
                    echo(ic, c, &flat, r, 0.085, sky, k);
                    if j == 0 && u > 0.18 {
                        echo(ic, c, &flat, 0.55 * r, 0.06, light(WHITE), 0.6 * k);
                    }
                }
            }
            // and while it rings its own blue lies round it
            let glow = 0.3 * (1.0 - ramp(0.0, RING * self.beat, age));
            if glow > 0.02 {
                for (j, l) in ic.iter_mut().enumerate() {
                    let d = flat.outside([c.sxp[j], c.szp[j]]);
                    if d < 0.42 {
                        let v = steel::steps(c, j, 1.0 - d.max(0.0) / 0.42) * glow;
                        for ch in 0..3 {
                            l[ch] += v * sky[ch];
                        }
                    }
                }
            }
        }
        // the place it will hit: a dashed ring that turns and draws tight as the hit comes near
        if let Some((q, nodes, _)) = self.line(t) {
            let at = nodes[nodes.len() - 1];
            let due = q.at[q.at.len() - 1];
            let near = ramp(due - 1.2 * self.beat, due, t);
            let show = ss(q.t0 + 0.1, q.t0 + 0.3, t);
            let r = TARGET + 0.4 * (1.0 - ss(q.t0 + 0.1, q.t0 + 0.4, t)) + 0.05 * dmath::sin(t * 9.0) * near;
            let tint = light(mix(SKY, WHITE, near));
            dashes(ic, c, at, r, t * (1.0 + 2.2 * near), tint, show * (0.8 + 0.6 * near));
        }
        // the hit: the ring bursts, its dashes fly off
        for h in self.hits.iter().filter(|h| h.last && (0.0..0.26).contains(&(t - h.t))) {
            let u = (t - h.t) / 0.26;
            let big = if h.kind == 3 { 1.5 } else { 1.0 };
            let foe = add(h.at, mul(h.way, 0.6));
            dashes(
                ic,
                c,
                foe,
                TARGET + 0.75 * big * ease_out(u),
                0.4,
                light(WHITE),
                1.4 * (1.0 - u),
            );
            if u < 0.5 {
                bf_picture::bold::floor::disc(ic, c, foe[0], foe[1], 1.0 * big, sky, 0.7 * (1.0 - u / 0.5));
            }
        }
    }

    /// The painted edges that keep that light readable on a bright floor.
    pub fn paint(&self, p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for b in &self.bars {
            let Some(bar) = self.plate(b, t) else {
                continue;
            };
            let bright = ss(0.45, 0.75, brightness(floor_colour(p, bar.mid, t)));
            let Some(s) = b.struck.iter().rev().find(|&&s| s <= t).copied() else {
                continue;
            };
            if bright <= 0.01 || b.hushed.iter().any(|&h| h >= s && h <= t) {
                continue;
            }
            for (j, k) in [1.0, 0.55, 0.36, 0.22].iter().enumerate() {
                let a = t - s - j as f64 * self.beat;
                if (0.0..ECHO).contains(&a) {
                    let u = a / ECHO;
                    let r = 0.06 + FAR * (0.45 + 0.55 * k) * ease_out(u);
                    let flat = Plate { bend: 0.0, ..bar };
                    echo_paint(
                        col,
                        c,
                        &flat,
                        r + 0.075,
                        0.032,
                        DEEP_BLUE,
                        bright * (1.0 - u) * (0.4 + 0.5 * k),
                    );
                }
            }
        }
        if let Some((q, nodes, _)) = self.line(t) {
            let at = nodes[nodes.len() - 1];
            let bright = ss(0.45, 0.75, brightness(floor_colour(p, at, t)));
            let show = ss(q.t0 + 0.1, q.t0 + 0.3, t) * bright;
            if show > 0.01 {
                for (j, px) in col.iter_mut().enumerate() {
                    let d = norm(sub([c.sxp[j], c.szp[j]], at));
                    if (d - TARGET - 0.09).abs() < 0.03 {
                        *px = mix(*px, DEEP_BLUE, 0.7 * show);
                    }
                }
            }
        }
    }

    /// The aim dots and the ball's trail, on the canvas under everything that stands on it.
    pub fn overlay(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>, t: f64, me: W2, lift: f64) {
        let cam = f.cam;
        if let Some((q, nodes, done)) = self.line(t) {
            let lens: Vec<f64> = nodes.windows(2).map(|w| norm(sub(w[1], w[0]))).collect();
            let all: f64 = lens.iter().sum();
            // they run out along the way from the ball
            let shown = (all * ease_out((t - q.t0) / (0.42 * self.beat))).min(done + SHOWN);
            let mut s = DOTS;
            while s < all - TOUCH + 0.25 {
                if s > done + AHEAD && s < shown {
                    let mut at = nodes[0];
                    let mut left = s;
                    for (j, &len) in lens.iter().enumerate() {
                        if left <= len {
                            at = lerp(nodes[j], nodes[j + 1], left / len.max(1e-9));
                            break;
                        }
                        left -= len;
                    }
                    let c = on_screen(cam, at, 0.02);
                    // a light runs along them, toward the enemy
                    let run = ((s - 6.0 * (t - q.t0)) / 2.2).rem_euclid(1.0);
                    let big = if run > 0.86 { 0.9 } else { 0.0 };
                    let new = 1.0 - ramp(0.0, 0.3 * self.beat, t - q.t0 - 0.1);
                    let end = ramp(0.0, 0.9, shown - s);
                    let r = (3.1 + big + 1.2 * new) * (0.45 + 0.55 * end);
                    oval(arr, c, r + 1.2, 0.82 * r + 1.2, INK, 0.9);
                    oval(arr, c, r, 0.82 * r, if big > 0.0 { WHITE } else { CREAM }, 1.0);
                }
                s += DOTS;
            }
        }
        // the trail: a wedge of its blue with a pale line in it, from where it was a moment ago
        for l in self.legs.iter().rev().take(3) {
            let (t1, w) = (l.t1.min(t), if l.what == 2 { 0.55 } else { 1.0 });
            if t < l.t0 || t > l.t1 + TRAIL {
                continue;
            }
            let at = |x: f64| lerp(l.from, l.to, ramp(l.t0, l.t1, x));
            let head = if t < l.t1 { me } else { at(t1) };
            let tail = at((t - TRAIL).max(l.t0));
            if norm(sub(head, tail)) < 0.12 || l.what == 2 {
                continue;
            }
            let fade = 1.0 - ramp(l.t1, l.t1 + TRAIL, t);
            let (a, b) = (
                on_screen(cam, tail, R * 0.8 + lift),
                on_screen(cam, head, R * 0.8 + lift),
            );
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let n = dmath::hypot(dx, dy).max(1e-6);
            let q = (-dy / n, dx / n);
            for (half, col, k) in [(17.0, BLUE, 0.3), (10.0, SKY, 0.36), (2.2, WHITE, 0.85)] {
                let h = half * w * (0.4 + 0.6 * fade);
                wedge(arr, a, b, (q.0 * h, q.1 * h), col, k * fade);
            }
        }
    }

    // -------------------------------------------------------------- over the ring

    /// Stars, sparks and chips, over what stands in the ring.
    pub fn over(&self, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, t: f64) {
        let cam = f.cam;
        for g in self.tings.iter().filter(|g| (0.0..SPARKS).contains(&(t - g.t))) {
            let age = t - g.t;
            let last = g.i + 1 == g.of;
            let c = on_screen(cam, add(g.at, mul(g.m, 0.66)), 0.42);
            let mid = middle(g.at, g.m);
            let len = self.bars.iter().find(|b| b.no == g.bar).map_or(2.2, |b| b.len);
            // sparks off both of its ends, where nothing hides them
            let a = perp(g.m);
            for (e, s) in [-1.0, 1.0].iter().enumerate() {
                for j in 0..6_u64 {
                    let seed = (g.t * 1000.0) as u64 * 7 + j + 40 * e as u64;
                    let out = 1.1 + 1.6 * rnd(seed, 1);
                    let side = (rnd(seed, 2) - 0.5) * 1.6;
                    let up = 1.2 + 1.6 * rnd(seed, 3);
                    let life = SPARKS * (0.55 + 0.45 * rnd(seed, 4));
                    if age > life {
                        continue;
                    }
                    let at = |x: f64| -> P2 {
                        let q = add(add(mid, mul(a, s * (len / 2.0 + out * x))), mul(g.m, side * x - 0.1));
                        on_screen(cam, q, (0.3 + up * x - 6.0 * x * x).max(0.02))
                    };
                    let (h, b) = (at(age), at((age - 0.045).max(0.0)));
                    let k = 1.0 - age / life;
                    px::line(arr, b, h, 1.9, INK, 0.5 * k);
                    px::line(arr, b, h, 1.1, SKY, k);
                    arr.mix(h.0 as i32, h.1 as i32, WHITE, k);
                }
            }
            if age < STAR {
                let u = age / STAR;
                let r = (if last { 16.0 } else { 13.5 }) * (1.0 - 0.45 * u);
                let rot = 0.35 + g.i as f64 * 0.7 + 0.5 * u;
                px::ink_star(arr, c, r, r * 0.42, 8, rot, STAR_GOLD, 1.0);
                px::star(arr, c, r * 0.62, r * 0.3, 8, rot + 0.39, WHITE, 1.0);
                fr.glow(c.0, c.1, 30.0, SKY, 0.8 * (1.0 - u));
            }
        }
        for h in self.hits.iter().filter(|h| (0.0..0.4).contains(&(t - h.t))) {
            let age = t - h.t;
            let big = if h.kind == 3 && h.last { 1.35 } else { 1.0 };
            let c = on_screen(cam, h.at, 0.55);
            if h.last {
                px::chips(arr, c, age, 0.4, 9, 40.0 * big, (h.t * 1000.0) as u64, SKY);
                px::chips(arr, c, age, 0.34, 6, 30.0 * big, (h.t * 1000.0) as u64 + 9, WHITE);
            }
            let life = if h.last { 0.17 } else { 0.1 };
            if age < life {
                let u = age / life;
                let r = if h.last { 19.0 * big } else { 11.0 } * (1.0 - 0.4 * u);
                px::ink_star(arr, c, r, r * 0.44, 9, 0.2 + u, STAR_GOLD, 1.0);
                px::star(arr, c, r * 0.66, r * 0.32, 9, 0.6 + u, WHITE, 1.0);
                fr.glow(c.0, c.1, 34.0 * big, SKY, 0.9 * (1.0 - u));
            }
        }
        // a sting: the bar shocks the enemy standing on it
        for &(tt, q, _) in self.touches.iter().filter(|x| (0.0..0.22).contains(&(t - x.0))) {
            let u = (t - tt) / 0.22;
            let c = on_screen(cam, q, 0.05);
            for j in 0..7_u64 {
                let a = TAU * (j as f64 + rnd((tt * 1000.0) as u64, j)) / 7.0;
                let (r0, r1) = (22.0 + 10.0 * u, 28.0 + 15.0 * u);
                let at = |r: f64| (c.0 + r * dmath::cos(a), c.1 + 0.62 * r * dmath::sin(a));
                px::line(arr, at(r0), at(r1), 3.0, INK, 1.0 - u);
                px::line(arr, at(r0), at(r1), 1.4, SKY, 1.0 - u);
            }
        }
    }

    /// The word DODGE over the enemy it sailed past, as any dodge has it, and its two halves when the hit in the back breaks it.
    pub fn words<S: Surface + ?Sized>(&self, s: &mut S, foe: Option<P2>, t: f64) {
        let Some(&(t0, _, t1, broken)) = self.dodges.iter().rev().find(|d| d.0 <= t) else {
            return;
        };
        let Some(c) = foe else {
            return;
        };
        let y = c.1 - 48.0 - 10.0 * ease_out((t - t0) / 0.2);
        let cx = c.0.clamp(50.0, 296.0);
        if t < t1 {
            let sc = if t - t0 < 0.07 { 3 } else { 2 };
            text(s, "DODGE", (cx, y), sc, WHITE, INK, 1.0);
        } else if broken {
            let u = (t - t1) / 0.3;
            if u < 1.0 {
                let a = 1.0 - ss(0.45, 1.0, u);
                let drop = 26.0 * u * u - 9.0 * u;
                text(s, "DOD", (cx - 13.0 - 11.0 * u, y + drop), 2, WHITE, INK, a);
                text(
                    s,
                    "GE",
                    (cx + 19.0 + 14.0 * u, y + 1.3 * drop + 3.0 * u),
                    2,
                    WHITE,
                    INK,
                    a,
                );
            }
        }
    }

    /// How hard an event of its shakes the picture.
    pub fn shake(e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gr_ting" => Some(0.12),
            "gr_hit" if e.i(7) == 1 => Some(if e.i(8) == 3 { 1.0 } else { 0.4 }),
            _ => None,
        }
    }

    /// The light of its tings, on the balls near them: where, and how strong.
    pub fn flashes(&self, t: f64) -> Vec<(W2, f64)> {
        self.tings
            .iter()
            .filter(|g| (0.0..0.2).contains(&(t - g.t)))
            .map(|g| (middle(g.at, g.m), 1.0 - (t - g.t) / 0.2))
            .collect()
    }
}

/// Eight dashes of light round `at`.
fn dashes(ic: &mut [V3], c: &CanvasCtx<'_>, at: W2, r: f64, turn: f64, tint: V3, k: f64) {
    if k <= 0.01 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let q = [c.sxp[j] - at[0], c.szp[j] - at[1]];
        let d = norm(q);
        let v = 1.0 - (d - r).abs() / 0.075;
        if v <= 0.0 {
            continue;
        }
        let a = ((dmath::atan2(q[1], q[0]) + turn) / TAU * 8.0).rem_euclid(1.0);
        if a < 0.62 {
            let v = ((v * 3.0 + bayer(c, j)).floor() / 3.0).min(1.0) * k;
            for ch in 0..3 {
                light[ch] += v * tint[ch];
            }
        }
    }
}

/// A wedge from the point `a` to `b`, `half` to either side of `b`, thinning out toward `a` in the canvas's dither.
fn wedge(arr: &mut Img<f32>, a: P2, b: P2, half: P2, col: V3, k: f64) {
    let pts = [a, (b.0 + half.0, b.1 + half.1), (b.0 - half.0, b.1 - half.1)];
    let (lo, hi) = steel::bounds(&pts);
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let n2 = (vx * vx + vy * vy).max(1e-9);
    for y in lo.1.floor() as i32..=hi.1.ceil() as i32 {
        for x in lo.0.floor() as i32..=hi.0.ceil() as i32 {
            let (cx, cy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            if !steel::inside(&pts, cx, cy) {
                continue;
            }
            let u = ((cx - a.0) * vx + (cy - a.1) * vy) / n2;
            let d = bf_picture::config::BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
            let v = ((u * 3.0 + d).floor() / 3.0).clamp(0.0, 1.0);
            arr.mix(x, y, col, k * v);
        }
    }
}

/// A word in the pixel font, its middle at `c`, `sc` pixels to a dot, with a dark edge.
pub(super) fn text<S: Surface + ?Sized>(s: &mut S, word: &str, c: P2, sc: u32, col: V3, edge: V3, a: f64) {
    if a <= 0.01 {
        return;
    }
    let m = font::text_mask(word, sc);
    let o = font::dilate(&m, 2);
    let (x, y) = (
        (c.0 - m.w as f64 / 2.0).round() as i32,
        (c.1 - m.h as f64 / 2.0).round() as i32,
    );
    for (mask, off, col) in [(&o, 2, edge), (&m, 0, col)] {
        for j in 0..mask.h {
            for (i, &v) in mask.row(j).iter().enumerate() {
                if v != 0 {
                    s.mix(x + i as i32 - off, y + j as i32 - off, col, a);
                }
            }
        }
    }
}
