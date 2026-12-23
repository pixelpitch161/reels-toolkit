//! ORCA-STRA in the picture (`u` = beats since it began, 0 to 16). Light ice runs out over the ring; a black fin cuts one circle
//! through it round the seal; the seal coughs up its fish; a black and white head takes them in one bite; the fin cuts a line to
//! the enemy, the ice bulges, and the orca stands up out of the ring with the enemy on its nose, in the seal's own pose. It tosses
//! the enemy, sinks, and its tail comes out last and slaps. A wave, and the ice breaks up.
//!
//! Three layers: `ice` (on the floor), `back` (behind the seal and the balls) and `front` (before them). `nose` says where the
//! enemy's ball is while the orca has it. The seal's part is played elsewhere (`acts`).

use bf_core::dmath::{self as dm, PI, TAU};

use super::canvas::{Canvas, P2, Rgb, mix};
use super::letter::{Floor, SNOW, add, dice, go, ice_hue, lerp, part, scratches, shape};
use super::seal;

const INK: Rgb = [6, 6, 14];
const BLACK: [Rgb; 4] = [[12, 13, 24], [24, 27, 44], [42, 48, 72], [86, 98, 132]];
const WHITE: [Rgb; 4] = [[136, 152, 190], [184, 198, 224], [224, 233, 246], [252, 254, 255]];
const SADDLE: Rgb = [104, 116, 150];
const MOUTH: Rgb = [96, 26, 44];
const TONGUE: Rgb = [222, 104, 116];
/// The light ice: its rim, its two bands, its scratches.
const ICE: [Rgb; 4] = [[134, 172, 208], [164, 200, 230], [194, 222, 243], [228, 242, 252]];
const ICE_INK: Rgb = [92, 132, 176];
const SLAB_INK: Rgb = [40, 66, 110];
/// The water in a hole: its far half, its near half.
const WATER: [Rgb; 2] = [[24, 40, 70], [40, 66, 104]];
/// The orca seen through the ice.
const BELOW: [Rgb; 3] = [[96, 136, 180], [86, 124, 168], [150, 186, 218]];

// ------------------------------------------------------------------ the beats

const FIN: f64 = 0.8;
const ROUND: f64 = 1.1;
const STOPS: f64 = 4.0;
const HEAD: f64 = 6.95;
const BITE: f64 = 7.5;
const DOWN: f64 = 7.75;
const LINE: f64 = 8.15;
const BULGE: f64 = 9.0;
const BREACH: f64 = 10.0;
const TOSS: f64 = 13.0;
const TAIL: f64 = 14.0;
const WAVE: f64 = 15.0;
const END: f64 = 16.0;

/// The circle the fin cuts: half its width and height on the picture.
const LAP: P2 = (92.0, 56.0);
/// The way it stands at the end of the circle, from the seal: a little to the front.
const STAND: f64 = 0.25;
/// Half the hole's width and height.
const HOLE: P2 = (56.0, 28.0);
const DOOR: P2 = (43.0, 24.0);
/// How far the middle of a ball on a nose is above the nose, and above the floor when it lies there.
const PERCH: f64 = 34.0;
const LIES: f64 = 11.0;
/// How far above the ring's middle the orca's nose stands.
const TALL: f64 = 204.0;

/// One ORCA-STRA at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Orca {
    /// Beats since it began.
    pub u: f64,
    pub floor: Floor,
    /// The point on the floor under the seal's nose when it began, and the side it waits on (+1 the right of the picture): there
    /// the fin stops, there the fish go.
    pub spot: P2,
    pub side: f64,
    /// How many fish lie on the heap now.
    pub heap: usize,
    /// The point on the floor where it comes up (the enemy's place), once it is known (`hpd_hole`).
    pub hole: Option<P2>,
    /// Whether it has the enemy (1 on `hpd_breach`): if not, the tail hits nothing.
    pub has: bool,
    /// Which way it and the seal look when they pose, and which way the tail sends the enemy (+1 the right of the picture).
    pub look: f64,
    pub way: f64,
    /// 0 while it runs; 0 to 1 while it clears away after it was broken off (`u` then stands still).
    pub gone: f64,
}

impl Orca {
    /// The same, broken off at its `u` and `v` (0 to 1) of the way back to a plain floor. Give it about a beat.
    pub fn finish(mut self, v: f64) -> Orca {
        self.gone = v.clamp(0.0, 1.0);
        self
    }

    fn k(&self) -> f64 {
        self.floor.scale()
    }

    /// 1 while it runs, falling to 0 as things sink away after it was broken off.
    fn up(&self) -> f64 {
        1.0 - go(self.gone, 0.0, 0.6)
    }

    /// The middle of the circle round the seal: pulled in so that the whole circle is on the ice.
    fn ring(&self) -> P2 {
        let k = self.k();
        self.floor
            .within(add(self.spot, (self.side * 10.0 * k, -4.0 * k)), 0.24)
    }

    /// Where the fin stops and the head comes up: in front of the seal's nose.
    pub fn door(&self) -> P2 {
        self.on_ring(0.0)
    }

    /// Where the fish go: the middle of the heap.
    pub fn heap_at(&self) -> P2 {
        let k = self.k();
        add(self.door(), (-self.side * 62.0 * k, 12.0 * k))
    }

    /// The place and the way of fish `i` on the heap.
    pub fn heaped(&self, i: usize) -> (P2, f64) {
        const ROWS: [(usize, usize); 5] = [(0, 5), (5, 4), (9, 3), (12, 2), (14, 1)];
        let i = i % 15;
        let (row, (first, n)) = ROWS
            .iter()
            .copied()
            .enumerate()
            .rev()
            .find(|(_, r)| r.0 <= i)
            .unwrap_or((0, (0, 5)));
        let j = i - first;
        // from the middle outwards
        let step = j.div_ceil(2) as f64 * if j.is_multiple_of(2) { 1.0 } else { -1.0 };
        let off = if n % 2 == 0 { step + 0.5 } else { step };
        let k = self.k();
        let p = add(self.heap_at(), (off * 12.0 * k, (4.0 - 7.0 * row as f64) * k));
        (p, [-0.3, 2.85, 0.35, 3.5][(i * 3 + row) % 4])
    }

    /// A point of the circle: 0 where it stops, 1 a whole lap before.
    fn on_ring(&self, back: f64) -> P2 {
        let (c, k) = (self.ring(), self.k());
        let a = STAND + TAU * back;
        add(c, (self.side * LAP.0 * k * dm::cos(a), LAP.1 * k * dm::sin(a)))
    }

    /// How much of the lap is still to go.
    fn lap(&self, u: f64) -> f64 {
        let v = part(u, ROUND, STOPS);
        // a steady round with a soft start and a soft stop
        1.0 - (0.75 * v + 0.25 * go(v, 0.0, 1.0))
    }

