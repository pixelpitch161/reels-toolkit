//! VOICE's show ([`Show`]), shown to viewers as MIC: its four attacks as Bar Fight's page draws them. It is the only fighter
//! that could speak, and it does not: no word, no letter, no syllable. It has a frog in its throat, three gentlemen with
//! quiffs behind it, a mountain that does not like to be yodelled at, and a microphone to drop.
//!
//! - Ordinary, Frog in the throat (steps, area (small)): it clears its throat, and out pops a fat green frog, sees a fly on
//!   the enemy's glass, and out goes its tongue, right across the page. Three endings: it gets the fly and its throat swells
//!   as big as itself; the tongue sticks fast and the frog is pulled over, belly first; it is the enemy that comes
//!   home on the tongue, and with its cheeks full the frog spits it at its neighbour.
//! - LV2, DOO-WOP (3 shots): three microphones in dinner jackets and quiffs sway in a row, glide over and butt the enemy with
//!   their heads: one, two, all three. That has flattened their quiffs. Out come the combs; and the enemy gets a quiff too.
//! - LV3, YODEL (trap): three mountains stand up round the enemy, and off them come three snowballs, one a beat, and pile up
//!   on its head: a snowman, that waves. Then the avalanche; and what is left is a snowman whose head is the enemy's ball.
//! - LOW, MIC DROP (crash): its microphone rises before the lens until it is longer than the page is high, and is let go:
//!   it lands on its head, everything on the page hops, it topples and feeds back.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, SILVER, SMOKE, Show, Strike, Tool,
    WHITE, Wants, Wear, Worn, hex, jagged, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(frog_in_throat).camera(Wants::Shooter((0.0, -0.6), 1.9), -3.0, 3.2),
    lv2: Act::new(doo_wop)
        .marks(lost_comb)
        .hit(Hit { dust: 0.6, ..Hit::FULL })
        .cold()
        .keeps(souvenirs),
    lv3: Act::new(yodel).marks(melted).hit(FLURRY).cold().keeps(souvenirs),
    low: Act::new(mic_drop).marks(waffle).hit(NEON),
    wears: Some(snowed),
};

/// How a snowball hits, and what falls on a glass with all the snow of three mountains.
const FLURRY: Hit = Hit {
    star: 0.0,
    light: 0.7,
    ..Hit::FULL
}
.in_col(hex(0xa8d8ff));
/// How a dropped microphone does.
const NEON: Hit = Hit::FULL.in_col(hex(0xff8ae0));
const CYAN: Col = hex(0x46beff);
const PINK: Col = hex(0xff46c8);

// ---- the frog in the throat

/// The frog's skin, its lit side and its deep one, its belly, its tongue and the light on it, its pupils and its throat.
const SKIN: Col = hex(0x86e04a);
const SKIN_LO: Col = hex(0x3f9e3c);
const BELLY: Col = hex(0xfdf8d2);
const TONGUE: Col = hex(0xff7fae);
const TONGUE_HI: Col = hex(0xffd0e2);
const PUPIL: Col = hex(0x191426);
const THROAT: Col = hex(0xfff08a);
const SPIT: Col = hex(0x9fe2ff);

/// A fat frog that sits and looks at us. Its own points are balls at `k` 1, x to the right, y up from its middle.
#[derive(Clone, Copy)]
struct Frog {
    at: P3,
    k: f64,
    roll: f64,
    /// Pressed flat (above 0) or drawn up tall (below 0).
    flat: f64,
    /// Where its eyes look: -1 to 1 to the right and down.
    look: P,
    /// How far its mouth is open, its eyes are shut, it blushes, its cheeks are full and its throat is blown up.
    open: f64,
    shut: f64,
    blush: f64,
    full: f64,
    throat: f64,
}

impl Frog {
    /// As it sits at `at`, `k` big.
    fn at(at: P3, k: f64) -> Frog {
        Frog {
            at,
            k,
            roll: 0.0,
            flat: 0.0,
            look: (0.0, 0.0),
            open: 0.0,
            shut: 0.0,
            blush: 0.0,
            full: 0.0,
            throat: 0.0,
        }
    }

    /// Its page: it is pressed flat from its feet up.
    fn place(&self) -> Place {
        let foot = 0.95 * self.k * self.flat;
        let at = (
            self.at.0 - foot * sin(self.roll),
            self.at.1 + foot * cos(self.roll),
            self.at.2,
        );
        Place::facing(at, self.roll).scaled(self.k * (1.0 + 0.5 * self.flat), self.k * (1.0 - self.flat))
    }

    /// Where its tongue comes out.
    fn mouth(&self) -> P {
        self.place().point((0.0, 0.3))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.06 {
            return;
        }
        let place = self.place();
        let k = self.k;
        let mut t = Tool::new(place);
        // its hind legs, folded, and their long toes
        for x in [-1.0, 1.0] {
            for toe in [1.02, 1.3, 1.56] {
                t.dot((x * toe, -0.9), 0.15, SKIN_LO);
            }
            t.oval((1.2 * x, -0.8), 0.42, 0.15, SKIN_LO)
                .oval((0.96 * x, -0.4), 0.5, 0.44, SKIN_LO);
        }
        t.oval((0.0, -0.2), 0.98, 0.84, SKIN)
            .oval((0.0, -0.4), 0.68, 0.56, BELLY)
            .flat();
        // its arms, in at the knees as a frog has them
        for x in [-1.0, 1.0] {
            t.taper(
                &[(0.66 * x, -0.2), (0.62 * x, -0.62), (0.4 * x, -0.92)],
                0.2,
                0.13,
                SKIN,
            );
            for toe in [0.2, 0.42, 0.64] {
                t.dot((x * toe, -0.98), 0.12, SKIN);
            }
        }
        // the head: one wide mouth with two eyes on top
        t.oval((0.0, 0.42), 1.16, 0.66, SKIN);
        for x in [-1.0, 1.0] {
            t.dot((0.62 * x, 0.96), 0.46, SKIN);
            if self.full > 0.02 {
                t.oval((0.88 * x, 0.2), 0.3 + 0.36 * self.full, 0.3 + 0.24 * self.full, SKIN);
            }
            if self.blush > 0.02 {
                t.oval(
                    (0.84 * x, 0.42),
                    0.26,
                    0.16,
                    mix(SKIN, hex(0xff6a7a), 0.85 * self.blush),
                )
                .flat();
            }
            if self.shut < 0.6 {
                let (px, py) = (0.62 * x + 0.15 * self.look.0, 0.98 - 0.15 * self.look.1);
                t.dot((0.62 * x, 0.98), 0.36, WHITE)
                    .flat()
                    .dot((px, py), 0.2, PUPIL)
                    .flat()
                    .dot((px - 0.07, py + 0.08), 0.07, WHITE)
                    .flat();
            }
        }
        if self.open > 0.05 {
            t.oval((0.0, 0.22), 0.5 + 0.14 * self.open, 0.42 * self.open, hex(0x7a1838))
                .flat();
        }
        fx.tool(t);
        // its mouth from ear to ear, its nostrils, its eyes when they are shut
        let h = self.at.2;
        let line = |fx: &mut Fx, pts: &[P], r: f64| {
            let pts: Vec<(P, f64)> = pts.iter().map(|&p| (place.point(p), r * k)).collect();
            fx.band(h, pts, hex(0x1d4a26), 0.0, false, 1.0);
        };
        if self.open <= 0.05 {
            line(
                fx,
                &[(-0.94, 0.42), (-0.62, 0.22), (0.0, 0.12), (0.62, 0.22), (0.94, 0.42)],
                0.07,
            );
        }
        for x in [-1.0, 1.0] {
            line(fx, &[(0.12 * x, 0.55), (0.16 * x, 0.6)], 0.05);
            if self.shut >= 0.6 {
                line(
                    fx,
                    &[(0.62 * x - 0.3, 1.0), (0.62 * x, 0.88), (0.62 * x + 0.3, 1.0)],
                    0.07,
                );
            }
        }
        if self.throat > 0.03 {
            // the bubble under its chin, thin enough to shine
            let r = 1.15 * self.throat;
            let c = (0.0, 0.16 - 0.72 * r);
            let mut t = Tool::new(place);
            t.oval(c, r, 0.94 * r, THROAT)
                .oval((c.0 - 0.36 * r, c.1 + 0.4 * r), 0.24 * r, 0.15 * r, WHITE)
                .flat();
            fx.tool(t);
        }
    }
}

/// The tongue from `root` to `tip`, bent by `slack` to its side, and what is at its end: pressed flat against something
/// (`stuck` 1) or a fat drop (0). It comes at `way`.
fn tongue(fx: &mut Fx, h: f64, root: P, tip: P, slack: f64, stuck: f64, way: f64) {
    let len = dist(root, tip);
    if len < 0.25 {
        return;
    }
    let on = angle(root, tip);
    let mid = off(root, on, 0.55 * len, slack);
    // (thin where it is drawn out long)
    let r = lerp(0.3, 0.23, seg(len, 5.0, 13.0));
    let line = curve(root, mid, tip, 16);
    let n = line.len() as f64 - 1.0;
    let pts: Vec<(P, f64)> = (line.iter().enumerate())
        .map(|(i, &p)| (p, r * (1.12 - 0.3 * bump(i as f64 / n))))
        .collect();
    fx.pipe(h, &pts, TONGUE, 0.0);
    let mut t = Tool::new(Place::along(up(tip, h), way));
    if stuck > 0.0 {
        let w = 0.55 + 0.4 * stuck;
        t.oval((-0.08, 0.0), 0.36, w, TONGUE);
        for (x, y, r) in [
            (0.02, 0.92, 0.22),
            (0.08, -0.86, 0.26),
            (-0.1, 0.5, 0.3),
            (-0.06, -0.45, 0.32),
        ] {
            t.dot((x, y * w), r, TONGUE);
        }
    } else {
        t.oval((-0.1, 0.0), 0.5, 0.42, TONGUE);
    }
    fx.tool(t);
    // the light along its back
    let from = (line.len() as f64 * 0.04) as usize;
    let shine: Vec<(P, f64)> = line[from..]
        .iter()
        .map(|&p| ((p.0, p.1 - 0.32 * r), 0.24 * r))
        .collect();
    fx.band(h, shine, TONGUE_HI, 0.0, false, 1.0);
}

/// A fly, fat and black with white wings, `k` big and leaning by `roll`; `flies` while it is in the air.
fn fly(fx: &mut Fx, at: P3, k: f64, roll: f64, t: f64, flies: bool) {
    if k < 0.05 {
        return;
    }
    let place = Place::facing(at, roll).scaled(k, k);
    let beat = if flies { 0.35 * sin(t * 90.0) } else { 0.0 };
    let mut w = Tool::new(place);
    for x in [-1.0, 1.0] {
        let (a, l) = (0.75 + beat, 0.95);
        let c = (x * (0.18 + 0.5 * l * cos(a)), 0.2 + 0.5 * l * sin(a));
        let pts: Vec<P> = (0..12)
            .map(|i| {
                let u = f64::from(i) * TAU / 12.0;
                let (p, q) = (0.52 * cos(u), 0.24 * sin(u));
                (c.0 + x * (p * cos(a) - q * sin(a)), c.1 + p * sin(a) + q * cos(a))
            })
            .collect();
        w.slab(&pts, hex(0xf4fbff));
    }
    w.oval((0.0, -0.12), 0.27, 0.36, hex(0x3b3358))
        .dot((0.0, 0.24), 0.24, hex(0x2a2342))
        .dot((-0.15, 0.32), 0.13, hex(0xff5a4a))
        .flat()
        .dot((0.15, 0.32), 0.13, hex(0xff5a4a))
        .flat();
    fx.tool(w);
}

/// The dots a fly leaves in the air behind it, along the way `at(b)` up to the beat `b`.
fn buzz(fx: &mut Fx, at: impl Fn(f64) -> P, b: f64, from: f64) {
    for i in 1..9 {
        let was = b - 0.075 * f64::from(i);
        if was > from {
            fx.light().disc(
                at(was),
                0.085 * (1.0 - 0.09 * f64::from(i)),
                WHITE,
                0.9 - 0.08 * f64::from(i),
            );
        }
    }
}

/// Where the tongue goes: the ball (its middle and how far its rim is from there) and the beat it gets there.
#[derive(Clone, Copy)]
struct Lick {
    b: f64,
    c: P,
    r: f64,
    popped: bool,
}

impl Lick {
    /// Where the tongue touches it, coming from `root`, and the way it comes.
    fn touch(&self, root: P) -> (P, f64) {
        let way = angle(root, self.c);
        (polar(self.c, way, -self.r), way)
    }
}

/// All it licks: what it was after, and an eighth or more later whoever sits beside that. If nobody does, it is only the
/// fly, over there.
fn licks(s: &Strike) -> Vec<Lick> {
    let mut out: Vec<Lick> = Vec::new();
    for b in &s.blows {
        let at = 0.5 * b.slot as f64;
        // (what comes later than the second beat is a chord's, and no lick)
        if out.last().is_none_or(|l| at > l.b + 0.01) && at < 1.1 {
            out.push(Lick {
                b: at,
                c: b.at,
                r: if b.shielded { 1.85 } else { 1.02 },
                popped: b.popped,
            });
        }
    }
    if out.is_empty() || out[0].b > 0.01 {
        let c = s.shots.first().map_or(s.to, |shot| shot.at(1.0).0);
        out.insert(
            0,
            Lick {
                b: 0.0,
                c,
                r: 0.0,
                popped: false,
            },
        );
    }
    if out.len() == 1 {
        let c = out[0].c;
        out.push(Lick {
            b: 1.0,
            c: (c.0 - 1.9 * s.dir(), c.1 - 2.2),
            r: 0.0,
            popped: false,
        });
    }
    out
}

