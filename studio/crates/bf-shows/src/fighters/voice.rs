//! VOICE's show ([`Show`]), shown to viewers as MIC: its four attacks as Bar Fight's page draws them. All four are its
//! Boxing moves in their karaoke neon: dark plates, glass tubes in cyan, pink and gold. Its words are the things it
//! throws, and whoever stands in their way ends up as the O.
//!
//! - Ordinary, Karaoke line (steps, area (small)): the bouncing ball of a sing-along hops from word to word, each
//!   lighting up under it, and the last word has a hole in it where the enemy stands: Y(O)U!
//! - LV2, DOO-WOP (3 shots): three backing singers in quiffs and bow ties slide in behind it and sway; each throws its
//!   word, a neon sign, DOO, WOP, and all together SH-BOOM!; the signs break and their O's stay on the ball like hoops.
//! - LV3, WORD STEPS (trap): it sings the ball up a stair of blocks, DO RE MI FA SO LA TI, a step an eighth; then the
//!   stair pops away under it, it hangs in the air for a moment, looks down, and falls.
//! - LOW, MIC DROP (crash): its microphone rises before the lens until it is longer than the page is high, and is let go:
//!   it lands on its head, everything on the page hops, it topples and feeds back.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, LOW, MID, P3, Pen, Place, Pose, SILVER, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    colour, hex, jagged, land, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(karaoke).hit(NEON),
    lv2: Act::new(doo_wop).marks(broken_tubes).hit(Hit::NONE),
    lv3: Act::new(word_steps).marks(last_step).hit(NEON),
    low: Act::new(mic_drop).marks(waffle).hit(NEON),
    wears: Some(stairs),
};

/// What a neon sign does as it breaks.
const NEON: Hit = Hit::FULL.in_col(hex(0xff8ae0));
const CYAN: Col = hex(0x46beff);
const PINK: Col = hex(0xff46c8);
const GOLD: Col = hex(0xffd23c);
/// A plate not lit yet, and lit.
const NIGHT: Col = hex(0x150d2e);
const NIGHT_LIT: Col = hex(0x3a0c4a);

// ---- the neon: letters bent out of glass tube

/// The tubes of the letter `c`, a capital 1 high, and how wide it is.
fn letter(c: char) -> (&'static [&'static [P]], f64) {
    match c {
        'A' => (
            &[
                &[
                    (0.0, 0.0),
                    (0.0, 0.62),
                    (0.2, 1.0),
                    (0.44, 1.0),
                    (0.64, 0.62),
                    (0.64, 0.0),
                ],
                &[(0.0, 0.4), (0.64, 0.4)],
            ],
            0.64,
        ),
        'B' => (
            &[
                &[
                    (0.4, 0.53),
                    (0.0, 0.53),
                    (0.0, 1.0),
                    (0.4, 1.0),
                    (0.55, 0.87),
                    (0.55, 0.66),
                    (0.4, 0.53),
                ],
                &[
                    (0.4, 0.53),
                    (0.6, 0.38),
                    (0.6, 0.14),
                    (0.42, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.53),
                ],
            ],
            0.6,
        ),
        'D' => (
            &[&[
                (0.0, 0.0),
                (0.0, 1.0),
                (0.36, 1.0),
                (0.62, 0.74),
                (0.62, 0.26),
                (0.36, 0.0),
                (0.0, 0.0),
            ]],
            0.62,
        ),
        'E' => (
            &[
                &[(0.54, 1.0), (0.0, 1.0), (0.0, 0.0), (0.54, 0.0)],
                &[(0.0, 0.52), (0.44, 0.52)],
            ],
            0.54,
        ),
        'F' => (
            &[&[(0.54, 1.0), (0.0, 1.0), (0.0, 0.0)], &[(0.0, 0.52), (0.42, 0.52)]],
            0.54,
        ),
        'G' => (
            &[&[
                (0.6, 0.82),
                (0.42, 1.0),
                (0.2, 1.0),
                (0.0, 0.76),
                (0.0, 0.24),
                (0.2, 0.0),
                (0.44, 0.0),
                (0.62, 0.2),
                (0.62, 0.44),
                (0.36, 0.44),
            ]],
            0.62,
        ),
        'H' => (
            &[
                &[(0.0, 0.0), (0.0, 1.0)],
                &[(0.6, 0.0), (0.6, 1.0)],
                &[(0.0, 0.52), (0.6, 0.52)],
            ],
            0.6,
        ),
        'I' => (&[&[(0.06, 0.0), (0.06, 1.0)]], 0.12),
        'L' => (&[&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.0)]], 0.5),
        'M' => (&[&[(0.0, 0.0), (0.0, 1.0), (0.4, 0.42), (0.8, 1.0), (0.8, 0.0)]], 0.8),
        'N' => (&[&[(0.0, 0.0), (0.0, 1.0), (0.62, 0.0), (0.62, 1.0)]], 0.62),
        'O' => (
            &[&[
                (0.22, 0.0),
                (0.0, 0.24),
                (0.0, 0.76),
                (0.22, 1.0),
                (0.46, 1.0),
                (0.68, 0.76),
                (0.68, 0.24),
                (0.46, 0.0),
                (0.22, 0.0),
            ]],
            0.68,
        ),
        'P' => (
            &[&[
                (0.0, 0.0),
                (0.0, 1.0),
                (0.4, 1.0),
                (0.58, 0.84),
                (0.58, 0.6),
                (0.4, 0.44),
                (0.0, 0.44),
            ]],
            0.58,
        ),
        'R' => (
            &[
                &[
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (0.4, 1.0),
                    (0.58, 0.84),
                    (0.58, 0.62),
                    (0.4, 0.46),
                    (0.0, 0.46),
                ],
                &[(0.3, 0.46), (0.6, 0.0)],
            ],
            0.6,
        ),
        'S' => (
            &[&[
                (0.57, 0.84),
                (0.42, 1.0),
                (0.16, 1.0),
                (0.0, 0.84),
                (0.0, 0.68),
                (0.14, 0.55),
                (0.44, 0.46),
                (0.58, 0.32),
                (0.58, 0.16),
                (0.42, 0.0),
                (0.14, 0.0),
                (0.0, 0.16),
            ]],
            0.58,
        ),
        'T' => (&[&[(0.0, 1.0), (0.64, 1.0)], &[(0.32, 1.0), (0.32, 0.0)]], 0.64),
        'U' => (
            &[&[
                (0.0, 1.0),
                (0.0, 0.22),
                (0.2, 0.0),
                (0.42, 0.0),
                (0.62, 0.22),
                (0.62, 1.0),
            ]],
            0.62,
        ),
        'W' => (
            &[&[(0.0, 1.0), (0.18, 0.0), (0.45, 0.66), (0.72, 0.0), (0.9, 1.0)]],
            0.9,
        ),
        'Y' => (
            &[&[(0.0, 1.0), (0.32, 0.48), (0.64, 1.0)], &[(0.32, 0.48), (0.32, 0.0)]],
            0.64,
        ),
        '-' => (&[&[(0.0, 0.48), (0.36, 0.48)]], 0.36),
        _ => (&[&[(0.08, 1.0), (0.08, 0.36)], &[(0.08, 0.04), (0.08, 0.0)]], 0.16),
    }
}