    /// Where the fin is.
    fn fin_at(&self, u: f64) -> P2 {
        match self.hole {
            Some(h) if u >= LINE => lerp(self.door(), h, part(u, LINE, BULGE - 0.08)),
            _ => self.on_ring(self.lap(u)),
        }
    }

    /// Which way it swims there, on the picture.
    fn fin_way(&self, u: f64) -> P2 {
        let unit = |d: P2| {
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            (d.0 / l, d.1 / l)
        };
        if u >= LINE - 0.4 {
            let (a, b) = (self.door(), self.hole.unwrap_or(self.floor.mid));
            return unit((b.0 - a.0, b.1 - a.1));
        }
        let l = self.lap(u.min(STOPS - 0.03));
        let (a, b) = (self.on_ring(l), self.on_ring(l - 0.01));
        let along = unit((b.0 - a.0, b.1 - a.1));
        // when it stops it turns to the seal
        unit(lerp(along, (-self.side, 0.1), go(u, STOPS - 0.15, STOPS + 0.35)))
    }

    /// How far the fin stands out of the ice (0 to 1).
    fn fin_up(&self) -> f64 {
        let u = self.u;
        let first = go(u, FIN, FIN + 0.35) * (1.0 - go(u, HEAD - 0.3, HEAD));
        let line = go(u, LINE - 0.35, LINE - 0.05) * (1.0 - go(u, BULGE - 0.25, BULGE));
        first.max(line) * self.up()
    }

    /// How far the head is out, and how far it leans over to the fish.
    fn head(&self) -> (f64, f64) {
        let u = self.u;
        let out = go(u, HEAD, HEAD + 0.28) * (1.0 - go(u, DOWN, DOWN + 0.3));
        let lean = go(u, BITE - 0.2, BITE) * (1.0 - go(u, BITE + 0.03, BITE + 0.2));
        (out * self.up(), lean)
    }

    /// How far it stands out of the hole (0 to 1).
    fn stands(&self) -> f64 {
        let u = self.u;
        let v = part(u, BREACH, BREACH + 0.55);
        let rise = 1.0 - (1.0 - v) * (1.0 - v) * (1.0 - v);
        let sink = part(u, TOSS + 0.1, TOSS + 0.62);
        rise * (1.0 - sink * sink) * self.up()
    }

    /// Its nose while it stands: over the hole, always as high in the picture.
    fn tip(&self, h: P2) -> P2 {
        let (u, k) = (self.u, self.k());
        let y1 = self.floor.mid.1 - TALL * k;
        let y0 = h.1 + 4.0 * k;
        // it dips before each tap and before the toss, and sways a little
        let dip = |t: f64, a: f64| a * (go(u, t - 0.3, t - 0.08) - go(u, t - 0.08, t + 0.04));
        let d =
            dip(BREACH + 1.0, 6.0) + dip(BREACH + 2.0, 6.0) + dip(TOSS, 16.0) - 10.0 * go(u, TOSS - 0.05, TOSS + 0.05);
        let over = 9.0 * dm::sin(PI * part(u, BREACH + 0.3, BREACH + 0.75));
        let sway = 1.6 * dm::sin(TAU * (u - BREACH) / 2.0);
        let s = self.stands();
        let aside = self.look * 12.0 * go(u, BREACH, BREACH + 0.15);
        (h.0 + (aside + sway * s) * k, y0 + (y1 - y0) * s + (d - over) * k * s)
    }

    /// Where its tail hits the enemy: the middle of the ball then.
    pub fn slap_at(&self) -> P2 {
        let (h, k) = (self.hole.unwrap_or(self.floor.mid), self.k());
        let p = add(h, (self.way * 104.0 * k, -138.0 * k));
        (p.0.clamp(34.0, 326.0), p.1)
    }

    /// The middle of the enemy's ball while the orca has it: on the bulge (from 9), on the nose (from 10), in the air (from 13)
    /// and where the tail meets it (14). Broken off: on its way down to the floor.
    pub fn nose(&self) -> P2 {
        let (u, k) = (self.u, self.k());
        let h = self.hole.unwrap_or(self.floor.mid);
        let low = add(h, (0.0, -LIES * k));
        let at = if u < BREACH {
            let v = part(u, BULGE, BREACH);
            let shake = 1.3 * v * dm::sin(TAU * 6.0 * u);
            add(low, (shake * k, -20.0 * v * k))
        } else {
            let hop = |t: f64| {
                let v = part(u, t, t + 0.5);
                15.0 * 4.0 * v * (1.0 - v)
            };
            let tip = |o: &Orca| add(o.tip(h), (0.0, (-PERCH - hop(BREACH + 1.0) - hop(BREACH + 2.0)) * k));
            if u < TOSS {
                tip(self)
            } else {
                let (a, b) = (
                    tip(&Orca {
                        u: TOSS - 1e-6,
                        ..*self
                    }),
                    self.slap_at(),
                );
                let v = part(u, TOSS, TAIL);
                // up out of the video and down again
                let high = 4.0 * v * (1.0 - v) * 150.0 * k;
                let p = lerp(a, b, v);
                (p.0, p.1 - high)
            }
        };
        let v = self.gone;
        lerp(at, low, v * v)
    }

    // -------------------------------------------------------------- the ice

    /// How much of the hole there is.
    fn open(&self) -> f64 {
        go(self.u, BREACH - 0.02, BREACH + 0.12) * self.up()
    }

    /// The ice, what is cut and broken in it, and what swims below.
    pub fn ice(&self, c: &mut Canvas) {
        let (u, f, k) = (self.u, &self.floor, self.k());
        if u <= 0.0 || u >= END {
            return;
        }
        let far = 330.0 * k * (0.1 * part(u, 0.0, 0.1) + 0.9 * part(u, 0.0, 0.95));
        let from = self.hole.unwrap_or(self.spot);
        let melt = part(u, WAVE + 0.05, END).max(self.gone);
        let q = self.spot;
        let floes = (melt > 0.0).then(|| Floes::new(f, from, melt, k));
        c.fill(&[f.left, f.right, f.top, f.bottom], 0.0, |x, y| {
            let d = f.out(x, y);
            if d > 1.0 {
                return None;
            }
            if u < 1.0 {
                let (dx, dy) = (x - q.0, (y - q.1) / 0.86);
                // a frost front with long teeth
                let t = dm::atan2(dy, dx);
                let teeth = 7.0 * (dm::sin(9.0 * t) + dm::sin(23.0 * t + 1.0)) * k;
                let r = (dx * dx + dy * dy).sqrt() + teeth;
                if r > far {
                    return None;
                }
                if r > far - 7.0 * k {
                    return Some(SNOW);
                }
            }
            let hue = ice_hue(f, x, y, d, &ICE);
            match &floes {
                None => Some(hue),
                Some(g) => g.at(x, y).map(|e| if e { ICE[0] } else { hue }),
            }
        });
        if melt > 0.0 {
            return;
        }
        scratches(c, f, &ICE);
        self.cuts(c);
        // the orca itself, under the ice
        let fin = self.fin_up();
        if fin > 0.3 {
            let (p, w) = (self.fin_at(u), self.fin_way(u));
            let at = add(p, (-w.0 * 2.0 * k, (-w.1 * 2.0 + 5.0) * k));
            shape(
                c,
                f,
                at,
                dm::atan2(w.1 / 0.86, w.0),
                0.98 * k,
                0.8 * dm::sin(TAU * 1.2 * u),
                &BELOW,
            );
        }
        let (head, _) = self.head();
        if u > HEAD - 0.1 && u < BULGE {
            let v = go(u, HEAD - 0.1, HEAD + 0.08) * (1.0 - go(u, DOWN + 0.25, BULGE - 0.3));
            pool(
                c,
                self.door(),
                (DOOR.0 * v.max(0.5 * head) * k, DOOR.1 * v.max(0.5 * head) * k),
            );
        }
        if let Some(h) = self.hole.filter(|_| u > BULGE - 0.05) {
            self.crack(c, h);
            let v = self.open();
            if v > 0.05 {
                pool(c, h, (HOLE.0 * v * k, HOLE.1 * v * k));
            }
        }
    }

