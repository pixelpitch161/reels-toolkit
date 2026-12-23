//! DRUMS's show ([`Show`]): its four attacks as Bar Fight's page draws them. It cannot sit still: every wind-up is
//! played with two hickory sticks, and what it throws is its own drum kit.
//!
//! - Ordinary, Drumhead rings (straight, area): it counts in on its sticks, one two three four, and hits a drum off its
//!   stand and over the enemy's head: the ball bursts up through the skin and wears the drum like a collar. On beat two
//!   the sticks come after it and play on it, and the ring rolls out over the page.
//! - LV2, DRUM ROLL (3 shots): a drum roll for suspense, then the oldest joke in the business: ba, dum, TSS. A tom, a
//!   floor tom, and the ball sits down in a big crash cymbal.
//! - LV3, CRASH CYMBAL (shield): it deals out cymbals like plates. One tips up on its stand before each of its own balls
//!   and is a shield, and the last one goes edge first into the enemy and wobbles to rest like a coin.
//! - LOW, DOUBLE KICK (crash): the hoop of a bass drum is screwed on round the enemy, two giant pedal beaters kick it up
//!   to the lens, and it comes down bouncing on the skin.
//!
//! From Boxing: the sticks over the ball, the drum skin whose ring rolls out, the cymbal that stands before the ball, the
//! giant felt beaters. New: the drum over the head, the joke, the frisbee, the trampoline.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, DUST, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wear,
    Worn, colour, hex, land, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(drumhead_rings).hit(BONK),
    lv2: Act::new(drum_roll).marks(prints).hit(Hit::NONE),
    lv3: Act::new(crash_cymbal).marks(crescents).hit(Hit { star: 0.0, ..BONK }),
    low: Act::new(double_kick).marks(skin_print).hit(Hit {
        star: 0.0,
        light: 0.35,
        chips: 0.6,
        dust: 0.0,
        ..Hit::FULL
    }),
    wears: Some(shield),
};

/// A drum brings its own ring: a smaller star beside it, and a dry thump of dust.
const BONK: Hit = Hit {
    star: 0.75,
    light: 0.6,
    chips: 0.7,
    dust: 1.2,
    ..Hit::FULL
};

/// A cymbal's: its strokes are the star.
const CRASH: Hit = Hit {
    star: 0.0,
    dust: 0.0,
    ..Hit::FULL
};

const SHELL: Col = hex(0xff7a1c);
const STEEL: Col = hex(0xb9c4d6);
const MAPLE: Col = hex(0xc8743a);
const CHROME: Col = hex(0xdfe5ef);
const CHROME_LO: Col = hex(0x78839a);
const SKIN: Col = hex(0xfff3dc);
const SKIN_LO: Col = hex(0xd8c6a4);
const INSIDE: Col = hex(0x3a1c10);
const HICKORY: Col = hex(0xe3b873);
const HICKORY_HI: Col = hex(0xfbe7bd);
const BRONZE: Col = hex(0xe2a332);
const BRONZE_HI: Col = hex(0xffe49a);
const BRONZE_LO: Col = hex(0x9a6414);
const FELT: Col = hex(0xf4ecd8);

// ---- The things: sticks, drums, cymbals

/// A drumstick from its butt to its tip.
fn stick(fx: &mut Fx, butt: P, tip: P, h: f64) {
    let l = dist(butt, tip) / 2.0;
    let mut t = Tool::new(Place::along(up(along(butt, tip, 0.5), h), angle(butt, tip)));
    t.taper(&[(-l, 0.0), (l - 0.55, 0.0)], 0.17, 0.14, HICKORY)
        .taper(&[(l - 0.55, 0.0), (l - 0.16, 0.0)], 0.13, 0.07, HICKORY)
        .oval((l - 0.04, 0.0), 0.2, 0.14, HICKORY_HI)
        .bar(-l + 0.12, -0.17, -l + 0.5, 0.17, SHELL)
        .flat();
    fx.tool(t);
}

/// How a drum is built: how wide and how deep it is, in balls, how many lugs hold its hoops, its shell.
#[derive(Clone, Copy)]
struct Kit {
    r: f64,
    deep: f64,
    lugs: u32,
    shell: Col,
}

const TOM: Kit = Kit {
    r: 1.42,
    deep: 1.7,
    lugs: 8,
    shell: SHELL,
};

/// The drums it may throw: which one, chance decides.
const THROWN: [Kit; 3] = [
    TOM,
    Kit {
        deep: 1.15,
        lugs: 10,
        shell: STEEL,
        ..TOM
    },
    Kit {
        deep: 1.9,
        lugs: 6,
        shell: MAPLE,
        ..TOM
    },
];

/// The drum `k` at `at`, its axis running over the page at `an` and lifted off it by `tilt`: at 0 it lies on its side, at a
/// quarter turn its skin looks up, and on round. `spin` turns it about its axis, `size` is a share of its own.
fn drum(fx: &mut Fx, at: P3, an: f64, tilt: f64, spin: f64, k: &Kit, size: f64) {
    if size < 0.05 {
        return;
    }
    let (st, ct) = (sin(tilt), cos(tilt));
    let (r, half) = (k.r * size, 0.5 * k.deep * size);
    let near = if st >= 0.0 { 1.0 } else { -1.0 };
    let (xn, xf) = (near * half * ct, -near * half * ct);
    let flat = r * st.abs();
    let mut t = Tool::new(Place::along(at, an));
    // a point on its wall: `s` along its axis, at the angle `a` round it
    let wall = |s: f64, a: f64, out: f64| (s * ct - out * sin(a) * st, out * cos(a));
    let hoop = 0.12 * size;
    t.oval((xf, 0.0), flat + hoop, r + hoop, CHROME_LO).metal();
    // its wall in flat tones, so the shell keeps its colour between the lugs: lit above, dark below
    let shell_x = xf + (xn - xf) * 0.12;
    let (lo, hi) = (shell_x.min(xn), shell_x.max(xn));
    t.oval((shell_x, 0.0), flat, r, mix(k.shell, INK, 0.3)).flat();
    if hi - lo > 0.02 {
        t.bar(lo, -r, hi, r, k.shell)
            .flat()
            .bar(lo, 0.42 * r, hi, 0.74 * r, mix(k.shell, WHITE, 0.5))
            .flat()
            .bar(lo, -r, hi, -0.6 * r, mix(k.shell, INK, 0.32))
            .flat();
    }
    for i in 0..k.lugs {
        let a = f64::from(i) * TAU / f64::from(k.lugs) + spin;
        if sin(a) * ct > 0.12 {
            let (p, q) = (wall(-0.78 * half, a, r), wall(0.78 * half, a, r));
            let (m0, m1) = (wall(-0.3 * half, a, r), wall(0.3 * half, a, r));
            t.rod(p, q, 0.05 * size, CHROME_LO)
                .flat()
                .rod(m0, m1, 0.13 * size, CHROME)
                .metal();
        }
    }
    // the hoop and the skin that look at us
    t.oval((xn, 0.0), flat + hoop, r + hoop, CHROME).metal();
    if flat > 0.1 {
        t.oval((xn, 0.0), (flat - 0.06).max(0.02), r - 0.06 * size, SKIN);
        t.oval((xn, 0.0), 0.62 * flat, 0.62 * r, mix(SKIN, SKIN_LO, 0.35))
            .flat();
        t.oval((xn, 0.0), 0.5 * flat, 0.5 * r, SKIN).flat();
    }
    for i in 0..k.lugs {
        let a = f64::from(i) * TAU / f64::from(k.lugs) + spin;
        let p = wall(near * half, a, r + 0.6 * hoop);
        t.dot(p, 0.09 * size, CHROME_LO).flat();
    }
    fx.tool(t);
}