/// When it is out of the microphone, when its tongue leaves, and when the microphone has it down again.
const OUT: f64 = -3.0;
const FLICK: f64 = -0.27;
const DOWN: f64 = 3.05;

/// A frog in the throat: the microphone clears its throat, and there it sits, and sees a fly on the enemy's glass.
fn frog_in_throat(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let all = licks(s);
    match s.nth % 3 {
        0 => catches(fx, s, &all),
        1 => goes_along(fx, s, &all),
        // (a ball that burst or sat under a dome is no mouthful)
        _ => match s.blows.iter().find(|b| b.slot == 0) {
            Some(b) if !b.popped && !b.shielded && !b.friendly => mouthful(fx, s, &all, b),
            _ => wrong_note(fx, s, &all),
        },
    }
}

/// The microphone's part, the same three times: two dry jerks, up it comes, and at the end it goes down again (`down`,
/// the beat). Returns where the frog sits and how big it is.
fn throat(fx: &mut Fx, s: &Strike, down: f64) -> (P, f64) {
    let hem = fade(s.since(-4.0), 0.3).max(fade(s.since(-3.5), 0.3));
    let bulge = eo(s.on(-3.4, OUT)) * (1.0 - s.on(OUT, OUT + 0.08));
    let out = fade(s.since(OUT), 0.25);
    let gulp = fade(s.since(down + 0.25), 0.35);
    let cough = fade(s.since(down + 0.7), 0.2);
    let shake = if bulge > 0.1 { 0.05 * cos(70.0 * s.t) } else { 0.0 };
    fx.pose(
        s.who,
        Pose {
            off: (shake, -0.18 * hem + 0.12 * out),
            size: 1.0 + 0.1 * bulge + 0.12 * gulp,
            squash: 0.16 * hem - 0.24 * out - 0.18 * gulp + 0.12 * cough,
            way: PI / 2.0,
            roll: 7.0 * hem * if s.b < -3.5 { 1.0 } else { -1.0 },
            ..Pose::REST
        },
    );
    let top = (s.me.0, s.me.1 - 0.95);
    for b in [-4.0, -3.5, down + 0.7] {
        // (a dry little cloud each time)
        let age = s.since(b);
        fx.puff(
            up((top.0 + 0.8 * s.dir(), top.1 - 0.4 * eo(seg(age, 0.0, 0.4))), 3.0),
            0.55,
            SMOKE,
            seg(age, 0.0, 0.4),
            s.seed + 3,
        );
    }
    let age = s.since(OUT);
    fx.splash(up(top, 2.5), None, age, 0.55, 12, 6.0, SPIT, s.seed + 5);
    fx.dust(top, 1.9, seg(age, 0.0, 0.4), s.seed + 6);
    // it grows out of the top, and goes back in there
    let up_ = pop(s.on(OUT, OUT + 0.3));
    let in_ = ei(s.on(down, down + 0.28));
    let k = 1.15 * up_ * (1.0 - in_);
    let seat = (s.me.0, s.me.1 - lerp(0.88, 0.1, in_) * up_.min(1.0));
    (seat, k)
}

/// The way from `p` to `q` as a frog's eyes have it.
fn looks(p: P, q: P) -> P {
    let a = angle(p, q);
    (cos(a), sin(a))
}

/// What it looks at before it strikes: us, for it is ashamed; the fly; us; the fly.
fn glances(b: f64, at_fly: P) -> P {
    if b < -2.5 || (-2.0..-1.5).contains(&b) {
        (0.0, 0.15)
    } else {
        at_fly
    }
}

/// The fly's way: round the enemy and down on its glass; up as the tongue comes; and over to the next one, each time.
fn fly_at(s: &Strike, all: &[Lick], b: f64) -> (P, bool) {
    let dir = s.dir();
    let sits = |l: &Lick| (l.c.0 - 0.3 * dir * l.r.min(1.0), l.c.1 - 0.62 * l.r.min(1.0));
    let first = sits(&all[0]);
    if b < -3.2 {
        // in over the page's edge, once round it
        let u = eo(seg(b, -4.0, -3.2));
        let r = lerp(3.4, 0.0, u);
        return (polar(first, -PI / 2.0 + dir * 5.2 * (1.0 - u), r), true);
    }
    for (i, l) in all.iter().enumerate() {
        let up_ = l.b - 0.14;
        if b < up_ {
            return (sits(l), false);
        }
        if let Some(next) = all.get(i + 1) {
            let there = next.b - 0.34;
            if b < there {
                let u = seg(b, up_, there);
                let (p, q) = (sits(l), sits(next));
                let mid = along(p, q, 0.45);
                let over = (mid.0 - 0.9 * dir, mid.1.min(p.1) - 2.2);
                let line = curve(p, over, q, 14);
                return (along_path(&line, eo(u)).0, true);
            }
        }
    }
    (sits(&all[all.len() - 1]), false)
}

/// Where the tongue's tip is at the beat `b`, how it lies between there and the mouth, how flat it is pressed and which
/// way it came. `None` while it is in the mouth.
fn tip_at(all: &[Lick], root: P, b: f64, home: f64) -> Option<(P, f64, f64, f64)> {
    let last = all.len() - 1;
    if !(FLICK..home).contains(&b) {
        return None;
    }
    let (t0, w0) = all[0].touch(root);
    if b < 0.0 {
        let u = seg(b, FLICK, 0.0);
        return Some((along(root, t0, u * (0.4 + 0.6 * u)), 0.0, 0.0, w0));
    }
    let i = all.iter().rposition(|l| b >= l.b).unwrap_or(0);
    let (t, w) = all[i].touch(root);
    if i == last {
        let u = seg(b, all[i].b + 0.2, home);
        let side = if t.1 < root.1 { 1.0 } else { -1.0 };
        return Some((along(t, root, ei(u)), 1.5 * side * bump(u), 1.0 - 4.0 * u, w));
    }
    // it lets go with a smack and swings on to the next
    let (q, wq) = all[i + 1].touch(root);
    let off_ = all[i].b + 0.4 * (all[i + 1].b - all[i].b);
    let u = seg(b, off_, all[i + 1].b);
    let back = along(along(t, q, 0.5), root, 0.4);
    let line = curve(t, back, q, 12);
    let side = if q.1 > t.1 { -1.0 } else { 1.0 };
    Some((
        along_path(&line, u * u).0,
        1.6 * side * bump(u),
        1.0 - 5.0 * u,
        turn(w, wq, u),
    ))
}

/// What a lick does besides the blow: spit, and the ball sticks to the tongue a little as that lets go.
fn smack(fx: &mut Fx, s: &Strike, all: &[Lick], root: P) {
    for (i, l) in all.iter().enumerate() {
        let (at, way) = l.touch(root);
        let age = s.since(l.b);
        fx.splash(
            up(at, MID + 1.5),
            Some(way + PI),
            age,
            0.6,
            11,
            7.5,
            SPIT,
            s.seed + 20 + i as u64,
        );
        if l.popped || l.r <= 0.0 {
            continue;
        }
        let lets = l.b + 0.4 * (all.get(i + 1).map_or(l.b + 0.6, |n| n.b) - l.b);
        let pull = bump(s.on(l.b + 0.12, lets)) * f64::from(s.b < lets) - 0.5 * ring(s.since(lets), 4.0, 0.5);
        for b in s.blows.iter().filter(|b| dist(b.at, l.c) < 0.1 && !b.shielded).take(1) {
            fx.pose(
                b.ball,
                Pose {
                    off: polar((0.0, 0.0), way + PI, 0.42 * pull),
                    squash: 0.16 * pull,
                    way,
                    ..Pose::REST
                },
            );
        }
    }
}

/// Where the fly goes when the tongue has something else on it: down on the frog's head at `seat`, from where it was at
/// the beat `from`.
fn on_its_head(s: &Strike, all: &[Lick], seat: P, from: f64) -> (P, bool) {
    if s.b < from {
        return fly_at(s, all, s.b);
    }
    let p = fly_at(s, all, from).0;
    let q = (seat.0 + 0.1 * s.dir(), seat.1 - 1.55);
    let u = s.on(from, from + 0.8);
    let line = curve(p, (lerp(p.0, q.0, 0.5), p.1.min(q.1) - 1.8), q, 14);
    (along_path(&line, eio(u)).0, u < 1.0)
}

/// The first time: the fly is quicker. The tongue swings on to the next one, and has it. Gulp.
fn catches(fx: &mut Fx, s: &Strike, all: &[Lick]) {
    let (seat, k) = throat(fx, s, DOWN);
    let last = all[all.len() - 1];
    let home = last.b + 0.72;
    // (of one that burst it gets a splinter, and the fly laughs)
    let splinter = all.iter().any(|l| l.popped);
    let mut frog = Frog::at(up(seat, MID + 1.6), k);
    let caught = s.b >= last.b && !splinter;
    let (at, flies) = if splinter {
        on_its_head(s, all, seat, last.b - 0.14)
    } else {
        fly_at(s, all, s.b)
    };
    frog.look = if caught {
        (0.0, -0.4)
    } else if s.b < home {
        glances(s.b, looks(frog.mouth(), at))
    } else {
        (0.1 * s.dir(), -1.0)
    };
    frog.blush = 1.0 - s.on(-2.6, -2.2);
    frog.flat = 0.16 * eio(s.on(-1.0, -0.5)) * (1.0 - s.on(FLICK, 0.0)) - 0.12 * fade(s.since(0.0), 0.25);
    let out = s.b >= FLICK && s.b < home;
    frog.open = if out { 1.0 } else { 0.0 };
    frog.shut = f64::from((home..home + 0.9).contains(&s.b) && !splinter);
    frog.full = bump(s.on(home, home + 0.3));
    frog.flat += 0.2 * fade(s.since(home), 0.3);
    // (as big as itself, for a moment)
    frog.throat = pop(s.on(home + 0.25, home + 0.6)) * (1.0 - eio(s.on(DOWN - 0.35, DOWN)));
    frog.draw(fx);
    let root = frog.mouth();
    smack(fx, s, all, root);
    let tip = tip_at(all, root, s.b, home);
    if let Some((p, slack, stuck, way)) = tip {
        tongue(fx, MID + 2.0, root, p, slack, stuck, way);
        if splinter && s.b >= last.b {
            let mut t = Tool::new(Place::along(up(p, MID + 2.4), way + 0.5));
            let glass = s.blows.iter().find(|b| b.popped).map_or(WHITE, |b| b.glass);
            t.slab(
                &[(-0.5, -0.3), (0.75, 0.0), (0.1, 0.55), (-0.45, 0.3)],
                mix(glass, WHITE, 0.45),
            )
            .slab(&[(-0.3, -0.1), (0.4, 0.05), (0.02, 0.3)], WHITE)
            .flat();
            fx.tool(t);
        }
    }
    if !caught {
        if flies && s.b < 0.0 {
            buzz(fx, |b| fly_at(s, all, b).0, s.b, -4.0);
        }
        fly(fx, up(at, MID + 2.4), 0.95, 0.3 * s.dir(), s.t, flies);
    } else if let Some((p, ..)) = tip {
        fly(fx, up(p, MID + 2.4), 0.95, 2.6, s.t, true);
    }
}

/// The frog from above, flying or flat on something: its head towards `way`, `k` big, `wide` flattened out (0 as it
/// flies, 1 as it sticks to a glass), dizzy or not. Its middle is at `at`.
fn splayed(fx: &mut Fx, at: P3, way: f64, k: f64, wide: f64, t: f64) {
    let place = Place::along(at, way).scaled(k * (1.0 - 0.42 * wide), k * (1.0 + 0.16 * wide));
    let mut f = Tool::new(place);
    for y in [-1.0, 1.0] {
        // hind legs: out behind it as it flies, out to the sides as it sticks
        let (knee, foot) = (
            (lerp(-1.25, -0.75, wide), y * lerp(0.62, 1.25, wide)),
            (lerp(-2.05, -1.15, wide), y * lerp(0.4, 1.75, wide)),
        );
        f.taper(&[(-0.6, 0.42 * y), knee, foot], 0.3, 0.16, SKIN_LO);
        for i in [-1.0, 0.0, 1.0] {
            let an = lerp(PI, 2.0 * y, wide) + 0.5 * i;
            f.taper(&[foot, polar(foot, an, 0.42)], 0.11, 0.13, SKIN_LO);
        }
        // the arms: reaching for it, and round it
        let (elbow, fist) = (
            (lerp(0.75, 0.9, wide), y * lerp(0.95, 1.2, wide)),
            (lerp(1.35, 2.35, wide), y * lerp(0.75, 1.1, wide)),
        );
        f.taper(&[(0.25, 0.5 * y), elbow, fist], 0.2, 0.14, SKIN);
        for i in [-1.0, 0.0, 1.0] {
            f.taper(
                &[fist, polar(fist, lerp(0.0, -0.5 * y, wide) + 0.6 * i, 0.36)],
                0.09,
                0.12,
                SKIN,
            );
        }
    }
    f.oval((-0.2, 0.0), 0.95, 0.78, SKIN)
        .oval((0.55, 0.0), 0.62, 0.72, SKIN)
        .oval((-0.55, 0.3), 0.22, 0.16, SKIN_LO)
        .flat()
        .oval((-0.2, -0.36), 0.26, 0.18, SKIN_LO)
        .flat()
        .oval((-0.85, -0.18), 0.17, 0.14, SKIN_LO)
        .flat();
    for y in [-1.0, 1.0] {
        let c = (0.62, 0.5 * y);
        // (each eye goes its own way once it has arrived)
        let an = if wide > 0.2 { y * t * 9.0 } else { 0.0 };
        f.dot(c, 0.36, SKIN)
            .dot(c, 0.29, WHITE)
            .flat()
            .dot(polar(c, an, 0.12), 0.14, PUPIL)
            .flat();
    }
    fx.tool(f);
}

