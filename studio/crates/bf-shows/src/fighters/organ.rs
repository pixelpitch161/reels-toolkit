//! ORGAN's show ([`Show`]): its four attacks as Bar Fight's page draws them. The church at midnight, and what lives in
//! its crypt: everything it does comes up from below, through the paper.
//!
//! - Ordinary, The pipes (straight, pierces): tin pipes break up through the page one after the other, each taller than
//!   the last. The tallest comes up under the enemy, who sits on it like a cork, till the steam throws it off: toot.
//!   (Boxing's pipes; the cork is new.)
//! - LV2, CATHEDRAL (shield): a rose window opens round each of its balls and throws its colours on the paper; a shot
//!   breaks the window. And a little ghost rings the bell for it, till the rope takes it along. (Boxing's stained glass,
//!   on the ball it belongs to; the ringer is new.)
//! - LV3, PULL ALL STOPS (three shots): out of three stops come three ghosts. The first says boo, and nobody minds; the
//!   second is bigger; the third gets up behind the enemy. The first one sees it too, and runs. (New.)
//! - LOW, TOCCATA (crash): twelve pipes grow round the enemy like the bars of a cage, bend over it and play the chord
//!   that every horror film begins with. Two yellow eyes stay in one of the holes. (Boxing's bats came along.)

use std::f64::consts::TAU;