/// Between two letters.
const GAP: f64 = 0.3;

/// Where each letter of `word` begins, its capitals 1 high, and how wide it is all together.
fn set(word: &str) -> (Vec<(char, f64)>, f64) {
    let mut x = 0.0;
    let mut out = Vec::new();
    for c in word.chars() {
        out.push((c, x));
        x += letter(c).1 + GAP;
    }
    (out, (x - GAP).max(0.0))
}

/// How a tube is lit: its colour, how much of it is white hot, how thick it is (its radius), and whether it stands free
/// (outlined, throwing a shadow) or lies on a dark plate.
#[derive(Clone, Copy)]
struct Tube {
    col: Col,
    core: f64,
    r: f64,
    free: bool,
}

/// The letter `c` with its foot at `at` of the page of `place`, `k` high.
fn glyph(fx: &mut Fx, place: Place, c: char, at: P, k: f64, tube: Tube) {
    let coats: &[bool] = if tube.free { &[true, false] } else { &[false] };
    for &ink in coats {
        for line in letter(c).0 {
            let pts: Vec<(P, f64)> = line
                .iter()
                .map(|p| (place.point((at.0 + k * p.0, at.1 + k * p.1)), tube.r))
                .collect();
            let core = if ink { 0.0 } else { tube.core };
            fx.band(place.at.2, pts, tube.col, core, ink, 1.0);
        }
    }
}

/// A dark plate `w` to each side and `h` up and down, its corners cut, a tube of `rim` round it.
fn plate(fx: &mut Fx, place: Place, w: f64, h: f64, fill: Col, rim: Col, core: f64) {
    let cut = 0.24_f64.min(0.4 * h);
    let shape = |g: f64| {
        let (w, h) = (w - g, h - g);
        vec![
            (cut - w, h),
            (w - cut, h),
            (w, h - cut),
            (w, cut - h),
            (w - cut, -h),
            (cut - w, -h),
            (-w, cut - h),
            (-w, h - cut),
        ]
    };
    let mut t = Tool::new(place);
    t.slab(&shape(0.0), fill);
    fx.tool(t);
    let mut line: Vec<(P, f64)> = shape(0.17).into_iter().map(|p| (place.point(p), 0.055)).collect();
    line.push(line[0]);
    fx.band(place.at.2, line, rim, core, false, 1.0);
}

// ---- the karaoke line: the ball bounces from word to word, and the last word is you

/// What it sings: three words, and the last one on both sides of its hole.
const SONGS: [([&str; 3], [&str; 2]); 5] = [
    (["LA", "LA", "LA"], ["Y", "U!"]),
    (["OH", "OH", "OH"], ["N", "!"]),
    (["HEY", "HEY", "HEY"], ["Y", "!"]),
    (["LA", "DA", "DA"], ["W", "W!"]),
    (["NA", "NA", "NA"], ["G", "!"]),
];
/// How far along its way to where it lands the three words lie, and how high the letters of the last one are.
const WORDS: [f64; 3] = [0.2, 0.45, 0.72];
const BIG: f64 = 1.75;
/// Where the last word's letters begin to both sides of the ball's middle.
const HOLE: f64 = 1.42;

fn karaoke(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // (the last word is its mark)
    fx.no_ring();
    let song = &SONGS[(rnd(s.seed, 1) * SONGS.len() as f64) as usize % SONGS.len()];
    let k = (shot.len / 9.5).clamp(0.72, 1.0);
    let spots = lines(s, shot, song, k);
    last_word(fx, s, shot, song.1);
    for (i, (&word, &at)) in song.0.iter().zip(&spots).enumerate() {
        let b = i as f64 - 3.0;
        lyric(fx, s, word, at, k, i, b);
    }
    singer(fx, s);
    bouncing(fx, s, shot, &spots.map(|p| (p.0, p.1 - 0.62 * k)));
}

/// How far the last word's plate reaches from the middle of its ball: to the left, to the right, up and down.
fn sign(sides: [&str; 2]) -> (f64, f64, f64) {
    let far = |w: &str| HOLE + BIG * set(w).1 + 0.42;
    (far(sides[0]), far(sides[1]), 0.5 * BIG + 0.5)
}

/// Where the three words lie: along the way, but clear of the last word and of each other, as the lines of a song do.
fn lines(s: &Strike, shot: &Shot, song: &([&str; 3], [&str; 2]), k: f64) -> [P; 3] {
    let c = s.aim.unwrap_or(s.to);
    let (left, right, high) = sign(song.1);
    let mut spots = WORDS.map(|u| shot.at(u).0);
    let above = if s.me.1 > c.1 + 1.0 { 1.0 } else { -1.0 };
    let half = |i: usize| k * (0.92 * set(song.0[i]).1 / 2.0 + 0.5);
    let tall = 0.92 * k;
    for i in (0..3).rev() {
        let w = half(i);
        let mut p = spots[i];
        // (off the singer)
        let way = if c.0 < s.me.0 { -1.0 } else { 1.0 };
        if (p.0 - s.me.0).abs() < w + 1.1 && (p.1 - s.me.1).abs() < 0.5 * tall + 0.9 {
            p.0 = s.me.0 + way * (w + 1.1);
        }
        if p.0 + w > c.0 - left && p.0 - w < c.0 + right && (p.1 - c.1).abs() < high + tall {
            p.1 = c.1 + above * (high + tall);
        }
        if i < 2 {
            let q = spots[i + 1];
            if (p.0 - q.0).abs() < w + half(i + 1) && (p.1 - q.1).abs() < 2.0 * tall {
                // beside it if there is room, or else a line further
                let x = q.0 - way * (w + half(i + 1));
                if (x - s.me.0) * way > w + 1.1 {
                    p = (x, q.1);
                } else {
                    p.1 = q.1 + above * 2.0 * tall;
                }
            }
        }
        spots[i] = p;
    }
    spots
}