/// The second time: the tongue sticks fast to the glass, and it is the frog that comes along.
fn goes_along(fx: &mut Fx, s: &Strike, all: &[Lick]) {
    const STICKS: f64 = -1.0;
    const LIFTS: f64 = -0.36;
    let landed = all.iter().filter(|l| l.r > 0.0).map(|l| l.b).fold(0.0, f64::max);
    let (falls, walks) = (landed + 0.45, 2.45);
    let (seat, k) = throat(fx, s, 3.2);
    let height = MID + 1.7;
    let first = all[0];
    // the fly sits there and looks on; then it is what goes round a dizzy head
    let sees = (first.c.0 - 0.3 * s.dir(), first.c.1 - 0.62);
    if s.b < LIFTS {
        let mut frog = Frog::at(up(seat, height), k);
        let tugs = [STICKS + 0.12, STICKS + 0.4]
            .map(|b| bump(s.on(b, b + 0.24)))
            .into_iter()
            .fold(0.0, f64::max);
        let stuck = s.b >= STICKS;
        frog.at.0 -= 0.45 * s.dir() * tugs;
        frog.roll = -0.2 * s.dir() * tugs;
        frog.flat = 0.14 * eio(s.on(-1.8, -1.3)) * (1.0 - s.on(-1.25, STICKS)) + 0.1 * tugs;
        frog.look = if stuck {
            looks(frog.mouth(), first.c)
        } else {
            glances(s.b - 0.4, looks(frog.mouth(), sees))
        };
        frog.blush = 1.0 - s.on(-2.6, -2.2);
        frog.open = f64::from(s.b >= STICKS - 0.25);
        frog.draw(fx);
        let root = frog.mouth();
        let (touch, way) = first.touch(root);
        let u = s.on(STICKS - 0.25, STICKS);
        if u > 0.0 {
            tongue(
                fx,
                height + 0.4,
                root,
                along(root, touch, u),
                0.0,
                f64::from(u >= 1.0),
                way,
            );
        }
        let age = s.since(STICKS);
        fx.splash(up(touch, height), Some(way + PI), age, 0.5, 9, 6.0, SPIT, s.seed + 40);
        if stuck {
            for b in s.foes.iter().filter(|b| dist(b.at, first.c) < 0.1) {
                fx.pose(
                    b.ball,
                    Pose {
                        off: polar((0.0, 0.0), way + PI, 0.3 * tugs + 0.12 * ring(age, 5.0, 0.4)),
                        ..Pose::REST
                    },
                );
            }
        }
    } else if s.b < falls {
        // off its seat, along its own tongue, belly first: SMACK; and over to the next one, SMACK
        let i = all.iter().rposition(|l| s.b >= l.b && l.r > 0.0);
        let next = all.iter().find(|l| l.b > s.b && l.r > 0.0);
        let on = |l: &Lick, from: P| {
            let way = angle(from, l.c);
            (polar(l.c, way, -l.r - 0.62), way)
        };
        let (start, w0) = on(&first, seat);
        let (at, way, wide, lift) = match (i, next) {
            (None, _) => {
                let u = s.on(LIFTS, 0.0);
                (along(seat, start, u * u), w0, 0.0, 1.4 * bump(u))
            }
            (Some(i), Some(l)) if s.b > lerp(all[i].b, l.b, 0.5) => {
                let u = s.on(lerp(all[i].b, l.b, 0.5), l.b);
                let p = on(&all[i], seat).0;
                let (q, w) = on(l, seat);
                let line = curve(p, (lerp(p.0, seat.0, 0.35), lerp(p.1, q.1, 0.4) - 1.2), q, 14);
                (along_path(&line, u * u).0, turn(w0, w, eo(u)), 0.0, 2.2 * bump(u))
            }
            (Some(i), _) => {
                let (p, w) = on(&all[i], seat);
                (p, w, 1.0 - 0.25 * fade(s.since(all[i].b) - 0.1, 0.3), 0.0)
            }
        };
        if wide == 0.0 {
            fx.streaks(up(off(at, way, -1.6, 0.0), height - 0.2), way, 3.2, 1.0, WHITE, 0.9);
        }
        // (its tongue is still in there, shorter and shorter)
        let (touch, _) = first.touch(seat);
        if i.is_none() {
            tongue(fx, height, off(at, way, 0.9, 0.0), touch, 0.0, 1.0, way);
        }
        splayed(fx, up(at, height + lift), way, 1.05, wide, s.now);
        if let Some(i) = i {
            let l = all[i];
            fx.splash(
                up(l.touch(seat).0, height),
                None,
                s.since(l.b),
                0.6,
                12,
                7.5,
                SPIT,
                s.seed + 50 + i as u64,
            );
        }
    } else {
        // it slides off, sits on the page and sees flies; and goes home in two hops
        let l = all.iter().rfind(|l| l.r > 0.0).copied().unwrap_or(first);
        let way = angle(seat, l.c);
        let stuck = polar(l.c, way, -l.r - 0.62);
        let sits = (stuck.0 - 0.75 * s.dir(), stuck.1 + 1.1);
        let u = s.on(falls, falls + 0.3);
        let hops = 2.0 * s.on(walks, 3.2);
        let g = (hops.floor() + eio(hops - hops.floor())) / 2.0;
        let at = if hops > 0.0 {
            along(sits, seat, g.min(1.0))
        } else {
            along(stuck, sits, ei(u))
        };
        let lift = 3.0 * bump(hops - hops.floor()) * f64::from(hops < 2.0);
        if u < 0.6 {
            splayed(
                fx,
                up(at, height),
                turn(way, -PI / 2.0, u),
                1.05,
                0.7 * (1.0 - u),
                s.now,
            );
        } else {
            let mut frog = Frog::at(up(at, height + lift), if s.b < 3.2 { 1.12 } else { k });
            let wakes = s.b >= walks - 0.15;
            frog.flat = 0.24 * fade(s.since(falls + 0.18), 0.3) - 0.12 * bump(hops - hops.floor());
            frog.roll = if wakes { 0.0 } else { 0.16 * sin(7.0 * s.now) };
            let an = 9.0 * s.now;
            frog.look = if wakes { looks(at, seat) } else { (cos(an), sin(an)) };
            frog.draw(fx);
        }
        for b in [walks, (walks + 3.2) / 2.0] {
            fx.dust(
                along(sits, seat, if b > walks { 0.5 } else { 0.0 }),
                1.0,
                s.on(b, b + 0.5),
                s.seed + 61,
            );
        }
    }
    // the fly: up as the frog comes, round its head, and off
    let round = |b: f64| {
        let l = all.iter().rfind(|l| l.r > 0.0).copied().unwrap_or(first);
        let way = angle(seat, l.c);
        let stuck = polar(l.c, way, -l.r - 0.62);
        let c = (stuck.0 - 0.75 * s.dir(), stuck.1 - 0.35);
        let a = 5.4 * b;
        (c.0 + 1.35 * cos(a), c.1 + 0.42 * sin(a))
    };
    let (at, flies) = if s.b < -0.1 {
        fly_at(s, all, s.b.min(-0.15))
    } else {
        let u = s.on(-0.1, 0.9);
        let up_ = (sees.0, sees.1 - 2.0 * eo(s.on(-0.1, 0.25)));
        (along(up_, round(s.b), eio(u)), true)
    };
    let away = ei(s.on(3.0, 3.8));
    let at = (at.0 + 6.0 * s.dir() * away, at.1 - 5.0 * away);
    fly(
        fx,
        up(at, height + 0.8),
        0.95 * (1.0 - s.on(3.6, 3.9)),
        0.3 * s.dir(),
        s.t,
        flies,
    );
}

/// When its mouth shuts on the ball, when it spits it out, and when the fly sits down on its tongue and is had.
const SHUTS: f64 = 0.3;
const SPITS: f64 = 0.8;
const SITS: f64 = 1.95;
const SLURP: f64 = 2.5;