use bf_picture::page::strike::geom::{
    P, PI, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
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
    // (a little ghost rings the bell to one side of the shooter's window, on beats 1, 2 and 3)
    lv2: Act::new(cathedral)
        .marks(holes)
        .hit(Hit {
            star: 0.8,
            dust: 0.5,
            ..Hit::FULL
        })
        .camera(Wants::Shooter((0.0, 0.6), 4.1), 1.0, 3.0),
    lv3: Act::new(pull_all_stops).hit(Hit {
        star: 0.8,
        dust: 0.2,
        ..Hit::FULL
    }),
    low: Act::new(toccata).marks(crypt).hit(Hit { star: 1.2, ..Hit::FULL }),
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
/// What shines up out of the crypt.
const GLOW: Col = hex(0xff3a6a);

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
/// How tall and wide the pipe under the enemy is, and how long the ball sits on it, in beats.
const TALLEST: f64 = 3.3;
const WIDEST: f64 = 1.5;
const CORKED: f64 = 1.5;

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
    for shot in &s.shots {
        march(fx, s, shot);
    }
    for b in &s.blows {
        corked(fx, s, b);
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
fn march(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (left, flight) = (shot.gone, shot.gone - shot.age);
    if left < -0.02 {
        return;
    }
    let all = stations(shot.len);
    // (one time in three somebody lives in one of them)
    let haunted = (s.seed.is_multiple_of(3) && shot.i == 0)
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
fn corked(fx: &mut Fx, s: &Strike, b: &Blow) {
    if !b.landed() {
        return;
    }
    let t = b.age / s.beat;
    let rise = pop(seg(t, 0.0, 0.28)) * (1.0 - ei(seg(t, 2.2, 2.75)));
    let (down, seed) = ((b.at.0, b.at.1 + 0.55), s.seed + 60 + b.ball as u64);
    let i = b.i as u64;
    if t < 3.1 {
        // (torn through the ball's mat as well: it lies over what is drawn on the paper)
        let wide = WIDEST * pop(seg(t, 0.0, 0.15)).min(1.0) * (1.0 - ei(seg(t, 2.7, 3.1)));
        let mut rip = Tool::new(Place::page(0.3));
        rip.slab(&torn(down, 1.24 * wide, seed), hex(0xfff6e2));
        rip.slab(&torn(down, wide, seed), LEAD).flat();
        fx.tool(rip);
    }
    let strain = seg(t, 0.35, CORKED) * f64::from(u8::from(t < CORKED));
    let shake = 0.09 * strain * sin(b.age * 70.0);
    let sits = !b.popped;
    pipe(
        fx,
        &Pipe {
            foot: (down.0 + 0.5 * shake, down.1),
            tall: TALLEST,
            wide: WIDEST * (1.0 + 0.10 * strain - 0.12 * bump(seg(t, CORKED, CORKED + 0.4))),
            out: rise,
            lean: 0.4 * shake,
            h: LOW + 0.3,
        },
    );
    let mouth = (down.0, down.1 - TALLEST * rise);
    if !sits {
        toot(fx, mouth, 1.7, b.age - 0.1, seed);
        return;
    }
    // where the ball is: on the mouth, then thrown off it
    let flies = seg(t, CORKED, CORKED + 1.1);
    let sit = (0.0, mouth.1 - 0.72 - b.at.1);
    let at = if t < CORKED {
        (shake, sit.1 * pop(seg(t, 0.0, 0.28)))
    } else {
        along(sit, (0.0, 0.0), ei(flies))
    };
    let falls = 0.8 * bump(seg(t, CORKED + 1.1, CORKED + 1.4));
    fx.pose(
        b.ball,
        Pose {
            off: at,
            lift: 0.5 * pop(seg(t, 0.0, 0.28)) * (1.0 - flies) + 4.6 * bump(flies) + falls,
            roll: 14.0 * ring(b.age, 3.0, 0.5) + 540.0 * eo(flies) * s.dir(),
            size: 1.0 + 0.05 * strain,
            ..Pose::REST
        },
    );
    // the steam finds the sides, more and more
    if (0.3..CORKED).contains(&t) {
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
    let toots = b.age - CORKED * s.beat;
    toot(fx, mouth, 2.0, toots, seed);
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
    thud(fx, b.at, 1.7, b.age - (CORKED + 1.1) * s.beat, seed + 5);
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
    pipes(fx, s);
    for g in s.given.iter().filter(|g| g.what == Wear::Shield && g.age < 0.0) {
        opening(fx, s, g);
    }
    ringer(fx, s);
}

/// When the bell-ringer hangs on its rope, in beats, and how far up the rope takes it after each, in balls: the last time
/// it does not bring it back.
const TOLLS: [(f64, f64); 3] = [(1.0, 1.5), (2.0, 2.6), (3.0, 13.0)];
/// Half its width, and how much room it wants, in balls.
const RINGER: (f64, f64) = (0.66, 2.1);

/// The bell-ringer: a little ghost gets up out of the paper beside the window and hangs with all its weight on a rope
/// that comes from somewhere up there. It goes down, and then the rope goes up, and the ghost with it, higher each time.
fn ringer(fx: &mut Fx, s: &Strike) {
    let comes = pop(s.on(0.5, 0.85));
    if comes < 0.05 {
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
        high -= 0.22 * bump(seg(t, -0.12, 0.14));
        high += if i + 1 < TOLLS.len() {
            takes * bump(seg(t, 0.12, 0.92))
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
    let falls = eo(s.on(0.55, 0.85));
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
            pen.poly(&pts, GLASS[i % 4], 0.30 * a);
        }
    }
}

/// The wind-up of one window: the stone ring opens like an iris, and the panes fill one after the other.
fn opening(fx: &mut Fx, s: &Strike, g: &Given) {
    let k = pop(s.on(-3.9, -3.4));
    if k <= 0.02 {
        return;
    }
    let lit = PETALS as f64 * s.on(-3.3, -1.2);
    colours(fx, g.at, lit, 1.0, s.t);
    window(fx, g.at, k, lit, 0.7 * bump(s.on(-1.2, -0.8)), 0.9 * (1.0 - k));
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
    let puffed = 1.0 + 0.22 * bump(seg(t, -0.06, 0.5)) - 0.12 * bump(seg(t, -0.35, -0.06));
    ghost(
        fx,
        up((c.0 + bob.0 * (1.0 - boo), c.1 + bob.1 * (1.0 - boo)), h),
        k * puffed,
        s.t,
        &Boo {
            arms: (boo * (1.0 - seg(t, 0.6, 1.0))).max(scared),
            mouth: (boo * (1.0 - seg(t, 0.6, 1.0))).max(scared),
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
}

// ---- TOCCATA: a cage of pipes

/// How many pipes stand round it, how far out, and when the last of them comes up: they come on the sixteenths.
const TWELVE: usize = 12;
const CAGE: P = (3.75, 3.45);
const LAST_UP: f64 = -1.25;

/// The hole of the pipe `i` round the spot `c`.
fn hour(c: P, i: usize) -> P {
    let an = TAU * i as f64 / TWELVE as f64 - PI / 2.0;
    (c.0 + CAGE.0 * cos(an), c.1 + 0.5 + CAGE.1 * sin(an))
}

fn toccata(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    fx.dim(0.55 * s.on(-4.0, -3.3) * (1.0 - eio(s.on(2.4, 3.4))));
    let glow = s.on(-3.9, -1.5) * (1.0 - eio(s.on(1.6, 3.2)));
    fx.pool(c, 5.6, GLOW, 0.55 * glow + 0.6 * fade(s.age, 0.5));
    // the figure everybody knows: they jerk in, out, in
    let trill = 0.16 * (bump(s.on(-0.78, -0.60)) - bump(s.on(-0.60, -0.42)) + bump(s.on(-0.42, -0.24)));
    let breathe = eio(s.on(-1.2, -0.85)) * (1.0 - eo(s.on(-0.05, 0.05)));
    let blows = fade(s.age, 0.55) + 0.55 * fade(s.since(0.75), 0.4) + 0.45 * fade(s.since(1.25), 0.4);
    let mut order: Vec<usize> = (0..TWELVE).collect();
    order.sort_by(|a, b| hour(c, *a).1.total_cmp(&hour(c, *b).1));
    for i in order {
        let foot = hour(c, i);
        let up_at = lerp(-4.0, LAST_UP, i as f64 / (TWELVE as f64 - 1.0));
        let since = s.since(up_at);
        if since < 0.0 {
            continue;
        }
        let sinks = s.on(1.8 + 0.11 * i as f64, 2.3 + 0.11 * i as f64);
        let (wide, n) = (1.28, s.seed + i as u64);
        if sinks < 1.0 {
            fx.hole(&torn(foot, wide * pop(since / 0.1).min(1.0), n), n);
        }
        // (one in front of it may not hide it)
        let front = ((foot.1 - c.1) / CAGE.1).max(0.0);
        let tall = lerp(3.5, 2.25, front) + 0.25 * rnd2(s.seed, 20 + i as u64);
        let inward = if (foot.0 - c.0).abs() < 0.3 {
            0.0
        } else {
            -(foot.0 - c.0) / CAGE.0
        };
        let lean =
            inward * (0.10 + 0.20 * s.on(-1.2, -0.8) + trill + 0.22 * blows.min(1.0)) + 0.05 * ring(since, 5.0, 0.4);
        pipe(
            fx,
            &Pipe {
                foot,
                tall: tall * (1.0 + 0.10 * breathe - 0.10 * blows.min(1.0)),
                wide: wide * (1.0 + 0.16 * breathe),
                out: pop(since / 0.2) * (1.0 - ei(sinks)),
                lean,
                h: LOW,
            },
        );
        fx.dust(foot, 1.1, since / 0.5, n);
        fx.scraps(up(foot, 0.5), since, 0.6, 5, 4.5, hex(0xefe3c8), n);
        // the chord: steam from every mouth to the middle
        let mouth = (foot.0 + tall * sin(lean), foot.1 - tall * cos(lean));
        let to = angle(mouth, c);
        for (b0, k) in [(0.0, 1.0), (0.75, 0.6), (1.25, 0.6)] {
            let t = if b0 == 0.0 { s.age } else { s.since(b0) };
            let u = t / 0.42;
            if (0.0..1.0).contains(&u) {
                steam(fx, mouth, to, (dist(mouth, c) - 0.9).max(0.6), k, u);
            }
        }
        bat(fx, s, c, foot, i);
    }
    fx.shock(c, 8.0, seg(s.age, 0.0, 0.6), GLOW);
}

/// A cone of steam out of a pipe's mouth at `mouth` toward `to`, `long` long and `k` thick, as `u` goes from 0 to 1: it
/// shoots out, and leaves the mouth behind.
fn steam(fx: &mut Fx, mouth: P, to: f64, long: f64, k: f64, u: f64) {
    let (head, tail) = (long * eo(u / 0.35), long * ei(seg(u, 0.3, 1.0)));
    if head - tail < 0.1 {
        return;
    }
    let pts: Vec<(P, f64)> = (0..=5)
        .map(|i| {
            let d = lerp(tail, head, f64::from(i) / 5.0);
            (polar(mouth, to, d), k * (0.13 + 0.38 * d / long) * (1.0 - 0.5 * u))
        })
        .collect();
    fx.band(LOW + 0.3, pts, WHITE, 0.0, true, 1.0);
}

/// The bat that came out of the hole of pipe `i` at `foot`: it flies round the middle `c` and away toward us, growing.
fn bat(fx: &mut Fx, s: &Strike, c: P, foot: P, i: usize) {
    let from = s.since(lerp(-4.0, LAST_UP, i as f64 / (TWELVE as f64 - 1.0)) + 0.2);
    let gone = s.on(0.9 + 0.05 * i as f64, 2.2 + 0.05 * i as f64);
    if from < 0.0 || gone >= 1.0 || i % 2 == 1 {
        return;
    }
    let n = i as u64;
    let an = angle(c, foot) + from * (1.5 + 0.5 * rnd(s.seed, 300 + n)) * if i.is_multiple_of(4) { 1.0 } else { -1.0 };
    let r = lerp(3.6, 5.2 + 0.6 * rnd2(s.seed, 320 + n), eo(from / 0.8)) + 7.0 * ei(gone);
    let round = (
        c.0 + r * cos(an),
        c.1 - 1.2 + 0.72 * r * sin(an) + 0.3 * sin(from * 9.0),
    );
    let at = along(foot, round, eo(from / 0.7));
    let k = pop(from / 0.3) * (0.62 + 1.6 * ei(gone));
    let flap = sin(s.t * 34.0 + n as f64);
    let mut t = Tool::new(Place::facing(up(at, MID + 1.5 + 5.0 * gone), 0.25 * cos(an)).scaled(k, k));
    for side in [-1.0, 1.0] {
        let tip = (side * 1.35, 0.35 + 0.55 * flap);
        t.slab(
            &[
                (side * 0.12, 0.22),
                (side * 0.60, 0.42 + 0.30 * flap),
                tip,
                (side * 1.02, -0.02 + 0.35 * flap),
                (side * 0.74, -0.26 + 0.25 * flap),
                (side * 0.46, -0.10 + 0.12 * flap),
                (side * 0.18, -0.34),
            ],
            hex(0x2a1830),
        );
    }
    t.oval((0.0, 0.0), 0.22, 0.36, hex(0x3a2444));
    for side in [-1.0, 1.0] {
        t.slab(
            &[(side * 0.04, 0.28), (side * 0.20, 0.62), (side * 0.21, 0.20)],
            hex(0x3a2444),
        );
        t.oval((side * 0.09, 0.16), 0.045, 0.06, hex(0xffe23a)).flat();
    }
    fx.tool(t);
}

/// The twelve holes stay, black; and somebody is still down there.
fn crypt(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let a = s.on(1.8, 3.4);
    for i in 0..TWELVE {
        let foot = hour(c, i);
        let edge = torn(foot, 1.28, s.seed + i as u64);
        let mut pen = fx.stain();
        pen.poly(&edge, hex(0x2a1c22), 0.85 * a);
    }
    // two yellow eyes, that blink now and then, and look the other way
    let foot = hour(c, 4);
    let t = s.now;
    let blink = (t * 0.31).fract() > 0.955 || (t * 0.31 + 0.93).fract() > 0.97;
    let look = 0.10 * sin((t * 0.45).floor() * 2.4);
    if a > 0.6 {
        let mut pen = fx.paper();
        for side in [-1.0, 1.0] {
            let p = (foot.0 + 0.27 * side + look, foot.1);
            if blink {
                pen.line((p.0 - 0.14, p.1), (p.0 + 0.14, p.1), 0.06, hex(0xffe23a), 1.0);
            } else {
                pen.disc(p, 0.17, hex(0xffe23a), 1.0);
                pen.oval((p.0 + 0.5 * look, p.1), 0.045, 0.12, 0.0, LEAD, 1.0);
            }
        }
    }
}