/// A cymbal of the radius `r` at `at`: its face is seen `open` wide (1 from above, 0 edge-on) across the way `an` it hangs
/// at, `turn` how far it has spun, `hot` how white a blow has made it.
fn cymbal(fx: &mut Fx, at: P3, an: f64, open: f64, r: f64, turn: f64, hot: f64) {
    if r > 0.05 {
        let wide = open.abs().max(0.06);
        face(fx, Place::along(at, an).scaled(r, r * wide), wide, turn, hot);
    }
}

/// A cymbal's face on `place`, whose page is 1 out to its edge, seen `wide` open: bronze in flat tones, for the light
/// lies on it in wedges that stand still while it spins; by its rivets it is seen to spin.
fn face(fx: &mut Fx, place: Place, wide: f64, turn: f64, hot: f64) {
    const O: P = (0.0, 0.0);
    let warm = |col: Col| mix(col, WHITE, hot);
    let mut t = Tool::new(place);
    let hoop = |k: f64| -> Vec<P> { (0..=26).map(|i| polar(O, f64::from(i) * TAU / 26.0, k)).collect() };
    let fan = |mid: f64, half: f64| {
        [
            O,
            polar(O, mid - half, 0.95),
            polar(O, mid - 0.4 * half, 0.97),
            polar(O, mid + 0.4 * half, 0.97),
            polar(O, mid + half, 0.95),
        ]
    };
    t.oval((0.0, -0.06 / wide.max(0.25)), 1.0, 1.0, warm(BRONZE_LO))
        .oval(O, 1.0, 1.0, warm(BRONZE_HI))
        .flat()
        .oval((0.02, -0.025), 0.95, 0.95, warm(BRONZE))
        .flat();
    for (mid, half, col) in [
        (0.8, 0.34, mix(BRONZE, BRONZE_HI, 0.55)),
        (0.8 + PI, 0.34, mix(BRONZE, BRONZE_HI, 0.55)),
        (0.8, 0.15, hex(0xfff4cf)),
        (0.8 + PI, 0.15, hex(0xfff4cf)),
        (0.8 + PI / 2.0, 0.3, mix(BRONZE, BRONZE_LO, 0.45)),
        (0.8 - PI / 2.0, 0.3, mix(BRONZE, BRONZE_LO, 0.45)),
    ] {
        t.slab(&fan(mid, half), warm(col)).flat();
    }
    for k in [0.84, 0.6] {
        t.taper(&hoop(k), 0.028, 0.028, warm(mix(BRONZE, BRONZE_LO, 0.7)))
            .flat();
    }
    for i in 0..5 {
        t.dot(polar(O, turn + f64::from(i) * TAU / 5.0, 0.73), 0.1, INK)
            .flat()
            .dot(polar(O, turn + f64::from(i) * TAU / 5.0, 0.73), 0.06, CHROME)
            .flat();
    }
    let lift = 0.17 * (1.0 - wide);
    t.oval((0.0, lift - 0.02), 0.33, 0.33, warm(BRONZE_LO))
        .flat()
        .oval((0.0, lift + 0.01), 0.29, 0.29, warm(BRONZE_HI))
        .flat()
        .oval((0.03, lift - 0.02), 0.23, 0.23, warm(BRONZE))
        .flat()
        .oval((0.0, lift + 0.01), 0.08, 0.08, INK)
        .flat();
    fx.tool(t);
}

/// The sizzle of a struck cymbal round `c`: short strokes of bronze running out from `r` to `r + far`, all round or
/// within `half` of the way `way`.
#[allow(clippy::too_many_arguments)] // a crash's own numbers
fn sizzle(fx: &mut Fx, c: P, h: f64, r: f64, far: f64, way: f64, half: f64, age: f64, seed: u64) {
    const LIFE: f64 = 0.62;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    let n = (half * r * 3.4).clamp(9.0, 34.0) as u64;
    for i in 0..n {
        let an = way + half * (2.0 * (i as f64 + 0.5) / n as f64 - 1.0) + 0.05 * rnd2(seed, i);
        let u = seg(age, 0.03 * rnd(seed, 40 + i), LIFE * (0.6 + 0.4 * rnd(seed, 80 + i)));
        if u >= 1.0 {
            continue;
        }
        let run = r + far * eo(u) * (0.6 + 0.4 * rnd(seed, 120 + i));
        let long = (1.25 - 0.9 * u) * (0.6 + 0.5 * rnd(seed, 160 + i));
        let (p, q) = (polar(c, an, run - long), polar(c, an, run));
        let w = 0.095 * (1.0 - 0.6 * u);
        let col = if i % 3 == 0 { BRONZE_HI } else { BRONZE };
        fx.band(h, vec![(p, 0.25 * w), (q, w)], col, 0.25, true, 1.0);
    }
}

/// The beat a shot leaves at.
fn leaves(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.gone / s.beat
}

// ---- Drumhead rings: one two three four, and a drum over the head

fn drumhead_rings(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let kit = THROWN[(s.seed % 3) as usize];
    let blow = s.blows.first().filter(|_| shot.on == On::Ball);
    count_in(fx, s, shot, &kit);
    if shot.flies() {
        fly(fx, s, shot, &kit, blow);
    } else if shot.age >= 0.0 {
        match blow {
            Some(b) => collar(fx, s, b, &kit),
            None => bounces(fx, s, shot, &kit),
        }
    }
}

/// The wind-up: its two sticks click a count of four over its head on the eighths, a drum standing ready before it, which
/// they hit off its stand.
fn count_in(fx: &mut Fx, s: &Strike, shot: &Shot, kit: &Kit) {
    let go = leaves(s, shot);
    let gone = shot.gone;
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - ei(seg(gone, 0.75, 1.0)));
    if out < 0.05 {
        return;
    }
    let first = s.since(go - 2.0);
    let click = (first / (0.5 * s.beat)).floor().clamp(0.0, 3.0);
    let since = first - click * 0.5 * s.beat;
    let near = polar(s.me, s.way, 0.7 + kit.r + 0.15);
    if gone < 0.0 {
        // the drum pops up on its stand, and trembles when it is about to be hit
        let ready = pop(seg(s.b, go - 1.2, go - 0.8));
        let nod = 0.06 * sin(s.t * 60.0) * seg(s.b, go - 0.5, go);
        if ready > 0.05 {
            for i in 0..3 {
                let foot = polar(near, s.way + f64::from(i) * TAU / 3.0 + 0.5, 1.9 * ready);
                let mut leg = Tool::new(Place::page(0.3));
                leg.rod(near, foot, 0.08, CHROME_LO).metal().dot(foot, 0.14, INK).flat();
                fx.tool(leg);
            }
            drum(
                fx,
                up((near.0 + nod, near.1), MID + 0.3),
                s.way,
                1.05,
                0.0,
                kit,
                0.95 * ready,
            );
        }
    }
    // open and shut: shut on every click, wider open before each
    let hit = seg(gone, 0.0, 0.14);
    let (open, down) = if gone < 0.0 {
        let before = seg(gone, -0.32, -0.1);
        let shut = if first < 0.0 { 0.35 } else { eo(since / (0.42 * s.beat)) };
        (lerp(0.12, 0.42 + 0.1 * click, shut), -0.55 * before)
    } else {
        (0.62, lerp(-0.55, 0.85, eo(hit)) - 0.85 * eio(seg(gone, 0.3, 0.6)))
    };
    // the two hands: on both sides of the ball, the tips crossing over its head; to strike they swing over to the drum
    let swing = eio(seg(gone, -0.3, -0.05)) * (1.0 - eio(seg(gone, 0.3, 0.6)));
    for side in [-1.0, 1.0] {
        let rest = (
            (s.me.0 + side * 1.15, s.me.1 - 0.35),
            (s.me.0 - side * (0.95 - 2.6 * open), s.me.1 - 2.45),
        );
        let strike = (
            off(s.me, s.way, 0.1 - 0.5 * down.min(0.0), side * 1.05),
            off(s.me, s.way, 2.55 + 0.5 * down, side * (0.42 + 0.5 * (-down).max(0.0))),
        );
        let butt = along(rest.0, strike.0, swing);
        let tip = along(rest.1, strike.1, swing);
        stick(fx, along(butt, tip, 1.0 - out), tip, MID + 1.6 + 1.2 * (-down).max(0.0));
    }
    if gone < 0.0 && first >= 0.0 {
        // tick
        let k = 0.55 + 0.17 * click;
        fx.star(
            up((s.me.0, s.me.1 - 1.75), MID + 2.0),
            0.95 * k,
            HICKORY_HI,
            since,
            s.seed + click as u64,
        );
        fx.pose(
            s.who,
            Pose {
                squash: -0.13 * fade(since, 0.16),
                way: PI / 2.0,
                lift: 0.25 * bump(seg(since, 0.0, 0.2)),
                ..Pose::REST
            },
        );
    } else if gone >= 0.0 {
        fx.star(up(near, MID + 0.2), 1.9, HICKORY_HI, gone, s.seed + 9);
        let back = fade(gone, 0.3);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.35 * back),
                squash: 0.12 * ring(gone, 4.0, 0.5),
                way: s.way,
                ..Pose::REST
            },
        );
    }
}

