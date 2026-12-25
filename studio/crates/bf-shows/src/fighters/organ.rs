//! ORGAN's show ([`Show`]): its four attacks as Bar Fight's page draws them. The church at midnight, and what lives in
//! its crypt: everything it does comes up from below, through the paper.
//!
//! - Ordinary, The pipes (straight, pierces): tin pipes break up through the page one after the other, each taller than
//!   the last. The tallest comes up under the enemy, who sits on it like a cork, till the steam throws it off: toot.
//!   And somebody lives in the pipes, another one each time: a ghost, an owl, a spider that lets the ball down again.
//! - LV2, CATHEDRAL (shield): a rose window opens round each of its balls and throws its colours on the paper; a shot
//!   breaks the window. A little ghost rings the bell, and that wakes the gargoyle over the shooter's window: its neck
//!   comes out, jerk by jerk, right up to the enemy, its cheeks fill, and it spits. A last drop, and it is stone again.
//! - LV3, PULL ALL STOPS (three shots): out of three stops come three ghosts. The first says boo, and nobody minds; the
//!   second is bigger; the third gets up behind the enemy. The first one sees it too, and runs. (New.)
//! - LOW, TOCCATA (crash): the full moon rises on the page, every note the organ plays is a small bat, and the bats are
//!   one: a vampire, its cape up to its nose. Its fangs are two striped straws. It drinks the enemy, gulp by gulp, its
//!   belly is a glass and fills with what was in yours; hic; and it falls to pieces again, tipsy ones. (Boxing's bats.)

use std::f64::consts::TAU;

use bf_picture::page::strike::geom::{
    P, PI, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Given, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Stand, Strike, Tool, WHITE, Wants,
    Wear, Worn, hex, jagged, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(pipes).marks(holes).hit(Hit {
        star: 0.8,
        dust: 0.5,
        ..Hit::FULL
    }),
    // (a little ghost rings the bell to one side of the shooter's window, and that wakes the gargoyle)
    lv2: Act::new(cathedral)
        .marks(puddles)
        .hit(Hit {
            star: 0.5,
            dust: 0.0,
            jolt: 0.6,
            ..Hit::FULL.in_col(WATER)
        })
        .cold()
        .camera(Wants::Shooter((0.0, 0.6), 4.1), -4.0, -2.4),
    lv3: Act::new(pull_all_stops).hit(Hit {
        star: 0.8,
        dust: 0.2,
        ..Hit::FULL
    }),
    low: Act::new(toccata).marks(crypt).hit(Hit {
        star: 0.7,
        dust: 0.4,
        ..Hit::FULL
    }),
    wears: Some(rose),
};

/// Tin, its gilt lips, leather, and the lead between the panes.
const TIN: Col = hex(0xc4c6d8);
const TIN_LO: Col = hex(0x74768e);
const GILT: Col = hex(0xf2c23c);
const CRIMSON: Col = hex(0xc42850);
const CRIMSON_LO: Col = hex(0x641430);
const LEAD: Col = hex(0x1c0a18);
const STONE: Col = hex(0xd8d0c4);
/// The four glasses of its windows.
const GLASS: [Col; 4] = [hex(0xe0305c), hex(0x2f6ae0), hex(0xf6bc34), hex(0x2fae72)];
/// What a gargoyle is full of; the pale stone it is of, and its horns.
const WATER: Col = hex(0x4fc3f2);
const WATER_LO: Col = hex(0x1f78c8);
const PALE: Col = hex(0xefe8dc);
const PALE_LO: Col = hex(0xa79fae);
const HORN: Col = hex(0xc9ae84);

// ---- One organ pipe, coming up through the page

/// A pipe: where it breaks through, how tall and wide it is when it is all out, how much of it is out (0 to 1), how it
/// leans, and how high it is drawn.
struct Pipe {
    foot: P,
    tall: f64,
    wide: f64,
    out: f64,
    lean: f64,
    h: f64,
}

/// The torn edge of the hole a pipe `wide` wide comes through.
fn torn(foot: P, wide: f64, seed: u64) -> Vec<P> {
    jagged((0.0, 0.0), 1.0, 9, 0.72, 0.25, 0.3, seed)
        .iter()
        .map(|p| (foot.0 + 0.86 * wide * p.0, foot.1 + 0.42 * wide * p.1))
        .collect()
}

fn pipe(fx: &mut Fx, p: &Pipe) {
    if p.out <= 0.02 {
        return;
    }
    let (w, top) = (0.5 * p.wide, p.tall * p.out);
    // (what has not come out yet is under the paper)
    let y = |down: f64| (top - down).max(0.0);
    let mut t = Tool::new(Place::facing(up(p.foot, p.h), p.lean));
    let lip = 0.30 * w;
    t.slab(&[(-w, 0.0), (w, 0.0), (w, top), (-w, top)], TIN).metal();
    t.slab(
        &[(-0.62 * w, 0.0), (-0.34 * w, 0.0), (-0.34 * w, top), (-0.62 * w, top)],
        WHITE,
    )
    .flat();
    t.slab(
        &[(0.62 * w, 0.0), (0.96 * w, 0.0), (0.96 * w, top), (0.62 * w, top)],
        TIN_LO,
    )
    .flat();
    // the gilt band, and its mouth: a pointed arch with a gilt lip
    if y(0.26) > 0.0 {
        t.bar(-1.02 * w, y(0.42), 1.02 * w, y(0.24), GILT).flat();
    }
    let arch = |k: f64, lo: f64, hi: f64| {
        [
            (-k * w, y(lo)),
            (k * w, y(lo)),
            (k * w, y(0.5 * (lo + hi))),
            (0.0, y(hi)),
            (-k * w, y(0.5 * (lo + hi))),
        ]
    };
    let mouth = 0.52 * p.tall;
    if y(mouth) > 0.0 {
        t.slab(&arch(0.66, mouth + 0.62 * p.wide, mouth), GILT).flat();
        t.slab(&arch(0.44, mouth + 0.55 * p.wide, mouth + 0.20 * p.wide), LEAD)
            .flat();
    }
    // its open top
    t.oval((0.0, top), 1.04 * w, 0.42 * w, mix(TIN, WHITE, 0.45));
    t.oval((0.0, top), 0.80 * w, 0.42 * w - lip * 0.45, LEAD).flat();
    fx.tool(t);
}

/// The steam a pipe blows, `t` seconds after: a ring of it, and a puff.
fn toot(fx: &mut Fx, at: P, k: f64, t: f64, seed: u64) {
    if !(0.0..0.75).contains(&t) {
        return;
    }
    let u = t / 0.75;
    for i in 0..3u64 {
        let way = -PI / 2.0 + 0.55 * rnd2(seed, i);
        fx.puff(
            up(
                polar(at, way, k * (0.3 + 1.5 * eo(u)) * (0.7 + 0.3 * i as f64)),
                MID + 0.6,
            ),
            0.55 * k,
            WHITE,
            0.1 + 0.9 * u,
            seed + i,
        );
    }
}

// ---- The pipes, and the ball that is a cork

/// The beat the bellows are pressed on.
const PRESSED: f64 = -1.5;
/// How tall and wide the pipe under the enemy is, and how long the ball sits on it, in beats, if nobody helps.
const TALLEST: f64 = 3.3;
const WIDEST: f64 = 1.5;
const CORKED: f64 = 1.5;

/// Who lives in its pipes: somebody else each time.
#[derive(Clone, Copy, PartialEq)]
enum Lodger {
    /// After all that noise a little ghost looks out of one of the smaller pipes.
    Ghost,
    /// An owl gets up out of the tallest, and rides down on it.
    Owl,
    /// A spider catches the ball up there and lets it down on its thread.
    Spider,
}

impl Lodger {
    /// How long the ball sits on the tallest pipe, beats: like a cork till the steam has had enough; or it goes up at once,
    /// for whoever sleeps in there wants to know who that was, or somebody waits for it up there.
    fn sits(self) -> f64 {
        match self {
            Lodger::Ghost => CORKED,
            Lodger::Owl => 0.2,
            Lodger::Spider => 0.36,
        }
    }
}

fn pipes(fx: &mut Fx, s: &Strike) {
    // two bellows draw breath, deeper on every beat, and are pressed as the first pipe breaks out
    let goes = s
        .shots
        .first()
        .map_or(PRESSED, |q| s.b - q.gone / s.beat)
        .clamp(-3.0, -0.5);
    let b = if s.b < goes {
        -4.0 + (s.b + 4.0) * (PRESSED + 4.0) / (goes + 4.0)
    } else {
        PRESSED + s.b - goes
    };
    let deep = |b: f64| 0.30 * bump(seg(b, -4.0, -3.2)) + 0.62 * bump(seg(b, -3.1, -2.2)) + eio(seg(b, -2.1, -1.65));
    let breath = deep(b) * (1.0 - eo(seg(b, PRESSED, PRESSED + 0.22)));
    let there = pop(seg(b, -4.0, -3.7)) * (1.0 - ei(seg(b, -0.9, -0.5)));
    if there > 0.02 {
        for side in [-1.0, 1.0] {
            bellows(fx, (s.me.0 + 2.05 * side, s.me.1 + 0.15), side, there, breath);
        }
    }
    let leaves = (b - PRESSED) * s.beat;
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.10 * breath - 0.10 * bump(leaves / 0.30),
            off: (0.0, 0.05 * ring(leaves, 8.0, 0.3)),
            ..Pose::REST
        },
    );
    let lodger = [Lodger::Ghost, Lodger::Owl, Lodger::Spider][s.nth % 3];
    for shot in &s.shots {
        march(fx, s, shot, lodger);
    }
    for b in &s.blows {
        // (a chord's note hits a ball that sits on its pipe already)
        match s.blows.iter().find(|q| q.i < b.i && q.ball == b.ball) {
            Some(first) => once_more(fx, s, b, first),
            None => corked(fx, s, b, lodger),
        }
    }
}

/// One more for a ball that `first` put on its pipe: the steam shoots out on both sides, and it hops.
fn once_more(fx: &mut Fx, s: &Strike, b: &Blow, first: &Blow) {
    if !b.landed() || b.popped {
        return;
    }
    let hop = bump(seg(b.age / s.beat, 0.0, 0.42));
    let pose = Pose {
        off: (0.0, -0.55 * hop),
        lift: 0.8 * hop,
        roll: 20.0 * hop * s.dir(),
        ..Pose::REST
    };
    fx.pose(b.ball, pose);
    let sits = f64::from((first.age - b.age) / s.beat < CORKED);
    let at = (b.at.0, b.at.1 - (TALLEST - 0.35) * sits);
    for side in [-1.0, 1.0] {
        toot(
            fx,
            (at.0 + 1.3 * side, at.1),
            0.7,
            b.age,
            s.seed + 90 + u64::from(side > 0.0),
        );
    }
}

/// One of the shooter's bellows beside it, blown up by `breath` (0 to 1): two boards on a hinge, the leather folded
/// between them, its nozzle toward the ball.
fn bellows(fx: &mut Fx, at: P, side: f64, k: f64, breath: f64) {
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0).scaled(k * side, k));
    let gape = 0.22 + 0.85 * breath;
    // (its hinge is on the ball's side, at x = -0.75)
    let rib = |v: f64| {
        let an = gape * (v - 0.5) * 1.5;
        ((-0.75 + 1.75 * cos(an)), 1.75 * sin(an))
    };
    t.taper(&[(-1.15, 0.0), (-0.70, 0.0)], 0.13 * k, 0.19 * k, GILT).metal();
    for i in 0..5_u32 {
        let (v0, v1) = (f64::from(i) / 5.0, (f64::from(i) + 1.0) / 5.0);
        let (p, q) = (rib(v0), rib(v1));
        let m = rib(0.5 * (v0 + v1));
        t.slab(
            &[(-0.75, 0.0), p, (m.0 - 0.22, m.1), q],
            if i.is_multiple_of(2) {
                CRIMSON
            } else {
                mix(CRIMSON, CRIMSON_LO, 0.55)
            },
        )
        .flat();
    }
    for v in [0.0, 1.0] {
        let p = rib(v);
        t.taper(
            &[(-0.75, 0.0), (p.0 + 0.22, p.1 * 1.13)],
            0.15 * k,
            0.12 * k,
            hex(0xb07a3c),
        );
    }
    fx.tool(t);
}