/// The third time: the tongue comes home, and it is not the fly that hangs on it but the whole ball `b`. Its cheeks are as
/// big as itself; it spits it out, at whoever sits next to that; and as it lets its tongue hang out, for that did not taste
/// nice, the fly sits down there all by itself.
fn mouthful(fx: &mut Fx, s: &Strike, all: &[Lick], b: &Blow) {
    let height = MID + 1.6;
    let (seat, k) = throat(fx, s, 3.15);
    let first = all[0];
    let inside = (SHUTS..SPITS).contains(&s.b);
    // it hits its neighbour on the way home, if it is not itself struck there once more by then
    let knocks = all
        .iter()
        .find(|l| l.b > 0.9 && l.r > 0.0)
        .filter(|l| !(s.blows.iter()).any(|o| o.ball == b.ball && o.slot > 0 && 0.5 * o.slot as f64 <= l.b + 0.6));
    let lands = if knocks.is_some() { 1.5 } else { 1.0 };
    let mut frog = Frog::at(up(seat, height), k);
    let (chokes, pfft) = (
        pop(s.on(SHUTS, SHUTS + 0.16)) * f64::from(inside),
        fade(s.since(SPITS), 0.3),
    );
    let hangs = eo(s.on(SPITS + 0.2, SPITS + 0.45)) * f64::from(s.b < SLURP);
    let shakes = hangs * (1.0 - s.on(1.6, 1.9)) * sin(TAU * 2.0 * s.b);
    frog.k *= 1.0 + 0.24 * chokes;
    frog.flat = 0.16 * eio(s.on(-1.0, -0.5)) * (1.0 - s.on(FLICK, 0.0)) - 0.1 * chokes
        + 0.2 * pfft
        + 0.16 * fade(s.since(SLURP), 0.3) * f64::from(s.b >= SLURP);
    // (back it leans to spit, and forward)
    let leans = s.on(SPITS - 0.22, SPITS - 0.04) * f64::from(inside);
    frog.roll = s.dir() * (-0.24 * leans + 0.2 * pfft * f64::from(s.b >= SPITS)) + 0.12 * shakes;
    frog.at.0 += 0.05 * chokes * sin(90.0 * s.t);
    let root = frog.mouth();
    // the fly: from glass to glass as always; and then down on the tongue that hangs there
    let tip_hangs = (root.0 + 0.34 * s.dir() + 0.3 * shakes, root.1 + 1.55 * hangs);
    let from = all[all.len() - 1].b - 0.14;
    let had = s.b >= SLURP;
    let (at, flies) = if s.b < from {
        fly_at(s, all, s.b)
    } else {
        let p = fly_at(s, all, from).0;
        let q = (root.0 + 0.34 * s.dir(), root.1 + 1.2);
        let u = s.on(from, SITS);
        let line = curve(p, (lerp(p.0, q.0, 0.6), p.1.min(q.1) - 2.6), q, 16);
        (along_path(&line, eio(u)).0, u < 1.0)
    };
    frog.look = if s.b < SHUTS {
        glances(s.b, looks(root, at))
    } else if inside {
        (0.0, 0.95)
    } else if had {
        (0.0, 0.0)
    } else if s.b < 1.45 {
        (0.8 * s.dir(), -0.2)
    } else {
        looks((root.0, root.1 - 0.7), at)
    };
    frog.blush = (1.0 - s.on(-2.6, -2.2))
        .max(chokes)
        .max(s.on(SLURP + 0.1, SLURP + 0.3) * 0.7);
    frog.full = if inside {
        1.15 * chokes
    } else {
        bump(s.on(SLURP, SLURP + 0.3))
    };
    frog.open = f64::from((FLICK..SLURP).contains(&s.b)) * if hangs > 0.0 { 0.75 } else { 1.0 };
    frog.shut = f64::from(had && s.b < SLURP + 0.75).max(f64::from((SPITS - 0.05..SPITS + 0.12).contains(&s.b)));
    frog.draw(fx);
    // the ball: on the tongue, in the mouth, through the air, and on its own mat
    let mouth = frog.place().point((0.0, 0.16));
    let home = first.c;
    let drags = ei(s.on(0.08, SHUTS));
    let (touch, way) = first.touch(root);
    if s.b < SHUTS {
        let (tip, stuck) = if s.b < 0.0 {
            let u = s.on(FLICK, 0.0);
            (along(root, touch, u * (0.4 + 0.6 * u)), 0.0)
        } else {
            (along(touch, root, drags), 1.0)
        };
        if s.b >= FLICK {
            tongue(fx, height + 0.4, root, tip, 0.0, stuck, way);
        }
        if s.b > 0.08 {
            let p = along(home, mouth, drags);
            fx.streaks(up(p, height - 0.2), way + PI, 3.0 * drags, 0.8, WHITE, 0.9);
            fx.pose(
                b.ball,
                Pose {
                    off: (p.0 - home.0, p.1 - home.1),
                    size: 1.0 - 0.2 * drags,
                    squash: 0.22 * bump(drags),
                    way,
                    ..Pose::REST
                },
            );
        }
    } else if inside {
        // (it is in there: what one sees between the lips is its double)
        let low = frog.place().point((0.0, -0.35));
        fx.pose(
            b.ball,
            Pose {
                off: (low.0 - home.0, low.1 - home.1),
                size: 0.4,
                ..Pose::REST
            },
        );
        let r = frog.k * lerp(0.6, 0.86, chokes.min(1.0));
        let mut glass = Tool::new(Place::page(height + 0.25));
        glass
            .dot(mouth, 0.92 * r, mix(b.glass, INK, 0.3))
            .flat()
            .dot((mouth.0, mouth.1 - 0.1 * r), 0.8 * r, mix(b.glass, WHITE, 0.12))
            .flat();
        fx.tool(glass);
        fx.ghost(1 - s.side, up(mouth, height + 0.3), 0.88 * r, 0.5);
        let mut shine = Tool::new(Place::page(height + 0.35));
        shine
            .oval((mouth.0 - 0.36 * r, mouth.1 - 0.42 * r), 0.22 * r, 0.14 * r, WHITE)
            .flat();
        fx.tool(shine);
        let lips: Vec<(P, f64)> = (0..=28)
            .map(|i| {
                let a = TAU * f64::from(i) / 28.0;
                (
                    (mouth.0 + 0.98 * r * cos(a), mouth.1 + 0.86 * r * sin(a)),
                    0.15 * frog.k,
                )
            })
            .collect();
        fx.band(height + 0.5, lips, SKIN, 0.0, true, 1.0);
    } else {
        // out it comes; CLONK; and over it goes, home
        let (at, lift, turns, hits) = match knocks {
            Some(l) if s.b < l.b => {
                let to = polar(l.c, angle(l.c, mouth), 1.95);
                let u = s.on(SPITS, l.b);
                (along(mouth, to, u), 0.6 * bump(u), u, false)
            }
            Some(l) => {
                let to = polar(l.c, angle(l.c, mouth), 1.95);
                let u = s.on(l.b, lands);
                (along(to, home, u), 2.6 * bump(u), 1.0 + u, s.b >= lands)
            }
            None => {
                let u = s.on(SPITS, lands);
                (along(mouth, home, u), 0.6 * bump(u), 2.0 * u, s.b >= lands)
            }
        };
        let since = s.since(lands);
        let still = f64::from(hits);
        if s.b < lands {
            let on = angle(mouth, at);
            fx.streaks(
                up(off(at, on, -1.0, 0.0), height - 0.4),
                on,
                2.6 * f64::from(lift < 0.61),
                0.8,
                WHITE,
                0.9,
            );
        }
        // (wet, it lands, and shakes itself)
        let shivers = still * bump(s.on(lands + 0.7, lands + 1.3));
        fx.pose(
            b.ball,
            Pose {
                off: (
                    at.0 - home.0 + 0.14 * shivers * sin(TAU * 7.0 * s.b),
                    at.1 - home.1 - 0.4 * lift,
                ),
                lift,
                roll: 360.0 * turns * s.dir() + 26.0 * shivers * sin(TAU * 7.0 * s.b),
                squash: -0.24 * fade(since, 0.2) * still,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.splash(up(home, MID + 1.0), None, since, 0.6, 16, 8.5, SPIT, s.seed + 80);
        fx.dust(home, 1.6, seg(since, 0.0, 0.4), s.seed + 81);
        fx.splash(
            up(home, MID + 1.0),
            None,
            s.since(lands + 0.85),
            0.5,
            14,
            9.0,
            SPIT,
            s.seed + 82,
        );
    }
    // the spit: as the tongue sticks, as it all comes out
    fx.splash(
        up(touch, height),
        Some(way + PI),
        s.since(0.0),
        0.6,
        11,
        7.5,
        SPIT,
        s.seed + 20,
    );
    fx.splash(
        up(mouth, height + 0.6),
        Some(way),
        s.since(SPITS),
        0.6,
        20,
        11.0,
        SPIT,
        s.seed + 83,
    );
    fx.blast(
        up(polar(mouth, way, 1.5), height + 0.5),
        way,
        3.4,
        0.6,
        WHITE,
        seg(s.since(SPITS), 0.0, 0.17),
        3,
    );
    // its tongue hangs out; the fly sits down on it; and that was that
    if hangs > 0.05 {
        tongue(fx, height + 0.4, root, tip_hangs, 0.12 * s.dir(), 0.0, PI / 2.0);
    }
    if !had {
        if flies && s.b < 0.0 {
            buzz(fx, |b| fly_at(s, all, b).0, s.b, -4.0);
        }
        fly(fx, up(at, height + 0.9), 0.95, 0.3 * s.dir(), s.t, flies);
    }
}

/// And if there was nothing to have: a note of the page is in the way of its tongue, and that is what it brings home. It
/// does not taste.
fn wrong_note(fx: &mut Fx, s: &Strike, all: &[Lick]) {
    const SPITS: f64 = 2.85;
    let (seat, k) = throat(fx, s, 3.35);
    let last = all[all.len() - 1];
    let home = last.b + 0.72;
    let height = MID + 1.6;
    let mut frog = Frog::at(up(seat, height), k);
    let (at, flies) = on_its_head(s, all, seat, home + 0.1);
    let out = s.b >= FLICK && s.b < home;
    // it chews on the beats, and stops
    let chews = [home + 0.15, home + 0.5, home + 0.85]
        .map(|b| bump(s.on(b, b + 0.3)))
        .into_iter()
        .fold(0.0, f64::max);
    let has = s.b >= home && s.b < SPITS;
    let pfft = fade(s.since(SPITS), 0.3);
    frog.look = if s.b < home {
        glances(s.b, looks(frog.mouth(), at))
    } else if has && s.b < home + 0.8 {
        (0.0, 0.1)
    } else {
        (0.75 * s.dir(), 0.4)
    };
    frog.blush = (1.0 - s.on(-2.6, -2.2)).max(s.on(home + 0.6, home + 1.0) * (1.0 - s.on(3.0, 3.3)));
    frog.flat = 0.16 * eio(s.on(-1.0, -0.5)) * (1.0 - s.on(FLICK, 0.0)) + 0.12 * chews - 0.16 * pfft;
    frog.full = if has { 0.75 + 0.35 * chews } else { 0.0 };
    frog.open = if out {
        1.0
    } else {
        0.7 * f64::from((SPITS..SPITS + 0.25).contains(&s.b))
    };
    let root = frog.mouth();
    // the note: in the lane, on the tongue, in the mouth, and back, not quite as it was
    let (touch, way) = all[0].touch(root);
    let lies = along(root, touch, 0.52);
    let grown = pop(s.on(-4.0, -3.6));
    let tip = tip_at(all, root, s.b, home);
    let taken = s.b >= FLICK * 0.42;
    let note = |fx: &mut Fx, at: P, h: f64, tilt: f64, k: f64| {
        if k > 0.05 {
            fx.note(up(at, h), 2.5 * k, hex(0x241b30), tilt);
        }
    };
    if !taken {
        note(fx, (lies.0, lies.1 - 0.5), LOW, 0.0, grown);
    }
    frog.draw(fx);
    smack(fx, s, all, root);
    if let Some((p, slack, stuck, w)) = tip {
        tongue(fx, height + 0.4, root, p, slack, stuck, w);
        if taken {
            let swing = 0.35 * s.dir() + 0.5 * ring(s.since(0.0), 2.0, 0.8);
            note(fx, off(p, w, -1.15, -0.55 * s.dir()), height + 0.7, swing, 0.92);
        }
    }
    if has {
        // (its stem still looks out)
        let turn_ = s.dir() * (1.15 + 0.35 * chews);
        let place = Place::facing(up(frog.mouth(), height + 0.3), turn_).scaled(k, k);
        let mut t = Tool::new(place);
        t.rod((0.0, 0.25), (0.0, 1.5), 0.13, hex(0x241b30)).taper(
            &[(0.0, 1.5), (0.62, 1.05), (0.66, 0.6)],
            0.2,
            0.1,
            hex(0x241b30),
        );
        fx.tool(t);
        fx.chips(
            up(frog.mouth(), height + 0.4),
            None,
            s.since(home + 0.5),
            0.5,
            5,
            4.0,
            hex(0x3a2f48),
            s.seed + 70,
        );
    }
    let u = s.on(SPITS, SPITS + 0.5);
    if u > 0.0 {
        let down = (lies.0 + 0.2 * s.dir(), lies.1 - 0.3);
        let p = along(root, down, eo(u));
        let fallen = s.since(SPITS + 0.5);
        let tilt = s.dir() * (0.75 + TAU * 1.0 * (1.0 - u)) + 0.25 * ring(fallen, 4.0, 0.4);
        note(fx, (p.0, p.1 - 1.6 * bump(u)), lerp(height + 0.6, LOW, u), tilt, 1.0);
        fx.splash(
            up(root, height + 0.5),
            Some(way),
            s.since(SPITS),
            0.5,
            10,
            7.0,
            SPIT,
            s.seed + 71,
        );
        fx.dust((down.0, down.1 + 0.8), 1.1, seg(fallen, 0.0, 0.4), s.seed + 72);
    }
    fly(fx, up(at, height + 0.9), 0.95, 0.3 * s.dir(), s.t, flies);
}

// ---- DOO-WOP: three gentlemen with quiffs. They butt you, politely, and then they do their hair; and yours

/// The three heads, their dinner jackets and their bow ties, hair and its shine, and what a comb is made of.
const TRIO: [Col; 3] = [hex(0x6fe6ff), hex(0xffe45e), hex(0xff86cf)];
const JACKET: Col = hex(0x2c2650);
const TIES: [Col; 3] = [hex(0xff4d5e), hex(0x3f7cff), hex(0x7a3cff)];
const HAIR: Col = hex(0x221a36);
const HAIR_HI: Col = hex(0x9db8ff);
const COMB: Col = hex(0xfff2cf);
const POMADE: Col = hex(0xbff6e4);
/// How big a head is, by itself, and how big they are.
const HEAD: f64 = 0.86;
const TALL: f64 = 1.12;
/// When their hair is flat, when the combs come, and when they have done.
const FLAT: f64 = 2.0;
const COMBS: f64 = 2.5;
const DONE: f64 = 3.95;

/// The outline of a quiff on a round head of the radius 1, its front to the right: `up_` 1 as it should be, 0 flat as a
/// pancake; `toss` how far its front is thrown up and back (radians).
fn quiff_line(pts: &[P], up_: f64, toss: f64) -> Vec<P> {
    (pts.iter())
        .map(|&(x, y)| {
            let y = 0.78 + (y - 0.78) * if y > 0.78 { lerp(0.12, 1.0, up_) } else { 1.0 };
            let x = x * lerp(1.22, 1.0, up_);
            let a = toss * seg(x, -0.9, 1.4);
            let (px, py) = (x + 0.7, y - 0.6);
            (px * cos(a) - py * sin(a) - 0.7, px * sin(a) + py * cos(a) + 0.6)
        })
        .collect()
}

/// A quiff on a head of the radius 1 round the middle of `place`; `dir` is the way its front looks.
fn quiff(fx: &mut Fx, place: Place, k: f64, dir: f64, up_: f64, toss: f64) {
    const HAIRLINE: [P; 13] = [
        (-0.98, -0.02),
        (-1.06, 0.7),
        (-0.86, 1.16),
        (-0.36, 1.42),
        (0.14, 1.8),
        (0.74, 2.1),
        (1.34, 1.96),
        (1.6, 1.5),
        (1.36, 1.06),
        (0.86, 0.78),
        (0.2, 0.74),
        (-0.44, 0.7),
        (-0.72, 0.2),
    ];
    let flip = |pts: Vec<P>| -> Vec<P> { pts.into_iter().map(|p| (dir * p.0, p.1)).collect() };
    let mut t = Tool::new(place);
    // (a bright rim, or it is a hole in the picture)
    t.slab(&flip(quiff_line(&HAIRLINE, up_, toss)), HAIR_HI).flat();
    let inner = HAIRLINE.map(|(x, y)| (0.26 + (x - 0.26) * 0.9, 0.98 + (y - 0.98) * 0.86));
    t.slab(&flip(quiff_line(&inner, up_, toss)), HAIR).flat();
    for (line, r) in [
        (
            &[(-0.7, 1.0), (-0.16, 1.22), (0.34, 1.6), (0.84, 1.78), (1.22, 1.62)][..],
            0.085,
        ),
        (&[(-0.2, 0.94), (0.34, 1.16), (0.82, 1.32)][..], 0.055),
    ] {
        t.taper(&flip(quiff_line(line, up_, toss)), r * k, 0.6 * r * k, HAIR_HI)
            .flat();
    }
    fx.tool(t);
}

/// A comb, its teeth down, its middle at `at`, `k` big and turned by `roll`.
fn comb(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for i in 0..7 {
        let x = -0.75 + 0.25 * f64::from(i);
        t.bar(x - 0.07, -0.42, x + 0.07, 0.08, COMB);
    }
    t.bar(-0.95, 0.02, 0.95, 0.34, COMB);
    fx.tool(t);
}

/// One of the three: a microphone in a dinner jacket and a bow tie, with a quiff.
#[derive(Clone, Copy)]
struct Crooner {
    /// The middle of its head, and how big it is.
    at: P3,
    k: f64,
    lean: f64,
    /// The way its quiff looks, and how that is ([`quiff_line`]).
    dir: f64,
    hair: f64,
    toss: f64,
    /// Where it looks, how far its eyes are open (0.5 is how a gentleman looks), and its mouth.
    look: P,
    wide: f64,
    mouth: f64,
    col: Col,
    tie: Col,
}

impl Crooner {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let r = HEAD * self.k;
        let place = Place::facing(self.at, self.lean).scaled(r, r);
        let mut t = Tool::new(place);
        t.taper(&[(0.0, -0.8), (0.0, -2.3)], 0.68 * r, 0.5 * r, HAIR_HI)
            .flat()
            .taper(&[(0.0, -0.8), (0.0, -2.28)], 0.58 * r, 0.4 * r, JACKET)
            .slab(&[(-0.34, -0.9), (0.34, -0.9), (0.0, -2.1)], WHITE)
            .flat()
            .dot((0.0, -1.5), 0.075, JACKET)
            .flat()
            .dot((0.0, -1.76), 0.065, JACKET)
            .flat()
            .bar(-0.62, -1.06, 0.62, -0.74, SILVER)
            .metal()
            .oval((0.0, 0.0), 1.0, 1.0, self.col);
        // the mesh of its head
        let mesh = mix(self.col, hex(0x24304a), 0.42);
        for i in [-1.0_f64, 0.0, 1.0] {
            let y = 0.52 * i;
            let x = (0.9_f64 - y * y).max(0.0).sqrt();
            for line in [[(-x, y), (0.0, y - 0.12), (x, y)], [(y, -x), (y * 1.35, 0.0), (y, x)]] {
                t.taper(&line, 0.036 * r, 0.036 * r, mesh).flat();
            }
        }
        fx.tool(t);
        let mut face = Tool::new(place);
        for x in [-1.0, 1.0] {
            let c = (0.4 * x + 0.1 * self.dir, 0.12);
            face.oval(c, 0.32, 0.12 + 0.28 * self.wide, WHITE)
                .flat()
                .dot(
                    (c.0 + 0.13 * self.look.0, c.1 - 0.12 * self.wide * self.look.1),
                    0.15,
                    PUPIL,
                )
                .flat();
        }
        if self.mouth > 0.05 {
            face.oval(
                (0.12 * self.dir, -0.5),
                0.16 + 0.05 * self.mouth,
                0.07 + 0.2 * self.mouth,
                hex(0x6b1a34),
            )
            .flat();
        }
        // the bow tie
        for x in [-1.0, 1.0] {
            face.slab(&[(0.08 * x, -1.0), (0.78 * x, -0.66), (0.78 * x, -1.34)], self.tie);
        }
        face.dot((0.0, -1.0), 0.2, mix(self.tie, WHITE, 0.3));
        fx.tool(face);
        quiff(fx, place, r, self.dir, self.hair, self.toss);
    }
}

/// Left on a beat and right on the next, with a little hold at each end.
fn sway(b: f64) -> f64 {
    (1.7 * cos(PI * b)).clamp(-1.0, 1.0)
}

/// Where the three blows land: the middle of the ball and how far off its rim is, by the shot.
fn butted(s: &Strike) -> [(P, f64); 3] {
    [0, 1, 2].map(|i| {
        (s.blows.iter().find(|b| b.slot == 2 * i && b.kind == HitKind::Own))
            .map(|b| (b.at, if b.shielded { 1.85 } else { 1.0 }))
            .or(s.shots.get(i).map(|shot| (shot.at(1.0).0, 0.3)))
            .unwrap_or((s.to, 1.0))
    })
}

/// Whether the ball at `c` is gone by the beat `b`, and since when.
fn gone_by(s: &Strike, c: P, b: f64) -> Option<f64> {
    (s.blows.iter())
        .filter(|h| h.popped && dist(h.at, c) < 0.1)
        .map(|h| 0.5 * h.slot as f64)
        .find(|&at| at <= b)
}

fn doo_wop(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let dir = s.dir();
    let hits = butted(s);
    let sw = sway(s.b);
    let bob = bump(s.b - s.b.floor());
    // the lead keeps time with them
    if s.b < 3.4 {
        fx.pose(
            s.who,
            Pose {
                off: (0.2 * sw, -0.12 * bob),
                roll: 9.0 * sw,
                ..Pose::REST
            },
        );
    }
    // where they stand before it: side by side between the two sides
    let to = hits[0].0;
    let gap = (((to.0 - s.me.0).abs() - 3.0) / 3.7).clamp(1.3, 1.85);
    let row = |j: usize| {
        (
            lerp(s.me.0, to.0, 0.45) + dir * gap * (1.0 - j as f64),
            lerp(s.me.1, to.1, 0.45) + 0.4,
        )
    };
    let c = hits[2].0;
    let arm = TALL * HEAD;
    // the i-th stands on this side of whoever it butts: from the left, from the right, from below
    let side = |j: usize| [(-dir, 0.12), (dir, 0.12), (0.0, 1.0)][j];
    let stand = |j: usize, c: P| {
        let (x, y) = side(j);
        (c.0 + x * 2.95, c.1 + if j == 2 { 3.55 } else { 0.35 + 0.2 * y })
    };
    let bye = |j: usize| ei(s.on(DONE - 0.15 + 0.06 * j as f64, DONE + 0.35 + 0.06 * j as f64));
    let order = [0, 1, 2];
    for j in order {
        let k = j as f64;
        let first = j as f64;
        // in from the page's foot, one after the other
        let come = eo(s.on(-4.0 + 0.14 * k, -3.45 + 0.14 * k));
        if come <= 0.0 {
            continue;
        }
        // the ways it goes: its place in the row; beside whom it butts first; beside the last one; and off
        let own = stand(j, hits[j].0);
        let last = stand(j, c);
        let go = eio(s.on(first - [0.95, 0.85, 1.3][j], first - 0.36));
        let mut at = row(j);
        at.1 += 7.0 * (1.0 - come);
        // (the second goes round behind it, not through it)
        let round = bump(go) * if j == 1 { 3.7 } else { 0.0 };
        at = along(at, own, go);
        at.1 += round;
        at = along(at, last, eio(s.on(first + 0.45, first + 0.9)));
        at.1 += 9.0 * bye(j);
        // the butts: its own on its beat, and all three at once
        let butt = |b: f64, wind: f64| {
            let back = bump(s.on(b - 0.42, b - 0.16));
            let on = ei(s.on(b - 0.18, b));
            let off_ = eo(s.on(b + 0.16, b + 0.5));
            (on * (1.0 - off_), -wind * back)
        };
        let (one, back1) = if j < 2 { butt(first, 0.35) } else { (0.0, 0.0) };
        let (all, back2) = butt(FLAT, 0.5);
        let (x, _) = side(j);
        // where its head is as it touches: the side of it the first time, its top as all three do it
        let (who, r) = hits[j];
        let touch1 = (who.0 + x * (r + arm - 0.08), who.1);
        let reach = hits[2].1 + arm + 0.18;
        let touch2 = if j == 2 {
            (c.0, c.1 + reach)
        } else {
            (c.0 + x * reach * 0.95, c.1 - 0.12)
        };
        at = along(at, touch1, one);
        at = along(at, touch2, all);
        at.0 -= x * 0.8 * (back1 + back2);
        at.1 -= if j == 2 { 0.9 * back2 } else { 0.0 };
        // a gentleman sways, bobs, throws his quiff back a beat before it starts; and leans in
        let still = one.max(all).max(back1.abs()).max(back2.abs());
        let swing = sw * (1.0 - still.min(1.0)) * f64::from(s.b < COMBS);
        at.0 += 0.26 * swing;
        at.1 -= 0.16 * bob * (1.0 - still.min(1.0));
        let toss = bump(s.on(-1.25, -0.55)) + 0.35 * ring(s.since(-0.6), 3.0, 0.5);
        let hums = fade(s.since(s.b.floor()), 0.32) * f64::from(s.b < 2.0);
        // the hair: flat from the third blow on, up again under the comb
        let flat = s.on(FLAT - 0.03, FLAT + 0.02);
        let stroke = |n: f64| eo(s.on(COMBS + 0.08 + 0.45 * n, COMBS + 0.4 + 0.45 * n));
        let hair = 1.0 - flat * (1.0 - 0.55 * stroke(0.0) - 0.45 * stroke(1.0));
        let sees = s.b > FLAT + 0.22 && s.b < COMBS + 0.35;
        let crooner = Crooner {
            at: up(at, MID + 1.2 + 0.05 * k),
            k: TALL * (0.5 + 0.5 * come) * (1.0 + 0.05 * hums),
            lean: 0.13 * swing - 0.42 * dir * bump(s.on(-1.25, -0.55))
                + -x * (0.42 * one + 1.12 * all)
                + 0.3 * x * (back1 + back2).abs(),
            dir: if j == 1 && s.b > 0.3 { -dir } else { dir },
            hair,
            toss: 0.5 * toss,
            look: if sees {
                (0.0, -1.0)
            } else if s.b > -1.0 && s.b < 3.3 {
                looks(at, c)
            } else {
                (0.5 * dir, 0.2)
            },
            wide: if sees { 1.0 } else { 0.42 },
            mouth: if sees { 0.8 } else { hums },
            col: TRIO[j],
            tie: TIES[j],
        };
        crooner.draw(fx);
        // the comb: it comes out, two strokes from front to back, and it is away
        let there = pop(s.on(COMBS - 0.12, COMBS + 0.05));
        let done = if j == 2 { s.on(3.4, 3.55) } else { 0.0 };
        if there > 0.0 && done < 1.0 && s.b < DONE {
            let n = (seg(s.b, COMBS + 0.08, COMBS + 0.98) * 2.0).min(1.999);
            let v = eio(n - n.floor());
            let d = crooner.dir;
            let mine = (
                at.0 + d * lerp(1.35, -0.75, v) * HEAD * TALL,
                at.1 - (1.5 + 0.55 * hair + 0.3 * bump(v)) * HEAD * TALL,
            );
            // (the two at its sides have a stroke to spare for you)
            let yours = eio(s.on(3.38, 3.52)) * f64::from(j < 2);
            let w = s.on(3.5 + 0.14 * k, 3.74 + 0.14 * k);
            let hers = (c.0 + dir * lerp(1.1, -0.7, w), c.1 - 1.95 - 0.25 * bump(w));
            let p = along(mine, hers, yours);
            comb(
                fx,
                up(p, MID + 2.6),
                0.95 * there * (1.0 - done),
                d * lerp(0.5, -0.45, if yours > 0.5 { w } else { v }),
            );
            if s.b < COMBS + 1.0 && v > 0.1 && v < 0.9 {
                fx.arc3(
                    up((at.0, at.1 - 0.7), MID + 2.5),
                    2.1,
                    -PI / 2.0 + d * lerp(0.6, -0.1, v),
                    -PI / 2.0 + d * lerp(0.6, -0.5, v),
                    0.07,
                    WHITE,
                    0.9,
                );
            }
        }
        for b in [first, FLAT] {
            // tonk: the two rims ring
            let age = s.since(b);
            if (0.0..0.4).contains(&age) && (b < FLAT || j != 1) {
                let p = if b < FLAT {
                    along(who, touch1, 0.52)
                } else {
                    along(c, touch2, 0.52)
                };
                fx.embers(up(p, MID + 2.0), None, age, 0.35, 7, 6.0, WHITE, s.seed + 11 * j as u64);
            }
        }
    }
    // the pomade that flies off a comb, and whom it meets
    for (n, b) in s.blows.iter().filter(|b| b.slot > 4).enumerate() {
        let at = 0.5 * b.slot as f64;
        let from = (c.0 + 1.9 * dir, c.1 - 1.6);
        let u = s.on(at - 0.42, at);
        if u > 0.0 && u < 1.0 {
            let p = along(from, b.at, u);
            let mut t = Tool::new(Place::along(
                up((p.0, p.1 - 1.8 * bump(u)), MID + 2.5),
                angle(from, b.at),
            ));
            t.oval((0.0, 0.0), 0.52, 0.4, POMADE)
                .dot((-0.55, 0.12), 0.2, POMADE)
                .oval((0.08, 0.14), 0.18, 0.1, WHITE)
                .flat();
            fx.tool(t);
        }
        if b.landed() && !b.shielded {
            fx.crown(up(b.at, LOW), 2.3, seg(b.age, 0.0, 0.5), POMADE, s.seed + 70 + n as u64);
            // (a dollop stays on the glass and runs down it)
            if !b.popped {
                let u = seg(b.age, 0.0, 0.9);
                let mut t = Tool::new(Place::facing(
                    up((b.at.0 - 0.25, b.at.1 - 0.55 + 0.5 * u), MID + 1.0),
                    0.0,
                ));
                t.oval((0.0, 0.0), 0.55 * (1.0 - 0.5 * u), 0.34 + 0.16 * u, POMADE)
                    .oval((-0.12, 0.1), 0.16, 0.09, WHITE)
                    .flat()
                    .shrink(1.0 - ei(s.on(3.7, 4.2)));
                fx.tool(t);
            }
        }
    }
    // of one that is gone the quiff is left: it comes down on the mat, and is combed all the same
    if let Some(b) = gone_by(s, c, s.b) {
        let u = s.on(b + 0.25, b + 0.7);
        if u > 0.0 {
            let fall = 1.0 - ei(u);
            let land_ = fade(s.since(b + 0.7), 0.3);
            let up_ = lerp(0.35, 1.0, eo(s.on(3.1, 3.5)));
            let at = (c.0, c.1 + 0.95 - 1.6 * fall);
            let place =
                Place::facing(up(at, MID + 3.0 * fall), 0.5 * dir * fall).scaled(1.0 + 0.2 * land_, 1.0 - 0.3 * land_);
            quiff(fx, place, 1.0, dir, up_, 0.3 * fall);
            fx.dust(c, 1.1, s.on(b + 0.7, b + 1.3), s.seed + 90);
        }
    }
}

/// What it leaves on whoever lived through it: a quiff, black and shiny, for the rest of the evening; `b` beats after the
/// first of them butted him.
fn quiffed(fx: &mut Fx, w: &Kept, b: f64) {
    if w.gone.is_some() || b < FLAT || w.size < 0.2 {
        return;
    }
    // flat first, as it has just been butted into it; up it goes under the two combs
    let up_ = 0.12 + 0.88 * (0.45 * eo(seg(b, 3.0, 3.3)) + 0.55 * pop(seg(b, 3.5, 3.95)));
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let k = 0.94 * w.size * pop(seg(b, FLAT, FLAT + 0.2));
    let place = Place::facing(up(w.at, MID + 0.9 + w.lift), w.roll).scaled(k, k);
    let toss = 0.25 * ring((b - 3.7) * w.beat, 3.0, 0.7);
    quiff(fx, place, k, dir, up_, toss);
}

/// What stays on the page: a comb, trodden into the paper, and a smear of pomade.
fn lost_comb(fx: &mut Fx, s: &Strike) {
    for (i, m) in s
        .marks
        .iter()
        .enumerate()
        .filter(|(_, m)| m.age >= 3.2 * s.beat)
        .take(1)
    {
        let seed = s.seed + 300 + i as u64;
        let at = (m.at.0 - 1.7 * s.dir(), m.at.1 + 1.9);
        let a = 0.5 * rnd2(seed, 1) - 0.3 * s.dir();
        let q = |x: f64, y: f64| off(at, a, x, y);
        fx.soak((at.0 + 0.6, at.1 + 0.5), 0.9, POMADE, 0.6, seed);
        let mut pen = fx.paper();
        for g in [0.09, 0.0] {
            let col = if g > 0.0 { hex(0x4a3a3a) } else { hex(0xe9d9b4) };
            for i in 0..7 {
                // (one tooth is out)
                if i == 4 {
                    continue;
                }
                let x = -0.75 + 0.25 * f64::from(i);
                pen.poly(
                    &[
                        q(x - 0.06 - g, 0.0),
                        q(x + 0.06 + g, 0.0),
                        q(x + 0.06 + g, 0.5 + g),
                        q(x - 0.06 - g, 0.5 + g),
                    ],
                    col,
                    1.0,
                );
            }
            pen.poly(
                &[
                    q(-0.95 - g, -0.28 - g),
                    q(0.95 + g, -0.28 - g),
                    q(0.95 + g, 0.04 + g),
                    q(-0.95 - g, 0.04 + g),
                ],
                col,
                1.0,
            );
        }
    }
}

// ---- YODEL: never do that in the mountains

/// Snow and its shaded side, the mountains in the light and in the shade, a crack, a carrot, a coal and a twig.
const SNOW: Col = hex(0xfafdff);
const SNOW_LO: Col = hex(0xb4d0f4);
const ROCK: Col = hex(0x8f9be0);
const ROCK_LO: Col = hex(0x5560ac);
const CRACK: Col = hex(0x27376e);
const CARROT: Col = hex(0xff8c2a);
const COAL: Col = hex(0x221b2e);
const TWIG: Col = hex(0x8a5a34);
/// The three peaks behind the enemy: where their foot is, from the middle of its ball, how wide they are to each side, how
/// high, and the beat they stand up on. The two high ones stand to its sides and leave the air over its head free: what
/// falls there is as white as they are.
const PEAKS: [(P, f64, f64, f64); 3] = [
    ((0.0, 0.8), 2.4, 2.1, -2.6),
    ((-3.0, 1.05), 2.2, 4.3, -3.6),
    ((3.1, 1.1), 2.2, 4.7, -3.1),
];
/// The three snowballs that come down on its head, one on each beat: how high over its middle they lie on each other, how
/// big they are, and off which peak they come.
const STACK: [(f64, f64, usize); 3] = [(1.66, 0.98, 1), (3.0, 0.8, 2), (4.1, 0.62, 1)];
/// When the third has a face.
const FACE: f64 = 2.3;
/// When the snow comes down, if it has not come before.
const COMES: f64 = 4.0;
/// How long the snowman stands: until whoever it is has had a turn, beats from the one.
const MELTS: f64 = 9.2;

/// How much of the snow is still up there `v` beats from when it is down at the ball.
fn still_up(v: f64) -> f64 {
    1.0 - eio(seg(v, -0.95, -0.35))
}

/// A mountain with snow on top: `up_` how far it has stood up, `snow` how much of it lies there, `crack` how far the crack
/// has run through it.
fn peak(fx: &mut Fx, foot: P, w: f64, h: f64, up_: f64, snow: f64, crack: f64) {
    if up_ < 0.04 {
        return;
    }
    // its ragged line from the left foot over the top to the right one, and the ridge that comes down towards us
    const LEFT: [P; 6] = [
        (-1.0, 0.0),
        (-0.72, 0.3),
        (-0.56, 0.31),
        (-0.3, 0.68),
        (-0.18, 0.69),
        (0.0, 1.0),
    ];
    const RIGHT: [P; 6] = [
        (0.0, 1.0),
        (0.2, 0.74),
        (0.33, 0.73),
        (0.55, 0.38),
        (0.7, 0.36),
        (1.0, 0.0),
    ];
    const RIDGE: [P; 5] = [(0.0, 1.0), (0.09, 0.72), (0.0, 0.5), (0.22, 0.24), (0.12, 0.0)];
    let size = |p: &P| (p.0 * w, p.1 * h);
    // (where one of these lines is at the height `y`)
    let at = |line: &[P], y: f64| -> f64 {
        line.windows(2)
            .find(|q| (q[0].1 - y) * (q[1].1 - y) <= 0.0 && (q[0].1 - q[1].1).abs() > 1e-9)
            .map_or(line[0].0, |q| lerp(q[0].0, q[1].0, (y - q[0].1) / (q[1].1 - q[0].1)))
    };
    let mut t = Tool::new(Place::facing(up(foot, 0.4), 0.0).scaled(1.0, up_));
    let whole: Vec<P> = LEFT.iter().chain(&RIGHT[1..]).map(size).collect();
    t.slab(&whole, ROCK).flat();
    let shade: Vec<P> = RIGHT.iter().chain(RIDGE.iter().rev()).map(size).collect();
    t.slab(&shade, ROCK_LO).flat();
    if snow > 0.02 {
        // all above the snow line, which goes down in tongues
        let low = lerp(0.97, 0.4, snow);
        let cap = |edge: &[P], n: i32, flip: f64| -> Vec<P> {
            let mut pts: Vec<P> = (0..=6)
                .map(|i| {
                    let y = lerp(1.0, low, f64::from(i) / 6.0);
                    size(&(at(edge, y), y))
                })
                .collect();
            for i in 1..n {
                let u = f64::from(i) / f64::from(n);
                let y = low + 0.085 * snow * flip * if i % 2 == 0 { 1.0 } else { -1.0 };
                pts.push(size(&(lerp(at(edge, low), at(&RIDGE, low), u), y)));
            }
            pts.extend((0..=6).map(|i| {
                let y = lerp(low, 1.0, f64::from(i) / 6.0);
                size(&(at(&RIDGE, y), y))
            }));
            pts
        };
        t.slab(&cap(&RIGHT, 4, 1.0), SNOW_LO).flat();
        t.slab(&cap(&LEFT, 5, 1.0), SNOW).flat();
        if crack > 0.0 {
            let line: Vec<P> = (0..=7)
                .map(|i| {
                    let u = f64::from(i) / 7.0 * crack;
                    let y = 0.66 + if i % 2 == 0 { 0.05 } else { -0.05 };
                    size(&(lerp(at(&LEFT, y), at(&RIGHT, y), u), y))
                })
                .collect();
            t.taper(&line, 0.12, 0.09, CRACK).flat();
        }
    }
    fx.tool(t);
}

/// A snowball, `r` in radius, turned by `roll`.
fn snowball(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.12 * sin(roll)).scaled(r, r));
    t.oval((0.0, 0.0), 1.0, 1.0, SNOW_LO)
        .flat()
        .oval((-0.09, 0.11), 0.87, 0.86, SNOW)
        .flat();
    fx.tool(t);
}