/// The word `word` lying at `at`, sung on the beat `b`: grey and cyan until the ball lands on it and it fills with
/// light from its left; out again as the ball comes back over it.
fn lyric(fx: &mut Fx, s: &Strike, word: &str, at: P, k: f64, i: usize, b: f64) {
    let up_ = pop(s.on(-4.0 + 0.2 * i as f64, -3.65 + 0.2 * i as f64));
    // (the ball is back over it, and puts it out)
    let back = [1.5, 1.0, 0.6][i];
    let out = ei(s.on(back + 0.4, back + 0.75));
    let size = k * up_ * (1.0 - out);
    if size < 0.05 {
        return;
    }
    let sung = s.since(b);
    let dead = s.since(back);
    let lit = sung >= 0.0 && dead < 0.0;
    let press = fade(sung, 0.16);
    let place = Place::facing(up(at, 0.45 * (1.0 - press)), 0.0)
        .scaled(size * (1.0 + 0.06 * press), size * (1.0 - 0.16 * press));
    let (letters, wide) = set(word);
    let high = 0.92;
    let half = high * wide / 2.0;
    let (fill, rim) = if lit { (NIGHT_LIT, PINK) } else { (NIGHT, CYAN) };
    if lit {
        fx.pool(at, 2.7 * k, PINK, 0.75 + 0.5 * press);
    }
    plate(fx, place, half + 0.46, 0.84, fill, rim, if lit { 0.4 } else { 0.0 });
    for &(c, x) in &letters {
        // (it fills from the left, a letter after the other)
        let on = lit && sung >= 0.11 * x / wide.max(0.1);
        let tube = if on {
            Tube {
                col: PINK,
                core: 0.62,
                r: 0.115 * size,
                free: false,
            }
        } else {
            Tube {
                col: mix(CYAN, NIGHT, 0.25),
                core: 0.0,
                r: 0.075 * size,
                free: false,
            }
        };
        glyph(fx, place, c, (high * x - half, -0.46), high, tube);
    }
    if sung > 0.0 {
        fx.embers(up(at, 1.0), None, sung, 0.4, 7, 6.0, PINK, s.seed + 10 * i as u64);
    }
}

/// The last word round the enemy, who is its O: cyan until the ball comes down on it; then its letters fly.
fn last_word(fx: &mut Fx, s: &Strike, shot: &Shot, sides: [&str; 2]) {
    let c = s.aim.unwrap_or(s.to);
    let up_ = pop(s.on(-3.4, -3.0));
    let struck = shot.age >= 0.0 && s.blows.iter().any(|b| dist(b.at, c) < 0.5);
    let (left, wl) = set(sides[0]);
    let right = set(sides[1]).0;
    let wl = BIG * wl;
    // each letter: which it is, and where its foot is from the ball's middle
    let mut all: Vec<(char, P)> = left
        .iter()
        .map(|&(ch, x)| (ch, (BIG * x - wl - HOLE, -0.5 * BIG)))
        .collect();
    all.extend(right.iter().map(|&(ch, x)| (ch, (BIG * x + HOLE, -0.5 * BIG))));
    if !struck || shot.age < 0.03 {
        // (no ball came: it goes out, a tube after the other)
        let miss = if struck { 0.0 } else { s.on(0.2, 1.4) };
        let size = up_ * (1.0 - ei(seg(miss, 0.75, 1.0)));
        if size < 0.05 {
            return;
        }
        let near = s.on(-1.0, 0.0);
        let (far_l, far_r, high) = sign(sides);
        let place = Place::facing(up(c, 0.4), 0.0).scaled(size, size);
        let mid = (c.0 + size * (far_r - far_l) / 2.0, c.1);
        let flat = Place::facing(up(mid, 0.4), 0.0).scaled(size, size);
        let (fill, rim) = if struck { (NIGHT_LIT, PINK) } else { (NIGHT, CYAN) };
        if struck {
            fx.pool(c, 5.0, PINK, 1.2);
        }
        plate(
            fx,
            flat,
            (far_l + far_r) / 2.0,
            high,
            fill,
            rim,
            if struck { 0.5 } else { 0.0 },
        );
        for (j, &(ch, at)) in all.iter().enumerate() {
            let out = miss > 0.15 + 0.12 * j as f64 && rnd(s.seed, (30.0 * miss) as u64 * 9 + j as u64) < 0.2 + miss;
            let tube = if struck {
                Tube {
                    col: PINK,
                    core: 0.62,
                    r: 0.21,
                    free: false,
                }
            } else {
                Tube {
                    col: if out {
                        mix(CYAN, NIGHT, 0.7)
                    } else {
                        mix(CYAN, WHITE, 0.3 * near)
                    },
                    core: 0.0,
                    r: 0.14 * size,
                    free: false,
                }
            };
            glyph(fx, place, ch, at, BIG, tube);
        }
        return;
    }
    // the letters fly: one at each of the others it strikes, the rest out to where its blast reaches
    let others: Vec<_> = s.blows.iter().filter(|b| dist(b.at, c) >= 0.5).collect();
    let n = all.len();
    for (j, &(ch, at)) in all.iter().enumerate() {
        let half = letter(ch).1 * BIG / 2.0;
        let from = (c.0 + at.0 + half, c.1);
        let (to, takes) = match others.get(n - 1 - j) {
            Some(b) => (b.rim, (b.age - shot.age).abs().max(0.12)),
            None => {
                let an = angle(c, from) + 0.55 * rnd2(s.seed, 20 + j as u64);
                (
                    polar(c, an, (s.reach + 1.6).max(3.6) + 0.7 * rnd(s.seed, 30 + j as u64)),
                    0.42,
                )
            }
        };
        let u = seg(shot.age, 0.0, takes);
        let left = 1.0 - ei(s.on(1.9, 2.4));
        if left < 0.05 {
            continue;
        }
        let p = along(from, to, eo(u));
        let turns = (0.55 + 0.4 * rnd(s.seed, 40 + j as u64)) * rnd2(s.seed, 50 + j as u64).signum() * TAU;
        let place = Place::facing(up(p, MID + 0.6 + 2.6 * bump(u) - 1.7 * u), turns * eo(u)).scaled(left, left);
        let hot = 1.0 - seg(shot.age, 0.45, 0.9);
        glyph(
            fx,
            place,
            ch,
            (-half, -0.5 * BIG),
            BIG,
            Tube {
                col: mix(hex(0xb46a9c), PINK, hot),
                core: 0.6 * hot,
                r: 0.18 * left,
                free: true,
            },
        );
    }
    fx.pool(c, 5.0, PINK, 1.2 * fade(shot.age, 0.35));
    fx.chips(up(c, MID), None, shot.age, 0.7, 14, 8.0, NIGHT_LIT, s.seed + 4);
    fx.embers(up(c, MID), None, shot.age, 0.6, 16, 11.0, PINK, s.seed + 5);
}