    /// The line the fin has cut: dark water between two white lips, freezing over again behind it.
    fn cuts(&self, c: &mut Canvas) {
        let (u, k) = (self.u, self.k());
        // how wide it still is, half of it, after `age` beats
        let wide = |age: f64| {
            if age < 0.0 {
                0.0
            } else {
                (2.7 - 0.95 * age).max(0.0) * k
            }
        };
        let mut lines: Vec<(P2, P2, f64)> = Vec::with_capacity(160);
        let mut add_way = |from: f64, to: f64, n: usize, at: &dyn Fn(f64) -> P2| {
            let t = |i: usize| from + (to - from) * i as f64 / n as f64;
            for i in 0..n {
                let (a, b) = (at(t(i)), at(t(i + 1)));
                let w = wide(u - t(i + 1));
                if w > 0.3 && self.floor.out(a.0, a.1).max(self.floor.out(b.0, b.1)) < 0.95 {
                    lines.push((a, b, w));
                }
            }
        };
        if u < STOPS + 3.0 {
            add_way(ROUND, STOPS, 90, &|t| self.on_ring(self.lap(t)));
        }
        if self.hole.is_some() && (LINE..BREACH + 2.0).contains(&u) {
            add_way(LINE, BULGE - 0.08, 24, &|t| self.fin_at(t));
        }
        for (a, b, w) in &lines {
            c.line(*a, *b, 2.0 * w + 3.4 * k, SNOW);
        }
        for (a, b, w) in &lines {
            c.line(*a, *b, 2.0 * w, WATER[0]);
        }
    }

    /// The cracks round the enemy, and the ice pushed up under it.
    fn crack(&self, c: &mut Canvas, h: P2) {
        let (u, k) = (self.u, self.k());
        let v = part(u, BULGE, BREACH);
        let long = 0.25 + 0.75 * v;
        if u < BREACH {
            // nine plates leaning against each other, light where they look up and left, dark water between them
            let r = ((30.0 + 32.0 * v) * k, (15.0 + 19.0 * v) * k);
            let top = add(h, (0.0, -24.0 * v * k));
            c.ellipse(add(h, (3.0 * k, 5.0 * k)), r.0, r.1, ICE[0]);
            let rim = |i: usize| {
                let a = TAU * (i % 9) as f64 / 9.0 + 0.25;
                add(h, (r.0 * dm::cos(a), r.1 * dm::sin(a)))
            };
            for i in [6, 5, 7, 4, 8, 3, 0, 2, 1] {
                let (a, b) = (rim(i), rim(i + 1));
                let m = lerp(a, b, 0.5);
                let l = -0.6 * (m.0 - h.0) / r.0 - 0.75 * (m.1 - h.1) / r.1;
                let hue = if l > 0.5 {
                    SNOW
                } else if l > 0.0 {
                    ICE[2]
                } else if l > -0.6 {
                    ICE[1]
                } else {
                    ICE[0]
                };
                c.poly(&[top, a, b], hue);
                c.line(top, a, (1.0 + 2.6 * v) * k, WATER[usize::from(v < 0.5)]);
                c.line(top, b, (1.0 + 2.6 * v) * k, WATER[usize::from(v < 0.5)]);
                c.line(a, b, 1.0, ICE_INK);
            }
        }
        for i in 0..11 {
            let a = TAU * i as f64 / 11.0 + 0.2;
            let start = if u < BREACH { 0.55 + 0.5 * v } else { 0.95 };
            let mut p = add(h, (HOLE.0 * start * dm::cos(a) * k, HOLE.1 * start * dm::sin(a) * k));
            for j in 0..4_u32 {
                let b = a + 1.1 * (dice(i, 20 + j) - 0.5);
                let l = 17.0 * long;
                let q = add(p, (l * dm::cos(b) * k, 0.62 * l * dm::sin(b) * k));
                if self.floor.out(q.0, q.1) > 0.95 || (j > 1 && v < 0.5) {
                    break;
                }
                let w = 1.0 + (i % 2) as f64;
                c.line(p, q, w * k, ICE_INK);
                p = q;
            }
        }
    }

    // -------------------------------------------------------------- what stands on it

    /// Behind the seal and the balls: whatever is further up the ring than the seal.
    pub fn back(&self, c: &mut Canvas) {
        self.things(c, false);
    }

    /// Before the seal and the balls.
    pub fn front(&self, c: &mut Canvas) {
        self.things(c, true);
        let v = part(self.u, WAVE - 0.08, END);
        if v > 0.0 && v < 1.0 && self.gone <= 0.0 {
            self.wave(c, v);
        }
    }