/// The snow that lies on the head of the ball at `at`: `n` snowballs of it.
fn heap(fx: &mut Fx, at: P, h: f64, n: f64, roll: f64) {
    if n < 0.05 {
        return;
    }
    let k = 0.56 + 0.2 * n;
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k, k));
    t.oval((-0.55, 0.92), 0.42, 0.3, SNOW)
        .oval((0.6, 0.9), 0.4, 0.28, SNOW)
        .oval((0.0, 1.08), 0.68, 0.24 + 0.2 * n, SNOW)
        .oval((0.3, 0.92), 0.4, 0.13, SNOW_LO)
        .flat();
    fx.tool(t);
}

/// When all of it lies still, a heap over the ball, and when that has become a snowman: beats from its coming down.
const HEAPED: f64 = 0.24;
const BUILT: f64 = 0.72;

/// The avalanche, `v` beats from its coming down on the ball at `c`: billow over billow down the slope, over it, and there
/// it stops, a heap, out of which something comes (it is up there at -0.85 and gone at [`BUILT`]).
fn avalanche(fx: &mut Fx, c: P, v: f64, t: f64, seed: u64) {
    if !(-0.85..1.3).contains(&v) {
        return;
    }
    let u = seg(v, -0.85, 0.0);
    // its front, its back and how wide it is
    let front = if v < 0.0 {
        lerp(-3.4, -1.5, ei(u))
    } else {
        lerp(-1.5, 2.4, eo(seg(v, 0.0, HEAPED)))
    };
    let back = lerp(-3.7, -0.9, eio(seg(v, -0.15, HEAPED + 0.06)));
    let settle = ei(seg(v, HEAPED + 0.14, BUILT));
    let rolls = 1.0 - seg(v, HEAPED - 0.05, HEAPED + 0.1);
    let wide = lerp(1.5, 2.5, u);
    let rows = 5;
    if settle < 1.0 && front > back {
        let mut mass = Tool::new(Place::page(MID + 2.4));
        for j in 0..rows {
            let far = f64::from(j) / f64::from(rows - 1);
            let y = lerp(back, front, far);
            // (the rows in front reach out less far to the sides, as a tongue does)
            let half = wide * (1.0 - 0.34 * far * far) * (1.0 - 0.3 * (1.0 - far));
            for i in 0..5 + j % 2 {
                let n = 540 + 10 * i as u64 + j as u64;
                let across = f64::from(i) / f64::from(4 + j % 2) * 2.0 - 1.0;
                let r = (0.66 + 0.34 * rnd(seed, n)) * lerp(0.6, 1.0, u) * (1.0 - settle);
                let boils = rolls * 0.24 * sin(t * (12.0 + 6.0 * rnd(seed, n + 100)) + 2.3 * f64::from(i + j));
                let p = (
                    c.0 + across * half * (1.0 - 0.45 * settle),
                    c.1 + y + 0.32 * (1.0 - across * across) + boils + 0.8 * settle * (1.0 - far),
                );
                // (each a round cloud, lit from above)
                mass.dot(p, r, SNOW_LO).flat();
                mass.dot((p.0 - 0.1 * r, p.1 - 0.17 * r), 0.85 * r, SNOW).flat();
            }
        }
        fx.tool(mass);
    }
    // the powder ahead of it, to its sides, and where it lies
    for i in 0..9u64 {
        let at = -0.5 + 0.14 * i as f64;
        let age = seg(v, at, at + 0.6);
        if age > 0.0 && age < 1.0 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = side * (0.75 * wide + 1.1 * age + 0.4 * rnd(seed, 580 + i));
            let y = lerp(-1.6, 2.2, seg(at, -0.4, 0.5)) + 0.5 * rnd2(seed, 590 + i);
            fx.puff(
                up((c.0 + x, c.1 + y), MID + 3.0),
                1.15,
                hex(0xeaf4ff),
                age,
                seed + 600 + i,
            );
        }
    }
    fx.chips(
        up((c.0, c.1 - 0.6), MID + 3.0),
        None,
        v.max(-1.0) * 0.5,
        0.7,
        12,
        8.0,
        SNOW,
        seed + 620,
    );
}