/// The shooter keeps time: down on the beat, up between.
fn singer(fx: &mut Fx, s: &Strike) {
    if s.b >= 3.0 {
        return;
    }
    let u = s.b - s.b.floor();
    let lean = if s.b.floor().rem_euclid(2.0) < 0.5 { 1.0 } else { -1.0 };
    let spits = fade(s.since(-3.5), 0.25);
    let gulp = fade(s.since(2.0), 0.3);
    fx.pose(
        s.who,
        Pose {
            off: (0.1 * lean * bump(u), -0.16 * bump(u)),
            size: 1.0 + 0.12 * spits + 0.12 * gulp,
            squash: -0.12 * fade(u * s.beat, 0.12) + 0.16 * spits,
            way: PI / 2.0,
            roll: 9.0 * lean * bump(u),
            ..Pose::REST
        },
    );
}

/// The bouncing ball: out of the singer onto the first word, a word a beat, always higher, down on the enemy on the one;
/// and back over the words, putting them out.
fn bouncing(fx: &mut Fx, s: &Strike, shot: &Shot, spots: &[P; 3]) {
    let (touch, way) = shot.at(1.0);
    let end = polar(touch, way, -0.72);
    // (its places by the beat, the hop between two of them, and how big it is there)
    let stops = [
        (-3.5, s.me, 0.0, 0.3),
        (-3.0, spots[0], 1.1, 0.5),
        (-2.0, spots[1], 1.7, 0.56),
        (-1.0, spots[2], 2.2, 0.64),
        (0.0, end, 3.4, 0.84),
        (1.0, spots[1], 2.6, 0.6),
        (2.0, s.me, 1.7, 0.35),
    ];
    let Some(i) = stops.windows(2).position(|w| s.b >= w[0].0 && s.b < w[1].0) else {
        return;
    };
    let ((b0, p, _, r0), (b1, q, high, r1)) = (stops[i], stops[i + 1]);
    let v = seg(s.b, b0, b1);
    let slam = i == 3;
    // up quickly and down with all its weight on the last one
    let (go, lift) = if slam {
        (
            eo(v * 1.15),
            if v < 0.5 {
                eo(v / 0.5)
            } else {
                1.0 - ei((v - 0.5) / 0.5)
            },
        )
    } else {
        (v, 1.0 - (2.0 * v - 1.0) * (2.0 * v - 1.0))
    };
    let at = |go: f64, lift: f64| {
        let p = along(p, q, go);
        (p.0, p.1 - high * lift)
    };
    let c = at(go, lift);
    let r = lerp(r0, r1, v) * (1.0 + 0.32 * lift);
    // flat where it lands, long as it flies
    let hit = if i == 4 { 1.0 } else { 0.45 };
    let flat = hit * fade(s.since(b0), 0.13) * f64::from(i > 0);
    let fast = 0.18 * (1.0 - lift) * f64::from(i > 0) * (1.0 - flat);
    let before = at(
        (go - 0.06).max(0.0),
        if slam && v > 0.5 { (lift + 0.2).min(1.0) } else { lift },
    );
    let along_ = if i == 4 && s.age < 0.05 { way } else { angle(before, c) };
    let (sx, sy) = if i == 4 && s.age < 0.05 {
        (1.0 - 0.36 * flat, 1.0 + 0.24 * flat)
    } else {
        (1.0 + fast, 1.0 - 0.6 * fast)
    };
    if slam && v > 0.5 {
        fx.streaks(up(c, MID), PI / 2.0 - 0.35 * s.dir(), 3.0, 0.7 * r, WHITE, 0.9);
    }
    fx.pool(along(p, q, go), 1.6, GOLD, 0.5);
    let mut t = Tool::new(Place::along(up(c, MID + 0.6 + 2.0 * lift), along_));
    t.oval((0.0, 0.0), r * sx, r * sy, hex(0xffc21e))
        .oval((0.0, 0.0), 0.74 * r * sx, 0.74 * r * sy, hex(0xffdc50))
        .flat();
    fx.tool(t);
    let mut shine = Tool::new(Place::facing(up(c, MID + 0.6 + 2.0 * lift), -0.5));
    shine.oval((-0.1 * r, 0.42 * r), 0.3 * r, 0.17 * r, WHITE).flat();
    fx.tool(shine);
}

// ---- DOO-WOP: three backing singers throw neon words, and their O's stay round your neck

/// What they sing: a word each, then one all together on two lines. (Mostly the first.)
const TUNES: [[[&str; 2]; 3]; 2] = [
    [["DOO", ""], ["WOP", ""], ["SH-", "BOOM!"]],
    [["BOP", ""], ["SHOO", ""], ["DOO-", "WAH!"]],
];
/// The singers' colours, and what their words burst in.
const TRIO: [Col; 3] = [CYAN, GOLD, PINK];
const BURSTS: [Col; 3] = [CYAN, hex(0xff9a4a), PINK];
/// How high their letters are.
const CAP: f64 = 1.1;
/// How long each word is on its way, beats.
const SLIDES: f64 = 3.0;

fn doo_wop(fx: &mut Fx, s: &Strike) {
    let tune = &TUNES[usize::from(rnd(s.seed, 2) < 0.35)];
    let homes = backing(fx, s);
    // the lead sways the other way
    if s.b < 3.4 {
        let sway = sway(s.b);
        let belts = (0..3)
            .map(|i| fade(s.since(f64::from(i) - SLIDES), 0.3))
            .fold(0.0, f64::max);
        fx.pose(
            s.who,
            Pose {
                off: (-0.16 * sway, -0.1 * bump(s.b - s.b.floor())),
                roll: -9.0 * sway,
                size: 1.0 + 0.1 * belts,
                ..Pose::REST
            },
        );
    }
    for shot in s.shots.iter().rev() {
        let i = shot.i.min(2);
        let from = if i == 2 { homes[1] } else { homes[2 * i] };
        word_sign(fx, s, shot, &tune[i], i, from);
    }
}

/// Left on a beat and right on the next, with a little hold at each end.
fn sway(b: f64) -> f64 {
    (1.7 * cos(PI * b)).clamp(-1.0, 1.0)
}