/// How many pipes come up along a way `len` long, and where: 0 to 1.
fn stations(len: f64) -> Vec<f64> {
    let n = ((len - 1.6) / 1.9).floor().clamp(1.0, 7.0);
    (0..n as usize).map(|i| (i as f64 + 0.75) / (n + 0.6)).collect()
}

/// The pipes along one shot's way, each on its own moment, each taller than the one before.
fn march(fx: &mut Fx, s: &Strike, shot: &Shot, lodger: Lodger) {
    let (left, flight) = (shot.gone, shot.gone - shot.age);
    if left < -0.02 {
        return;
    }
    let all = stations(shot.len);
    let haunted = (lodger == Lodger::Ghost && shot.i == 0)
        .then(|| {
            all.iter()
                .copied()
                .min_by(|a, b| (a - 0.6).abs().total_cmp(&(b - 0.6).abs()))
        })
        .flatten();
    let mut row: Vec<(f64, P)> = all.iter().map(|u| (*u, shot.at(*u).0)).collect();
    row.sort_by(|a, b| a.1.1.total_cmp(&b.1.1));
    for (u, foot) in row {
        let since = left - u * flight;
        if since < 0.0 {
            continue;
        }
        let i = s.seed + (u * 100.0) as u64;
        let lives = haunted == Some(u);
        let goes = if lives {
            s.since(3.35)
        } else {
            shot.age - (0.35 + 0.5 * u) * s.beat
        };
        let wide = lerp(0.62, 1.02, u);
        if goes < 0.4 {
            fx.hole(&torn(foot, wide * pop(since / 0.10).min(1.0), i), i);
        }
        let p = Pipe {
            foot,
            tall: lerp(1.25, 2.6, u),
            wide,
            out: pop(since / 0.16) * (1.0 - ei(goes / 0.32)),
            lean: 0.07 * ring(since, 5.0, 0.5) * if i.is_multiple_of(2) { 1.0 } else { -1.0 },
            h: LOW,
        };
        pipe(fx, &p);
        if lives {
            peeps(fx, s, (foot.0, foot.1 - p.tall * p.out), wide);
        }
        fx.dust(foot, 1.0, since / 0.5, i);
        toot(fx, (foot.0, foot.1 - p.tall * p.out), 0.75 * wide, since - 0.14, i);
        fx.scraps(up(foot, 0.5), since, 0.6, 5, 4.0, hex(0xefe3c8), i);
    }
}

/// Whoever lives in the pipe with its mouth at `mouth`: after all that noise it looks out, left, right, and goes down
/// again.
fn peeps(fx: &mut Fx, s: &Strike, mouth: P, wide: f64) {
    let out = pop(s.on(1.8, 2.1)) * (1.0 - ei(s.on(3.0, 3.2)));
    if out < 0.05 {
        return;
    }
    let k = 0.46 * wide;
    let look = -eio(s.on(2.15, 2.3)) + 2.0 * eio(s.on(2.55, 2.7)) - eio(s.on(2.85, 2.95));
    let under = 1.36 - 2.35 * out;
    let boo = Boo {
        arms: 0.0,
        mouth: 0.5 * s.on(2.7, 2.8),
        lean: 0.10 * look,
        seen: 1.0,
        look: s.dir() * look,
        cut: under,
        hangs: false,
    };
    ghost(fx, up((mouth.0, mouth.1 + under * k), LOW + 0.02), k, s.t, &boo);
}

/// The tallest pipe under a ball that was hit: it is lifted, sits on the pipe's mouth like a cork while the steam looks for
/// a way out, and is blown off.
fn corked(fx: &mut Fx, s: &Strike, b: &Blow, lodger: Lodger) {
    if !b.landed() {
        return;
    }
    let t = b.age / s.beat;
    // (the first ball hit has the lodger)
    let lodger = if b.i == 0 { lodger } else { Lodger::Ghost };
    // it goes down again: with the owl on it later, and for the spider in time
    let corked = lodger.sits();
    let sinks = match lodger {
        Lodger::Ghost => 2.2,
        Lodger::Owl => 2.8,
        Lodger::Spider => 0.95,
    };
    let rise = pop(seg(t, 0.0, 0.28)) * (1.0 - ei(seg(t, sinks, sinks + 0.5)));
    let (down, seed) = ((b.at.0, b.at.1 + 0.55), s.seed + 60 + b.ball as u64);
    let i = b.i as u64;
    if t < sinks + 0.9 {
        // (torn through the ball's mat as well: it lies over what is drawn on the paper)
        let shuts = ei(seg(t, sinks + 0.45, sinks + 0.85));
        let wide = WIDEST * pop(seg(t, 0.0, 0.15)).min(1.0) * (1.0 - shuts);
        let mut rip = Tool::new(Place::page(0.3));
        rip.slab(&torn(down, 1.24 * wide, seed), hex(0xfff6e2));
        rip.slab(&torn(down, wide, seed), LEAD).flat();
        fx.tool(rip);
    }
    let strain = seg(t, 0.35, corked.max(0.5)) * f64::from(u8::from(t < corked));
    let shake = 0.09 * strain * sin(b.age * 70.0);
    let sits = !b.popped;
    pipe(
        fx,
        &Pipe {
            foot: (down.0 + 0.5 * shake, down.1),
            tall: TALLEST,
            wide: WIDEST * (1.0 + 0.10 * strain - 0.12 * bump(seg(t, corked, corked + 0.4))),
            out: rise,
            lean: 0.4 * shake,
            h: LOW + 0.3,
        },
    );
    let mouth = (down.0, down.1 - TALLEST * rise);
    if lodger == Lodger::Owl {
        owl(fx, s, mouth, t);
    }
    if lodger == Lodger::Spider && !sits && t >= corked {
        // (nobody to let down: it comes all the same, looks at the empty mat, and goes)
        let (o, swing) = abseils(b.at.1, -TALLEST - 0.17, t);
        spider(fx, (b.at.0 + o.0, b.at.1 + o.1), swing, t, false);
    }
    if !sits {
        toot(fx, mouth, 1.7, b.age - 0.1, seed);
        return;
    }
    // where the ball is: on the mouth, then thrown off it (off an owl's head it slides sooner, and to the side)
    let (long, aside) = if lodger == Lodger::Owl { (0.9, 2.9) } else { (1.1, 0.0) };
    let flies = seg(t, corked, corked + long);
    let sit = (0.0, mouth.1 - 0.72 - b.at.1);
    let mut pose = Pose {
        off: if t < corked {
            (shake, sit.1 * pop(seg(t, 0.0, 0.28)))
        } else {
            off(
                along(sit, (0.0, 0.0), ei(flies)),
                0.0,
                aside * bump(flies) * s.dir(),
                0.0,
            )
        },
        lift: 0.5 * pop(seg(t, 0.0, 0.28)) * (1.0 - flies)
            + 4.6 * bump(flies)
            + 0.8 * bump(seg(t, corked + long, corked + long + 0.3)),
        roll: 14.0 * ring(b.age, 3.0, 0.5) + 540.0 * eo(flies) * s.dir(),
        size: 1.0 + 0.05 * strain,
        ..Pose::REST
    };
    let mut lands = corked + long;
    if lodger == Lodger::Spider && t >= corked {
        lands = LET_DOWN[3].0;
        let (off, swing) = abseils(b.at.1, -TALLEST - 0.17, t);
        pose.off = off;
        pose.lift = 0.6 * (1.0 - seg(t, lands, lands + 0.1));
        pose.roll = 360.0 * eo(seg(t, corked, LET_DOWN[0].0)) * s.dir() + 30.0 * swing;
        spider(fx, (b.at.0 + off.0, b.at.1 + off.1), swing, t, true);
    }
    fx.pose(b.ball, pose);
    // the steam finds the sides, more and more
    if (0.3..corked).contains(&t) {
        for side in [-1.0, 1.0] {
            for j in 0..3u64 {
                let u = (b.age * 3.4 + 0.33 * j as f64 + 0.15 * side).fract();
                let p = off(
                    mouth,
                    if side > 0.0 { -0.25 } else { PI + 0.25 },
                    0.7 + 1.5 * eo(u) * (0.5 + 0.5 * strain),
                    0.0,
                );
                fx.puff(
                    up(p, LOW + 0.4),
                    (0.26 + 0.44 * strain) * (0.6 + 0.4 * u),
                    WHITE,
                    0.15 + 0.85 * u,
                    seed + 3 * i + j,
                );
            }
        }
    }
    let toots = b.age - corked * s.beat;
    if lodger == Lodger::Owl {
        for side in [-1.0, 1.0] {
            toot(
                fx,
                (mouth.0 + 1.9 * side, mouth.1 + 0.6),
                0.9,
                toots,
                seed + u64::from(side > 0.0),
            );
        }
    } else {
        toot(fx, mouth, 2.0, toots, seed);
    }
    fx.shock(mouth, 2.6, seg(toots, 0.0, 0.35), WHITE);
    if (0.0..1.0).contains(&toots) {
        let u = toots;
        fx.note(
            up(
                (mouth.0 + 1.2 * s.dir() + 0.8 * u, mouth.1 - 1.0 - 2.2 * eo(u)),
                MID + 2.0,
            ),
            0.8 * pop(seg(u, 0.0, 0.15)) * (1.0 - ei(seg(u, 0.7, 1.0))),
            INK,
            0.25 * sin(u * 12.0),
        );
    }
    thud(fx, b.at, 1.7, b.age - lands * s.beat, seed + 5);
}

/// An owl's feathers, the darker ones, its face, and its eyes.
const PLUMAGE: Col = hex(0xfff0d2);
const PLUMAGE_LO: Col = hex(0xd88f3e);
const FACE: Col = hex(0xfff3dc);
const LAMP: Col = hex(0xffd23c);