    fn things(&self, c: &mut Canvas, front: bool) {
        let (u, k) = (self.u, self.k());
        if u <= 0.0 || u >= END {
            return;
        }
        let up = self.fin_up();
        let p = self.fin_at(u);
        if up > 0.02 && (p.1 > self.spot.1 + 2.0) == front {
            fin(c, p, self.fin_way(u), up, u, k);
        }
        if front && u < BITE && self.up() > 0.5 {
            for i in 0..self.heap.min(15) {
                let (q, w) = self.heaped(i);
                seal::fish(c, q, w, 18.0 * k, 99.0);
            }
        }
        let (out, lean) = self.head();
        if out > 0.02 && front {
            head(c, self.door(), -self.side, out, lean, u, k);
        }
        let Some(h) = self.hole.filter(|_| u >= BREACH - 0.02) else {
            return;
        };
        let slabs = go(u, BREACH - 0.02, BREACH + 0.14) * (1.0 - go(u, WAVE, WAVE + 0.5)) * self.up();
        let s = self.stands();
        if !front {
            ring_of_slabs(c, h, slabs, k, false);
            if s > 0.01 {
                body(c, h, self.tip(h), self.look, k);
            }
            if u > TAIL - 0.5 && self.up() > 0.05 {
                self.tail(c, h);
            }
            return;
        }
        // water thrown up: at the breach, as it sinks, and round the tail
        for (t, long, high) in [
            (BREACH, 0.95, 1.0),
            (TOSS + 0.25, 0.6, 0.55),
            (TAIL - 0.45, 0.6, 0.6),
            (TAIL + 0.45, 0.5, 0.5),
        ] {
            let v = part(u, t, t + long);
            if v > 0.0 && v < 1.0 && self.gone <= 0.0 {
                crown(c, h, v, high, self.look, k);
            }
        }
        let foam = s.max(go(u, TAIL - 0.5, TAIL - 0.3) * (1.0 - go(u, TAIL + 0.6, TAIL + 0.9))) * self.up();
        if foam > 0.1 {
            collar(c, h, foam, u, k);
        }
        ring_of_slabs(c, h, slabs, k, true);
    }

    /// Its tail: wound back, then through the enemy, and down again.
    fn tail(&self, c: &mut Canvas, h: P2) {
        let (u, k) = (self.u, self.k());
        let out = go(u, TAIL - 0.5, TAIL - 0.22) * (1.0 - go(u, TAIL + 0.42, TAIL + 0.85)) * self.up();
        if out <= 0.01 {
            return;
        }
        // how far it leans from upright: back, through, and on
        let v = part(u, TAIL - 0.2, TAIL + 0.14);
        let turn =
            self.way * (-0.62 * go(u, TAIL - 0.5, TAIL - 0.2) + 1.62 * v * v - 0.28 * go(u, TAIL + 0.14, TAIL + 0.6));
        let mut line = Vec::with_capacity(9);
        let mut p = add(h, (-self.way * 6.0 * k, (14.0 + 150.0 * (1.0 - out)) * k));
        let long = 134.0 * k;
        for i in 0..=8 {
            let w = f64::from(i) / 8.0;
            line.push((p, (28.0 - 20.0 * w) * k));
            let a = turn * 1.25 * dm::pow(w, 1.2);
            p = add(p, (dm::sin(a) * long / 8.0, -dm::cos(a) * long / 8.0));
        }
        let skin = Skin::new(&line, 84);
        let lip = Lip::new(h, HOLE, k);
        let (end, way) = (self.way, line[8].0);
        // the flukes first: they lie behind the stalk
        let a = turn * 1.25;
        let (ax, ay) = (dm::sin(a), -dm::cos(a));
        let at = |o: f64, w: f64| add(way, ((ax * o - ay * w) * k, (ay * o + ax * w) * k));
        let mut flukes = Canvas::round(way, (78.0 * k) as i32, (78.0 * k) as i32);
        for g in [-1.0, 1.0] {
            let lobe = |m: f64| {
                [
                    (-8.0, 3.0),
                    (2.0, 20.0),
                    (14.0, 44.0),
                    (30.0, 60.0),
                    (33.0, 58.0),
                    (29.0, 36.0),
                    (26.0, 16.0),
                    (19.0, 0.0),
                    (0.0, 0.0),
                ]
                .map(|(o, w): (f64, f64)| at(9.0 + (o - 9.0) * m, g * (24.0 + (w - 24.0) * m)))
            };
            flukes.poly(&lobe(1.0), BLACK[1]);
            flukes.poly(
                &[(3.0, 12.0), (14.0, 34.0), (26.0, 50.0), (23.0, 34.0), (18.0, 8.0)].map(|(o, w)| at(o, g * w)),
                WHITE[2],
            );
        }
        flukes.outline(INK);
        flukes.recolour(|x, y, q| if y as f64 > lip.at(f64::from(x)) { INK } else { q });
        // three arcs where it has swept
        let sweep = part(u, TAIL - 0.12, TAIL + 0.3);
        if sweep > 0.0 && sweep < 1.0 {
            for (r, z) in [(148.0, 5.0), (132.0, 4.0), (116.0, 3.0)] {
                let at = |i: i32| {
                    let w = f64::from(i) / 16.0;
                    let a = turn * 0.9 - end * (0.12 + (1.0 - w) * (1.0 - 0.5 * sweep));
                    add(h, (r * dm::sin(a) * k, -r * dm::cos(a) * k))
                };
                for i in 0..16 {
                    let z = z * f64::from(i + 1) / 16.0 * (1.0 - sweep) * k;
                    if z > 0.8 {
                        c.line(at(i), at(i + 1), z, SNOW);
                    }
                }
            }
        }
        c.stamp(&flukes);
        skin.paint(
            c,
            |x, y| y < lip.at(x),
            |_, s, lit| {
                // its underside is white: on the side the tail comes from
                if s * end < -0.3 {
                    WHITE[tone(lit, -0.35, 0.0, 0.45)]
                } else {
                    BLACK[tone(lit, -0.2, 0.34, 0.9)]
                }
            },
        );
        // and the star where it hits
        let v = part(u, TAIL - 0.02, TAIL + 0.32);
        if self.has && self.gone <= 0.0 && v > 0.0 && v < 1.0 {
            let m = lerp(self.slap_at(), at(26.0, 0.0), 0.35);
            let r = (24.0 + 26.0 * v) * k;
            let star: Vec<P2> = (0..16)
                .map(|i| {
                    let a = TAU * f64::from(i) / 16.0 + 0.2;
                    let z = if i % 2 == 0 { r } else { r * (0.42 - 0.3 * v) };
                    add(m, (z * dm::cos(a), z * dm::sin(a)))
                })
                .collect();
            let mut t = Canvas::round(m, r as i32 + 3, r as i32 + 3);
            t.poly(&star, [255, 246, 206]);
            t.outline(INK);
            c.stamp(&t);
        }
    }

    /// The wave that runs out over the ropes when it is all over: four flat bands, its crest uneven.
    fn wave(&self, c: &mut Canvas, v: f64) {
        let (f, k) = (&self.floor, self.k());
        let h = self.hole.unwrap_or(f.mid);
        let r = (30.0 + 250.0 * v) * k;
        let most = 34.0 * (1.0 - 0.8 * v) * k;
        let e = r + 12.0 * k;
        c.fill(&[(h.0 - e, h.1 - e), (h.0 + e, h.1 + e)], 0.0, |x, y| {
            let (dx, dy) = (x - h.0, (y - h.1) / 0.8);
            let d2 = dx * dx + dy * dy;
            if d2 > e * e || d2 < (r - most - 12.0 * k) * (r - most - 12.0 * k) {
                return None;
            }
            // beyond the ropes it runs thin and ends
            let thick = most * ((1.36 - f.out(x, y)) / 0.3).min(1.0);
            if thick < 1.0 {
                return None;
            }
            let t = dm::atan2(dy, dx);
            let crest = r
                + (5.0 * dm::sin(5.0 * t + 7.0 * v) + 3.5 * dm::sin(9.0 * t - 5.0 * v + 1.0) + 1.5 * dm::sin(23.0 * t))
                    * k;
            let q = (crest - d2.sqrt()) / thick;
            Some(match q {
                q if !(0.0..=1.0).contains(&q) => return None,
                q if q < 0.09 => ICE_INK,
                q if q < 0.36 => SNOW,
                q if q < 0.6 => ICE[2],
                q if q < 0.85 => ICE[1],
                _ => ICE[0],
            })
        });
    }
}