/// The three backing singers behind the lead: small ones of its own kind in quiffs and bow ties. Returns where they
/// stand.
fn backing(fx: &mut Fx, s: &Strike) -> [P; 3] {
    let dir = s.dir();
    let homes = [(-1.85, -1.75), (-2.35, 0.1), (-1.85, 1.95)].map(|p| (s.me.0 + dir * p.0, s.me.1 + p.1));
    let sway = sway(s.b);
    for (i, home) in homes.iter().enumerate() {
        let k = i as f64;
        let come = eo(s.on(-4.0 + 0.16 * k, -3.6 + 0.16 * k));
        let go = ei(s.on(3.25 + 0.12 * k, 3.75 + 0.12 * k));
        if come <= 0.0 || go >= 1.0 {
            continue;
        }
        // each steps forward for its word, and all three for the last
        let steps = fade(s.since(k - SLIDES), 0.5).max(if i == 2 { 0.0 } else { fade(s.since(-1.0), 0.5) });
        let hops = (0..3).map(|j| fade(s.since(f64::from(j)), 0.22)).fold(0.0, f64::max);
        let bow = bump(s.on(2.9, 3.3));
        let away = 5.0 * (1.0 - come) + 5.0 * go;
        let at = (
            home.0 + 0.24 * sway + dir * (0.55 * steps - away),
            home.1 - 0.22 * bump(s.b - s.b.floor()) - 0.3 * hops + 0.25 * bow,
        );
        let r = 0.68 * (1.0 + 0.16 * steps);
        backer(fx, s, at, r, 0.2 * sway + dir * (0.35 * bow + 0.12 * steps), TRIO[i]);
        // (they snap their fingers between the beats)
        let snap = s.since(0.5 * (2.0 * s.b).floor());
        if (2.0 * s.b).floor().rem_euclid(2.0) > 0.5 && s.b < 3.0 && s.b > -3.6 {
            let hand = up(off(at, 0.0, 0.95 * r * sway.signum(), 0.2), 1.4);
            fx.embers(hand, None, snap, 0.16, 4, 5.0, TRIO[i], s.seed + i as u64);
        }
    }
    homes
}

/// One backing singer at `at`, `r` big and leaning by `lean`: a small ball with a shining quiff and a bow tie.
fn backer(fx: &mut Fx, s: &Strike, at: P, r: f64, lean: f64, col: Col) {
    fx.pool(at, 2.0, col, 0.45);
    fx.ring3(up(at, 0.5 * r), 1.12 * r, 0.09, col, 1.0);
    fx.ghost(s.side, up(at, r), r, 1.0);
    let dir = s.dir();
    let place = Place::facing(up(at, r + 0.25), lean).scaled(r, r);
    let shape = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| (dir * p.0, p.1)).collect() };
    let mut hair = Tool::new(place);
    hair.slab(
        &shape(&[
            (-0.86, 0.42),
            (-0.94, 0.78),
            (-0.7, 1.06),
            (-0.2, 1.2),
            (0.2, 1.46),
            (0.72, 1.6),
            (1.14, 1.4),
            (1.2, 1.02),
            (0.96, 0.76),
            (0.6, 0.72),
            (0.1, 0.8),
            (-0.4, 0.76),
        ]),
        hex(0x241c38),
    );
    fx.tool(hair);
    let gloss: Vec<(P, f64)> = shape(&[(-0.62, 0.92), (-0.16, 1.02), (0.3, 1.26), (0.74, 1.36), (0.98, 1.2)])
        .into_iter()
        .map(|p| (place.point(p), 0.05))
        .collect();
    fx.band(r + 0.3, gloss, hex(0x8f8ac8), 0.3, false, 1.0);
    let mut tie = Tool::new(place);
    tie.slab(&[(-0.06, -0.94), (-0.52, -0.66), (-0.52, -1.24)], col)
        .slab(&[(0.06, -0.94), (0.52, -1.24), (0.52, -0.66)], col)
        .oval((0.0, -0.94), 0.14, 0.16, mix(col, WHITE, 0.5));
    fx.tool(tie);
}

/// The letters of `lines` set round the middle of their sign, `cap` high (each with where its foot is), and how far
/// their plate reaches from the middle, across and up.
fn spell(lines: &[&str; 2], cap: f64) -> (Vec<(char, P)>, P) {
    let rows: Vec<&str> = lines.iter().copied().filter(|l| !l.is_empty()).collect();
    let (n, step) = (rows.len() as f64, 1.32 * cap);
    let mut out = Vec::new();
    let mut half: f64 = 0.0;
    for (j, row) in rows.iter().enumerate() {
        let (letters, wide) = set(row);
        half = half.max(cap * wide / 2.0);
        let foot = step * ((n - 1.0) / 2.0 - j as f64) - cap / 2.0;
        out.extend(letters.into_iter().map(|(c, x)| (c, (cap * (x - wide / 2.0), foot))));
    }
    (out, (half + 0.44, (step * (n - 1.0) + cap) / 2.0 + 0.4))
}