/// The owl of the tallest pipe with its mouth at `mouth`, `t` beats after the blow: it was asleep in there. Up it comes, all
/// its feathers on end; it looks at us, turns its head once right round, blinks, and goes down with the pipe.
fn owl(fx: &mut Fx, s: &Strike, mouth: P, t: f64) {
    let up_at = Lodger::Owl.sits();
    let out = pop(seg(t, up_at, up_at + 0.24)) * (1.0 - ei(seg(t, 2.8, 3.1)));
    if out < 0.05 {
        return;
    }
    let wild = fade((t - up_at) * s.beat, 0.6);
    let turn = TAU * eio(seg(t, 1.5, 2.25)) * s.dir();
    let shut = [(1.25, 1.34), (2.5, 2.6)].iter().any(|q| (q.0..q.1).contains(&t));
    // (what has not come out yet is in the pipe: nothing goes under the rim of its mouth)
    let w = 0.36 * WIDEST;
    let rim = |p: P| (p.0, p.1.max(-0.40 * w * (1.0 - (p.0 / w) * (p.0 / w)).max(0.0).sqrt()));
    let neck = lerp(-1.7, 0.75, out);
    let c = (0.0, neck + 0.55);
    let r = 0.80 + 0.10 * wild;
    let mut tool = Tool::new(Place::facing(up(mouth, LOW + 0.34), 0.05 * sin(3.0 * turn)).scaled(1.32, 1.32));
    // its wings, thrown open with the fright, and folded again
    let spread = pop(seg(t, up_at + 0.04, up_at + 0.3)) * (1.0 - eio(seg(t, 1.0, 1.3)));
    if spread > 0.05 {
        let flap = 0.35 * sin(s.t * 24.0) * wild + 0.2;
        for side in [-1.0, 1.0] {
            let to = |(x, y): P| (side * (0.7 * w + x * spread), 0.35 + y + flap * x * 0.5);
            let wing = [
                (0.0, 0.3),
                (0.9, 0.62),
                (2.2, 0.55),
                (2.5, 0.2),
                (2.15, 0.12),
                (2.3, -0.2),
                (1.85, -0.18),
                (1.85, -0.52),
                (1.35, -0.38),
                (1.2, -0.72),
                (0.7, -0.5),
                (0.0, -0.45),
            ];
            tool.slab(&wing.map(to), PLUMAGE);
            for (p, q) in [
                ((0.5, 0.18), (2.0, 0.34)),
                ((0.5, -0.08), (1.75, 0.0)),
                ((0.4, -0.3), (1.2, -0.3)),
            ] {
                tool.rod(to(p), to(q), 0.075, PLUMAGE_LO).flat();
            }
        }
    }
    let body = [
        (-0.96 * w, -0.4),
        (-1.12 * w, 0.3),
        (-0.8 * w, neck.max(0.0)),
        (0.8 * w, neck.max(0.0)),
        (1.12 * w, 0.3),
        (0.96 * w, -0.4),
    ];
    tool.slab(&smooth(&body, 3).into_iter().map(rim).collect::<Vec<P>>(), PLUMAGE);
    for (x, y) in [(-0.3, 0.42), (0.0, 0.30), (0.3, 0.42), (-0.15, 0.10), (0.15, 0.10)] {
        if y < neck {
            tool.taper(
                &[(x - 0.09, y + 0.05), (x, y - 0.05), (x + 0.09, y + 0.05)],
                0.05,
                0.05,
                PLUMAGE_LO,
            )
            .flat();
        }
    }
    // its head: feathers on end all round, two tufts
    let n = 26;
    let head: Vec<P> = (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            let spike = if i % 2 == 0 { 0.06 + 0.42 * wild } else { 0.0 };
            (c.0 + 1.06 * (r + spike) * cos(a), c.1 + 0.88 * (r + spike) * sin(a))
        })
        .collect();
    for side in [-1.0, 1.0] {
        let tuft = [
            (c.0 + 0.30 * side, c.1 + 0.55),
            (c.0 + 0.98 * side, c.1 + 1.12 + 0.2 * wild),
            (c.0 + 0.86 * side, c.1 + 0.2),
        ];
        tool.slab(&tuft.map(rim), PLUMAGE_LO);
    }
    tool.slab(&head.into_iter().map(rim).collect::<Vec<P>>(), PLUMAGE);
    if out > 0.6 {
        // what of its face one sees as it turns
        let (x0, sees) = (0.62 * sin(turn), cos(turn));
        if sees > 0.1 {
            for side in [-1.0, 1.0] {
                let x = c.0 + x0 + 0.36 * side * sees;
                let wide = 0.40 * sees;
                tool.oval((x, c.1 + 0.02), wide, 0.44, FACE).flat();
                if shut {
                    tool.taper(
                        &[
                            (x - 0.8 * wide, c.1 + 0.08),
                            (x, c.1 - 0.04),
                            (x + 0.8 * wide, c.1 + 0.08),
                        ],
                        0.06,
                        0.06,
                        INK,
                    )
                    .flat();
                } else {
                    tool.oval((x, c.1 + 0.06), 0.74 * wide, 0.30, LAMP).flat();
                    tool.oval((x, c.1 + 0.06), 0.42 * wide, 0.18, INK).flat();
                }
            }
            tool.slab(
                &[
                    (c.0 + x0 - 0.12, c.1 - 0.10),
                    (c.0 + x0 + 0.12, c.1 - 0.10),
                    (c.0 + x0, c.1 - 0.42),
                ],
                hex(0xf28a2a),
            )
            .flat();
        } else {
            for (x, y) in [
                (-0.3, 0.2),
                (0.1, 0.35),
                (0.4, 0.1),
                (-0.1, -0.1),
                (0.25, -0.3),
                (-0.42, -0.25),
            ] {
                tool.dot((c.0 + x, c.1 + y), 0.08, PLUMAGE_LO).flat();
            }
        }
    }
    fx.tool(tool);
}

/// The beats the spider lets the ball down on, a jerk each, and how far it is down after it: from up there to its mat.
const LET_DOWN: [(f64, f64); 4] = [(0.85, 0.0), (1.25, 0.32), (1.75, 0.66), (2.25, 1.0)];

/// Where the ball is whose place is `y` balls down the page, from its place, `t` beats after the blow: it is blown from
/// `from` up as high as the page goes, and comes down on the thread. And how it swings (-1 to 1).
fn abseils(y: f64, from: f64, t: f64) -> (P, f64) {
    let high = (-7.5_f64).max(-y - 0.6).min(from);
    if t < LET_DOWN[0].0 {
        return (
            (0.0, lerp(from, high, eo(seg(t, Lodger::Spider.sits(), LET_DOWN[0].0)))),
            0.0,
        );
    }
    let mut down = 0.0;
    for q in LET_DOWN.windows(2) {
        down = lerp(down, q[1].1, eio(seg(t, q[0].0 + 0.03, q[1].0)));
    }
    let swing = sin(TAU * (t - LET_DOWN[0].0)) * (1.0 - seg(t, 1.8, LET_DOWN[3].0));
    ((0.55 * swing * (1.0 - 0.5 * down), lerp(high, 0.0, down)), swing)
}

/// A spider's fur, and what shines on it.
const FUR: Col = hex(0x7a50bc);
const FUR_HI: Col = hex(0xd2b8ff);

/// The spider that has the ball at `ball` by the head, `t` beats after the blow: it came down on its thread to meet it, lets
/// it down on its mat, looks at us, and is hauled up again. (`has` is whether there is a ball at all.)
fn spider(fx: &mut Fx, ball: P, swing: f64, t: f64, has: bool) {
    let meets = 1.0 - eo(seg(t, Lodger::Spider.sits(), LET_DOWN[0].0));
    let leaves = ei(seg(t, 2.95, 3.5));
    if leaves >= 1.0 {
        return;
    }
    let at = (ball.0 + 0.1 * swing, ball.1 - 1.72 - 9.0 * meets - 16.0 * leaves);
    // the thread
    let mut thread = Tool::new(Place::page(MID + 0.8));
    thread.rod((at.0, at.1 - 0.5), (at.0 - 0.3 * swing, at.1 - 26.0), 0.07, WHITE);
    fx.tool(thread);
    let holds = seg(t, LET_DOWN[0].0 - 0.08, LET_DOWN[0].0) * (1.0 - seg(t, 2.4, 2.6)) * f64::from(has);
    let paddles = 1.0 - holds;
    let mut tool = Tool::new(Place::facing(up(at, MID + 0.9), 0.12 * swing).scaled(1.25, 1.25));
    // eight legs with high knees: two pairs round the ball (or paddling for it), two pairs spread
    let knees = [(0.85, -0.12), (1.30, 0.12), (1.50, 0.78), (1.08, 1.38)];
    let free = [(0.95, -1.15), (1.80, -0.80), (2.40, -0.12), (1.98, 0.80)];
    let hold = [(0.62, -1.02), (1.10, -1.55), free[2], free[3]];
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let beats = 0.16 * paddles * sin(TAU * (3.0 * t + 0.25 * i as f64));
            let foot = along(free[i], hold[i], holds);
            let leg = [
                (0.35, 0.12 * i as f64),
                (knees[i].0, knees[i].1 + 0.5 * beats),
                (foot.0, foot.1 + beats),
            ];
            tool.taper(&leg.map(|p| (side * p.0, p.1)), 0.12, 0.07, FUR);
        }
    }
    // (head down, as they hang)
    tool.oval((0.0, 0.42), 0.66, 0.60, FUR);
    tool.oval((-0.2, 0.62), 0.24, 0.16, FUR_HI).flat();
    tool.oval((0.0, -0.22), 0.48, 0.40, FUR);
    // two eyes as big as lamps, on the ball as long as it has it, then on us
    let looks = if t < LET_DOWN[3].0 { -0.08 } else { 0.0 };
    let shut = (2.62..2.72).contains(&t);
    for side in [-1.0, 1.0] {
        let e = (0.23 * side, -0.20);
        if shut {
            tool.taper(&[(e.0 - 0.14, e.1), (e.0 + 0.14, e.1)], 0.06, 0.06, LAMP)
                .flat();
        } else {
            tool.dot(e, 0.21, LAMP).flat();
            tool.dot((e.0, e.1 + looks), 0.10, INK).flat();
        }
    }
    fx.tool(tool);
}

/// What is left of the holes: torn stars, folded down again.
fn holes(fx: &mut Fx, s: &Strike) {
    let mut all: Vec<(P, f64)> = Vec::new();
    for shot in &s.shots {
        all.extend(stations(shot.len).iter().map(|u| (shot.at(*u).0, lerp(0.62, 1.02, *u))));
    }
    all.extend(s.blows.iter().map(|b| ((b.at.0, b.at.1 + 0.55), WIDEST)));
    let mut pen = fx.stain();
    for (i, (foot, wide)) in all.iter().enumerate() {
        let edge = torn(*foot, *wide, s.seed + i as u64);
        pen.poly(&edge, hex(0x6a5644), 0.35);
        for p in edge.iter().step_by(2) {
            pen.line(*foot, *p, 0.07, hex(0x3a2a20), 0.7);
        }
    }
}

// ---- CATHEDRAL: a rose window round each of its balls

/// A window's petals, and how far out its parts lie.
const PETALS: usize = 12;
const ROSE: (f64, f64, f64) = (1.30, 2.06, 2.36);

fn cathedral(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    for g in s.given.iter().filter(|g| g.what == Wear::Shield && g.age < 0.0) {
        opening(fx, s, g);
    }
    ringer(fx, s);
    gargoyle(fx, s);
}

/// The beats its neck comes on, a jerk each, and how far out it is after each; the beats its cheeks fill on.
const CREAKS: [(f64, f64); 4] = [(-2.5, 0.22), (-2.0, 0.52), (-1.5, 0.82), (-1.25, 1.0)];
const FILLS: [(f64, f64); 3] = [(-1.5, 0.35), (-1.0, 0.7), (-0.5, 1.0)];
/// From when to when it spits, in beats, and by when it has nothing left.
const SPITS: f64 = -0.13;
const EMPTY: f64 = 2.0;
/// How far its lips are from the middle of its head, in balls.
const LIPS: f64 = 1.62;

/// What the stairs `steps` (a beat, and what it is from then on) come to at the beat `b`, each taken with a jerk.
fn jerks(b: f64, from: f64, steps: &[(f64, f64)]) -> f64 {
    steps
        .iter()
        .fold(from, |v, &(at, to)| lerp(v, to, pop(seg(b, at, at + 0.22))))
}

/// Where the gargoyle's head comes to a halt before the one it is going to spit at, whose middle is `aim`: on the way to
/// it, near enough to look it in the eye, and before nobody else.
fn face_to_face(s: &Strike, aim: P) -> P {
    let far = dist(s.me, aim);
    let way = angle(s.me, aim);
    let nearest = ROSE.2 + 0.9;
    let mut best = (f64::INFINITY, polar(s.me, way, (far - 4.9).max(nearest)));
    for i in 0..=8 {
        for side in [0.0, 1.0, -1.0, 2.0, -2.0] {
            let on = (far - 4.3 - 0.3 * f64::from(i)).max(nearest);
            let p = off(s.me, way, on, side);
            let mut costs = (dist(p, aim) - 4.9).abs() + 0.5 * side.abs();
            for q in s.mates.iter().chain(&s.foes) {
                if dist(q.at, aim) > 0.5 {
                    costs += 4.0 * (3.3 - dist(p, q.at)).max(0.0);
                }
            }
            if costs < best.0 {
                best = (costs, p);
            }
        }
    }
    best.1
}