// ------------------------------------------------------------------ the parts

/// The ice breaking up: every floe's middle, and how much of it is gone. The floes nearest to `from` go first.
struct Floes {
    mid: P2,
    cell: f64,
    /// 16 by 16 cells round the middle: the middle of the floe in it (in cells), and how much of it is gone.
    all: Vec<(P2, f64)>,
}

impl Floes {
    const N: usize = 16;

    fn new(f: &Floor, from: P2, v: f64, k: f64) -> Floes {
        let cell = 46.0 * k;
        let all = (0..Self::N * Self::N)
            .map(|n| {
                let s = (
                    (n % Self::N) as f64 + 0.15 + 0.7 * dice(n, 41),
                    (n / Self::N) as f64 + 0.15 + 0.7 * dice(n, 42),
                );
                let (x, y) = (
                    f.mid.0 + (s.0 - 8.0) * cell - from.0,
                    f.mid.1 + (s.1 - 8.0) * 0.86 * cell - from.1,
                );
                let wait = 0.45 * ((x * x + y * y).sqrt() / (230.0 * k)).min(1.0);
                (s, 1.05 * part(v, wait, wait + 0.55))
            })
            .collect();
        Floes { mid: f.mid, cell, all }
    }

    /// Whether the ice at a pixel is still there: `Some(true)` on a floe's edge.
    fn at(&self, x: f64, y: f64) -> Option<bool> {
        let (a, b) = (
            (x - self.mid.0) / self.cell + 8.0,
            (y - self.mid.1) / (0.86 * self.cell) + 8.0,
        );
        let last = Self::N - 2;
        let (ia, ib) = ((a.max(1.0) as usize).min(last), (b.max(1.0) as usize).min(last));
        let (mut one, mut two, mut gone) = (f64::INFINITY, f64::INFINITY, 0.0);
        for j in ib - 1..=ib + 1 {
            for i in ia - 1..=ia + 1 {
                let (s, g) = self.all[j * Self::N + i];
                let d = (a - s.0) * (a - s.0) + (b - s.1) * (b - s.1);
                if d < one {
                    (two, one, gone) = (one, d, g);
                } else if d < two {
                    two = d;
                }
            }
        }
        let left = two.sqrt() - one.sqrt() - gone;
        (left > 0.0).then_some(left < 0.07 && gone > 0.0)
    }
}

/// Open water with a white lip.
fn pool(c: &mut Canvas, at: P2, r: P2) {
    if r.0 < 3.0 {
        return;
    }
    c.ellipse(at, r.0 + 4.0, r.1 + 4.0, ICE_INK);
    c.ellipse(at, r.0 + 3.0, r.1 + 3.0, SNOW);
    c.fill(&[(at.0 - r.0, at.1 - r.1), (at.0 + r.0, at.1 + r.1)], 1.0, |x, y| {
        let (a, b) = ((x - at.0) / r.0, (y - at.1) / r.1);
        (a * a + b * b <= 1.0).then_some(WATER[usize::from(b > 0.35)])
    });
}

/// The near edge of a hole: whatever stands in it is cut off there.
struct Lip {
    at: P2,
    r: P2,
}

impl Lip {
    fn new(at: P2, r: P2, k: f64) -> Lip {
        Lip {
            at,
            r: (r.0 * k, r.1 * k),
        }
    }

    /// The lowest picture row at column `x`.
    fn at(&self, x: f64) -> f64 {
        let a = (x - self.at.0) / self.r.0;
        self.at.1 + self.r.1 * (1.0 - a * a).max(0.0).sqrt() - 1.0
    }
}

/// The fin, `up` of it out of the ice at `p`, swimming `way`: seen from the side it is wide, from behind narrow.
fn fin(c: &mut Canvas, p: P2, way: P2, up: f64, u: f64, k: f64) {
    let d = way.0;
    let wide = (0.34 + 0.66 * d.abs()) * if d < 0.0 { -1.0 } else { 1.0 };
    let high = 40.0 * up * k;
    let bob = 1.2 * dm::sin(TAU * 0.9 * u) * k;
    let q = |x: f64, y: f64| add(p, (x * wide * k, -y * high + bob * y));
    let outer = [
        q(18.0, 0.0),
        q(13.0, 0.36),
        q(4.0, 0.8),
        q(-7.0, 1.0),
        q(-9.0, 0.93),
        q(-6.0, 0.55),
        q(-10.0, 0.2),
        q(-17.0, 0.0),
    ];
    let mut t = Canvas::round(add(p, (0.0, -0.5 * high)), (26.0 * k) as i32, (30.0 * k) as i32);
    t.poly(&outer, BLACK[1]);
    // its front edge catches the light, its hind edge is dark
    for (a, b) in [(0, 1), (1, 2), (2, 3)] {
        t.line(outer[a], outer[b], 2.4 * k, BLACK[3]);
    }
    for (a, b) in [(4, 5), (5, 6), (6, 7)] {
        t.line(outer[a], outer[b], 2.4 * k, BLACK[0]);
    }
    t.outline(INK);
    c.stamp(&t);
    // slush where it cuts
    let half = (22.0 * (0.45 + 0.55 * d.abs()) * k).round() as i32;
    for i in -half..=half {
        let e = f64::from(i) / f64::from(half.max(1));
        let e = 1.0 - e * e;
        let y = p.1 + (3.0 * e + 1.0) * k;
        let h = (2.2 + 2.6 * dm::sin(0.9 * f64::from(i) + 11.0 * u).abs()) * e.sqrt() * k * up;
        let x = p.0 + f64::from(i);
        c.line(
            (x, y - h),
            (x, y),
            1.0,
            if (i.rem_euclid(6)) < 3 { SNOW } else { ICE[2] },
        );
        c.line((x, y + 1.0), (x, y + 1.0), 1.0, ICE_INK);
    }
}