/// One word of theirs: a neon sign that slides and turns over the page in three steps, a step a beat, breaks at whoever
/// it meets, and leaves an O round him.
fn word_sign(fx: &mut Fx, s: &Strike, shot: &Shot, lines: &[&str; 2], i: usize, from: P) {
    let (letters, half) = spell(lines, CAP);
    let col = TRIO[i];
    let b0 = i as f64 - SLIDES;
    let (end, way) = shot.at(1.0);
    // (its front edge meets the rim)
    let reach = (half.0 / cos(way).abs().max(1e-6)).min(half.1 / sin(way).abs().max(1e-6));
    let stop = polar(end, way, -reach);
    if shot.age < 0.02 {
        let v = s.on(b0, b0 + SLIDES);
        if s.b < b0 - 0.05 {
            return;
        }
        let step = (3.0 * v).min(2.999_9);
        let f = step - step.floor();
        let u = (step.floor() + if step < 2.0 { eio(eio(f)) } else { ei(f) }) / 3.0;
        let path = shot.at(u).0;
        let back = lerp(0.0, reach, u);
        let near = (
            (path.0 + (from.0 - s.me.0) * (1.0 - u)),
            path.1 + (from.1 - s.me.1) * (1.0 - u),
        );
        let p = polar(near, shot.at(u).1, -back);
        let size = 0.35 + 0.65 * pop(seg(v, 0.0, 0.16));
        // a turn on its heel in the middle step, a lean in the others
        let spin = if (1.0..2.0).contains(&step) {
            cos(TAU * eio(f)).abs().max(0.12)
        } else {
            1.0
        };
        let lean = 0.2 * sway(s.b) * (1.0 - ei(seg(v, 0.8, 1.0)));
        let h = MID + 1.1 - 0.3 * i as f64 + 0.8 * bump(f);
        let place = Place::facing(up(p, h), lean).scaled(size * spin, size);
        fx.pool(p, 2.6 + 0.3 * half.0, col, 0.7);
        let lit = v > 0.05 && !(v < 0.16 && rnd(s.seed, (60.0 * v) as u64 + 90) < 0.4);
        plate(fx, place, half.0, half.1, NIGHT, col, if lit { 0.45 } else { 0.0 });
        for &(c, at) in &letters {
            glyph(
                fx,
                place,
                c,
                at,
                CAP,
                Tube {
                    col: if lit { col } else { mix(col, NIGHT, 0.55) },
                    core: if lit { 0.6 } else { 0.0 },
                    r: 0.14 * size,
                    free: false,
                },
            );
        }
        if step >= 2.0 {
            fx.streaks(up(p, h - 0.4), way, 2.0 + 2.0 * f, half.1, col, 0.8 * f);
        }
        return;
    }
    let age = shot.age;
    let blow = s.blows.iter().find(|b| b.landed() && (b.age - age).abs() < 0.05);
    if let Some(b) = blow {
        let col = colour(s, b, Some(BURSTS[i]));
        land(
            fx,
            s,
            b,
            &if i == 2 {
                Hit::FULL
            } else {
                Hit {
                    light: 0.8,
                    ..Hit::FULL
                }
            }
            .in_col(col),
        );
    } else {
        fx.star(up(end, MID), 1.2, col, age, s.seed + i as u64);
    }
    // its O drops round him
    let ring_ = blow.filter(|b| !b.shielded);
    let mut spare = ring_.is_none();
    let c = blow.map_or(end, |b| b.at);
    for (j, &(ch, at)) in letters.iter().enumerate() {
        let mid = (stop.0 + at.0 + CAP * letter(ch).1 / 2.0, stop.1 - at.1 - CAP / 2.0);
        if ch == 'O' && !spare {
            spare = true;
            if let Some(b) = ring_ {
                hoop(fx, s, i, mid, b, age, col);
            }
            continue;
        }
        let n = 100 * i as u64 + j as u64;
        let an = angle(c, mid) + 0.7 * rnd2(s.seed, 200 + n);
        let to = polar(c, an, 3.3 + 1.6 * rnd(s.seed, 210 + n));
        let u = seg(age, 0.0, 0.45 + 0.15 * rnd(s.seed, 220 + n));
        let left = 1.0 - ei(seg(age, 0.6, 0.85));
        if left < 0.05 {
            continue;
        }
        let turns = (0.6 + 0.6 * rnd(s.seed, 230 + n)) * rnd2(s.seed, 240 + n).signum() * TAU;
        let place = Place::facing(
            up(along(mid, to, eo(u)), MID + 0.5 + 2.4 * bump(u) - 1.6 * u),
            turns * eo(u),
        );
        let hot = 1.0 - seg(age, 0.35, 0.6);
        glyph(
            fx,
            place.scaled(left, left),
            ch,
            (-0.5 * CAP * letter(ch).1, -0.5 * CAP),
            CAP,
            Tube {
                col: mix(hex(0x8a7a96), col, hot),
                core: 0.6 * hot,
                r: 0.14 * left,
                free: true,
            },
        );
    }
    fx.chips(
        up(stop, MID),
        Some(way + PI),
        age,
        0.7,
        10 + 6 * i as u64,
        8.0,
        NIGHT_LIT,
        s.seed + 40 + i as u64,
    );
    fx.scraps(
        up(stop, MID),
        age,
        0.9,
        10,
        7.0,
        mix(col, WHITE, 0.4),
        s.seed + 50 + i as u64,
    );
}

/// The O of the word `i`: up from where it stood in its sign, over the ball that the blow `b` hit, and down round it like
/// a hoop. It stays until the turn is over; if the ball is gone it lies where it stood.
fn hoop(fx: &mut Fx, s: &Strike, i: usize, from: P, b: &Blow, age: f64, col: Col) {
    let c = b.at;
    let r = 1.32 + 0.31 * i as f64;
    let u = seg(age, 0.0, 0.5 * s.beat);
    let on = age - 0.5 * s.beat;
    let gone = s.on(3.3 + 0.1 * i as f64, 3.75 + 0.1 * i as f64);
    if gone >= 1.0 {
        return;
    }
    let at = along(from, c, eo(u));
    let high = if b.popped { 0.15 } else { 1.0 };
    let h = lerp(MID + 1.0, high, u) + 5.0 * bump(u);
    // it wobbles as it settles
    let ring_ = if on > 0.0 { 0.12 * ring(on, 3.0, 0.4) } else { 0.0 };
    let size = lerp(0.4 * CAP, r, eo(u)) + ring_;
    let dark = gone > 0.0 && rnd(s.seed, (40.0 * s.now) as u64 + i as u64) < 0.25 + gone;
    let at = (at.0 + 0.5 * ring_, at.1 - 0.4 * ring_);
    let tube: Vec<(P, f64)> = (0..=36)
        .map(|j| (polar(at, TAU * f64::from(j) / 36.0, size), 0.125))
        .collect();
    if dark {
        fx.band(h, tube, mix(col, NIGHT, 0.55), 0.0, true, 1.0);
    } else {
        fx.pool(at, 1.6 * r, col, 0.55);
        fx.band(h, tube, col, 0.5, true, 1.0);
    }
    if on > 0.0 {
        fx.embers(up(c, 0.4), None, on, 0.3, 9, 7.0, col, s.seed + 60 + i as u64);
    }
}

/// What the words leave: broken tubes, grey on the page, and one of them that still tries.
fn broken_tubes(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|m| m.age >= 0.8) else {
        return;
    };
    let bits: [(char, f64, f64, f64); 5] = [
        ('D', -2.0, -1.2, -0.4),
        ('W', 1.7, -1.5, 0.5),
        ('P', -1.7, 1.45, 0.9),
        ('S', 1.95, 1.0, -0.3),
        ('O', 0.1, 2.05, 0.2),
    ];
    for (j, &(c, x, y, a)) in bits.iter().enumerate() {
        let a = a + 0.4 * rnd2(s.seed, 300 + j as u64);
        let at = (
            m.at.0 + x + 0.3 * rnd2(s.seed, 310 + j as u64),
            m.at.1 + y + 0.3 * rnd2(s.seed, 320 + j as u64),
        );
        let tries =
            c == 'O' && s.now.rem_euclid(2.0 * s.beat) < 0.9 * s.beat && rnd(s.seed, (24.0 * s.now) as u64) > 0.12;
        painted(
            &mut fx.paper(),
            c,
            off(at, a, -0.26, 0.4),
            a,
            0.85,
            if tries { PINK } else { hex(0xb8aebf) },
        );
        if tries {
            fx.pool(at, 1.3, PINK, 0.5);
        }
    }
}

// ---- WORD STEPS: up the scale, a step an eighth, and no step at the end of it