fn yodel(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    // (a ball that is knocked to another place takes the snow with it, and the mountains)
    let left = s.given.iter().find(|g| g.what == Wear::Left);
    let c = left.map_or(s.aim.unwrap_or(s.to), |g| g.at);
    let struck = s.blows.iter().find(|b| b.landed() && dist(b.at, c) < 0.1);
    let burst = if left.is_some() { None } else { gone_by(s, c, s.b) };
    let buried = burst.is_some() || left.is_some();
    let comes = burst.map_or(COMES, |b| b + 1.0);
    // small, big; small, big; small, big: and it listens
    let mut size = 1.0;
    for (i, big) in [
        (-4.0, 0.0),
        (-3.5, 1.0),
        (-3.0, 0.0),
        (-2.5, 1.0),
        (-2.0, 0.0),
        (-1.5, 1.0),
    ] {
        size += lerp(0.1, 0.3, big) * fade(s.since(i), 0.3) - 0.1 * (1.0 - big) * bump(seg(s.since(i), -0.12, 0.0));
        let peak_ = (c.0, c.1 - 2.4);
        for n in 0..3 {
            let late = 0.13 * f64::from(n);
            // out it goes, and half a beat later it comes back
            for (from, to, at, w) in [(s.me, peak_, i, 0.24), (peak_, s.me, i + 0.75, 0.15)] {
                let u = s.on(at + late, at + late + 0.8);
                if u <= 0.0 || u >= 1.0 || (big < 0.5 && (w < 0.2 || n > 0)) {
                    continue;
                }
                let an = angle(from, to);
                let far = lerp(1.3, 0.62 * dist(from, to), u);
                fx.arc3(
                    up(from, MID + 1.0),
                    far,
                    an - 0.36,
                    an + 0.36,
                    w,
                    hex(0xfff3c4),
                    1.0 - u * u,
                );
            }
        }
    }
    let ears = bump(s.on(-1.0, -0.2));
    let oops = bump(s.on(comes - 1.0, comes + 0.2));
    fx.pose(
        s.who,
        Pose {
            size,
            squash: 0.12 * (size - 1.0) - 0.16 * oops,
            way: PI / 2.0,
            roll: 10.0 * s.dir() * ears - 9.0 * s.dir() * oops,
            off: (0.0, -0.5 * (size - 1.0)),
            ..Pose::REST
        },
    );
    // the peaks: they stand up out of the paper, each on its beat, and they tremble before the end
    let v = if buried { s.b - comes } else { -9.0 };
    let shiver = 0.07 * cos(70.0 * s.t) * seg(v, -1.0, -0.5) * (1.0 - seg(v, 0.2, 0.5));
    let down = if buried {
        ei(seg(v, 0.1, 0.6))
    } else {
        ei(s.on(2.6, 3.2))
    };
    for (i, &(foot, w, h, b)) in PEAKS.iter().enumerate() {
        let up_ = pop(s.on(b, b + 0.32)) * (1.0 - down);
        let at = (c.0 + s.dir() * foot.0 + shiver, c.1 + foot.1);
        let runs = seg(v, -2.0 + [0.22, 0.0, 0.5][i], -1.75 + [0.25, 0.0, 0.5][i]);
        peak(fx, at, w, h, up_, still_up(v), runs);
        let age = s.since(b + 0.1);
        fx.dust(
            (at.0 - 0.5 * w, at.1),
            1.1,
            seg(age, 0.0, 0.45),
            s.seed + 700 + i as u64,
        );
        // a beam of snow dust off the top as it stands up
        fx.chips(
            up((at.0, at.1 - h), 1.5),
            None,
            age,
            0.6,
            4,
            3.0,
            SNOW,
            s.seed + 710 + i as u64,
        );
    }
    if (-1.0..0.6).contains(&v) {
        fx.ripple(
            c,
            5.0,
            1.3,
            4.0,
            0.1 * seg(v, -1.0, -0.2) * (0.6 + 0.4 * sin(s.t * 40.0)),
        );
    }
    // three snowballs, big, middle, small: off the peaks as off a ski jump, and on its head, one on the other
    let stands = left.is_some();
    // (how the pile leans: it swings out after each)
    let lean = |b: f64| {
        let since = |at: f64| (b - at) * s.beat;
        let hit = |at: f64| if b > at { ring(since(at), 2.2, 0.9) } else { 0.0 };
        s.dir() * (0.07 * hit(0.0) - 0.09 * hit(1.0) + 0.1 * hit(2.0)) + 0.03 * sin(2.4 * s.t) + 0.6 * shiver
    };
    let foot = -0.12 * s.dir();
    let lies = |i: usize, b: f64| -> P {
        let (high, _, _) = STACK[i];
        (c.0 + foot + high * sin(lean(b)), c.1 - high * cos(lean(b)))
    };
    for (i, &(_, r, from)) in STACK.iter().enumerate() {
        let b = i as f64;
        if i > 0 && !stands {
            continue;
        }
        let u = s.on(b - 0.95, b);
        if u > 0.0 && s.b < b {
            let (at, _, high, _) = PEAKS[from];
            let top = (c.0 + s.dir() * at.0, c.1 + at.1 - high);
            let g = u * (0.45 + 0.55 * u);
            let p = along(top, lies(i, b), g);
            let r = r * lerp(0.45, 1.0, eo(u));
            fx.streaks(
                up((p.0, p.1 - 1.5 * bump(g)), MID + 1.0),
                angle(top, c),
                2.2,
                0.8 * r,
                SNOW,
                0.8 * u,
            );
            snowball(fx, up((p.0, p.1 - 1.7 * bump(g)), MID + 1.2), r, 9.0 * g);
        }
        // plop
        let age = s.since(b);
        if !stands && age >= 0.0 && s.b < b + 0.16 {
            snowball(fx, up(lies(i, b), MID + 1.2), r, 0.0);
        }
        fx.chips(
            up((lies(i, b).0, lies(i, b).1 + 0.8 * r), MID + 1.4),
            Some(-PI / 2.0),
            age,
            0.55,
            8,
            5.0,
            SNOW,
            s.seed + 720 + i as u64,
        );
        for side in [-1.0, 1.0] {
            fx.puff(
                up((c.0 + 0.95 * side, lies(i, b).1 + 0.75 * r), MID + 1.0),
                0.6,
                SNOW,
                seg(age, 0.0, 0.45),
                s.seed + 730 + i as u64,
            );
        }
    }
    // there it stands on its head: a snowman, till the great snow has it
    if stands && s.b >= 0.0 && v < 0.12 {
        let h = MID + 1.2;
        let roll = lean(s.b);
        let grown = pop(s.on(FACE - 0.05, FACE + 0.2));
        for (i, &(_, r, _)) in STACK.iter().enumerate() {
            let b = i as f64;
            if s.b < b {
                break;
            }
            if i == 1 && grown > 0.05 {
                // its arms, twigs; it waves with one, and throws up both when it hears it coming
                let mut t = Tool::new(Place::facing(up(lies(1, s.b), h), roll).scaled(grown, grown));
                let alarm = eo(s.on(3.05, 3.25));
                let waves = 0.45 * sin(TAU * 1.6 * (s.b - FACE)) * (1.0 - alarm);
                for side in [-1.0, 1.0] {
                    let lift = lerp(0.35 + if side == s.dir() { 0.0 } else { waves }, 1.15, alarm);
                    let hand = (side * 1.75, lift);
                    t.taper(&[(side * 0.6, 0.0), hand], 0.13, 0.1, TWIG).taper(
                        &[along((side * 0.6, 0.0), hand, 0.7), (side * 1.5, lift + 0.5)],
                        0.1,
                        0.07,
                        TWIG,
                    );
                }
                fx.tool(t);
            }
            // (pressed flat a little as the next one comes down on it)
            let pressed = if i < 2 {
                0.1 * bump(seg(s.since(b + 1.0), 0.0, 0.2))
            } else {
                0.0
            };
            let mine = 0.14 * fade(s.since(b), 0.2);
            snowball(
                fx,
                up((lies(i, s.b).0, lies(i, s.b).1 + pressed + mine), h + 0.1 * b),
                r * (1.0 + 0.5 * mine),
                0.0,
            );
        }
        if grown > 0.05 {
            let mut t = Tool::new(Place::facing(up(lies(2, s.b), h + 0.4), roll).scaled(grown, grown));
            let looks = s.dir() * lerp(1.0, -1.0, eio(s.on(3.05, 3.2)));
            for x in [-0.22, 0.2] {
                t.dot((x + 0.08 * looks, 0.16), 0.115, COAL).flat();
            }
            t.slab(
                &[(0.05 * looks, 0.14), (0.95 * looks, -0.06), (0.05 * looks, -0.16)],
                CARROT,
            );
            fx.tool(t);
            let mut t = Tool::new(Place::facing(up(lies(1, s.b), h + 0.4), roll).scaled(grown, grown));
            for y in [-0.25, 0.25] {
                t.dot((0.0, y), 0.12, COAL).flat();
            }
            fx.tool(t);
        }
    }
    if let Some(b) = struck.filter(|b| !b.popped && !b.shielded && buried) {
        // it gives a little under each; then it feels it too
        let under = 0.2 * (bump(s.on(1.0, 1.4)) + bump(s.on(2.0, 2.4)));
        fx.pose(
            b.ball,
            Pose {
                off: (shiver, 0.3 * under),
                squash: -under,
                way: PI / 2.0,
                roll: 14.0 * ring(s.since(1.05), 2.6, 0.6),
                ..Pose::REST
            },
        );
    }
    if burst.is_some() {
        avalanche(fx, c, v, s.t, s.seed);
    }
}