/// Its head out of the hole at `at`: `out` of it, its white throat to `f` (+1 the right of the picture), leaning `lean` over to the
/// fish with its mouth open.
fn head(c: &mut Canvas, at: P2, f: f64, out: f64, lean: f64, u: f64, k: f64) {
    let look = 0.05 * dm::sin(TAU * 0.8 * (u - HEAD));
    let turn = f * (0.1 + look + 1.75 * lean);
    let gape = 1.05 * lean;
    // along its middle line: how far from the water, how thick
    let line = |from: usize, more: f64| -> Vec<(P2, f64)> {
        const L: [(f64, f64); 6] = [
            (-6.0, 30.0),
            (14.0, 30.0),
            (34.0, 27.0),
            (52.0, 20.0),
            (64.0, 12.0),
            (69.0, 7.0),
        ];
        let mut p = add(at, (0.0, (16.0 + 92.0 * (1.0 - out)) * k));
        let mut v = Vec::with_capacity(6);
        for (i, (l, r)) in L.iter().enumerate() {
            if i > 0 {
                let a = turn * (0.35 + 0.65 * f64::from(i as u32) / 5.0) + if i > from { more } else { 0.0 };
                let d = (l - L[i - 1].0) * k * (1.0 + 0.25 * lean);
                p = add(p, (dm::sin(a) * d, -dm::cos(a) * d));
            }
            v.push((p, r * k));
        }
        v
    };
    let lip = Lip::new(at, DOOR, k);
    let cut = |x: f64, y: f64| y < lip.at(x);
    let upper = line(2, -f * 0.55 * gape);
    if gape > 0.05 {
        // the lower jaw, the mouth between the two, tongue and teeth
        let mut lower: Vec<(P2, f64)> = line(2, f * 0.7 * gape)[2..].to_vec();
        for q in &mut lower {
            q.1 *= 0.62;
        }
        let (a, b, z) = (upper[5].0, lower[3].0, upper[2].0);
        Skin::new(&lower, 26).paint(c, cut, |_, _, lit| WHITE[tone(lit, -0.45, -0.1, 0.4)]);
        c.poly(&[z, a, lerp(a, b, 0.5), b], MOUTH);
        c.poly(
            &[lerp(z, b, 0.35), lerp(z, lerp(a, b, 0.5), 0.75), lerp(z, b, 0.86)],
            TONGUE,
        );
        for i in 0..5 {
            let w = 0.42 + 0.12 * f64::from(i);
            for (e, o) in [(a, b), (b, a)] {
                let q = lerp(z, e, w);
                let into = lerp(q, lerp(z, o, w), 0.2);
                c.poly(&[lerp(z, e, w - 0.045), lerp(z, e, w + 0.045), into], SNOW);
            }
        }
    }
    let skin = Skin::new(&upper, 64);
    skin.paint(c, cut, |v, s, lit| {
        let white = s * f > 0.30 + 0.25 * (0.5 - v).max(0.0) && !(gape > 0.05 && v > 0.55);
        if white {
            WHITE[tone(lit, -0.45, -0.1, 0.4)]
        } else {
            BLACK[tone(lit, -0.25, 0.25, 0.86)]
        }
    });
    // its eye and the white patch behind it, on the middle line, a little to the back
    let on = |v: f64, s: f64| {
        let i = ((v * 5.0) as usize).min(4);
        let w = v * 5.0 - i as f64;
        let (p, q) = (upper[i], upper[i + 1]);
        let (m, r) = (lerp(p.0, q.0, w), p.1 + (q.1 - p.1) * w);
        let (dx, dy) = (q.0.0 - p.0.0, q.0.1 - p.0.1);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        (add(m, (-dy / l * s * r, dx / l * s * r)), (dx / l, dy / l))
    };
    let (p, d) = on(0.36, -0.3 * f);
    if cut(p.0, p.1 + 10.0 * k) {
        oval(c, p, d, 12.0 * k, 6.0 * k, WHITE[3]);
    }
    let (p, _) = on(0.56, -0.02 * f);
    if cut(p.0, p.1 + 4.0 * k) {
        eye(c, p, (f * 0.9, 0.7), k);
    }
    if gape <= 0.05 {
        let m: Vec<P2> = [(0.98, 0.32), (0.8, 0.36), (0.62, 0.30), (0.5, 0.12)]
            .iter()
            .map(|(v, s)| on(*v, s * f).0)
            .collect();
        for w in m.windows(2) {
            c.line(w[0], w[1], 1.0, INK);
        }
    }
    if out > 0.3 {
        // the waterline round its neck
        for i in 0..40 {
            let a = PI * f64::from(i) / 39.0;
            let q = add(at, ((DOOR.0 - 9.0) * k * dm::cos(a), (DOOR.1 - 4.0) * dm::sin(a) * k));
            c.disc(q, (1.4 + 0.9 * dm::sin(5.0 * a + 8.0 * u).abs()) * k, SNOW);
        }
    }
}

/// An ellipse turned along `d`.
fn oval(c: &mut Canvas, p: P2, d: P2, a: f64, b: f64, col: Rgb) {
    c.fill(&[p], a.max(b) + 1.0, |x, y| {
        let (dx, dy) = (x - p.0, y - p.1);
        let (u, v) = ((dx * d.0 + dy * d.1) / a, (dy * d.0 - dx * d.1) / b);
        (u * u + v * v <= 1.0).then_some(col)
    });
}

/// A round eye that looks towards `to`.
fn eye(c: &mut Canvas, p: P2, to: P2, k: f64) {
    c.disc(p, 3.7 * k, WHITE[3]);
    c.disc(add(p, (to.0 * k, to.1 * k)), 2.2 * k, INK);
    c.put(
        (p.0 + (to.0 - 0.9) * k).round() as i32,
        (p.1 + (to.1 - 1.1) * k).round() as i32,
        SNOW,
    );
}

/// How bright: 0 darkest to 3, by three limits.
fn tone(lit: f64, a: f64, b: f64, c: f64) -> usize {
    usize::from(lit > a) + usize::from(lit > b) + usize::from(lit > c)
}