/// The gargoyle: it pushes out of the stone of the shooter's window, longer and longer, right up to the enemy's nose;
/// its cheeks fill, rounder and rounder; it spits. Then a drop hangs on its lip, and it sees that we are looking.
fn gargoyle(fx: &mut Fx, s: &Strike) {
    let hit = s.blows.first();
    let shot = s.shots.iter().find(|q| !q.from_hit);
    let Some(aim) = hit.map(|b| b.at).or(shot.map(|q| q.at(1.0).0)) else {
        return;
    };
    let gone = hit.is_some_and(|b| b.popped);
    let out = jerks(s.b, 0.0, &CREAKS) * (1.0 - eio(s.on(3.35, 3.9)));
    if out <= 0.01 || s.b < CREAKS[0].0 {
        return;
    }
    let head = face_to_face(s, aim);
    let way = angle(head, aim);
    let root = polar(s.me, angle(s.me, head), ROSE.2 - 0.25);
    // it leans back, and throws itself into it
    let back = 0.75 * eio(s.on(-0.45, -0.14)) * (1.0 - eo(s.on(SPITS, 0.0)));
    let throws = 0.35 * eo(s.on(SPITS, 0.0)) * (1.0 - eio(s.on(EMPTY - 0.5, EMPTY)));
    let full = jerks(s.b, 0.0, &FILLS);
    let left = 1.0 - s.on(0.0, EMPTY - 0.2);
    let cheeks = if s.b < SPITS {
        full
    } else {
        full * (0.25 + 0.75 * left) * (1.0 - s.on(EMPTY - 0.3, EMPTY))
    };
    // it gargles
    let gargles = if s.b < -0.45 {
        0.05 * full * sin(s.t * 60.0)
    } else {
        0.0
    };
    let shakes = if (SPITS..EMPTY - 0.3).contains(&s.b) {
        0.05 * left * sin(s.t * 80.0)
    } else {
        0.0
    };
    let at = along(root, head, out);
    let at = polar(at, way, throws - back + gargles + shakes);
    let at = (at.0, at.1 + 0.6 * gargles);
    // the neck, ring by ring; it swings a little with every jerk
    let bend = 0.10 * dist(root, at) * (1.0 + 0.5 * ring(s.since(-1.25), 2.0, 0.6) * f64::from(s.b > -1.25));
    let mid = along(root, at, 0.5);
    let nape = polar(at, way + PI, 0.7);
    let line: Vec<P> = bf_picture::page::strike::geom::curve(root, (mid.0, mid.1 + 1.4 * bend), nape, 18);
    neck(fx, &line);
    // it sees us
    let sees = eio(s.on(2.35, 2.6)) * (1.0 - s.on(3.3, 3.5));
    let stone = s.on(2.95, 3.05);
    let looks = if gone {
        // where did it go?
        sin(PI * 2.0 * s.on(0.5, 1.7))
    } else {
        0.0
    };
    let face = Face {
        cheeks: cheeks.clamp(0.0, 1.15),
        spits: s.on(SPITS, 0.0) * (1.0 - s.on(EMPTY - 0.25, EMPTY)),
        sees,
        stone,
        looks,
        brow: s.on(-0.55, -0.42) * (1.0 - s.on(0.0, 0.1)),
        wings: eo(s.on(-2.3, -1.6)) + 0.5 * ring(s.since(SPITS), 3.0, 0.7) * f64::from(s.b >= SPITS),
    };
    // (its jet comes from behind its lips)
    let lips = polar(at, way, LIPS);
    jet(fx, s, lips, aim, hit);
    head_of_stone(fx, up(at, MID + 0.7), way, s.dir(), &face);
    // the last drop: it hangs, it grows, plip
    let hangs = s.on(EMPTY - 0.05, 2.75);
    if hangs > 0.0 && s.b < 3.2 {
        let lip = lerp(LIPS - 0.1, 0.0, sees);
        let p = polar(at, way, lip);
        let falls = ei(s.on(2.75, 2.95));
        let y = p.1 + 0.42 + 0.35 * hangs + 2.0 * falls;
        if falls < 1.0 {
            drop_of(fx, up((p.0, y), MID + 1.0), 0.18 + 0.20 * hangs);
        }
        let ground = (p.0, p.1 + 2.7);
        fx.shock(ground, 1.1, seg(s.since(2.95), 0.0, 0.3), WATER);
        fx.splash(up(ground, 0.3), None, s.since(2.95), 0.4, 5, 3.0, WATER, s.seed + 9);
    }
}

/// A drop hanging: round below, a point above.
fn drop_of(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(r, r));
    t.slab(&[(-0.75, 0.5), (0.0, 2.0), (0.75, 0.5)], WATER).flat();
    t.dot((0.0, 0.0), r, WATER);
    t.oval((-0.35, 0.25), 0.25, 0.35, WHITE).flat();
    fx.tool(t);
}

/// Its neck along `line`: rings of pale stone, a dark seam between each two, a comb of small spikes along its back.
fn neck(fx: &mut Fx, line: &[P]) {
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 0.3 {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.5));
    let n = (long / 0.62).ceil().max(1.0) as usize;
    let at = |u: f64| bf_picture::page::strike::geom::along_path(line, u);
    // the spikes first: they stand up behind it
    for i in 0..n {
        let (p, a) = at((i as f64 + 0.5) / n as f64);
        let a = if cos(a) >= 0.0 { a } else { a + PI };
        let up_ = |on: f64, high: f64| off(p, a, on, -high);
        t.slab(&[up_(-0.26, 0.4), up_(0.0, 1.0), up_(0.26, 0.4)], HORN);
    }
    let wide = |u: f64| lerp(0.72, 0.5, u);
    t.taper(line, wide(0.0), wide(1.0), PALE);
    for i in 1..n {
        let u = i as f64 / n as f64;
        let (p, a) = at(u);
        let r = wide(u) * 0.96;
        t.taper(
            &[off(p, a, -0.10, -r), off(p, a, 0.10, 0.0), off(p, a, -0.10, r)],
            0.05,
            0.05,
            PALE_LO,
        )
        .flat();
    }
    fx.tool(t);
}

/// How the gargoyle looks: how full its cheeks are, how far its mouth is open to spit, how far it has turned to us, how
/// much of stone its eyes are, to which side it looks (-1 to 1), how high its brow is, how far its wings are out.
struct Face {
    cheeks: f64,
    spits: f64,
    sees: f64,
    stone: f64,
    looks: f64,
    brow: f64,
    wings: f64,
}

/// Its head, its middle at `at`, looking along `way`: ram's horns, a bad temper, and two wings behind it.
fn head_of_stone(fx: &mut Fx, at: P3, way: f64, dir: f64, f: &Face) {
    let tilt = if dir > 0.0 { way } else { way - PI };
    let tilt = (tilt + PI).rem_euclid(TAU) - PI;
    let roll = tilt * (1.0 - f.sees);
    let mut t = Tool::new(Place::facing(at, roll).scaled(dir, 1.0));
    // the wings: a bone, three fingers, the skin between them
    for (far, col, bone) in [
        (true, PALE_LO, mix(PALE_LO, INK, 0.25)),
        (false, mix(PALE, PALE_LO, 0.45), PALE_LO),
    ] {
        let k = f.wings.max(0.05) * if far { 0.85 } else { 1.0 };
        let o = if far { (-0.5, 0.45) } else { (-1.05, 0.25) };
        let q = |x: f64, y: f64| (o.0 + x * k, o.1 + y * k);
        let (elbow, a, b, c) = (q(-0.55, 1.5), q(-1.5, 2.15), q(-2.35, 1.05), q(-2.05, 0.05));
        let skin = [o, elbow, a, q(-1.65, 1.35), b, q(-1.65, 0.55), c, q(-0.95, 0.12)];
        t.slab(&skin, col);
        for tip in [a, b, c] {
            t.taper(&[elbow, tip], 0.09, 0.05, bone).flat();
        }
        t.taper(&[o, elbow], 0.15, 0.11, bone);
    }
    // the skull
    t.oval((-0.05, 0.12), 1.12, 1.0, PALE);
    // ram's horns: back, down and forward again
    for (x, col) in [(0.42, mix(HORN, INK, 0.2)), (-0.42, HORN)] {
        let x = lerp(x, x * 1.9, f.sees);
        let turns = if x < 0.0 || f.sees < 0.5 { -1.0 } else { 1.0 };
        let curl: Vec<P> = (0..=14)
            .map(|i| f64::from(i) / 14.0)
            .map(|u| {
                let a = 0.4 * PI + 1.55 * PI * u;
                let r = lerp(0.82, 0.34, u);
                let c = (x + turns * 0.62, 0.72);
                (c.0 - turns * r * cos(a), c.1 + r * sin(a))
            })
            .collect();
        t.taper(&curl, 0.30, 0.10, col);
        for i in [3, 6, 9] {
            let (p, q) = (curl[i], curl[i + 1]);
            let a = angle(p, q) + PI / 2.0;
            let r = lerp(0.25, 0.12, i as f64 / 14.0);
            t.taper(&[polar(p, a, r), polar(p, a, -r)], 0.045, 0.045, mix(HORN, INK, 0.45))
                .flat();
        }
    }
    // the cheek it fills, and the far one
    let r = lerp(0.42, 1.02, f.cheeks);
    let near = lerp(0.62, -0.62, f.sees);
    if f.sees > 0.05 {
        t.oval((0.62, -0.34), 0.46, 0.44, PALE);
    }
    t.oval((near, -0.34 - 0.10 * f.cheeks), r * 1.02, r, PALE);
    if f.cheeks > 0.35 {
        t.oval((near - 0.3 * r, -0.05 + 0.25 * f.cheeks), 0.26 * r, 0.16 * r, WHITE)
            .flat();
    }
    // the lips: pursed, then a round spout
    let m = (
        lerp(1.12 + 0.34 * f.cheeks.max(f.spits), 0.0, f.sees),
        lerp(-0.30, -0.52, f.sees),
    );
    if f.sees < 0.5 {
        t.oval(m, 0.30 + 0.05 * f.spits, 0.32 + 0.12 * f.spits, PALE_LO);
        t.oval((m.0 + 0.10, m.1), 0.13 + 0.10 * f.spits, 0.12 + 0.17 * f.spits, LEAD)
            .flat();
    } else {
        // nothing has happened
        t.taper(&[(m.0 - 0.42, m.1), (m.0 + 0.42, m.1)], 0.07, 0.07, LEAD)
            .flat();
    }
    for x in [-0.24, 0.24] {
        let x = m.0 - 0.12 * (1.0 - f.sees) + x * lerp(0.6, 1.3, f.sees);
        t.slab(
            &[(x - 0.10, m.1 - 0.22), (x + 0.10, m.1 - 0.22), (x, m.1 + 0.16)],
            WHITE,
        )
        .flat();
    }
    // its eyes, yellow under two heavy brows; of stone, they are empty
    let glass = mix(hex(0xffe23a), PALE, f.stone);
    for (i, x) in [lerp(0.08, -0.42, f.sees), lerp(0.72, 0.42, f.sees)]
        .into_iter()
        .enumerate()
    {
        let y = 0.46;
        t.oval((x, y), 0.29, 0.30, LEAD).flat();
        t.oval((x, y), 0.23, 0.24, glass).flat();
        if f.stone < 0.5 {
            let look = 0.10 * (1.0 - f.sees) + 0.13 * f.looks;
            t.oval((x + look, y - 0.02), 0.08, 0.15, LEAD).flat();
        }
        let s = if i == 0 { 1.0 } else { -1.0 };
        let calm = f.sees.max(f.looks.abs());
        let high = 0.24 * f.brow * f64::from(u8::from(i == 1)) + 0.18 * calm;
        let (inner, outer) = (lerp(0.62, 0.76, calm) + high, lerp(0.92, 0.80, calm) + high);
        t.taper(&[(x - 0.36 * s, outer), (x + 0.34 * s, inner)], 0.14, 0.12, PALE_LO);
    }
    fx.tool(t);
}