/// The scale, and what its steps shine in.
const SCALE: [(&str, Col); 7] = [
    ("DO", hex(0x3cc8ff)),
    ("RE", hex(0x5a8cff)),
    ("MI", hex(0x8c6eff)),
    ("FA", hex(0xc85aff)),
    ("SO", hex(0xff50d2)),
    ("LA", hex(0xff5f8c)),
    ("TI", hex(0xff9646)),
];
/// Half a step's width and its height, and how far the next is from it: along, and up.
const STEP: P = (0.9, 1.02);
const RISE: P = (1.76, 0.5);
/// How many steps are to be seen at once: the lowest folds away as a new one comes, as on an escalator.
const SEEN: usize = 5;
/// When the stair goes, and when the ball has noticed, beats since the one.
const POPS: f64 = 3.1;
const FALLS: f64 = 3.68;

fn word_steps(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // it sings higher and higher, on its toes; then it can't look
    let sung = (2.0 * s.b).floor().clamp(-1.0, 6.0);
    let on = s.b >= 0.0 && s.b < POPS;
    let note_ = fade(s.since(0.5 * sung), 0.2);
    let high = if on { (sung + 1.0) / 7.0 } else { 0.0 };
    let duck = bump(s.on(3.7, 4.5));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.5 * high - 0.12 * note_),
            squash: 0.18 * high + 0.12 * note_ - 0.2 * duck,
            way: PI / 2.0,
            roll: 5.0 * if sung.rem_euclid(2.0) < 0.5 { 1.0 } else { -1.0 } * note_ - 12.0 * s.dir() * duck,
            size: 1.0 + 0.1 * fade(s.since(-3.0), 0.3),
            ..Pose::REST
        },
    );
    cube(fx, s, shot);
    if let Some(b) = s.blows.first().filter(|b| b.landed() && !b.shielded && !b.popped) {
        // (the steps are its state's: see `stairs`)
        fx.pool(b.at, 3.0, SCALE[0].1, fade(b.age, 0.4));
    }
}

/// DO, a block that tumbles over the page a quarter turn an eighth, and is right way up as it runs under the ball.
fn cube(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (word, col) = SCALE[0];
    let grown = pop(s.on(-3.7, -3.2));
    let hit = s.blows.iter().any(|b| b.landed() && !b.shielded);
    if grown <= 0.0 || (shot.age >= 0.0 && hit) || shot.age > 0.9 {
        return;
    }
    let half = 0.86;
    let v = 6.0 * s.on(-3.0, 0.0);
    let (k, f) = (v.floor().min(5.0), v - v.floor().min(5.0));
    // (it stands on its edge for a moment and falls over it)
    let g = if f < 0.45 {
        0.35 * eo(f / 0.45)
    } else {
        0.35 + 0.65 * ei((f - 0.45) / 0.55)
    };
    let u = (k + g) / 6.0;
    let (end, way) = shot.at(1.0);
    let (p, _) = shot.at(u);
    let back = half * u;
    let mut at = polar(p, way, -back);
    let mut turn_ = (k + g - 6.0) * 0.5 * PI * s.dir();
    let mut high = 0.42 * bump(g) * half;
    let mut size = grown;
    if shot.age >= 0.0 && !hit {
        // it met something harder: it drops where it is
        at = polar(end, way, -half - 1.2 * eo(seg(shot.age, 0.0, 0.3)));
        turn_ = -0.5 * PI * s.dir() * eo(seg(shot.age, 0.0, 0.4));
        high = 0.0;
        size = 1.0 - ei(seg(shot.age, 0.6, 0.85));
    }
    if size < 0.05 {
        return;
    }
    let place = Place::facing(up((at.0, at.1 - high), 0.5 + high), turn_).scaled(size, size);
    fx.pool(at, 2.2, col, 0.6);
    let lit = s.b < -3.0 || f < 0.5 || shot.age >= 0.0;
    plate(
        fx,
        place,
        half,
        half,
        mix(NIGHT, col, 0.12),
        col,
        if lit { 0.4 } else { 0.0 },
    );
    let (letters, wide) = set(word);
    for &(c, x) in &letters {
        glyph(
            fx,
            place,
            c,
            (0.72 * (x - wide / 2.0), -0.36),
            0.72,
            Tube {
                col,
                core: 0.6,
                r: 0.1 * size,
                free: false,
            },
        );
    }
    if k >= 1.0 && f < 0.4 && s.b < 0.0 {
        fx.dust((at.0, at.1 + half), 0.7, f / 0.4, s.seed + k as u64);
    }
}

/// One step of the stair, the middle of its front edge at `at`: a dark block with its word, and its top lit.
fn stair(fx: &mut Fx, at: P, h: f64, i: usize, lit: f64, size: f64) {
    let (word, col) = SCALE[i];
    let place = Place::facing(up(at, h), 0.0).scaled(size, size);
    let (w, d) = STEP;
    let mut block = Tool::new(place);
    block
        .slab(
            &[(-w, 0.0), (w, 0.0), (w, -d), (-w, -d)],
            mix(NIGHT, col, 0.1 + 0.16 * lit),
        )
        .slab(
            &[(-0.86 * w, 0.42), (0.86 * w, 0.42), (w, 0.0), (-w, 0.0)],
            mix(mix(col, NIGHT, 0.35), mix(col, WHITE, 0.45), lit),
        );
    fx.tool(block);
    let (letters, wide) = set(word);
    let cap = 0.66;
    for &(c, x) in &letters {
        glyph(
            fx,
            place,
            c,
            (cap * (x - wide / 2.0), -0.5 * d - 0.5 * cap),
            cap,
            Tube {
                col,
                core: 0.35 + 0.35 * lit,
                r: 0.088 * size,
                free: false,
            },
        );
    }
}