/// What the ball wears in the end: all the snow there is. (What stands on its head before that is [`yodel`]'s.)
fn snowed(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    if w.ended.is_none() || w.b > 3.5 {
        avalanche(fx, w.at, w.b - COMES, w.t, w.seed);
    }
}

/// The snowman whose head is the ball at `at` (or who has none), `up_` how far it has risen, `melt` how far it is gone.
fn snowman(fx: &mut Fx, w: &Kept, up_: f64, melt: f64) {
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let c = w.at;
    let h = LOW - 0.1;
    let k = up_ * (1.0 - 0.75 * melt);
    if k < 0.05 {
        return;
    }
    let sink = 1.5 * melt;
    let mut t = Tool::new(Place::page(h));
    // the heap it stands on, its belly, its arms of twigs, its buttons
    t.oval((c.0, c.1 + 3.35), 2.35 * k, 0.85 * k, SNOW)
        .dot((c.0 - 1.5 * k, c.1 + 3.3), 0.62 * k, SNOW)
        .dot((c.0 + 1.6 * k, c.1 + 3.4), 0.55 * k, SNOW)
        .oval((c.0 + 0.5, c.1 + 3.75), 1.5 * k, 0.28 * k, SNOW_LO)
        .flat();
    let belly = (c.0, c.1 + 1.95 + sink);
    for x in [-1.0, 1.0] {
        let wave = 0.22 * sin(5.0 * w.t + x);
        let (a, b) = (
            (belly.0 + x * 1.1 * k, belly.1 - 0.25),
            (belly.0 + x * 2.45 * k, belly.1 - 1.15 - wave),
        );
        t.taper(&[a, b], 0.13 * k, 0.09 * k, TWIG)
            .taper(
                &[along(a, b, 0.7), (b.0 - 0.1 * x, b.1 - 0.5)],
                0.08 * k,
                0.05 * k,
                TWIG,
            )
            .taper(
                &[along(a, b, 0.8), (b.0 + 0.45 * x, b.1 + 0.2)],
                0.08 * k,
                0.05 * k,
                TWIG,
            );
    }
    t.dot(belly, 1.42 * k, SNOW)
        .oval((belly.0 + 0.45 * k, belly.1 + 0.72 * k), 0.62 * k, 0.3 * k, SNOW_LO)
        .flat();
    for y in [-0.35, 0.2, 0.75] {
        t.dot((belly.0 - 0.1 * dir, belly.1 + y * k), 0.17 * k, COAL).flat();
    }
    fx.tool(t);
    let carrot = |fx: &mut Fx, at: P, h: f64, roll: f64, k: f64| {
        let mut n = Tool::new(Place::along(up(at, h), roll).scaled(k, k));
        n.slab(&[(0.0, 0.26), (1.25, 0.0), (0.0, -0.26), (-0.12, 0.0)], CARROT)
            .slab(&[(0.1, 0.2), (0.7, 0.05), (0.1, 0.04)], hex(0xffc27a))
            .flat();
        fx.tool(n);
    };
    if let Some(gone) = w.gone {
        // nobody is under the snow: the nose and the eyes have come down on the heap in front
        let u = seg(gone - 1.35 * w.beat, 0.0, 0.7 * w.beat);
        let falls = |x: f64, y: f64| (c.0 + x * eo(u), lerp(c.1 + 0.4, c.1 + y, u) - 1.1 * bump(u));
        let turn_ = if dir < 0.0 { PI } else { 0.0 } + dir * (0.25 + 5.0 * (1.0 - u));
        carrot(fx, falls(-0.2 * dir, 3.35), MID, turn_, 1.25 * k);
        let mut e = Tool::new(Place::page(MID));
        for (x, y) in [(-0.85, 3.1), (-1.3, 3.5)] {
            e.dot(falls(x * dir, y), 0.2 * k, COAL);
        }
        fx.tool(e);
        return;
    }
    // its face is on the glass: two coals, a carrot, and what is left of the snow for a hat
    let r = w.size * (1.0 - melt);
    if r < 0.1 || up_ < 0.3 {
        return;
    }
    let h = MID + 0.9 + w.lift;
    heap(fx, w.at, h, 2.0 * (1.0 - melt), w.roll);
    let place = Place::facing(up(w.at, h), w.roll).scaled(r, r);
    let mut e = Tool::new(place);
    for x in [-1.0, 1.0] {
        e.dot((0.4 * x + 0.1 * dir, 0.3), 0.17 * r, COAL);
    }
    for (x, y) in [(-0.42, -0.42), (-0.16, -0.58), (0.14, -0.6), (0.42, -0.46)] {
        e.dot((x + 0.1 * dir, y), 0.1 * r, COAL);
    }
    fx.tool(e);
    let nose = place.point((0.05 * dir, -0.05));
    carrot(fx, nose, h + 0.1, w.roll + if dir < 0.0 { PI - 0.12 } else { 0.12 }, r);
}

/// What the balls keep of it all: a quiff for the rest of the evening, and for a turn the snowman they are the head of.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    for &(level, age) in &w.had {
        let b = age / w.beat;
        match level {
            Some(Level::Lv2) => quiffed(fx, w, b),
            Some(Level::Lv3) => {
                // (the snow came at once on one that burst)
                let burst = w.gone.map(|g| b - g / w.beat);
                let comes = burst.map_or(COMES, |at| if at < COMES - 0.2 { at + 1.0 } else { COMES });
                let ends = if burst.is_some() { comes + 3.6 } else { MELTS };
                if burst.is_none_or(|at| at < COMES + 0.3) && b > comes + HEAPED && b < ends {
                    let up_ = pop(seg(b, comes + HEAPED + 0.12, comes + BUILT));
                    snowman(fx, w, up_, ei(seg(b, ends - 1.0, ends)));
                }
            }
            _ => {}
        }
    }
}

/// What is left on the page when it has melted: a puddle, a carrot, three coals and a twig.
fn melted(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 0.0).take(1) {
        let seed = s.seed + 800 + i as u64;
        let c = s.aim.unwrap_or(m.at);
        let burst = s.blows.iter().any(|b| b.popped && dist(b.at, c) < 0.1);
        let from = if burst { 4.4 } else { MELTS - 0.6 };
        let k = eo(seg(m.age / s.beat, from, from + 1.0));
        if k <= 0.0 {
            continue;
        }
        let at = (c.0 - 0.2, c.1 + 2.6);
        fx.soak(at, 1.9 * k, hex(0xb8dcff), 0.6 * k, seed);
        let mut pen = fx.paper();
        for (x, y) in [(-0.9, 0.2), (0.75, -0.35), (0.2, 0.55)] {
            pen.disc((at.0 + x, at.1 + y), 0.19, COAL, k);
        }
        let a = 0.5 + 0.5 * rnd2(seed, 2);
        for (g, col) in [(0.07, COAL), (0.0, CARROT)] {
            pen.poly(
                &[
                    off(at, a, -0.35 - g, -0.24 - g),
                    off(at, a, 0.85 + 2.0 * g, 0.0),
                    off(at, a, -0.35 - g, 0.24 + g),
                ],
                col,
                k,
            );
        }
        pen.line(off(at, a + 1.4, 0.7, 0.9), off(at, a + 1.2, 1.9, 0.7), 0.12, TWIG, k);
    }
}