/// The jet from its lips at `lips` to the enemy at `aim`: on it at the one, hard as a fire hose's; and as it has nothing
/// left, it falls shorter and shorter. What it hits goes round and round, and the splash reaches the next one.
fn jet(fx: &mut Fx, s: &Strike, lips: P, aim: P, hit: Option<&Blow>) {
    let way = angle(lips, aim);
    let rim = if hit.is_some_and(|b| b.shielded) { 1.8 } else { 0.92 };
    let gone = hit.is_some_and(|b| b.popped);
    let full = (dist(lips, aim) - if gone && s.b > 0.1 { -0.6 } else { rim }).max(0.3);
    let reach = full * s.on(SPITS, 0.0) * (1.0 - 0.86 * ei(s.on(EMPTY - 0.7, EMPTY - 0.1)));
    let k = 1.0 - eio(s.on(EMPTY - 0.35, EMPTY));
    if s.b > SPITS && k > 0.02 {
        let droop = 0.9 * s.on(EMPTY - 0.7, EMPTY - 0.1);
        let wide = lerp(1.0, 0.5, s.on(0.3, EMPTY - 0.5)) * k;
        let line = |w0: f64, w1: f64, side: f64| -> Vec<(P, f64)> {
            (0..=8)
                .map(|i| f64::from(i) / 8.0)
                .map(|u| {
                    let p = off(lips, way, reach * u, side * lerp(0.5, 1.0, u));
                    (
                        (p.0, p.1 + droop * u * u),
                        lerp(w0, w1, u) * (1.0 + 0.07 * sin(s.t * 50.0 - 9.0 * u)),
                    )
                })
                .collect()
        };
        fx.band(MID + 0.5, line(0.30 * wide, 0.74 * wide, 0.0), WATER, 0.0, true, 1.0);
        fx.band(
            MID + 0.52,
            line(0.10 * wide, 0.22 * wide, 0.42 * wide),
            WATER_LO,
            0.0,
            false,
            0.8,
        );
        fx.band(
            MID + 0.54,
            line(0.11 * wide, 0.27 * wide, -0.16 * wide),
            WHITE,
            0.0,
            false,
            0.95,
        );
        // drops that fly beside it
        for i in 0..4u64 {
            let u = (s.t * 2.6 + rnd(s.seed, 400 + i)).fract();
            let side = 0.62 + 0.75 * u + 0.3 * rnd(s.seed, 410 + i);
            let p = off(lips, way, reach * u, side * wide * if i % 2 == 0 { 1.0 } else { -1.0 });
            let mut t = Tool::new(Place::page(MID + 0.8));
            t.dot((p.0, p.1 + droop * u * u), 0.13 + 0.05 * rnd(s.seed, 420 + i), WATER);
            fx.tool(t);
        }
        // where it falls short it splashes on the paper
        if s.b > EMPTY - 0.7 {
            let end = off(lips, way, reach, 0.0);
            fx.splash(
                up((end.0, end.1 + droop), 0.4),
                Some(PI / 2.0),
                (s.t * 2.0).fract() * 0.4,
                0.4,
                5,
                3.0,
                WATER,
                s.seed,
            );
        }
    }
    for b in &s.blows {
        soaked(fx, s, b, if b.i == 0 { way } else { b.way });
    }
    // it glances off, a second jet, and has the next one by the ear
    for shot in s.shots.iter().filter(|q| q.from_hit && q.gone > 0.0) {
        let dries = seg(shot.age, 0.25 * s.beat, 0.7 * s.beat);
        let head = shot.at(ei(seg(shot.u, 0.35, 1.0)));
        if shot.u < 0.35 || dries >= 1.0 {
            continue;
        }
        let n = 7;
        let body: Vec<(P, f64)> = (0..=n)
            .map(|i| f64::from(i) / f64::from(n))
            .map(|u| {
                let far = lerp(
                    ei(seg(shot.u, 0.35, 1.0)) * u,
                    lerp(u, 1.0, dries),
                    seg(shot.age, 0.0, 0.01),
                );
                let q = shot.at(far).0;
                ((q.0, q.1 - 0.7 * bump(far)), lerp(0.20, 0.46, u) * (1.0 - 0.7 * dries))
            })
            .collect();
        let thin = |k: f64| body.iter().map(|(p, w)| (*p, w * k)).collect::<Vec<_>>();
        fx.band(MID + 0.5, body.clone(), WATER, 0.0, true, 1.0);
        fx.band(MID + 0.52, thin(0.36), WHITE, 0.0, false, 0.95);
        if shot.flies() {
            fx.streaks(up(head.0, MID + 0.6), head.1, 1.2, 0.8, WHITE, 0.6);
        }
    }
}

/// A ball the water hits, from the angle `way`: a crown of it bursts off it, it goes round itself as long as the jet
/// lasts, and it drips.
fn soaked(fx: &mut Fx, s: &Strike, b: &Blow, way: f64) {
    if !b.landed() || b.above {
        return;
    }
    let first = b.i == 0;
    let rim = polar(b.at, way + PI, if b.shielded { 1.7 } else { 0.8 });
    let n = s.seed + 50 + b.i as u64;
    // (under the ball, that one sees who has it)
    let c = polar(b.at, way, 0.25);
    fx.crown(
        up(c, LOW + 0.4),
        if first { 3.0 } else { 2.3 },
        seg(b.now, 0.0, 0.46),
        WATER,
        n,
    );
    // it goes on splashing off it on every sixteenth
    let more = if first { 6 } else { 1 };
    for i in 0..more {
        let t = b.now - 0.25 * s.beat * f64::from(i);
        let side = if i % 2 == 0 { 0.9 } else { -0.9 };
        fx.splash(up(rim, MID), Some(way + side), t, 0.5, 7, 7.0, WATER, n + 7 * i as u64);
    }
    if b.shielded || b.popped {
        return;
    }
    let held = if first { EMPTY - 0.5 } else { 0.4 };
    let u = seg(b.age, 0.0, held * s.beat);
    let turns = if first { 900.0 } else { 360.0 };
    fx.pose(
        b.ball,
        Pose {
            off: polar(
                (0.0, 0.0),
                way,
                if first { 0.55 } else { 0.3 } * eo(seg(b.age, 0.0, 0.1)) * (1.0 - eio(seg(u, 0.75, 1.0))),
            ),
            roll: turns * eo(u) * s.dir(),
            squash: -0.12 * (1.0 - u),
            way,
            ..Pose::REST
        },
    );
}

/// What stays: a puddle under each of them, with the colours of the window in it.
fn puddles(fx: &mut Fx, s: &Strike) {
    for b in s.blows.iter().filter(|b| b.landed() && !b.above) {
        let n = s.seed + 90 + b.i as u64;
        let r = if b.i == 0 { 2.5 } else { 1.7 };
        let c = polar(b.at, b.way, 0.5);
        let k = eo(seg(b.age, 0.0, 0.9));
        fx.soak(c, r * k, hex(0x8fc8e8), 0.62, n);
        let mut pen = fx.stain();
        for (i, col) in GLASS.into_iter().enumerate() {
            let a = TAU * (i as f64 + 0.3 * rnd(n, 3)) / 4.0 + 0.5;
            let p = polar(c, a, 0.62 * r * k);
            pen.oval(p, 0.44 * r * k, 0.17 * r * k, a + PI / 2.0, mix(col, WHITE, 0.25), 0.55);
        }
    }
}

/// When the bell-ringer hangs on its rope, in beats, and how far up the rope takes it after each, in balls: the last time
/// it does not bring it back.
const TOLLS: [(f64, f64); 3] = [(-3.5, 1.2), (-3.0, 1.9), (-2.5, 13.0)];
/// Half its width, and how much room it wants, in balls.
const RINGER: (f64, f64) = (0.66, 2.1);

/// The bell-ringer: a little ghost gets up out of the paper beside the window and hangs with all its weight on a rope
/// that comes from somewhere up there. It goes down, and then the rope goes up, and the ghost with it, higher each time.
fn ringer(fx: &mut Fx, s: &Strike) {
    let comes = pop(s.on(-4.0, -3.7));
    if comes < 0.05 || s.b > -1.4 {
        return;
    }
    // beside the window, where nobody stands and the page goes on
    let free = |c: &P| {
        let on_page = c.0 > 1.2 && c.0 < s.page.0 - 1.2 && c.1 > 3.0 && c.1 < s.page.1 - 0.3;
        let stands = |b: &Stand| dist(b.at, (c.0, c.1 - 0.8)) < RINGER.1;
        on_page && !s.mates.iter().chain(&s.foes).any(stands)
    };
    let near = -s.dir() * 3.3;
    let spots = [(near, 1.6), (-near, 1.6), (0.0, 3.9), (near, -1.6), (-near, -1.6)];
    let Some(c) = spots.map(|(x, y)| (s.me.0 + x, s.me.1 + y)).into_iter().find(free) else {
        return;
    };
    let k = RINGER.0;
    let mut high = 0.0;
    for (i, (toll, takes)) in TOLLS.into_iter().enumerate() {
        let t = s.b - toll;
        // it lets itself fall into the rope, and off it goes
        high -= 0.22 * bump(seg(t, -0.08, 0.08));
        high += if i + 1 < TOLLS.len() {
            takes * bump(seg(t, 0.06, 0.46))
        } else {
            takes * ei(seg(t, 0.12, 0.95))
        };
        fx.shock(c, 2.2, seg(t, 0.0, 0.5), STONE);
        if i > 0 {
            fx.dust(c, 1.1, (t + 0.06) * s.beat / 0.5, s.seed + 30 + i as u64);
        }
    }
    let under = 1.36 - 2.65 * comes;
    let flies = seg(high, 0.1, 1.2);
    let h = LOW + 0.3 + 0.30 * high.max(0.0);
    let mid = (c.0, c.1 + under * k - high);
    let boo = Boo {
        arms: 0.0,
        mouth: 0.9 * flies,
        lean: 0.16 * flies * sin(2.0 * PI * s.b),
        seen: 1.0,
        look: 0.0,
        cut: under,
        hangs: true,
    };
    // the rope with its woollen grip, over the hands
    let falls = eo(s.on(-3.95, -3.7));
    let end = (mid.0, mid.1 - 1.5 * k - 12.0 * (1.0 - falls));
    let mut rope = Tool::new(Place::page(h - 0.02));
    rope.rod(end, (end.0, end.1 - 16.0), 0.09, STONE);
    for (i, col) in [CRIMSON, WHITE, GLASS[1], WHITE].into_iter().enumerate() {
        let y = end.1 - 0.62 - 0.40 * i as f64;
        rope.rod((end.0, y), (end.0, y - 0.32), 0.21, col);
    }
    fx.tool(rope);
    ghost(fx, up(mid, h), k, s.t, &boo);
}

/// A petal's pane: the way it lies, `grow` of its length, `g` in from its lead.
fn pane(i: usize, grow: f64, g: f64) -> Vec<P> {
    let mid = TAU * i as f64 / PETALS as f64 - PI / 2.0;
    let half = PI / PETALS as f64;
    let (r0, r1) = (ROSE.0 + g, lerp(ROSE.0 + g, ROSE.1 - g, grow));
    let mut pts = vec![
        polar((0.0, 0.0), mid - half + g / r0, r0),
        polar((0.0, 0.0), mid + half - g / r0, r0),
        polar((0.0, 0.0), mid + half - g / r1.max(0.5), lerp(r0, r1, 0.72)),
    ];
    for j in 0..=4 {
        let v = f64::from(j) / 4.0;
        pts.push(polar(
            (0.0, 0.0),
            mid + (half - g / r1.max(0.5)) * (1.0 - 2.0 * v) * 0.8,
            lerp(lerp(r0, r1, 0.72), r1, sin(PI * v).max(0.0).sqrt()),
        ));
    }
    pts.push(polar((0.0, 0.0), mid - half + g / r1.max(0.5), lerp(r0, r1, 0.72)));
    pts
}

/// The window round the ball at `at`: its stone ring `k` of its size, its panes as far as `lit` (0 to 12) filled, `hot`
/// white, `turned` round. It lies in the paper, and the ball's mat, which shows its HP, lies on it.
fn window(fx: &mut Fx, at: P, k: f64, lit: f64, hot: f64, turned: f64) {
    let o = (0.0, 0.0);
    let on = |p: P| polar(at, angle(o, p) + turned, k * dist(o, p));
    let mut pen = fx.paper();
    pen.disc(at, k * (ROSE.2 + 0.07), INK, 1.0);
    pen.disc(at, k * ROSE.2, STONE, 1.0);
    pen.disc(at, k * (ROSE.2 - 0.17), LEAD, 1.0);
    for i in 0..PETALS {
        let full = (lit - i as f64).clamp(0.0, 1.0);
        let col = GLASS[i % 4];
        if full > 0.0 {
            let outer: Vec<P> = pane(i, full, 0.05).into_iter().map(on).collect();
            let inner: Vec<P> = pane(i, 0.62 * full, 0.13).into_iter().map(on).collect();
            pen.poly(&outer, mix(col, WHITE, hot), 1.0);
            pen.poly(&inner, mix(col, WHITE, 0.38 + 0.6 * hot), 1.0);
        }
        let an = TAU * (i as f64 + 0.5) / PETALS as f64 - PI / 2.0;
        let gem = mix(GLASS[(i + 2) % 4], WHITE, 0.35 + 0.5 * hot);
        pen.disc(on(polar(o, an, ROSE.1 + 0.02)), 0.13 * k, gem, 1.0);
    }
    // the sun stands behind it: the panes shine by themselves, however dark the church is
    let mut sun = fx.light();
    for i in 0..PETALS {
        let full = (lit - i as f64).clamp(0.0, 1.0);
        if full > 0.0 {
            let outer: Vec<P> = pane(i, full, 0.07).into_iter().map(on).collect();
            let inner: Vec<P> = pane(i, 0.62 * full, 0.15).into_iter().map(on).collect();
            sun.poly(&outer, mix(GLASS[i % 4], WHITE, 0.10 + hot), 0.62);
            sun.poly(&inner, mix(GLASS[i % 4], WHITE, 0.45 + 0.5 * hot), 0.70);
        }
    }
}