/// The whole animal, upright: from the hole at `h` to its nose at `nose`, its white belly to `f` (+1 the right of the picture).
fn body(c: &mut Canvas, h: P2, nose: P2, f: f64, k: f64) {
    // how far along, how thick
    const L: [(f64, f64); 9] = [
        (0.0, 33.0),
        (0.14, 38.0),
        (0.32, 43.0),
        (0.5, 43.0),
        (0.66, 38.0),
        (0.8, 30.0),
        (0.9, 20.0),
        (0.97, 10.0),
        (1.0, 6.0),
    ];
    // it is always as long as when it stands: the rest is still under the ice
    let long = 252.0 * k;
    let foot = (h.0, nose.1 + long);
    let g = |t: f64, o: f64, l: f64| {
        let bow = -f * 20.0 * k * dm::sin(PI * t * 0.95);
        (foot.0 + (nose.0 - foot.0) * t + bow + o * k, foot.1 - long * t + l * k)
    };
    let line: Vec<(P2, f64)> = L.iter().map(|(t, r)| (g(*t, 0.0, 0.0), r * k)).collect();
    let lip = Lip::new(h, HOLE, k);
    let cut = |x: f64, y: f64| y < lip.at(x);
    // the fin on its back, behind the body
    let mut t = Canvas::round(g(0.45, -f * 56.0, 0.0), (50.0 * k) as i32, (46.0 * k) as i32);
    let d = -f;
    let p = [
        (30.0, 28.0),
        (50.0, 6.0),
        (76.0, -4.0),
        (83.0, 1.0),
        (72.0, 14.0),
        (60.0, 34.0),
        (34.0, 52.0),
    ]
    .map(|(x, y)| g(0.45, d * x, y));
    t.poly(&p, BLACK[1]);
    for (a, b) in [(0, 1), (1, 2)] {
        t.line(p[a], p[b], 2.4 * k, BLACK[3]);
    }
    for (a, b) in [(3, 4), (4, 5), (5, 6)] {
        t.line(p[a], p[b], 2.6 * k, BLACK[0]);
    }
    t.outline(INK);
    t.each(|x, y, q| {
        if cut(f64::from(x), f64::from(y)) {
            c.put(x, y, q);
        }
    });
    Skin::new(&line, 140).paint(c, cut, |t, s, lit| {
        let s = s * f;
        // how far round the white reaches: narrow at the throat, a lobe up its side low down
        let edge = if t > 0.8 {
            0.10
        } else if t > 0.62 {
            0.42
        } else if t > 0.20 {
            0.30
        } else {
            // from the lobe down it is white all the way across
            -0.02 + (0.20 - t) * 1.2
        };
        let (a, b) = ((t - 0.20) / 0.12, (s - 0.28) / 0.30);
        let lobe = a * a + b * b;
        if s > edge || lobe <= 1.0 {
            let near = if s > edge {
                s - edge < 0.13 && lobe > 1.0
            } else {
                lobe > 0.72
            };
            let w = WHITE[tone(lit, -0.32, 0.02, 0.4)];
            return if near { mix(w, WHITE[1], 0.6) } else { w };
        }
        let (a, b) = ((t - 0.30 + (s + 0.6) * 0.10) / 0.055, (s + 0.66) / 0.34);
        if a * a + b * b <= 1.0 {
            return if lit > 0.6 { mix(SADDLE, SNOW, 0.3) } else { SADDLE };
        }
        BLACK[tone(lit, -0.20, 0.34, 0.90)]
    });
    // the white patch, the eye, the mouth
    let e = g(0.80, -f * 8.0, 3.0);
    if cut(e.0, e.1 + 18.0 * k) {
        oval(c, e, (f * 0.30, -0.954), 17.0 * k, 7.5 * k, WHITE[3]);
    }
    let e = g(0.875, f * 2.0, 0.0);
    if cut(e.0, e.1 + 6.0 * k) {
        eye(c, e, (f * 0.7, -0.9), k);
        let m = [
            g(0.985, f * 4.0, 0.0),
            g(0.94, f * 8.0, 0.0),
            g(0.89, f * 8.0, 0.0),
            g(0.85, f * 13.0, 0.0),
        ];
        for w in m.windows(2) {
            c.line(w[0], w[1], 1.0, INK);
        }
    }
    // the near flipper, held out like the seal's
    let q = g(0.56, f * 20.0, 0.0);
    let mut t = Canvas::round(add(q, (f * 18.0 * k, 12.0 * k)), (44.0 * k) as i32, (34.0 * k) as i32);
    let p = [
        (-16.0, -10.0),
        (14.0, -2.0),
        (42.0, 14.0),
        (52.0, 28.0),
        (44.0, 36.0),
        (24.0, 34.0),
        (-2.0, 22.0),
        (-18.0, 10.0),
    ]
    .map(|(x, y)| add(q, (f * x * k, y * k)));
    t.poly(&p, BLACK[1]);
    for (a, b) in [(0, 1), (1, 2), (2, 3)] {
        t.line(p[a], p[b], 2.4 * k, BLACK[3]);
    }
    for (a, b) in [(4, 5), (5, 6), (6, 7)] {
        t.line(p[a], p[b], 2.6 * k, BLACK[0]);
    }
    t.outline(INK);
    t.each(|x, y, q| {
        if cut(f64::from(x), f64::from(y)) {
            c.put(x, y, q);
        }
    });
}

/// Eleven blocks of broken ice standing round the hole; `up` of them. Those behind the hole, or those before it.
fn ring_of_slabs(c: &mut Canvas, h: P2, up: f64, k: f64, front: bool) {
    if up <= 0.05 {
        return;
    }
    let r = (58.0 * k, 28.0 * k);
    for i in 0..11 {
        let a = TAU * i as f64 / 11.0 + 0.3;
        let (sn, cs) = (dm::sin(a), dm::cos(a));
        if (sn >= 0.0) != front {
            continue;
        }
        let q = dice(i, if front { 7 } else { 2 });
        let (x, y) = (h.0 + r.0 * cs, h.1 + r.1 * sn + if front { 4.0 * k } else { 0.0 });
        let w = (13.0 + 8.0 * q) * k;
        let high = if front { 20.0 } else { 26.0 } * (0.7 + 0.6 * q) * up * k;
        let o = 9.0 * cs * k;
        let p = [
            (x - w, y + 3.0 * k),
            (x - 0.5 * w + o, y - high),
            (x + 0.6 * w + o, y - 0.8 * high),
            (x + w, y + 4.0 * k),
            (x + 2.0 * k, y + 9.0 * k),
        ];
        let mut t = Canvas::round((x, y - 0.4 * high), (34.0 * k) as i32, (32.0 * k) as i32);
        t.poly(&p, ICE[2]);
        t.poly(
            &[(x + 2.0 * k + 0.4 * o, y - 0.88 * high), p[2], p[3], p[4]],
            [150, 188, 222],
        );
        t.line(p[1], p[2], 2.0 * k, SNOW);
        t.outline(SLAB_INK);
        c.stamp(&t);
    }
}