// ---- MIC DROP: held out over his head, and let go

/// How big it is by itself, as it hangs before the lens, as it lands, and as it lies.
const SIZES: [f64; 4] = [0.42, 1.95, 1.45, 1.1];
/// How long it is from the middle of its head to its tail, by itself.
const LONG: f64 = 5.5;
/// When it is held still, when it is let go, when it has toppled, when it howls, and when it is pulled home.
const HELD: f64 = -1.75;
const OPENS: f64 = -0.36;
const LIES: f64 = 1.0;
const HOWLS: f64 = 2.0;
const HAULS: f64 = 3.15;

fn mic_drop(fx: &mut Fx, s: &Strike) {
    let Some(c) = s.aim else { return };
    let dir = s.dir();
    // the lamp goes down for it, and a light stays on the one below
    let hush = eio(s.on(-3.4, -2.0)) * (1.0 - eio(s.on(0.25, 1.75)));
    fx.dim(0.5 * hush);
    fx.pool(c, 2.4, hex(0xfff2dc), 1.1 * hush);
    // it comes from the singer's side, slanting, so that nobody is hid
    let slant = angle((0.0, 0.0), (0.64 * dir, 0.77));
    let touch = polar(c, slant + PI, 1.0 + 0.9 * SIZES[2]);
    let held = polar(c, slant + PI, 1.0 + 0.9 * SIZES[1] + 2.4);
    let rest = (c.0 - 2.35 * dir, c.1 + 0.75);
    let lying = angle((0.0, 0.0), (0.5 * dir, -0.87));
    let (mut at, mut way, k, h);
    if s.b < HELD {
        // out of the singer and up, twirling once like a drum major's stick
        let u = s.on(-3.8, HELD);
        let g = eio(u);
        at = along(s.me, held, g);
        at.1 -= 2.4 * bump(g);
        way = slant - dir * TAU * (1.0 - eo(u));
        k = lerp(SIZES[0], SIZES[1], eio(seg(u, 0.1, 1.0))) * pop(seg(u, 0.0, 0.12));
        h = lerp(MID + 1.0, HIGH, g);
    } else if s.b < 0.0 {
        let fall = s.on(OPENS, 0.0);
        let g = fall * fall * fall;
        at = along(held, touch, g);
        way = slant + 0.045 * cos(1.2 * PI * (s.b - HELD)) * (1.0 - fall);
        k = lerp(SIZES[1], SIZES[2], g);
        h = lerp(HIGH, MID + 1.5, g);
        if fall > 0.3 {
            fx.streaks(
                up(polar(at, slant + PI, 1.5), h - 0.2),
                slant,
                4.0 * fall,
                1.3 * k,
                WHITE,
                fall,
            );
        }
    } else if s.b < HAULS {
        // off his head, and over
        let u = s.on(0.0, LIES);
        let g = eio(u);
        at = along(touch, rest, g);
        at.1 -= 1.1 * bump(seg(u, 0.0, 0.75));
        let swing = lying - slant;
        let swing = if dir > 0.0 {
            swing
        } else {
            swing + if swing > 0.0 { 0.0 } else { TAU }
        };
        way = slant + swing * (0.12 * eo(u) + 0.88 * u * u);
        way += dir * 0.12 * ring(s.since(LIES), 4.0, 0.45);
        let bounce = if s.b >= LIES { bump(s.on(LIES, LIES + 0.5)) } else { 0.0 };
        k = lerp(SIZES[2], SIZES[3], g) * (1.0 + 0.05 * bounce);
        h = lerp(MID + 1.5, 0.5, g) + 0.8 * bounce;
        // it shivers as it howls
        let howl = fade(s.since(HOWLS), 0.5);
        at.0 += 0.06 * howl * cos(110.0 * s.now);
    } else {
        let u = s.on(HAULS, 4.1);
        if u >= 1.0 {
            return singer_drops(fx, s, c);
        }
        let g = ei(u);
        at = along(rest, s.me, g);
        way = turn(lying, angle(s.me, rest), eo(seg(u, 0.0, 0.5)));
        k = lerp(SIZES[3], SIZES[0], g);
        h = 0.5 + 2.2 * g;
        fx.dust(polar(at, way + PI, 2.0 * k), 0.8, u, s.seed + 3);
    }
    singer_drops(fx, s, c);
    let tail = microphone(fx, up(at, h), way, k, if s.b < 0.0 { 0.5 + 0.5 * hush } else { 1.0 });
    // its cable
    let sag = if s.b < HAULS {
        1.0
    } else {
        1.0 - s.on(HAULS, HAULS + 0.2)
    };
    let (p, q) = (s.me, tail);
    let mid = |u: f64, x: f64| {
        let m = along(p, q, u);
        (m.0 + x * sag * 0.8, m.1 + (1.0 + x.abs()) * sag * 1.3)
    };
    let curl = 0.3 * sin(PI * s.b);
    let cable = curve(p, mid(0.35, 1.2 + curl), along(p, q, 0.5), 8);
    let rest_ = curve(along(p, q, 0.5), mid(0.75, -1.4 - curl), q, 8);
    let line: Vec<(P, f64)> = cable.into_iter().chain(rest_).map(|p| (p, 0.1)).collect();
    fx.band(if s.b < 0.0 { 1.2 } else { 0.35 }, line, hex(0x2a2636), 0.0, true, 1.0);
    if s.b >= 0.0 {
        dropped(fx, s, c, up(at, h));
    }
}

/// What the singer does: gives it up, waits, opens its hand, turns away, and catches it as it comes home.
fn singer_drops(fx: &mut Fx, s: &Strike, c: P) {
    let dir = s.dir();
    let gives = fade(s.since(-3.8), 0.3);
    let still = s.on(-3.6, HELD) * (1.0 - s.on(OPENS, OPENS + 0.15));
    let cool = eio(s.on(0.4, 1.0)) * (1.0 - eio(s.on(3.4, 3.9)));
    let caught = fade(s.since(4.05), 0.25);
    let hop = hops(s, dist(s.me, c));
    fx.pose(
        s.who,
        Pose {
            off: (-0.35 * dir * cool, -0.22 * still - 0.1 * gives),
            lift: hop,
            size: 1.0 + 0.16 * gives + 0.16 * caught,
            squash: 0.1 * still,
            way: PI / 2.0,
            roll: -14.0 * dir * still + 360.0 * dir * eio(s.on(0.5, 1.2)) * f64::from(s.b < 1.2) - 10.0 * dir * cool,
            ..Pose::REST
        },
    );
}

/// How high a ball `d` balls from where it lands is off the page as the wave goes through under it.
fn hops(s: &Strike, d: f64) -> f64 {
    let age = s.since(0.0) - d / 26.0;
    0.95 * bump(seg(age, 0.0, 0.26)) * (1.0 - 0.6 * seg(d, 3.0, 22.0)) + 0.25 * bump(seg(age, 0.26, 0.4))
}

/// Everything its landing does to the page: the wave under all the balls, the thuds, and the howl.
fn dropped(fx: &mut Fx, s: &Strike, c: P, head: P3) {
    let age = s.since(0.0);
    thud(fx, c, 2.6, age, s.seed);
    fx.ripple(c, 26.0 * age, 2.6, 3.0, 0.55 * fade(age, 0.8));
    fx.cracks(c, 3.4, 11, eo(seg(age, 0.0, 0.1)), 0.85, s.seed + 1);
    if let Some(b) = s.blows.first().filter(|b| !b.popped && !b.shielded) {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.4 * fade(age, 0.3) + 0.08 * ring(age, 5.0, 0.6),
                way: PI / 2.0,
                roll: 16.0 * ring(age, 4.0, 0.9),
                ..Pose::REST
            },
        );
    }
    let struck = s.blows.first().map_or(usize::MAX, |b| b.ball);
    let howl = fade(s.since(HOWLS), 0.55);
    for b in s.foes.iter().chain(&s.mates) {
        let shiver = 0.07 * howl * cos(120.0 * s.now + b.ball as f64);
        let lift = if b.ball == struck || b.ball == s.who {
            0.0
        } else {
            hops(s, dist(b.at, c))
        };
        fx.pose(
            b.ball,
            Pose {
                off: (shiver, 0.0),
                lift,
                ..Pose::REST
            },
        );
    }
    // its tail slaps down
    let slap = s.since(LIES);
    let tail = (
        head.0 - 0.5 * s.dir() * LONG * SIZES[3],
        head.1 + 0.87 * LONG * SIZES[3],
    );
    if (0.0..0.6).contains(&slap) {
        fx.dust(tail, 1.6, slap / 0.6, s.seed + 11);
        fx.ripple(tail, 14.0 * slap, 1.4, 2.0, 0.25 * fade(slap, 0.26));
    }
    // and it howls: jagged rings, higher than anyone can bear
    let since = s.since(HOWLS);
    for i in 0..4u32 {
        let age = since - 0.09 * f64::from(i);
        let u = seg(age, 0.0, 0.42);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let r = lerp(1.2, 6.2, u);
        let mut ring_: Vec<(P, f64)> = jagged(
            (head.0, head.1),
            r,
            15,
            0.72,
            0.16,
            0.3 * f64::from(i),
            s.seed + u64::from(i),
        )
        .into_iter()
        .map(|p| (p, 0.13 * (1.0 - 0.6 * u)))
        .collect();
        ring_.push(ring_[0]);
        fx.band(
            HIGH,
            ring_,
            if i % 2 == 0 { PINK } else { CYAN },
            0.6,
            true,
            1.0 - seg(u, 0.75, 1.0),
        );
    }
    if since > 0.0 {
        fx.glow(head, 2.4, PINK, 0.9 * fade(since, 0.6));
    }
}

/// The microphone, the middle of its head at `at` and pointing along `way`, `k` times its size, the ring on its neck
/// lit by `lit`. Returns where its cable goes in.
fn microphone(fx: &mut Fx, at: P3, way: f64, k: f64, lit: f64) -> P {
    let place = Place::along(at, way);
    let q = |x: f64, y: f64| (k * x, k * y);
    let black = hex(0x2f2b40);
    fx.pool((at.0, at.1), 2.6 * k, PINK, 0.35 * lit);
    let mut t = Tool::new(place);
    t.rod(q(-4.9, 0.0), q(-LONG, 0.0), 0.3 * k, SILVER)
        .metal()
        .taper(&[q(-1.0, 0.0), q(-5.0, 0.0)], 0.72 * k, 0.47 * k, black)
        .bar(k * -1.78, k * -0.72, k * -1.5, k * 0.72, mix(hex(0x7a2f66), PINK, lit))
        .flat()
        .oval(q(-2.75, 0.0), 0.36 * k, 0.17 * k, hex(0x14111e))
        .bar(k * -2.95, k * -0.1, k * -2.72, k * 0.1, SILVER)
        .bar(k * -1.34, k * -0.9, k * -0.86, k * 0.9, hex(0x8d90a8))
        .metal()
        .oval(q(-0.04, 0.0), 1.1 * k, 1.02 * k, hex(0xb6bccd));
    fx.tool(t);
    // the light along its back
    let back = [(-1.95, 0.42), (-3.4, 0.36), (-4.8, 0.27)];
    fx.band(
        at.2,
        back.map(|p| (place.point(q(p.0, p.1)), 0.055 * k)).to_vec(),
        hex(0x8580a6),
        0.2,
        false,
        1.0,
    );
    // its mesh, and the band round it
    let mesh = hex(0x6a6f86);
    for i in -3..=3 {
        let y = 0.27 * f64::from(i);
        let x = (0.94 - y * y).max(0.0);
        let x = x.sqrt();
        for line in [[(-x, y), (x, y)], [(y, -x), (y, x)]] {
            fx.band(
                at.2,
                line.map(|p| (place.point(q(p.0 - 0.04, p.1)), 0.036 * k)).to_vec(),
                mesh,
                0.0,
                false,
                1.0,
            );
        }
    }
    let mut t = Tool::new(place);
    t.bar(k * -0.2, k * -1.06, k * 0.06, k * 1.06, hex(0xd5d9e6)).metal();
    fx.tool(t);
    let mut shine = Tool::new(place);
    shine.oval(q(0.42, 0.42), 0.22 * k, 0.15 * k, WHITE).flat();
    fx.tool(shine);
    place.point(q(-LONG, 0.0))
}

/// What it leaves: the waffle of its grille pressed into the page, cracks, and a loop of its cable.
fn waffle(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|m| m.age >= 0.0) else {
        return;
    };
    let r = 1.75;
    let print: Vec<P> = (0..28).map(|i| polar(m.at, TAU * f64::from(i) / 28.0, r)).collect();
    fx.press(&print, 0.6);
    fx.cracks(m.at, 3.4, 11, 1.0, 0.6, s.seed + 1);
    let mut pen = fx.paper();
    let ink = hex(0x6b4a34);
    pen.ring(m.at, r, 0.14, ink, 0.6).ring(m.at, r + 0.24, 0.07, ink, 0.35);
    for i in -3..=3 {
        let y = 0.44 * f64::from(i);
        let x = (r * r - y * y).max(0.0).sqrt() - 0.08;
        for (p, q) in [((-x, y), (x, y)), ((y, -x), (y, x))] {
            pen.line(off(m.at, 0.4, p.0, p.1), off(m.at, 0.4, q.0, q.1), 0.09, ink, 0.5);
        }
    }
}