/// The window's light on the paper beside it, where the sun behind it throws it: `a` strong, wandering with `t`.
fn colours(fx: &mut Fx, at: P, lit: f64, a: f64, t: f64) {
    let c = (at.0 + 3.1 + 0.35 * sin(t * 0.7), at.1 + 2.5 + 0.2 * cos(t * 0.7));
    let mut pen = fx.light();
    for i in 0..PETALS {
        let full = (lit - i as f64).clamp(0.0, 1.0);
        if full > 0.0 {
            // (a slice as wide as its petal; the whole of it wider than the window, and slanting)
            let mid = TAU * i as f64 / PETALS as f64 - PI / 2.0;
            let half = 0.92 * PI / PETALS as f64;
            let pts: Vec<P> = [
                (mid - half, 0.55),
                (mid - half, 2.35),
                (mid, 2.5),
                (mid + half, 2.35),
                (mid + half, 0.55),
            ]
            .map(|(an, r)| polar((0.0, 0.0), an, r * lerp(0.4, 1.0, full)))
            .map(|p| (c.0 + p.0 + 0.42 * p.1, c.1 + 0.88 * p.1))
            .to_vec();
            pen.poly(&pts, GLASS[i % 4], 0.20 * a);
        }
    }
}

/// The wind-up of one window: the stone ring opens like an iris, and the panes fill one after the other.
fn opening(fx: &mut Fx, s: &Strike, g: &Given) {
    let k = pop(s.on(-3.9, -3.4));
    if k <= 0.02 {
        return;
    }
    let lit = PETALS as f64 * s.on(-3.6, -2.0);
    colours(fx, g.at, lit, 1.0, s.t);
    fx.lit(
        up(g.at, 1.5),
        WHITE,
        0.45 * s.on(-3.6, -2.2) * (1.0 - s.on(-0.9, -0.3)),
        3.6,
    );
    window(fx, g.at, k, lit, 0.7 * bump(s.on(-2.0, -1.6)), 0.9 * (1.0 - k));
}

/// The window as its ball wears it, and as a shot breaks it.
fn rose(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let Some(gone) = w.ended else {
        colours(fx, w.at, PETALS as f64, 1.0, w.t);
        window(fx, w.at, 1.0, PETALS as f64, 0.0, 0.0);
        return;
    };
    // every pane in pieces, each in its own colour; the light on the paper goes out pane by pane
    colours(
        fx,
        w.at,
        PETALS as f64 * (1.0 - seg(gone, 0.05, 0.6)),
        1.0 - seg(gone, 0.3, 0.7),
        w.t,
    );
    let from = w.blow.unwrap_or(0.0);
    let small = 1.0 - ei(seg(gone, 0.85, 1.2));
    for i in 0..3 * PETALS {
        let n = i as u64;
        let an = TAU * (i as f64 + 0.5 * rnd(w.seed, n)) / (3 * PETALS) as f64;
        let r0 = lerp(ROSE.0 + 0.1, ROSE.1, rnd(w.seed, 50 + n));
        let push = 0.5 + 0.5 * cos(an - from);
        let far = r0 + (1.0 + 2.2 * rnd(w.seed, 100 + n) + 1.6 * push) * eo(gone / 0.8);
        let h = lerp(0.6, 0.2, seg(gone, 0.3, 0.9)) + (1.6 + 2.6 * rnd(w.seed, 150 + n)) * bump(gone / 0.75);
        let turn = an + (4.0 + 6.0 * rnd(w.seed, 200 + n)) * eo(gone / 0.9);
        let flat = 0.35 + 0.65 * cos(3.0 * turn).abs();
        let k = small * (0.24 + 0.22 * rnd(w.seed, 250 + n));
        let mut t = Tool::new(Place::facing(up(polar(w.at, an, far), h), turn).scaled(k, k * flat));
        t.slab(
            &[(-1.0, -0.7), (0.5, -1.0), (1.1, 0.4), (-0.3, 1.0)],
            GLASS[(i / 3) % 4],
        );
        t.slab(&[(-0.6, -0.3), (0.3, -0.5), (0.2, 0.1)], WHITE).flat();
        fx.tool(t);
    }
    fx.shock(w.at, 3.8, seg(gone, 0.0, 0.36), WHITE);
}

// ---- PULL ALL STOPS: three ghosts

/// How big the three are, and the beats their stops are pulled on.
const SIZES: [f64; 3] = [0.82, 1.45, 3.1];
const PULLED: [f64; 3] = [-4.0, -3.0, -2.0];
const SHEET: Col = hex(0xf6f8ff);
const SHEET_LO: Col = hex(0xb9bfe0);

fn pull_all_stops(fx: &mut Fx, s: &Strike) {
    fx.dim(0.30 * s.on(-4.0, -3.0) * (1.0 - s.on(2.9, 3.6)));
    let away = s.way + PI;
    for (i, b0) in PULLED.iter().enumerate() {
        stop(
            fx,
            s,
            off(s.me, away, 0.0, 0.0),
            away + 0.85 * (i as f64 - 1.0),
            s.since(*b0),
            i,
        );
    }
    let tug: f64 = PULLED.iter().map(|b| fade(s.since(b + 0.18), 0.35)).sum();
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), away, 0.16 * tug),
            ..Pose::REST
        },
    );
    // (the giant first: it stands behind the others)
    for (i, shot) in s.shots.iter().enumerate().take(3).rev() {
        ghost_of(fx, s, shot, i);
    }
}

/// One of the three stops, an ivory knob on a brass rod, pulled out of the shooter `t` seconds ago.
fn stop(fx: &mut Fx, s: &Strike, me: P, way: f64, t: f64, i: usize) {
    if t < 0.0 {
        return;
    }
    let out = pop(t / 0.18) * (1.0 - eio(s.on(2.6, 3.2)));
    if out < 0.05 {
        return;
    }
    let end = polar(me, way, 0.9 + 1.3 * out);
    let mut t = Tool::new(Place::page(LOW));
    t.rod(polar(me, way, 0.8), end, 0.13, GILT).metal();
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(end, LOW + 0.1), 0.0));
    t.dot((0.0, 0.0), 0.62, hex(0xfff8e4));
    t.oval((0.0, 0.0), 0.48, 0.48, GILT).flat();
    t.oval((0.0, 0.0), 0.39, 0.39, hex(0xfff8e4)).flat();
    for j in 0..=i {
        t.oval((0.17 * (j as f64 - 0.5 * i as f64), 0.0), 0.06, 0.12, LEAD)
            .flat();
    }
    fx.tool(t);
}

/// How a ghost looks: how far its arms are up, how wide its mouth is open, how it leans, how much of it can be seen, to
/// which side it looks (-1 to 1), what of its own page under `cut` is hidden (in the pipe it looks out of), and whether it
/// hangs by its hands, over its head.
struct Boo {
    arms: f64,
    mouth: f64,
    lean: f64,
    seen: f64,
    look: f64,
    cut: f64,
    hangs: bool,
}

/// A ghost, `k` its half width, its middle at `at`: a sheet with two holes in it.
fn ghost(fx: &mut Fx, at: P3, k: f64, t: f64, g: &Boo) {
    if g.seen < 0.03 {
        return;
    }
    let mut tool = Tool::new(Place::facing(at, g.lean).scaled(k, k));
    let out = |p: P| (p.0, p.1.max(g.cut));
    for side in [-1.0, 1.0] {
        let (elbow, hand) = if g.hangs {
            ((side * 1.02, 0.95), (side * 0.12, 1.66))
        } else {
            let hand = (side * lerp(1.10, 1.42, g.arms), lerp(-0.20, 0.85, g.arms));
            ((side * 1.05, 0.5 * hand.1), hand)
        };
        if g.cut < -0.5 {
            tool.taper(&[(side * 0.66, 0.05), elbow, hand], 0.30 * k, 0.17 * k, SHEET)
                .flat();
        }
    }
    let mut pts: Vec<P> = (0..=12)
        .map(|i| {
            let a = PI * f64::from(i) / 12.0;
            (0.92 * cos(a), 0.35 + 0.98 * sin(a))
        })
        .collect();
    // its hem: four scallops that swing as it flies
    for i in 0..=12 {
        let v = f64::from(i) / 12.0;
        let wave = (sin(v * 4.0 * PI + 0.0) * 0.13).abs() * 1.6 + 0.10 * sin(t * 7.0 + v * 7.0);
        pts.push((-0.98 + 1.96 * v + 0.07 * sin(t * 6.0 + v * 3.0), -1.28 + wave));
    }
    tool.slab(&pts.into_iter().map(out).collect::<Vec<P>>(), SHEET).flat();
    for (x, w) in [(-0.46, 0.10), (0.22, 0.12), (0.60, 0.09)] {
        let pleat = [
            (x - w, -0.95),
            (x + w, -0.95),
            (x + 0.4 * w, -0.05),
            (x - 0.4 * w, -0.05),
        ];
        tool.slab(&pleat.map(out), SHEET_LO).flat();
    }
    for side in [-1.0, 1.0] {
        tool.oval(
            (side * 0.31 + 0.24 * g.look, 0.62),
            0.14 + 0.03 * g.mouth,
            0.22 + 0.05 * g.mouth,
            LEAD,
        )
        .flat();
    }
    if g.mouth > 0.05 {
        tool.oval(
            (0.26 * g.look, 0.12 - 0.10 * g.mouth),
            0.12 + 0.10 * g.mouth,
            0.26 * g.mouth,
            LEAD,
        )
        .flat();
    }
    if g.seen < 0.98 {
        tool.shrink(lerp(0.6, 1.0, g.seen));
    }
    fx.tool(tool);
}

/// What one of the three does: out of its stop, a wait, over to the enemy, boo.
fn ghost_of(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize) {
    let big = SIZES[i];
    let out = s.since(PULLED[i] + 0.15);
    if out < 0.0 {
        return;
    }
    let t = shot.age / s.beat;
    let (land, way) = shot.at(1.0);
    let hit = s
        .blows
        .iter()
        .find(|b| b.i == i || (shot.on == On::Ball && dist(b.rim, land) < 0.6));
    let target = hit.map_or(land, |b| b.at);
    let k = big * pop(out / 0.35);
    // it waits over its stop, bobbing
    let stop_way = s.way + PI + 0.85 * (i as f64 - 1.0);
    let wait = polar(s.me, stop_way, 2.6 + 0.8 * big);
    let bob = (
        0.16 * sin(s.now * 2.0 + s.since(-4.0) * 2.6 + i as f64),
        0.22 * sin(s.since(-4.0) * 4.0 + 2.0 * i as f64),
    );
    // where it says boo: the first two before the ball, the giant behind it, its arms round it
    let there = if i == 2 {
        (target.0, target.1 - 0.95)
    } else {
        // (far enough off that neither hides the ball it frightens: only a hand touches its rim)
        let p = polar(
            target,
            way + PI + [1.25, -0.35, 0.0][i.min(2)] * s.dir(),
            1.0 + 1.36 * big,
        );
        (p.0, p.1 - if i == 0 { 0.4 } else { 0.0 })
    };
    let u = eio(seg(t, -1.0, -0.06));
    let arc = -1.2 * bump(u);
    let c = along(wait, there, u);
    let boo = seg(t, -0.06, 0.06);
    let after = if i == 1 { seg(t, 0.62, 0.95) } else { seg(t, 1.1, 1.7) };
    let flees = i == 0 && s.shots.len() > 2;
    // the first one hangs about, sees the third, and is off
    let sees = if flees { s.since(2.45) } else { -1.0 };
    let (c, lean, seen, scared) = if flees && t > 0.5 {
        // (proud of itself it strolls aside: the giant would have it white on white)
        let aside = (target.0 - 4.9 * s.dir(), target.1 + 1.5);
        let strolls = seg(t, 0.6, 1.75);
        let sulk = along(there, aside, eio(strolls));
        let sulk = (sulk.0, sulk.1 - 0.35 * sin(strolls * 3.0 * PI).abs());
        let run = ei(sees / 0.75);
        let jump = 0.8 * bump(sees / 0.22);
        (
            (
                sulk.0 - 13.0 * s.dir() * run,
                sulk.1 - jump + 0.25 * sin(sees.max(0.0) * 40.0) * f64::from(u8::from(sees > 0.2)),
            ),
            -0.5 * s.dir() * seg(sees, 0.15, 0.35),
            1.0,
            eo(sees / 0.12),
        )
    } else {
        ((c.0, c.1 + arc), 0.25 * s.dir() * bump(u), 1.0 - after, 0.0)
    };
    let h = if i == 2 {
        lerp(MID + 0.5, LOW, seg(t, -0.6, -0.2))
    } else {
        MID + 0.4
    };
    // a chord's note that strikes the ball once more: the giant still stands behind it, and says boo once more
    let more = (s.blows.iter())
        .filter(|b| i == 2 && b.landed() && b.age < shot.age && dist(b.at, target) < 1.0)
        .map(|b| b.age)
        .reduce(f64::min);
    let again = more.map_or(0.0, |age| 1.0 - seg(age / s.beat, 0.35, 0.7));
    let puffed = 1.0 + 0.22 * bump(seg(t, -0.06, 0.5)) - 0.12 * bump(seg(t, -0.35, -0.06)) + 0.1 * again;
    let says = (boo * (1.0 - seg(t, 0.6, 1.0))).max(scared).max(again);
    ghost(
        fx,
        up((c.0 + bob.0 * (1.0 - boo), c.1 + bob.1 * (1.0 - boo)), h),
        k * puffed,
        s.t,
        &Boo {
            arms: says,
            mouth: says,
            lean,
            seen,
            look: if flees { s.dir() * s.on(2.2, 2.4) } else { 0.0 },
            cut: -9.0,
            hangs: false,
        },
    );
    if i == 2 {
        fx.shock(target, 6.5, seg(shot.age, 0.0, 0.5), SHEET);
    }
    if let Some(age) = more {
        fx.shock(target, 6.5, seg(age, 0.0, 0.5), SHEET);
    }
}