/// The drum on its way: end over end, lobbed, and down over the head at the end.
fn fly(fx: &mut Fx, s: &Strike, shot: &Shot, kit: &Kit, blow: Option<&Blow>) {
    let u = shot.u;
    let home = blow.map_or(shot.head, |b| along(shot.head, b.at, eio(seg(u, 0.62, 1.0))));
    let start = polar(s.me, s.way, 0.7 + kit.r + 0.15);
    let at = along(start, home, eo(seg(u, 0.0, 0.22)));
    let h = MID + 0.4 + 4.2 * bump(0.06 + 0.88 * u);
    let tilt = 1.05 + (1.5 * TAU + PI / 2.0 - 1.05) * u;
    fx.streaks(
        up(off(at, shot.way, -1.5, 0.0), h),
        shot.way,
        3.0,
        1.2,
        WHITE,
        0.9 * (1.0 - seg(u, 0.85, 1.0)),
    );
    drum(fx, up(at, h), shot.way, tilt, 5.0 * u, kit, 1.0);
    fx.pool(at, 2.4, SHELL, 0.45);
}

/// The drum on the enemy's head: the ball has burst up through its skin and wears it like a collar. On beat two the
/// sticks come after it and play on its rim, and its ring rolls out.
fn collar(fx: &mut Fx, s: &Strike, b: &Blow, kit: &Kit) {
    let (age, now) = (b.age, b.now);
    let seed = s.seed + 11;
    let lie = colour(s, b, Some(kit.shell));
    // it is worn through beat two, then slips off and rolls away on its hoop
    let off_at = 2.6 * s.beat;
    let gone = seg(age, off_at, off_at + 0.85);
    let rattle = (1..=3)
        .map(|i| ring(age - f64::from(i) * s.beat, 7.0, 0.45))
        .fold(0.0, |a: f64, v| if v.abs() > a.abs() { v } else { a });
    if gone <= 0.0 {
        let place = (
            b.at.0 + 0.13 * rattle,
            b.at.1 + 0.16 * ring(age, 5.0, 0.5) + 0.05 * rattle,
        );
        worn_drum(
            fx,
            place,
            0.3 * rattle + 0.2 * ring(age, 3.0, 0.7),
            kit,
            pop(seg(now, -0.02, 0.1)),
            seed,
        );
    } else {
        // on edge, rolling off the way the blow drove it
        let way = b.way;
        let p = off(b.at, way, 5.2 * eio(gone), 1.4 * gone);
        let r = kit.r * (1.0 - 0.75 * ei(gone));
        drum(
            fx,
            up(p, 0.9),
            way + PI / 2.0,
            0.55,
            6.0 * gone,
            &Kit {
                r,
                deep: 0.5 * kit.deep,
                ..*kit
            },
            1.0 - ei(gone),
        );
    }
    // the ring: the hoop's own, out over the page as far as it reaches; thin at the bonk, whole on beat two
    for (from, k) in [(0.0, 0.7), (s.beat, 1.0)] {
        let u = seg(age - from, 0.0, 0.5);
        if u > 0.0 && u < 1.0 {
            skin_ring(
                fx,
                b.at,
                1.7 + (s.reach.max(2.6) * 1.25 - 1.0) * eo(u),
                k * (1.0 - u),
                lie,
            );
        }
    }
    if age > 0.012 {
        // the burst skin
        fx.scraps(up(b.at, 2.0), age, 0.9, 9, 7.5, SKIN, seed);
    }
    // the sticks come after it: ta-dum on the rim
    for (i, side) in [(0.0, -1.0), (0.5, 1.0)] {
        let t = age - (1.0 + i) * s.beat;
        let come = eio(seg(t, -0.75 * s.beat, -0.12));
        let leave = seg(t, 0.55, 0.95);
        if come <= 0.0 || leave >= 1.0 {
            continue;
        }
        let from = b.way + PI + side * 0.95;
        let down = ei(seg(t, -0.12, 0.0)) * (1.0 - 0.7 * eo(seg(t, 0.0, 0.18)));
        let tip = polar(b.at, from, lerp(3.4, 1.55, down) + 3.5 * (1.0 - come) + 2.5 * ei(leave));
        let butt = off(tip, from + side * 0.35, 3.0, side * (0.7 - 0.7 * down));
        stick(
            fx,
            along(tip, butt, 1.0 - 0.9 * ei(leave)),
            tip,
            MID + 0.8 + 2.0 * (1.0 - down),
        );
        fx.star(
            up(polar(b.at, from, 1.7), MID + 0.5),
            1.1,
            HICKORY_HI,
            t,
            seed + 3 + i as u64,
        );
        if t >= 0.0 && !b.popped {
            fx.pose(
                b.ball,
                Pose {
                    squash: -0.12 * fade(t, 0.15),
                    way: from,
                    roll: 16.0 * side * ring(t, 3.0, 0.5),
                    ..Pose::REST
                },
            );
        }
    }
}

/// How far a worn drum leans: we look down into it and see the front of its shell.
const LEANS: f64 = 1.08;

/// The drum round the ball at `at`, leaning by `roll` to one side: the ball stands in its open top, the skin burst open
/// round it in petals (`open` of the way).
fn worn_drum(fx: &mut Fx, at: P, roll: f64, kit: &Kit, open: f64, seed: u64) {
    let up_ = -PI / 2.0 + roll;
    let hangs = polar(at, up_, -0.5 * kit.deep * cos(LEANS));
    let kit = &Kit {
        r: kit.r + 0.12,
        ..*kit
    };
    drum(fx, up(hangs, MID - 0.35), up_, LEANS, 0.4, kit, 1.0);
    let tall = sin(LEANS);
    let mut t = Tool::new(Place::facing(up(at, MID - 0.3), roll).scaled(1.0, tall));
    let r = kit.r - 0.04;
    t.oval((0.0, 0.0), r, r, INSIDE).flat();
    const PETALS: u64 = 9;
    for i in 0..PETALS {
        let an = (i as f64 + 0.3 * rnd2(seed, i)) * TAU / PETALS as f64;
        let half = 0.25 + 0.05 * rnd(seed, 20 + i);
        let tip = lerp(r - 0.85, r + 0.32 + 0.34 * rnd(seed, 30 + i), open);
        t.slab(
            &[
                polar((0.0, 0.0), an - half, r),
                polar((0.0, 0.0), an - 0.5 * half, lerp(r, tip, 0.62)),
                polar((0.0, 0.0), an + 0.12 * rnd2(seed, 50 + i), tip),
                polar((0.0, 0.0), an + 0.55 * half, lerp(r, tip, 0.55)),
                polar((0.0, 0.0), an + half, r),
            ],
            if i % 2 == 0 { SKIN } else { mix(SKIN, SKIN_LO, 0.4) },
        );
    }
    fx.tool(t);
}