/// Water thrown up round the hole, `v` (0 to 1) of its way: spikes left and right that shoot up and fall, drops off their tips.
fn crown(c: &mut Canvas, h: P2, v: f64, high: f64, look: f64, k: f64) {
    let tall = 4.0 * v * (1.0 - v) + 0.25 * (1.0 - v);
    for i in 0..11 {
        let a = -PI * (0.02 + 0.96 * (i as f64 + 0.2 + 0.6 * dice(i, 6)) / 11.0);
        let (sn, cs) = (dm::sin(a), dm::cos(a));
        if cs.abs() < 0.45 {
            continue;
        }
        let q = dice(i, 5);
        let (x, y) = (h.0 + 62.0 * cs * k, h.1 + (4.0 + 9.0 * sn) * k);
        // lower at its back: there the seal has its ball
        let high = if cs * look < 0.0 { 0.62 * high } else { high };
        let t = 76.0 * high * (0.3 + 0.7 * q) * (0.55 + 0.45 * cs.abs()) * tall * k;
        let o = cs * (0.35 + 0.4 * v) * t;
        if t > 4.0 {
            let p = [
                (x - 11.0 * k, y + 3.0),
                (x + 0.3 * o - 5.0 * k, y - 0.5 * t),
                (x + 1.25 * o, y - t),
                (x + 0.5 * o + 5.0 * k, y - 0.4 * t),
                (x + 11.0 * k, y + 3.0),
            ];
            c.poly(&p, SNOW);
            c.poly(
                &[
                    (x + 3.0 * k, y + 3.0),
                    (x + 0.4 * o + 1.0, y - 0.45 * t),
                    p[2],
                    p[3],
                    p[4],
                ],
                ICE[1],
            );
            c.line(p[0], p[1], 1.0, ICE_INK);
            c.line(p[1], p[2], 1.0, ICE_INK);
            c.line(p[2], p[3], 1.0, ICE_INK);
            c.line(p[3], p[4], 1.0, ICE_INK);
        }
        for j in 0..3_u32 {
            // each drop flies its own way and falls
            let (d1, d2) = (dice(i, 50 + j), dice(i, 60 + j));
            let dx = cs * (16.0 + 62.0 * d1) * v * high * k;
            let dy = ((130.0 + 90.0 * d2) * v - (150.0 + 60.0 * d1) * v * v) * high * k;
            let z = 1.0 + (2.4 * dice(i, 70 + j)).floor();
            let s = (x + dx, y - dy);
            if dy > -8.0 {
                c.disc(s, z + 0.9, ICE_INK);
                c.disc(s, z, SNOW);
            }
        }
    }
}

/// Foam round whatever stands in the hole.
fn collar(c: &mut Canvas, h: P2, up: f64, u: f64, k: f64) {
    let r = (HOLE.0 * k, HOLE.1 * k);
    let n = (0.93 * r.0) as i32;
    for i in -n..=n {
        let a = f64::from(i) / r.0;
        let y = h.1 + r.1 * (1.0 - a * a).max(0.0).sqrt();
        let v = f64::from(i) / k;
        let t = (12.0 + 3.6 * dm::sin(0.55 * v + 5.0 * u) + 3.6 * dm::sin(0.23 * v + 1.0 - 3.0 * u)) * up * k;
        let x = h.0 + f64::from(i);
        c.line((x, y - t - 1.0), (x, y - t), 1.0, ICE_INK);
        c.line((x, y - t), (x, y + 2.0), 1.0, SNOW);
        if i.rem_euclid(5) > 1 {
            c.line((x, y - t + 8.0 * k), (x, y - t + 10.0 * k), 1.0, ICE[2]);
        }
        c.line((x, y + 1.0), (x, y + 3.0), 1.0, ICE[1]);
    }
}

// ------------------------------------------------------------------ a skin over a row of circles

/// A body: the circles along a smooth line through a few points, and for every pixel on it how far along it is, how far to the
/// side, and how the light falls on it.
struct Skin {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    /// Per pixel: the squared distance from the nearest circle's middle (1 at its edge), along, x and y from that middle, side.
    px: Vec<[f32; 5]>,
}

impl Skin {
    /// Through `line` (points and radii), as `n` circles.
    fn new(line: &[(P2, f64)], n: usize) -> Skin {
        let at = |i: isize| {
            let q = line[i.clamp(0, line.len() as isize - 1) as usize];
            [q.0.0, q.0.1, q.1]
        };
        let row: Vec<[f64; 3]> = (0..n)
            .map(|i| {
                let v = i as f64 / (n - 1) as f64 * (line.len() - 1) as f64;
                let s = (v.floor() as isize).min(line.len() as isize - 2);
                let t = v - s as f64;
                let (a, b, c, d) = (at(s - 1), at(s), at(s + 1), at(s + 2));
                std::array::from_fn(|j| {
                    0.5 * (2.0 * b[j]
                        + (c[j] - a[j]) * t
                        + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                        + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
                })
            })
            .collect();
        let low = |j: usize| row.iter().map(|q| q[j] - q[2]).fold(f64::INFINITY, f64::min).floor() as i32 - 2;
        let top = |j: usize| row.iter().map(|q| q[j] + q[2]).fold(f64::NEG_INFINITY, f64::max).ceil() as i32 + 2;
        let (x0, y0) = (low(0), low(1));
        let (w, h) = (top(0) - x0 + 1, top(1) - y0 + 1);
        let mut px = vec![[9.0_f32, 0.0, 0.0, 0.0, 0.0]; (w * h) as usize];
        for (i, q) in row.iter().enumerate() {
            let (a, b) = (row[i.saturating_sub(1)], row[(i + 1).min(n - 1)]);
            let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
            let l = (tx * tx + ty * ty).sqrt().max(1e-6);
            let (tx, ty) = ((tx / l) as f32, (ty / l) as f32);
            let r = q[2].max(0.8);
            let along = (i as f64 / (n - 1) as f64) as f32;
            let e = r.ceil() as i32 + 1;
            let (cx, cy) = (q[0].round() as i32 - x0, q[1].round() as i32 - y0);
            for y in (cy - e).max(0)..=(cy + e).min(h - 1) {
                let dy = ((f64::from(y + y0) + 0.5 - q[1]) / r) as f32;
                for x in (cx - e).max(0)..=(cx + e).min(w - 1) {
                    let dx = ((f64::from(x + x0) + 0.5 - q[0]) / r) as f32;
                    let d = dx * dx + dy * dy;
                    let p = &mut px[(y * w + x) as usize];
                    if d < p[0] {
                        *p = [d, along, dx, dy, tx * dy - ty * dx];
                    }
                }
            }
        }
        Skin { x0, y0, w, h, px }
    }

    fn on(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.px[(y * self.w + x) as usize][0] <= 1.0
    }

    /// Draws it with a dark outline wherever `keep` says so; `hue` = the colour from how far along, how far to the side (-1 to 1,
    /// + is the right of whoever looks along it) and the light (-1 to 1).
    fn paint(&self, c: &mut Canvas, keep: impl Fn(f64, f64) -> bool, hue: impl Fn(f64, f64, f64) -> Rgb) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (px, py) = (x + self.x0, y + self.y0);
                if self.on(x, y) {
                    if keep(f64::from(px), f64::from(py)) {
                        let [d, along, dx, dy, side] = self.px[(y * self.w + x) as usize].map(f64::from);
                        let lit = -0.52 * dx - 0.62 * dy + 0.58 * (1.0 - d).max(0.0).sqrt();
                        c.put(px, py, hue(along, side, lit));
                    }
                } else if (self.on(x + 1, y) || self.on(x - 1, y) || self.on(x, y + 1) || self.on(x, y - 1))
                    && keep(f64::from(px), f64::from(py))
                {
                    c.put(px, py, INK);
                }
            }
        }
    }
}