// ---- TOCCATA: the vampire, and its two straws

/// The full moon on the page, its light side and its craters.
const MOON: Col = hex(0xffeeb4);
const MOON_LO: Col = hex(0xd9b878);
/// The bat's fur, that in the shade, its light belly; its wings, and what they are lined with; the pink of its ears.
const PELT: Col = hex(0x9a78d2);
const PELT_LO: Col = hex(0x5f4596);
const DOWN: Col = hex(0xf6ecff);
const CAPE: Col = hex(0x3a2150);
const LINING: Col = hex(0xe02a4a);
const EARS: Col = hex(0xffa2b8);
/// The beats its small ones leave the organ on, one a note; when they are one, when it opens its cape.
const NOTES: [f64; 5] = [-4.0, -3.5, -3.0, -2.5, -2.0];
const ONE: f64 = -1.25;
const OPENS: f64 = -0.5;
/// How far from the ball's middle the middle of its head is, balls.
const TABLE: f64 = 2.06;
/// It swallows on these beats; it has had enough; it falls to pieces.
const GULPS: [f64; 4] = [0.5, 1.0, 1.5, 2.0];
const ENOUGH: f64 = 2.4;
const TO_BITS: f64 = 3.1;

/// Which way from the ball `c` the bat sits: below it, or as near to that as the other balls leave room.
fn seat(s: &Strike, c: P) -> f64 {
    let room = |lean: f64| {
        let p = polar(c, PI / 2.0 + lean, 3.1);
        let balls = s.foes.iter().chain(&s.mates).filter(|b| dist(b.at, c) > 0.5);
        let near = balls.map(|b| dist(b.at, p)).fold(3.4, f64::min);
        near - 0.55 * lean.abs() + 0.15 * s.dir() * lean
    };
    let all = [0.0, 0.5, -0.5, 0.95, -0.95, 1.4, -1.4];
    all.into_iter()
        .max_by(|&a, &b| room(a).total_cmp(&room(b)))
        .unwrap_or(0.0)
}