/// A drum's ring rolling out flat over the page round `c`: a hoop with its lugs, cream skin inside it, `a` strong.
fn skin_ring(fx: &mut Fx, c: P, r: f64, a: f64, shell: Col) {
    let (a, w) = ((2.2 * a).min(1.0), 0.16 + 0.34 * a);
    fx.paper()
        .ring(c, r - 0.8 * w, 1.6 * w, SKIN, 0.75 * a)
        .ring(c, r, w + 0.12, INK, a)
        .ring(c, r, w, shell, a);
    let mut pen = fx.paper();
    for i in 0..10 {
        pen.disc(polar(c, f64::from(i) * TAU / 10.0 + 0.2, r), 0.62 * w, CHROME, a);
    }
    for i in 0..14u64 {
        let p = polar(c, (i as f64 + 0.5 * rnd(5, i)) * TAU / 14.0, r + 0.2);
        fx.puff(up(p, 0.3), 0.42, DUST, 1.0 - 0.8 * a, 60 + i);
    }
}

/// A drum that something else stopped (a note, a dome, the bare page): it bounces off with its skin whole, and rolls.
fn bounces(fx: &mut Fx, s: &Strike, shot: &Shot, kit: &Kit) {
    let (touch, way) = shot.at(1.0);
    let age = shot.age;
    let side = if s.seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let fly = seg(age, 0.0, 0.6);
    let roll = seg(age, 0.6, 1.9);
    let p = off(
        touch,
        way,
        -1.0 - 2.2 * eo(fly) - 1.0 * eo(roll),
        side * (1.4 * fly + 1.6 * eo(roll)),
    );
    let h = if fly < 1.0 {
        MID + 0.2 + 2.6 * bump(fly) - 0.9 * fly
    } else {
        0.8
    };
    let tilt = 1.3 + side * 5.2 * eo(fly);
    drum(
        fx,
        up(p, h),
        way + side * (0.6 * fly + 0.5 * eo(roll)),
        tilt,
        3.0 * eo(roll),
        kit,
        0.85,
    );
    let u = seg(age, 0.0, 0.5);
    if u > 0.0 && u < 1.0 {
        skin_ring(fx, touch, 0.8 + 2.0 * eo(u), 0.8 * (1.0 - u), kit.shell);
    }
    if fly >= 1.0 {
        fx.dust(p, 1.3, seg(age, 0.6, 1.05), s.seed + 3);
    }
}

// ---- DRUM ROLL: ba, dum, TSS

/// What the joke is played with: a tom, a floor tom, a cymbal.
const BA: Kit = Kit {
    r: 1.05,
    deep: 1.25,
    lugs: 6,
    shell: SHELL,
};
const DUM: Kit = Kit {
    r: 1.55,
    deep: 2.1,
    lugs: 8,
    shell: SHELL,
};
/// The cymbal's radius.
const TSS: f64 = 2.75;

fn drum_roll(fx: &mut Fx, s: &Strike) {
    let down = eio(s.on(-4.0, -2.2)) * (1.0 - eio(s.on(2.0, 3.6)));
    fx.dim(0.5 * down);
    rolls(fx, s, down);
    for shot in &s.shots {
        let b = s.blows.iter().find(|b| b.i == shot.i && shot.on == On::Ball);
        stopped(fx, s, shot);
        match shot.i % 3 {
            0 => piece(fx, s, shot, b, &BA, 0.95),
            1 => piece(fx, s, shot, b, &DUM, -0.95),
            _ => tss(fx, s, shot, b),
        }
    }
    for b in &s.blows {
        // (the cymbal is its own star)
        land(fx, s, b, if b.slot >= 4 { &CRASH } else { &BONK });
    }
    // the light stands on whoever the joke is on
    let there = eio(s.on(-2.0, -1.0)) * (1.0 - eio(s.on(2.6, 3.6)));
    fx.pool(s.to, 4.6, hex(0xffd9a0), 0.9 * there);
}

/// What a note that is in the way does: the thing knocks a burst of ink out of it.
fn stopped(fx: &mut Fx, s: &Strike, shot: &Shot) {
    if shot.on != On::Note || !(0.0..1.0).contains(&shot.age) {
        return;
    }
    let p = shot.at(1.0).0;
    fx.crown(
        up(p, LOW),
        1.5,
        (shot.age + 0.05) / 0.55,
        hex(0x2b2440),
        s.seed + shot.i as u64,
    );
    fx.scraps(up(p, 0.5), shot.age, 0.7, 5, 5.5, SCRAP, s.seed + 20 + shot.i as u64);
}