/// The ball is sung up the stair: a step comes up under it each eighth and the others move down one; then they pop from
/// the bottom, it stands on nothing, looks, and falls.
fn stairs(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    // (the page is about 26 balls wide; the stair comes from the other side)
    let from = if w.at.0 > 12.9 { -1.0 } else { 1.0 };
    let c = w.at;
    if let Some(age) = w.ended {
        if w.blow.is_some() || w.b > 3.5 {
            crash(fx, w, c, from, age);
        }
        return;
    }
    let b = w.b;
    let top = (2.0 * b).floor().clamp(0.0, 6.0);
    let since = (b - 0.5 * top) * w.beat;
    // the escalator: how far the steps have moved down since the last one came
    let come = eo(seg(since, 0.0, 0.13));
    let high = top + come;
    let gone = |i: usize| s_on(b, POPS + 0.06 * i as f64, POPS + 0.06 * i as f64 + 0.1);
    let foot = (c.0, c.1 + 0.72);
    for i in (0..=top as usize).rev() {
        let down = top - i as f64 - (1.0 - come);
        let at = (foot.0 + from * RISE.0 * down.max(0.0), foot.1 + RISE.1 * down.max(0.0));
        // the new one shoves up from under the page; the last one folds
        let new = i as f64 == top;
        let at = match (new, i) {
            // (the first is the block that has just run into it)
            (true, 0) => along((c.0 + from * 1.9, c.1 - 0.5), at, come),
            (true, _) => (at.0, at.1 + 0.9 * (1.0 - come)),
            _ => at,
        };
        let fold = 1.0 - eo(seg(down, SEEN as f64 - 1.0, SEEN as f64 - 0.2));
        let pops = gone(i);
        let size = fold * (1.0 + 0.25 * bump(pops)) * if pops >= 1.0 { 0.0 } else { 1.0 - 0.6 * ei(pops) };
        if size < 0.06 {
            if pops >= 1.0 && fold > 0.1 {
                let age = (b - POPS - 0.06 * i as f64 - 0.1) * w.beat;
                let mid = (at.0, at.1 + 0.4);
                fx.scraps(up(mid, 0.6), age, 0.5, 7, 6.0, SCALE[i].1, w.seed + i as u64);
                fx.puff(
                    up(mid, 0.6),
                    0.9,
                    mix(SCALE[i].1, WHITE, 0.6),
                    seg(age, 0.0, 0.35),
                    w.seed + 9 + i as u64,
                );
            }
            continue;
        }
        let lit = if new { fade(since, 0.4).max(0.35) } else { 0.25 };
        fx.pool(
            (at.0, at.1 + 0.6),
            1.9,
            SCALE[i].1,
            0.35 + 0.5 * if new { fade(since, 0.3) } else { 0.0 },
        );
        stair(fx, at, LOW + 0.03 * (top - i as f64), i, lit, size);
    }
    // the ball: up a step with a hop; it hangs; it looks; it falls
    let hop = if b < POPS { bump(seg(since, 0.0, 0.2)) } else { 0.0 };
    let fall = ei(s_on(b, FALLS, 4.0));
    let hang = s_on(b, POPS + 0.3, FALLS);
    let up_ = 0.5 * high * (1.0 - fall);
    let shake = if hang > 0.35 && fall <= 0.0 {
        0.06 * cos(60.0 * w.t)
    } else {
        0.0
    };
    fx.pose(
        w.ball,
        Pose {
            off: (shake, (-0.1 * high - 0.3 * hop) * (1.0 - fall)),
            lift: up_ + 0.5 * hop,
            roll: from * (-26.0 * eio(seg(hang, 0.15, 0.4)) * (1.0 - fall)) + 300.0 * from * fall,
            squash: 0.16 * bump(seg(since, 0.0, 0.12)) * f64::from(b < POPS) + 0.3 * fall,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if fall > 0.0 {
        fx.streaks(
            up((c.0, c.1 - 1.0), MID + 1.0),
            PI / 2.0,
            2.6 * fall,
            0.9,
            WHITE,
            0.9 * fall,
        );
    }
}

/// How far `b` is from `a` to `z`, 0 to 1.
fn s_on(b: f64, a: f64, z: f64) -> f64 {
    seg(b, a, z)
}

/// It comes down: the page gives, and there is the last note of the scale.
fn crash(fx: &mut Fx, w: &Worn, c: P, from: f64, age: f64) {
    thud(fx, c, 1.9, age, w.seed);
    fx.cracks(
        c,
        2.6,
        9,
        eo(seg(age, 0.0, 0.12)),
        0.8 * (1.0 - seg(age, 0.8, 1.2)),
        w.seed,
    );
    fx.ripple(c, 9.0 * age, 1.6, 2.0, 0.28 * fade(age, 0.6));
    fx.pose(
        w.ball,
        Pose {
            squash: -0.42 * fade(age, 0.22) + 0.1 * ring(age, 6.0, 0.6),
            way: PI / 2.0,
            roll: 14.0 * ring(age, 5.0, 0.7),
            ..Pose::REST
        },
    );
    // DO!, an octave up
    let size = 1.35 * pop(seg(age, 0.02, 0.16)) * (1.0 - ei(seg(age, 0.45, 0.62)));
    if size > 0.05 {
        let (letters, wide) = set("DO!");
        let out = eo(seg(age, 0.0, 0.3));
        let at = up((c.0 - from * (1.9 + 1.3 * out), c.1 - 1.1 * out), HIGH);
        let place = Place::facing(at, -0.12 + 0.1 * ring(age, 5.0, 0.5)).scaled(size, size);
        for &(ch, x) in &letters {
            glyph(
                fx,
                place,
                ch,
                (x - wide / 2.0, -0.5),
                1.0,
                Tube {
                    col: SCALE[0].1,
                    core: 0.55,
                    r: 0.15 * size,
                    free: true,
                },
            );
        }
        fx.glow(at, 2.4, SCALE[0].1, 0.7 * fade(age, 0.6));
    }
}

/// What it leaves: the dent, and beside it the last step, broken off, its word gone out.
fn last_step(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 4.0 * s.beat) {
        let seed = s.seed + 400 + i as u64;
        fx.cracks(m.at, 2.0, 7, 1.0, 0.5, seed);
        fx.scorch(m.at, 1.3, 0.3, seed);
        let (at, a) = ((m.at.0 + 1.9 * s.dir(), m.at.1 + 1.75), 0.35 + 0.3 * rnd2(seed, 1));
        let q = |x: f64, y: f64| off(at, a, x, y);
        let mut pen = fx.paper();
        pen.poly(
            &[
                q(-0.95, -0.5),
                q(0.4, -0.55),
                q(0.62, -0.1),
                q(0.9, -0.2),
                q(0.95, 0.5),
                q(-0.9, 0.52),
            ],
            hex(0x3a3148),
            0.85,
        )
        .poly(
            &[
                q(-0.86, -0.42),
                q(0.34, -0.46),
                q(0.56, 0.0),
                q(0.84, -0.08),
                q(0.87, 0.42),
                q(-0.82, 0.44),
            ],
            hex(0x4d4160),
            0.9,
        );
        let (letters, wide) = set("TI");
        for (c, x) in letters {
            painted(
                &mut pen,
                c,
                q(0.62 * (x - wide / 2.0) - 0.12, 0.3),
                a,
                0.62,
                hex(0x9a8a78),
            );
        }
    }
}

/// The letter `c` painted on the page, its foot at `at`, `k` high and turned by `a`: a tube gone out.
fn painted(pen: &mut Pen, c: char, at: P, a: f64, k: f64, col: Col) {
    for line in letter(c).0 {
        let pts: Vec<P> = line.iter().map(|p| off(at, a, k * p.0, -k * p.1)).collect();
        pen.stroke(&pts, 0.2 * k, 0.2 * k, hex(0x2c2436), 0.75)
            .stroke(&pts, 0.11 * k, 0.11 * k, col, 0.9);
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