fn toccata(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    fx.no_ring();
    fx.dim(0.5 * s.on(-4.0, -2.9) * (1.0 - eio(s.on(2.6, 3.6))));
    let lean = seat(s, c);
    let below = PI / 2.0 + lean;
    let first = s.blows.first();
    let gone = first.is_none_or(|b| b.popped);
    let drink = first.map_or(CRIMSON, |b| b.glass);
    // the moon comes up behind them
    let rises = eio(s.on(-4.0, -2.4)) * (1.0 - ei(s.on(2.9, 3.9)));
    moon(
        fx,
        polar(c, below, 1.35),
        5.1 * rises,
        s.on(-4.0, -3.4) * (1.0 - s.on(3.2, 3.9)),
    );
    // a bat for every note it plays; they fly round and are one
    for (i, &b0) in NOTES.iter().enumerate() {
        let u = s.on(b0, ONE);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let n = i as f64;
        let an = angle(c, s.me) + TAU * (0.2 * n + 1.1 * eio(u)) * s.dir();
        let round = polar(polar(c, below, 1.2), an, lerp(4.4, 0.4, ei(u)));
        let at = along(polar(s.me, s.way, 0.8), round, eo(seg(u, 0.0, 0.45)));
        let flap = sin(s.t * 30.0 + 2.0 * n);
        batlet(
            fx,
            up((at.0, at.1 + 0.3 * sin(9.0 * u + n)), MID + 2.5),
            0.95 * pop(seg(u, 0.0, 0.15)),
            flap,
            0.0,
            None,
        );
    }
    let thumps: f64 = NOTES.iter().map(|&b| fade(s.since(b), 0.2)).sum();
    fx.pose(
        s.who,
        Pose {
            squash: -0.2 * thumps,
            way: PI / 2.0,
            size: 1.0 + 0.08 * thumps,
            ..Pose::REST
        },
    );
    for (i, &b) in NOTES.iter().enumerate() {
        toot(
            fx,
            polar(s.me, -PI / 2.0, 0.9),
            0.8,
            s.since(b),
            s.seed + 300 + i as u64,
        );
    }
    // there it is; and again it is five
    let since = s.since(ONE);
    let bits = s.since(if gone { 2.3 } else { TO_BITS });
    if since >= 0.0 && bits < 0.0 {
        vampire(fx, s, c, lean, drink, gone);
    }
    for t in [since, bits] {
        for i in 0..7u64 {
            let u = seg(t, 0.0, 0.24 + 0.05 * (i % 3) as f64);
            let p = polar(polar(c, below, 3.2), TAU * i as f64 / 7.0 + 0.3, 0.9 + 2.0 * eo(u));
            if u > 0.0 {
                fx.puff(up(p, MID + 3.0), 0.85, hex(0xb9a2e0), u, s.seed + 310 + i);
            }
        }
    }
    if bits >= 0.0 {
        let away = s.on(if gone { 2.3 } else { TO_BITS }, if gone { 3.7 } else { 4.2 });
        for i in 0..5u64 {
            let n = i as f64;
            let an = below + 1.25 * (n - 2.0) * 0.5;
            // (they are not quite straight in the air any more)
            let p = polar(
                polar(c, below, 2.6),
                an + 0.35 * sin(7.0 * away + n),
                0.6 + 9.5 * ei(away) + 1.2 * eo(away),
            );
            let k = 0.95 * (1.0 - 0.6 * s.on(3.6, 4.2));
            batlet(
                fx,
                up(p, MID + 2.5),
                if away < 1.0 { k } else { 0.0 },
                sin(s.t * 26.0 + 2.0 * n),
                0.6 * sin(9.0 * away + 1.7 * n),
                Some(drink),
            );
        }
    }
    if let Some(b) = first
        && !gone
        && s.age < 0.0
    {
        // it feels that somebody is standing behind it
        let afraid = s.on(ONE, ONE + 0.2);
        fx.pose(
            b.ball,
            Pose {
                off: (0.07 * afraid * sin(s.t * 72.0), 0.0),
                squash: -0.1 * afraid,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    // whoever stands too near is bitten by a small one
    let start = polar(c, below, 2.4);
    for (i, b) in s.blows.iter().enumerate().skip(1) {
        let long = 0.42 * s.beat;
        let u = seg(b.age, -long, 0.0);
        let leaves = seg(b.age, 1.1 * s.beat, 2.2 * s.beat);
        if u <= 0.0 || leaves >= 1.0 {
            continue;
        }
        let sits = polar(b.at, PI / 2.0, 1.15);
        let p = along(
            along(start, sits, ei(u)),
            (sits.0 - 5.0 * s.dir(), sits.1 + 5.0),
            ei(leaves),
        );
        let flap = if b.age > 0.0 && leaves <= 0.0 {
            0.9
        } else {
            sin(s.t * 32.0 + i as f64)
        };
        batlet(fx, up(p, MID + 1.6), 1.05, flap, 0.0, (b.age > 0.0).then_some(b.glass));
    }
}

/// The full moon on the page round `c`, `r` in radius.
fn moon(fx: &mut Fx, c: P, r: f64, a: f64) {
    if r <= 0.1 || a <= 0.0 {
        return;
    }
    fx.pool(c, 1.3 * r, MOON, 0.4 * a);
    fx.paper().disc(c, r + 0.1, INK, 0.5 * a);
    let mut pen = fx.light();
    pen.disc(c, r, MOON, 0.78 * a);
    for (x, y, q) in [
        (-0.55, -0.45, 0.2),
        (0.6, -0.5, 0.13),
        (0.72, 0.28, 0.17),
        (-0.72, 0.3, 0.12),
        (0.12, -0.74, 0.1),
        (0.3, 0.78, 0.12),
    ] {
        pen.disc((c.0 + x * r, c.1 + y * r), q * r, MOON_LO, 0.42 * a);
    }
}

/// How far the drink is up in it, 0 to 1: a little more with every gulp; of one that is gone it had all at once.
fn fill(s: &Strike, gone: bool) -> f64 {
    if gone {
        return if s.blows.is_empty() { 0.0 } else { pop(s.on(0.1, 0.7)) };
    }
    GULPS.iter().map(|&b| 0.25 * pop(s.on(b, b + 0.28))).sum()
}

/// The vampire: a bat in its cape, below the ball at `c` (turned round it by `lean`), its two fangs two straws. It
/// drinks `drink`.
fn vampire(fx: &mut Fx, s: &Strike, c: P, lean: f64, drink: Col, gone: bool) {
    let below = PI / 2.0 + lean;
    let opens = pop(s.on(OPENS, OPENS + 0.22));
    let falls = ei(s.on(-0.32, 0.0));
    let f = fill(s, gone);
    let enough = if gone { 1.2 } else { ENOUGH };
    // hic: the whole of it jumps
    let hics = [enough, enough + 0.5].map(|b| fade(s.since(b), 0.22));
    let hic = hics[0].max(hics[1]);
    let sips: f64 = if gone {
        0.0
    } else {
        GULPS.iter().map(|&b| bump(s.on(b - 0.12, b + 0.26))).sum()
    };
    let far = TABLE + 1.0 * (1.0 - falls) + 1.2 * eo(s.on(enough - 0.15, enough + 0.15));
    let at = polar(c, below, far);
    let sways = 0.14 * s.on(enough, enough + 0.3) * sin((s.b - enough) * 7.0);
    let h = MID + 0.9 + 3.6 * (1.0 - falls) + 1.6 * hic;
    let k = pop(s.on(ONE, ONE + 0.3));
    let place = Place::facing(up(at, h), lean + sways).scaled(k, k);
    let mut t = Tool::new(place);
    // its wings: folded round it, wide open, and up on both sides of its table
    let hug = eo(s.on(-0.3, 0.1)) * (1.0 - s.on(enough, enough + 0.3));
    let beat = 0.5 * sin(s.t * 9.0) * (1.0 - hug) * opens;
    const WIDE: [P; 9] = [
        (0.45, -0.35),
        (2.0, 1.5),
        (4.0, 1.3),
        (3.2, 0.35),
        (3.5, -1.0),
        (2.4, -0.65),
        (2.2, -2.2),
        (1.4, -1.6),
        (0.5, -2.5),
    ];
    const UP: [P; 9] = [
        (0.45, -0.35),
        (1.75, 1.9),
        (2.15, 3.95),
        (2.6, 2.5),
        (3.7, 1.9),
        (2.95, 0.7),
        (3.45, -0.7),
        (2.2, -0.95),
        (0.5, -2.5),
    ];
    let folded = lerp(0.24, 1.0, opens);
    for side in [-1.0, 1.0] {
        let at = |i: usize| -> P {
            let p = along(WIDE[i], UP[i], hug);
            let y = p.1 + if (1..8).contains(&i) { beat * p.0 * 0.4 } else { 0.0 };
            (side * p.0 * folded, y)
        };
        let all: Vec<P> = (0..9).map(at).collect();
        // (a hem between two fingers hangs in)
        let hem = |a: P, m: P, b: P| -> Vec<P> { curve(a, along(along(a, b, 0.5), m, 1.6), b, 5) };
        let mut edge = vec![all[0], all[1], all[2]];
        edge.extend(hem(all[2], all[3], all[4]));
        edge.extend(hem(all[4], all[5], all[6]));
        edge.extend(hem(all[6], all[7], all[8]));
        t.slab(&edge, LINING);
        for (a, b, w) in [(1, 2, 0.15), (1, 4, 0.11), (1, 6, 0.11), (0, 1, 0.2)] {
            t.rod(all[a], all[b], w * k, CAPE);
        }
        t.dot(all[1], 0.2 * k, CAPE)
            .rod(all[1], (all[1].0 - 0.12 * side, all[1].1 + 0.42), 0.07 * k, WHITE);
    }
    // what it has in it: its belly is a glass
    let r = 0.98 + 0.86 * f + 0.05 * sips;
    let m = (0.0, -0.95 - 0.82 * r + 0.1);
    for side in [-1.0, 1.0] {
        t.rod(
            (0.42 * side * r, m.1 - 0.8 * r),
            (0.55 * side * r, m.1 - 1.12 * r),
            0.13 * k,
            PELT_LO,
        )
        .oval((0.62 * side * r, m.1 - 1.14 * r), 0.3, 0.14, PELT_LO);
    }
    t.oval(m, 1.06 * r, r, PELT);
    t.oval((0.0, m.1 - 0.04), 0.86 * r, 0.82 * r, DOWN).flat();
    if f > 0.02 {
        let level = lerp(-0.95, 0.72, f.min(1.0));
        let q = 0.8 * r;
        let slosh = 0.1 * sin(s.t * 8.0) * (0.3 + hic + sips.min(1.0));
        // (its top, a little aslant)
        let half = (1.0 - level * level).max(0.0).sqrt();
        let lower: Vec<P> = (0..=16)
            .map(|i| {
                let from = PI - asin_of(level);
                let to = TAU + asin_of(level);
                let an = lerp(from, to, f64::from(i) / 16.0);
                (1.05 * q * cos(an), m.1 - 0.04 + q * sin(an))
            })
            .collect();
        let mut body = lower;
        body.push((0.4 * q * half, m.1 - 0.04 + q * (level + slosh)));
        body.push((-0.4 * q * half, m.1 - 0.04 + q * (level - slosh)));
        t.slab(&body, drink).flat();
        t.oval((-0.42 * q, m.1 + 0.3 * q), 0.13 * r, 0.22 * r, WHITE).flat();
    }
    // its head: two ears like sails, a snout, two lamps for eyes
    let nod = 0.12 * sips;
    let y = |v: f64| v + nod;
    for side in [-1.0, 1.0] {
        let flick = 0.12 * hic;
        t.slab(
            &[
                (0.2 * side, y(0.5)),
                ((1.3 + flick) * side, y(1.62)),
                (1.04 * side, y(0.05)),
            ],
            PELT,
        );
        t.slab(
            &[
                (0.48 * side, y(0.55)),
                ((1.16 + flick) * side, y(1.32)),
                (0.9 * side, y(0.3)),
            ],
            EARS,
        )
        .flat();
    }
    t.oval((0.0, y(0.0)), 1.08, 0.86, PELT);
    t.oval((0.0, y(-0.36)), 0.66, 0.4, DOWN).flat();
    t.oval((0.0, y(-0.42)), 0.34, 0.2, hex(0x5a1430)).flat();
    let tipsy = s.on(enough - 0.2, enough);
    for side in [-1.0, 1.0] {
        let e = (0.56 * side, y(0.2));
        t.oval(e, 0.36, 0.38, hex(0xffe23a)).flat();
        // it squints down its straws; and in the end each eye looks at something else
        let inward = lerp(-0.14 * side * s.on(-0.05, 0.1), 0.14, tipsy);
        let down = lerp(0.12, 0.16 * side, tipsy);
        t.oval(
            (e.0 + inward, e.1 + down * s.on(-0.05, 0.1)),
            0.12,
            lerp(0.26, 0.13, s.on(-0.05, 0.1)),
            LEAD,
        )
        .flat();
        // (its lids: angry before, heavy after)
        let lid = lerp(0.12, 0.34, tipsy) * if s.b < 0.1 { 1.0 } else { lerp(0.0, 1.0, tipsy) };
        if lid > 0.02 {
            let (inner, outer) = if tipsy > 0.0 {
                (lid, lid)
            } else {
                (lid + 0.2, lid - 0.06)
            };
            t.slab(
                &[
                    (e.0 - 0.42 * side, e.1 + 0.46),
                    (e.0 + 0.42 * side, e.1 + 0.46),
                    (e.0 + 0.42 * side, e.1 + 0.4 - outer),
                    (e.0 - 0.42 * side, e.1 + 0.4 - inner),
                ],
                PELT,
            )
            .flat();
        }
        if tipsy > 0.0 {
            t.oval((0.78 * side, y(-0.22)), 0.2, 0.12, EARS).flat();
        }
    }
    // the cape, up to its nose, till it opens
    if opens < 0.6 {
        let w = 1.0 - 0.9 * opens;
        t.slab(
            &[
                (-1.35 * w, 0.45),
                (-0.6 * w, -0.05),
                (0.0, -0.18),
                (0.6 * w, -0.05),
                (1.35 * w, 0.45),
                (1.75 * w, -2.9),
                (1.0 * w, -2.55),
                (0.45 * w, -3.05),
                (0.0, -2.6),
                (-0.45 * w, -3.05),
                (-w, -2.55),
                (-1.75 * w, -2.9),
            ],
            CAPE,
        );
        t.slab(&[(-1.35 * w, 0.45), (-0.6 * w, -0.05), (-0.95 * w, -0.5)], LINING)
            .flat()
            .slab(&[(1.35 * w, 0.45), (0.6 * w, -0.05), (0.95 * w, -0.5)], LINING)
            .flat();
        t.rod((0.0, -0.3), (0.0, -2.4), 0.05 * k, PELT_LO).flat();
    }
    // its fangs: two straws, in your glass
    let long = pop(s.on(OPENS + 0.1, OPENS + 0.32));
    if long > 0.0 {
        for side in [-1.0, 1.0] {
            let (p, q) = ((0.17 * side, y(-0.4)), (0.36 * side, lerp(-0.1, 1.42, long)));
            t.rod(p, q, 0.155 * k, WHITE);
            for i in 0..5 {
                let u = 0.1 + 0.19 * f64::from(i);
                let (a, b) = (along(p, q, u), along(p, q, u + 0.085));
                t.slab(
                    &[
                        (a.0 - 0.15, a.1 - 0.05),
                        (a.0 + 0.15, a.1 + 0.05),
                        (b.0 + 0.15, b.1 + 0.05),
                        (b.0 - 0.15, b.1 - 0.05),
                    ],
                    LINING,
                )
                .flat();
            }
            if !gone {
                // a mouthful on its way down
                for &b in &GULPS {
                    let u = s.on(b - 0.4, b);
                    if u > 0.0 && u < 1.0 {
                        t.dot(along(q, p, u), 0.25 * k, drink);
                    }
                }
            }
        }
    }
    fx.tool(t);
    // hic
    for (i, b) in [enough, enough + 0.5].into_iter().enumerate() {
        let u = s.on(b, b + 0.7);
        if u > 0.0 && u < 1.0 {
            let out = place.point((0.5, -0.4));
            let p = (out.0 + s.dir() * -1.4 * eo(u), out.1 - 1.5 * u + 0.4 * i as f64);
            let mut bubble = Tool::new(Place::facing(up(p, h + 1.0), 0.0));
            let r = 0.36 * pop(seg(u, 0.0, 0.3)) * if u > 0.9 { 1.35 } else { 1.0 };
            bubble
                .oval((0.0, 0.0), r, r, mix(drink, WHITE, 0.5))
                .oval((-0.3 * r, 0.35 * r), 0.28 * r, 0.2 * r, WHITE)
                .flat();
            fx.tool(bubble);
        }
    }
    // you: a little less of you with every gulp
    if let Some(b) = s.blows.first().filter(|b| !gone && b.landed()) {
        let pull = polar((0.0, 0.0), below, 0.12 * sips);
        fx.pose(
            b.ball,
            Pose {
                off: pull,
                size: 1.0 - 0.17 * f * (1.0 - s.on(3.0, 3.5)),
                squash: 0.14 * sips,
                way: below,
                white: 0.45 * f * (1.0 - s.on(2.9, 3.5)),
                ..Pose::REST
            },
        );
    }
}

/// The angle whose sine is `v`, near enough for a glass that is so full (-1 to 1).
fn asin_of(v: f64) -> f64 {
    let v = v.clamp(-1.0, 1.0);
    // (halving the way to it: no arc sine but the one that is the same on every machine)
    let (mut lo, mut hi) = (-PI / 2.0, PI / 2.0);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if sin(mid) < v { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// A small bat at `at`, `k` its size, its wings up or down by `flap` (-1 to 1), a round belly if it has had something.
fn batlet(fx: &mut Fx, at: P3, k: f64, flap: f64, tilt: f64, belly: Option<Col>) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, tilt).scaled(k, k));
    for side in [-1.0, 1.0] {
        let f = 0.55 * flap;
        t.slab(
            &[
                (side * 0.1, 0.24),
                (side * 0.66, 0.46 + 0.5 * f),
                (side * 1.5, 0.3 + f),
                (side * 1.12, -0.05 + 0.6 * f),
                (side * 0.95, -0.34 + 0.5 * f),
                (side * 0.6, -0.12 + 0.2 * f),
                (side * 0.4, -0.45 + 0.1 * f),
                (side * 0.1, -0.3),
            ],
            LINING,
        );
        t.rod((side * 0.1, 0.2), (side * 0.66, 0.46 + 0.5 * f), 0.07 * k, CAPE);
        t.rod((side * 0.66, 0.46 + 0.5 * f), (side * 1.5, 0.3 + f), 0.06 * k, CAPE);
        t.slab(&[(side * 0.02, 0.4), (side * 0.32, 0.92), (side * 0.36, 0.26)], PELT);
    }
    if let Some(col) = belly {
        t.oval((0.0, -0.32), 0.5, 0.48, PELT)
            .oval((0.0, -0.34), 0.36, 0.34, col)
            .flat();
    }
    t.oval((0.0, 0.16), 0.4, 0.38, PELT);
    for side in [-1.0, 1.0] {
        t.oval((side * 0.16, 0.22), 0.12, 0.14, hex(0xffe23a)).flat();
        t.slab(
            &[(side * 0.06, -0.02), (side * 0.16, -0.02), (side * 0.11, -0.2)],
            WHITE,
        )
        .flat();
    }
    fx.tool(t);
}

/// Where it sat: its shadow has burnt itself into the paper, and two small round holes where you stood.
fn crypt(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let a = s.on(2.6, 3.8);
    if a <= 0.0 {
        return;
    }
    let below = PI / 2.0 + seat(s, c);
    let m = polar(c, below, 2.5);
    let turned = |p: P| -> P {
        let (x, y) = (0.62 * p.0, -0.62 * p.1);
        off(m, below - PI / 2.0, x, y)
    };
    const HALF: [P; 11] = [
        (0.0, 0.55),
        (0.35, 0.5),
        (0.75, 1.35),
        (0.95, 0.4),
        (1.9, 1.15),
        (4.0, 1.0),
        (3.15, 0.1),
        (2.7, -0.95),
        (1.9, -0.45),
        (1.25, -1.5),
        (0.7, -1.0),
    ];
    let mut pts: Vec<P> = HALF.iter().map(|&p| turned(p)).collect();
    pts.push(turned((0.0, -2.1)));
    pts.extend(HALF.iter().skip(1).rev().map(|&p| turned((-p.0, p.1))));
    let mut pen = fx.stain();
    pen.poly(&pts, hex(0x4a2a5c), 0.75 * a);
    let mut pen = fx.paper();
    for side in [-1.0, 1.0] {
        pen.disc(turned((0.42 * side, 0.02)), 0.15, MOON, a);
    }
}