/// The roll: two sticks blurred over its own glass, wider and louder on every beat, until the last shot has left.
fn rolls(fx: &mut Fx, s: &Strike, down: f64) {
    let last = s.shots.iter().map(|shot| leaves(s, shot)).fold(-2.0, f64::max);
    let on = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(last + 0.6, last + 1.0)));
    if on < 0.05 {
        return;
    }
    let loud = 0.35 + 0.65 * s.on(-4.0, last);
    let still = s.on(last, last + 0.12);
    fx.pool(s.me, 3.6, hex(0xffd9a0), 0.9 * down * (1.0 - s.on(-1.6, -0.6)));
    for side in [-1.0, 1.0] {
        let beat = sin(s.t * 58.0 + if side > 0.0 { PI } else { 0.0 });
        let butt = (s.me.0 + side * 2.6, s.me.1 - 1.9);
        let mid = angle(butt, (s.me.0 + side * 0.3, s.me.1 - 0.55));
        let swing = |k: f64| polar(butt, mid + side * (0.26 * loud * k + 0.1 * loud), 2.75);
        // its blur: a pale fan
        let mut fan = Tool::new(Place::page(MID + 0.9));
        fan.slab(&[butt, swing(-1.0), swing(-0.3), swing(0.4), swing(1.0)], HICKORY_HI)
            .flat()
            .glass(0.55 * (1.0 - still) * on);
        fx.tool(fan);
        let tip = along(swing(beat), polar(butt, mid + side * 0.75, 2.75), still);
        stick(fx, along(tip, butt, on), tip, MID + 1.2);
    }
    let hits = fade(s.since((s.b * 4.0).floor() / 4.0), 0.1) * (1.0 - still);
    fx.pose(
        s.who,
        Pose {
            off: (0.05 * loud * sin(s.t * 90.0) * (1.0 - still), 0.0),
            squash: -0.1 * loud * hits,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if s.b < last {
        let u = (s.b * 4.0).rem_euclid(1.0);
        fx.shock(s.me, 1.5 + 1.1 * loud, u, HICKORY_HI);
    }
}

/// A drum of the joke: lobbed at the enemy, it hits with its skin, rights itself beside it and stays standing there.
/// `side` is where round the ball it lands, an angle from the way it came.
fn piece(fx: &mut Fx, s: &Strike, shot: &Shot, b: Option<&Blow>, kit: &Kit, side: f64) {
    let (touch, way) = shot.at(1.0);
    let c = b.map_or(off(touch, way, 1.0, 0.0), |b| b.at);
    let from = way + PI + side;
    // it hits with its skin, its axis at the ball; then it stands clear of it
    let hits = polar(c, from, 1.0 + 0.5 * kit.deep);
    let stands = polar(c, from, 1.35 + kit.r);
    if shot.flies() {
        let u = shot.u;
        let at = along(shot.head, hits, eio(seg(u, 0.15, 0.9)));
        let h = MID + 0.3 + (3.0 + kit.r) * bump(u);
        let an = way + (from + PI - way) * eio(seg(u, 0.4, 1.0));
        drum(
            fx,
            up(at, h),
            an,
            TAU * (1.0 + f64::from(shot.i as u32)) * (u - 1.0),
            4.0 * u,
            kit,
            1.0,
        );
        fx.streaks(
            up(off(at, shot.way, -kit.r, 0.0), h),
            shot.way,
            2.4,
            0.9 * kit.r,
            WHITE,
            0.8 * (1.0 - u),
        );
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let rise = seg(age, 0.02, 0.4);
    let at = along(hits, stands, eio(rise));
    let shake = ring(age, 6.0, 0.4) + 0.6 * ring(age - s.beat, 7.0, 0.3);
    let place = (at.0 + 0.05 * shake, at.1);
    // (floor tom: its legs)
    if kit.r > 1.3 && rise > 0.6 {
        for i in 0..3 {
            let foot = polar(place, from + f64::from(i) * TAU / 3.0 + 0.6, kit.r + 0.55);
            let mut leg = Tool::new(Place::page(0.5));
            leg.rod(place, foot, 0.1, CHROME).metal().dot(foot, 0.16, INK).flat();
            fx.tool(leg);
        }
    }
    let h = MID - 0.4 + 1.8 * bump(rise);
    drum(
        fx,
        up(place, h.clamp(LOW, MID - 0.05)),
        from + PI,
        (PI / 2.0 - 0.32) * eo(rise),
        0.2,
        kit,
        1.0,
    );
    let u = seg(age, 0.0, 0.42);
    if u > 0.0 && u < 1.0 {
        skin_ring(fx, c, 1.2 + (0.8 + 1.1 * kit.r) * eo(u), 1.0 - u, kit.shell);
    }
    fx.dust(place, 1.1 * kit.r, seg(age, 0.3, 0.8), s.seed + shot.i as u64);
}

/// TSS: the cymbal comes flat over the page, slides under the ball, and the ball sits down in it.
fn tss(fx: &mut Fx, s: &Strike, shot: &Shot, b: Option<&Blow>) {
    let (touch, way) = shot.at(1.0);
    let c = b.map_or(touch, |b| b.at);
    let r = TSS;
    if shot.flies() {
        let u = shot.u;
        let at = along(shot.head, c, eio(seg(u, 0.5, 1.0)));
        // (flat, a little tilted, spinning, small as it leaves)
        let grown = pop(seg(u, 0.0, 0.25));
        cymbal(
            fx,
            up(at, 1.2),
            0.3,
            0.8 + 0.12 * sin(9.0 * u),
            r * grown * lerp(0.7, 1.0, u),
            17.0 * shot.gone,
            0.0,
        );
        fx.streaks(
            up(off(at, shot.way, -0.8 * r, 0.0), 1.2),
            shot.way,
            3.0,
            1.8,
            BRONZE_HI,
            0.9,
        );
        if let Some(b) = b.filter(|b| !b.popped) {
            // the ball is still in the air from the last one, and comes down on it
            let hop = seg(shot.age, -0.72 * s.beat, 0.0);
            fx.pose(
                b.ball,
                Pose {
                    lift: 4.2 * bump(hop),
                    roll: 200.0 * hop,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let now = b.map_or(age, |b| b.now);
    // it swings out like a struck cymbal: one side down, then the other, turning slower and slower
    let wob = ring(age, 3.4, 1.6);
    let hang = 0.5 + 4.0 * eo(age / 1.6);
    let hot = 0.4 * fade(now, 0.16);
    cymbal(
        fx,
        up(c, MID - 0.25),
        hang,
        0.97 - 0.2 * wob.abs(),
        r * (1.0 + 0.05 * wob),
        2.0 + 5.0 * eo(age / 1.8),
        hot,
    );
    sizzle(fx, c, MID - 0.3, r - 0.2, 2.6, way, PI, now, s.seed + 5);
    sizzle(fx, c, MID - 0.3, r - 0.2, 1.8, way + 0.1, PI, age - 0.16, s.seed + 6);
    fx.flash(up(c, 2.6), BRONZE_HI, 1.5, 4.0, now);
    if let Some(b) = b.filter(|b| !b.popped) {
        fx.pose(
            b.ball,
            Pose {
                lift: 1.1 * bump(seg(age, 0.0, 0.24)),
                off: (0.1 * wob, 0.06 * ring(age, 5.1, 1.2)),
                ..Pose::REST
            },
        );
    }
}

/// What the joke leaves: three round prints that overlap, small, big, biggest, the last with a cymbal's grooves.
fn prints(fx: &mut Fx, s: &Strike) {
    for shot in s.shots.iter().filter(|shot| shot.age >= 0.0) {
        let (touch, way) = shot.at(1.0);
        let c = off(touch, way, 1.0, 0.0);
        if !fx.seen(c, 4.0) {
            continue;
        }
        let a = 0.55 * seg(shot.age, 0.05, 0.4);
        let mut pen = fx.stain();
        match shot.i % 3 {
            0 => {
                pen.ring(polar(c, way + PI + 0.95, 2.4), 1.0, 0.16, hex(0xd9a77a), a);
            }
            1 => {
                pen.ring(polar(c, way + PI - 0.95, 2.9), 1.5, 0.2, hex(0xd9a77a), a);
            }
            _ => {
                for k in [1.0, 0.86, 0.68, 0.5] {
                    pen.ring(c, TSS * k, if k > 0.95 { 0.2 } else { 0.08 }, hex(0xdcae62), a);
                }
            }
        }
    }
}

// ---- CRASH CYMBAL: one before each of its own, and the last one for the enemy

/// How far before its ball a cymbal stands, and how big it is.
const STANDS: f64 = 1.72;
const GUARD: f64 = 1.75;

/// The way the balls of the side `side` look at the enemy's.
fn ahead(side: usize) -> f64 {
    if side == 0 { 0.0 } else { PI }
}

fn crash_cymbal(fx: &mut Fx, s: &Strike) {
    for (j, g) in s.given.iter().filter(|g| g.what == Wear::Shield).enumerate() {
        if g.age < 0.0 {
            dealt(fx, s, g.at, j);
        }
    }
    for q in s.blows.iter().filter(|q| q.landed()) {
        // (the shared star of a special has a frame of ink behind it: a flash)
        fx.star(up(q.rim, MID + 1.0), 1.5, s.col, q.now, s.seed + q.i as u64);
    }
    let Some(shot) = s.shots.first() else { return };
    dealer(fx, s, shot);
    let b = s.blows.first().filter(|_| shot.on == On::Ball);
    if shot.flies() {
        // edge first, spinning flat over the page like a thrown plate
        let u = shot.u;
        let at = shot.at(lerp(u, ei(u), 0.35)).0;
        let grown = pop(seg(u, 0.0, 0.12));
        cymbal(
            fx,
            up(at, MID + 0.6 + 0.8 * bump(u)),
            shot.way + 0.35 * sin(8.0 * shot.gone),
            0.62 + 0.16 * sin(11.0 * shot.gone),
            1.5 * grown,
            24.0 * shot.gone,
            0.0,
        );
        fx.streaks(
            up(off(at, shot.way, -1.2, 0.0), MID + 0.6),
            shot.way,
            3.6,
            1.1,
            BRONZE_HI,
            0.95,
        );
        fx.pool(at, 2.4, BRONZE_HI, 0.5);
    } else if shot.age >= 0.0 {
        crashes(fx, s, shot, b);
    }
}

/// The dealer: a flick of the ball toward each of its own as a cymbal leaves it.
fn dealer(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let mut turn = Pose::REST;
    for j in 0..s.given.len() {
        let since = s.since(-3.9 + 0.5 * j as f64);
        let to = s.given[j].at;
        let way = if dist(to, s.me) > 0.5 { angle(s.me, to) } else { s.way };
        let k = fade(since, 0.25);
        turn.off = (turn.off.0 + 0.3 * k * cos(way), turn.off.1 + 0.3 * k * sin(way));
        turn.roll += 28.0 * ring(since, 2.4, 0.35);
    }
    let k = fade(shot.gone, 0.3);
    turn.off = (turn.off.0 + 0.4 * k * cos(s.way), turn.off.1 + 0.4 * k * sin(s.way));
    let wind = seg(shot.gone, -0.4, 0.0) * (1.0 - seg(shot.gone, 0.0, 0.05));
    turn.roll -= 40.0 * wind - 40.0 * ring(shot.gone, 2.0, 0.4);
    fx.pose(s.who, turn);
    if wind > 0.0 {
        // the last one, held back beside it
        let at = off(s.me, s.way, 0.2 - 0.5 * wind, 1.9);
        cymbal(
            fx,
            up(at, MID + 1.0),
            s.way + 0.6 * wind,
            0.55,
            1.5 * pop(wind.min(1.0)),
            4.0 * wind,
            0.0,
        );
    }
}

/// A cymbal on its way to the ball at `at`, the `j`th to be dealt: it sails out flat, tips up on its stand before the
/// ball, shivers and is choked.
fn dealt(fx: &mut Fx, s: &Strike, at: P, j: usize) {
    let since = s.since(-3.9 + 0.5 * j as f64);
    if since < 0.0 {
        return;
    }
    let way = ahead(s.side);
    let place = polar(at, way, STANDS);
    let fly = seg(since, 0.0, 0.62 * s.beat);
    let up_ = seg(since, 0.62 * s.beat, 1.0 * s.beat);
    if fly < 1.0 {
        let p = along(s.me, place, eio(fly));
        let h = MID + 0.5 + 2.2 * bump(fly);
        cymbal(
            fx,
            up(p, h),
            way + PI / 2.0,
            0.9,
            GUARD * lerp(0.45, 1.0, eo(fly)),
            16.0 * since,
            0.0,
        );
        return;
    }
    let ting = since - 1.0 * s.beat;
    let tip = 0.9 + (0.34 - 0.9) * eio(up_) + 0.2 * ring(ting, 7.0, 0.45);
    guard(
        fx,
        place,
        way,
        tip,
        16.0 * 0.62 * s.beat + 3.0 * eo(up_),
        0.45 * fade(ting, 0.15),
        pop(up_),
        0.0,
    );
    fx.dust(
        place,
        0.9,
        seg(since, 0.62 * s.beat, 0.62 * s.beat + 0.4),
        s.seed + j as u64,
    );
}

/// A cymbal standing at `p` looking `way`, its face `open` wide; `legs` how far its stand is out, `back` how far a blow has
/// swung it back.
#[allow(clippy::too_many_arguments)] // a stand's own numbers
fn guard(fx: &mut Fx, p: P, way: f64, open: f64, turn: f64, hot: f64, legs: f64, back: f64) {
    if legs > 0.05 {
        for i in 0..3 {
            let foot = polar(p, way + PI / 2.0 + f64::from(i) * TAU / 3.0, 1.15 * legs);
            let mut leg = Tool::new(Place::page(0.3));
            leg.rod(p, foot, 0.09, CHROME).metal().dot(foot, 0.15, INK).flat();
            fx.tool(leg);
        }
    }
    let at = off(p, way, -0.55 * back, 0.0);
    // (seen from above it leans: its face looks up and at the enemy)
    let mut place = Place::along(up(at, MID + 0.35), way + PI / 2.0);
    place.y = (cos(way), sin(way));
    let wide = open.max(0.12);
    face(fx, place.scaled(GUARD, GUARD * wide), wide, turn, hot);
    let nut = off(at, way, 0.12, 0.0);
    let mut t = Tool::new(Place::facing(up(nut, MID + 0.5), way));
    t.rod((0.0, -0.22), (0.0, 0.22), 0.09, CHROME).metal();
    fx.tool(t);
}

/// The last cymbal hits: edge first, a crash of strokes; then it drops flat and wobbles to rest like a coin.
fn crashes(fx: &mut Fx, s: &Strike, shot: &Shot, b: Option<&Blow>) {
    let (touch, way) = shot.at(1.0);
    let (age, now) = (shot.age, b.map_or(shot.age, |b| b.now));
    let r = 1.5;
    sizzle(fx, touch, MID + 0.2, 0.7, 2.9, way + PI, 1.5, now, s.seed + 7);
    sizzle(fx, touch, MID + 0.2, 0.7, 2.0, way + PI, 1.7, age - 0.14, s.seed + 8);
    fx.flash(up(touch, 2.4), BRONZE_HI, 1.5, 3.4, now);
    let fly = seg(age, 0.03, 0.5);
    let side = if s.seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let p = off(touch, way, -1.05 - 1.7 * eo(fly), side * 1.3 * eo(fly));
    if fly < 1.0 {
        let h = MID + 0.5 + 2.4 * bump(fly) - 1.6 * fly;
        // (stuck in the blow it stands on its edge and shivers)
        let shiver = 0.1 * ring(now, 14.0, 0.3);
        let open = 0.2 + shiver + 0.75 * bump(1.5 * fly).max(0.0);
        cymbal(
            fx,
            up(p, h),
            way + 0.2 + 5.0 * fly,
            open,
            r,
            7.0 * fly,
            0.35 * fade(now, 0.14),
        );
        return;
    }
    // the coin: it leans less and less and runs round faster and faster, then lies still
    let u = seg(age, 0.5, 0.5 + 2.2 * s.beat);
    let lean = 0.62 * (1.0 - u).sqrt();
    let run = 5.0 + 26.0 * u * u;
    let last = if u >= 1.0 { 0.0 } else { lean };
    cymbal(fx, up(p, 0.4), run, 1.0 - 0.75 * last, r, 0.6 * run, 0.0);
    if u < 1.0 {
        fx.arc3(
            up(p, 0.3),
            r + 0.35,
            run - 0.5,
            run + 0.5,
            0.18,
            BRONZE_HI,
            0.8 * (1.0 - u),
        );
    }
}

/// The cymbal before a ball for as long as it guards it, a glint running round it, and the crash that ends it.
fn shield(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let way = ahead(w.side);
    let p = polar(w.at, way, STANDS);
    let turn = 2.0 + 1.1 * w.t;
    let Some(gone) = w.ended else {
        // it sways on the beat
        let sway = 0.05 * sin(TAU * w.b / 2.0);
        guard(
            fx,
            p,
            way,
            0.34 + sway + 0.12 * ring(w.age, 6.0, 0.4),
            turn,
            0.5 * fade(w.age, 0.18),
            1.0,
            0.0,
        );
        return;
    };
    let Some(blow) = w.blow else {
        // its ball is gone, or nobody came: it falls flat
        let u = seg(gone, 0.0, 0.5);
        guard(fx, p, way, lerp(0.34, 0.95, eo(u)), turn, 0.0, 1.0 - u, 0.0);
        return;
    };
    // CRASH: it swings back and forth, the strokes run out before it; then it drops and is gone
    let swing = ring(gone, 2.6, 0.9);
    let drop = seg(gone, 0.62, 1.15);
    if drop < 1.0 {
        guard(
            fx,
            p,
            way,
            (0.34 + 0.75 * swing.abs() + 0.5 * drop).min(1.0),
            turn + 9.0 * eo(gone),
            0.9 * fade(gone, 0.2),
            1.0 - drop,
            swing + 0.4 * fade(gone, 0.1),
        );
    }
    let from = blow + PI;
    sizzle(fx, p, MID + 0.2, 1.2, 3.4, from, 1.5, gone, w.seed + 3);
    sizzle(fx, p, MID + 0.2, 1.2, 2.4, from, 1.6, gone - 0.15, w.seed + 4);
    sizzle(fx, p, MID + 0.2, 1.2, 1.8, from, 1.4, gone - 0.32, w.seed + 5);
    fx.shock(p, 4.0, seg(gone, 0.0, 0.36), BRONZE_HI);
    fx.flash(up(p, 2.6), BRONZE_HI, 1.7, 3.6, gone);
}

/// What the cymbals leave: a thin crescent pressed in the paper before every ball that had one.
fn crescents(fx: &mut Fx, s: &Strike) {
    for g in s.given.iter().filter(|g| g.what == Wear::Shield && g.age >= 0.0) {
        let way = ahead(s.side);
        let c = polar(g.at, way, STANDS - 1.0);
        fx.stain().arc(c, 1.9, 0.16, way - 0.85, way + 0.85, hex(0xdcae62), 0.6);
    }
}

// ---- DOUBLE KICK: a bass drum screwed on round the enemy, and two giant beaters

/// How far out the bass drum's hoop lies.
const HOOP: f64 = 3.35;
/// How many claws hold it.
const CLAWS: u32 = 8;

fn double_kick(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    fx.no_ring();
    let out = 1.0 - ei(s.on(3.4, 4.2));
    let booms = kicks(s);
    // how far down the skin is: a dish under each boom
    let dish = booms.iter().map(|&t| fade(s.age - t, 0.3)).fold(0.0, f64::max);
    skin(fx, s, c, out, dish);
    for (i, &t) in booms.iter().enumerate() {
        beater(fx, s, c, i, s.age - t);
        let age = s.age - t;
        if (0.0..1.0).contains(&age) {
            fx.ripple(c, 0.6 + 9.0 * age, 1.9, 2.0, 0.5 * (1.0 - age));
            for j in 0..16u64 {
                let an = (j as f64 + 0.6 * rnd(s.seed + i as u64, j)) * TAU / 16.0;
                let u = seg(age, 0.0, 0.5 + 0.2 * rnd(s.seed, 30 + j));
                fx.puff(
                    up(polar(c, an, HOOP + 0.3 + 0.9 * eo(u)), 0.3),
                    0.5,
                    DUST,
                    u,
                    s.seed + j,
                );
            }
        }
        let hop = bump(seg(age, 0.03, 0.27));
        if hop > 0.0 {
            // everything that lies on the page jumps
            for m in s.foes.iter().chain(&s.mates) {
                if s.blows.iter().all(|b| b.ball != m.ball) {
                    fx.pose(
                        m.ball,
                        Pose {
                            lift: 1.3 * hop,
                            roll: 6.0 * hop * rnd2(s.seed, m.ball as u64),
                            ..Pose::REST
                        },
                    );
                }
            }
        }
    }
    kicked(fx, s, c, &booms);
    // the drummer: both feet on the pedals, harder on every beat
    let beat = s.b.floor();
    if s.b < 1.0 {
        let u = s.b - beat;
        let k = 0.4 + 0.15 * (beat + 4.0);
        let since = s.since(beat);
        fx.pose(
            s.who,
            Pose {
                lift: 1.5 * k * bump(seg(u, 0.45, 1.0)),
                squash: -0.24 * k * fade(since, 0.2),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.dust(s.me, 1.5, seg(since, 0.0, 0.4), s.seed + (beat + 9.0) as u64);
    }
}

/// When its kicks land, seconds from the one: as its blows do, or both on their eighths where it hit nobody.
fn kicks(s: &Strike) -> [f64; 2] {
    [0.0, 0.5 * s.beat]
}

/// The bass drum: its hoop slams down round the enemy, its claws are screwed tight a pair a beat, the paper inside is its
/// skin.
fn skin(fx: &mut Fx, s: &Strike, c: P, out: f64, dish: f64) {
    let land = s.since(-4.0) - 0.16;
    let fall = 1.0 - ei(seg(land, -0.16, 0.0));
    let white = eo(seg(land, 0.0, 0.25)) * out;
    if white > 0.0 {
        let tight = s.on(-3.5, -0.5);
        let r = HOOP - 0.1;
        let mut pen = fx.paper();
        pen.disc(c, r, WHITE, white);
        pen.ring(c, r - 0.4, 0.1, mix(SKIN, SKIN_LO, 0.9), 0.9 * white);
        pen.poly(&badge(c, 2.05), mix(SHELL, INK, 0.25), white)
            .poly(&badge(c, 1.86), SHELL, white);
        // the dish: dark at its foot, on the side away from the lamp
        if dish > 0.02 {
            for (k, a) in [(0.9, 0.2), (0.7, 0.26), (0.5, 0.34)] {
                pen.disc(c, r * k, hex(0x8a6238), a * dish * white);
            }
        }
        // creases that are pulled out of it as it goes tight
        for i in 0..CLAWS {
            let a = (f64::from(i) + 0.5) * TAU / f64::from(CLAWS);
            let long = 1.5 * (1.0 - tight);
            if long > 0.05 {
                pen.stroke(
                    &[polar(c, a, r - 0.1), polar(c, a + 0.12, r - 0.1 - long)],
                    0.16,
                    0.03,
                    SKIN_LO,
                    white,
                );
            }
        }
        // a sound ring standing on it after every boom
        for (n, t) in kicks(s).into_iter().chain([2.0 * s.beat, 3.0 * s.beat]).enumerate() {
            let u = seg(s.age - t, 0.0, 0.42);
            if u > 0.0 && u < 1.0 {
                let k = if n < 2 { 1.0 } else { 0.6 };
                pen.ring(
                    c,
                    0.8 + (r - 0.9) * eo(u),
                    0.34 * k * (1.0 - u),
                    SHELL,
                    (1.6 * (1.0 - u)).min(1.0) * white,
                );
            }
        }
    }
    if out < 0.05 {
        return;
    }
    // the hoop: orange, a chrome claw at every lug, each pair turned home on its beat
    let slack = 0.16 * (1.0 - s.on(-3.2, -0.8)) + 0.1 * dish;
    let r = HOOP + slack + 0.05 * ring(land, 8.0, 0.35);
    let h = 0.5 + 6.5 * fall;
    let mut t = Tool::new(Place::facing(up(c, h), 0.0).scaled(out, out));
    let ring_pts: Vec<P> = (0..=40)
        .map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 40.0, r))
        .collect();
    t.taper(&ring_pts, 0.27, 0.27, SHELL).metal();
    for i in 0..CLAWS {
        let a = (f64::from(i) + 0.5) * TAU / f64::from(CLAWS);
        let home = s.since(-3.0 + 0.5 * f64::from(i % 4));
        let turned = 2.4 * eo(seg(home, -0.1, 0.12));
        let reach = 0.42 - 0.12 * eo(seg(home, 0.0, 0.1));
        let (p, q) = (polar((0.0, 0.0), a, r - reach), polar((0.0, 0.0), a, r + 0.55));
        t.rod(p, q, 0.17, CHROME).metal();
        let wing = |k: f64| off(q, a, 0.0, k * cos(turned));
        t.rod(wing(-0.34), wing(0.34), 0.1, CHROME_LO).metal();
    }
    fx.tool(t);
    for j in 0..14u64 {
        let u = seg(land, 0.0, 0.45);
        if u > 0.0 {
            let an = (j as f64 + 0.6 * rnd(s.seed, j)) * TAU / 14.0;
            fx.puff(
                up(polar(c, an, HOOP + 0.4 + 0.7 * eo(u)), 0.3),
                0.45,
                DUST,
                u,
                s.seed + j,
            );
        }
    }
}

/// The five-pointed star printed on the skin round `c`, `r` out to its points: the enemy stands on it.
fn badge(c: P, r: f64) -> Vec<P> {
    (0..10)
        .map(|i| {
            let k = if i % 2 == 0 { 1.0 } else { 0.5 };
            polar(c, f64::from(i) * TAU / 10.0 - PI / 2.0, r * k)
        })
        .collect()
}

/// One of the two beaters, `age` since its kick lands: drawn back high over the lower edge of the picture, down on the
/// skin beside the ball, and up again.
fn beater(fx: &mut Fx, s: &Strike, c: P, i: usize, age: f64) {
    let side = if i == 0 { -1.0 } else { 1.0 };
    let come = eio(s.on(-2.4, -1.4));
    let away = ei(seg(age, 0.32, 0.95));
    if come <= 0.0 || away >= 1.0 {
        return;
    }
    // cocked: it draws back a little farther on every beat, then it holds its breath
    let cock = 0.5 * eo(s.on(-1.4, -1.0)) + 0.5 * eo(s.on(-1.0, -0.6));
    let down = ei(seg(age, -0.13, 0.0)) * (1.0 - 0.55 * eo(seg(age, 0.05, 0.3)));
    let high = lerp(6.2 + 1.3 * cock, 0.95, down) + 3.0 * away;
    let rest = (c.0 + side * (3.0 + 0.4 * cock), c.1 + 3.9 + 0.7 * cock);
    let hits = (c.0 + side * 1.35, c.1 + 1.5);
    let mut at = along(rest, hits, down);
    at.1 += 7.0 * (1.0 - come) + 8.0 * away;
    let foot = (c.0 + side * 3.4, c.1 + 15.0);
    let an = angle(foot, at);
    let mut t = Tool::new(Place::along(up(at, high), an));
    // the chrome shaft out of the picture, the memory lock on it, the felt head on its hub
    t.rod((-13.0, 0.0), (-0.9, 0.0), 0.2, CHROME)
        .metal()
        .bar(-4.3, -0.42, -3.6, 0.42, CHROME_LO)
        .metal();
    let flat = 1.0 - 0.2 * fade(age, 0.12);
    let head = |k: f64, by: f64| -> Vec<P> {
        (0..30)
            .map(|i| {
                let a = f64::from(i) * TAU / 30.0;
                // (a round, fat felt, a little flat before and behind)
                let (x, y) = (cos(a), sin(a));
                let fat = 1.0 / (x.powi(4) + y.powi(4)).sqrt().sqrt();
                (by + 1.12 * k * flat * x * fat, 1.38 * k * y * fat)
            })
            .collect()
    };
    t.slab(&head(1.0, 0.0), mix(FELT, SKIN_LO, 0.55))
        .slab(&head(0.92, 0.03), FELT)
        .slab(&[(-0.42, -1.36), (0.1, -1.38), (0.1, 1.38), (-0.42, 1.36)], SHELL)
        .slab(&head(0.4, 0.55), mix(FELT, SKIN_LO, 0.35))
        .flat();
    fx.tool(t);
    if age > 0.0 {
        for j in 0..5u64 {
            let u = seg(age, 0.0, 0.55 + 0.2 * rnd(s.seed, j));
            let p = polar(hits, rnd(s.seed + i as u64, 10 + j) * TAU, 0.9 + 1.5 * eo(u));
            fx.puff(up(p, 1.4), 0.4, FELT, u, s.seed + 70 + j);
        }
    }
}

/// The enemy, kicked: the first throws it up, the second hits it in the air and sends it up to the lens; it falls back on
/// the skin and bounces there, lower every beat, as a pea does on a drum.
fn kicked(fx: &mut Fx, s: &Strike, c: P, booms: &[f64]) {
    let before = s.on(-3.4, 0.0);
    let who = s.blows.first().map(|b| b.ball);
    if s.age < 0.0 {
        if let Some(ball) = who {
            // it trembles on the tightening skin
            let k = 0.05 * before;
            fx.pose(
                ball,
                Pose {
                    off: (k * sin(s.t * 80.0), 0.0),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    let second = booms.get(1).copied().unwrap_or(0.25);
    let (peak, falls) = (second + 0.8 * s.beat, 2.0 * s.beat);
    for b in s.blows.iter().filter(|b| b.i == 0 || b.ball != s.blows[0].ball) {
        let gone = s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed());
        if gone || !b.landed() || dist(b.at, c) > 0.5 {
            continue;
        }
        let t = s.age;
        let (lift, size) = if t < second {
            let u = seg(t, 0.0, second);
            (3.4 * eo(u), 0.12 * eo(u))
        } else if t < falls {
            let up_ = eo(seg(t, second, peak));
            let down = ei(seg(t, peak, falls));
            let k = up_ * (1.0 - down);
            (3.4 * (1.0 - down) + 3.6 * k, 0.12 * (1.0 - down) + 0.4 * k)
        } else {
            let n = ((t - falls) / s.beat).floor();
            let u = (t - falls) / s.beat - n;
            let high = [2.4, 1.1, 0.4, 0.0][(n as usize).min(3)];
            (high * bump(u), 0.0)
        };
        let lands = (0..3)
            .map(|n| fade(t - falls - f64::from(n) * s.beat, 0.12))
            .fold(0.0, f64::max);
        fx.pose(
            b.ball,
            Pose {
                lift,
                size: 1.0 + size - 0.12 * lands,
                squash: 0.0,
                roll: 540.0 * eio(seg(t, 0.0, falls)),
                ..Pose::REST
            },
        );
    }
}

/// What the kicks leave: the hoop's print with its claws, two dents of felt, and the dust in the figure a drum's skin
/// shakes it into.
fn skin_print(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let a = seg(s.age, 0.6, 1.6);
    if a <= 0.0 || !fx.seen(c, HOOP + 1.0) {
        return;
    }
    let mut pen = fx.stain();
    pen.ring(c, HOOP, 0.42, hex(0xe0b48c), 0.7 * a);
    for i in 0..CLAWS {
        let an = (f64::from(i) + 0.5) * TAU / f64::from(CLAWS);
        pen.line(
            polar(c, an, HOOP - 0.4),
            polar(c, an, HOOP + 0.6),
            0.24,
            hex(0xc7a98c),
            0.8 * a,
        );
    }
    for side in [-1.0, 1.0] {
        pen.oval((c.0 + side * 1.35, c.1 + 1.6), 1.0, 0.8, 0.0, hex(0xd9c3a2), 0.7 * a);
    }
    let mut pen = fx.paper();
    for i in 0..96u64 {
        let an = i as f64 * TAU / 96.0;
        let r = (HOOP - 1.0) * (0.72 + 0.24 * cos(4.0 * an)) + 0.12 * rnd2(s.seed, i);
        let k = 0.05 + 0.05 * rnd(s.seed, 200 + i);
        pen.disc(polar(c, an, r), k + 0.03, hex(0x9a7a58), 0.5 * a)
            .disc(polar(c, an, r), k, SCRAP, a);
    }
}
